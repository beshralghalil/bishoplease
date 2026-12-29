//! A game between two devices in one network. This only carries the messages. The interface of the
//! host has the game and the clock.

use std::{
    io::{BufRead, BufReader, Read, Write},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::Duration,
};

use link::{Code, Computer, Input, Line, Listener, Lookout, Output, Request, Sign, Waiting};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, ipc::Channel};

use crate::error::Error;

/// Of one message, in bytes. The longest game possible fits.
const LONGEST: u64 = 64 << 10;
/// An empty line says that this side is still here.
const BEAT: Duration = Duration::from_secs(2);
/// After this silence, the other side is gone.
const GONE: Duration = Duration::from_secs(7);

#[derive(Default)]
pub struct Nearby {
    listener: Mutex<Option<Listener>>,
    /// Up while the chair is free.
    sign: Mutex<Option<Sign>>,
    lookout: Mutex<Option<Lookout>>,
    table: Mutex<Table>,
}

#[derive(Default)]
struct Table {
    /// To the other player.
    output: Option<Output>,
    /// Counts the lines, so the end of an old one changes nothing.
    line: u64,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    White,
    Black,
}

#[derive(Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Winner {
    White,
    Black,
    Draw,
}

/// What the board does not show.
#[derive(Clone, Copy, Serialize, Deserialize)]
pub enum Reason {
    #[serde(rename = "by resignation")]
    Resigned,
    #[serde(rename = "on time")]
    Time,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct End {
    winner: Winner,
    reason: Option<Reason>,
}

/// Milliseconds.
#[derive(Clone, Serialize, Deserialize)]
pub struct Time {
    white: f64,
    black: f64,
}

/// What the players tell each other. The guest only says what it wants.
#[derive(Clone, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum Message {
    Hello {
        name: String,
    },
    Move {
        /// How many moves came before.
        at: usize,
        uci: String,
    },
    Resign,
    /// Offers a draw, or accepts one.
    Draw,
    Decline,
    /// From the host, whenever something changes: everything there is to know.
    State {
        /// Another number is another game.
        game: u64,
        /// Of the host.
        name: String,
        /// The side of the guest.
        you: Side,
        /// Where it started, if not at the usual start.
        fen: Option<String>,
        moves: Vec<String>,
        time: Option<Time>,
        /// Who offers a draw.
        offer: Option<Side>,
        end: Option<End>,
    },
}

/// For the other player.
#[derive(Serialize)]
pub struct Invitation {
    code: Code,
    /// Of this device, with the port. The likely one is first.
    addresses: Vec<String>,
}

impl Nearby {
    fn table(&self) -> MutexGuard<'_, Table> {
        self.table.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn listener(&self) -> MutexGuard<'_, Option<Listener>> {
        self.listener.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn sign(&self) -> MutexGuard<'_, Option<Sign>> {
        self.sign.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn lookout(&self) -> MutexGuard<'_, Option<Lookout>> {
        self.lookout.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leave(&self) {
        *self.sign() = None;
        *self.listener() = None;
        let mut table = self.table();
        table.output = None;
        table.line += 1;
    }
}

/// Takes the only free chair.
fn sit_down(app: &AppHandle, line: Line) -> Result<(u64, BufReader<Input>), Error> {
    let (input, output) = line.split(Some(GONE))?;
    let nearby = app.state::<Nearby>();
    let mut table = nearby.table();
    table.output = Some(output);
    table.line += 1;
    let line = table.line;
    drop(table);
    let app = app.clone();
    thread::spawn(move || {
        loop {
            thread::sleep(BEAT);
            let nearby = app.state::<Nearby>();
            let mut table = nearby.table();
            if table.line != line {
                return;
            }
            let Some(output) = &mut table.output else { return };
            // When it fails, the other thread notices the silence.
            let _ = output.write_all(b"\n");
        }
    });
    Ok((line, input))
}

/// Until the line ends.
fn listen(app: &AppHandle, line: u64, mut input: BufReader<Input>) {
    let nearby = app.state::<Nearby>();
    while let Some(text) = read_line(&mut input) {
        if text == b"\n" {
            continue;
        }
        let Ok(message) = serde_json::from_slice::<Message>(&text) else { break };
        if nearby.table().line != line {
            return;
        }
        // Fails only when the window is gone.
        let _ = app.emit("nearby", message);
    }
    let mut table = nearby.table();
    if table.line == line {
        table.output = None;
        let _ = app.emit("nearby-lost", ());
    }
}

fn read_line(input: &mut impl BufRead) -> Option<Vec<u8>> {
    let mut text = Vec::new();
    input.take(LONGEST).read_until(b'\n', &mut text).ok()?;
    text.ends_with(b"\n").then_some(text)
}

fn welcome(app: &AppHandle, mut line: Line) -> Result<(), Error> {
    let is_game = line.request()? == Request::Game;
    if !is_game || app.state::<Nearby>().table().output.is_some() {
        return Ok(line.refuse(&Error::GameFull)?);
    }
    line.send(&Ok::<_, String>(()))?;
    let (line, input) = sit_down(app, line)?;
    *app.state::<Nearby>().sign() = None;
    listen(app, line, input);
    Ok(())
}

/// Lets one player in, until `leave_nearby`. Each invitation has its own code.
#[tauri::command(async)]
pub fn invite_nearby(
    app: AppHandle,
    nearby: State<'_, Nearby>,
    name: &str,
) -> Result<Invitation, Error> {
    nearby.leave();
    let code = Code::short()?;
    let table = app.clone();
    *nearby.listener() = Some(Listener::for_game(code.clone(), move |line| {
        if let Err(error) = welcome(&table, line) {
            eprintln!("a player was cut off: {error}");
        }
    })?);
    // Without it, the code and the address still work.
    match Sign::for_game(name, &code, link::GAME_PORT) {
        Ok(sign) => *nearby.sign() = Some(sign),
        Err(error) => eprintln!("nobody sees this game: {error}"),
    }
    let addresses = link::own_addresses();
    let addresses = addresses.iter().map(|ip| format!("{ip}:{}", link::GAME_PORT)).collect();
    Ok(Invitation { code, addresses })
}

/// Tells which games wait for a player, whenever that changes, until `stop_looking_nearby`.
#[tauri::command(async)]
pub fn look_nearby(
    nearby: State<'_, Nearby>,
    on_change: Channel<Vec<Waiting>>,
) -> Result<(), Error> {
    // Fails only when the window is gone.
    *nearby.lookout() = Some(Lookout::start(move |games| drop(on_change.send(games)))?);
    Ok(())
}

#[tauri::command(async)]
pub fn stop_looking_nearby(nearby: State<'_, Nearby>) {
    *nearby.lookout() = None;
}

/// `address` may be empty. Also to come back after the line was lost.
#[tauri::command(async)]
pub fn join_nearby(
    app: AppHandle,
    nearby: State<'_, Nearby>,
    code: &str,
    address: String,
) -> Result<(), Error> {
    nearby.leave();
    let host = Computer { code: Code::read_short(code)?, address };
    let mut line = host.connect_to_game().map_err(|error| match error {
        link::Error::NoAnswer | link::Error::WrongCode => Error::NoGame,
        error => error.into(),
    })?;
    line.ask::<()>(Request::Game)?;
    let (line, input) = sit_down(&app, line)?;
    thread::spawn(move || listen(&app, line, input));
    Ok(())
}

/// Says nothing when nobody is there. The other side gets everything when it is back.
#[tauri::command(async)]
pub fn send_nearby(nearby: State<'_, Nearby>, message: Message) -> Result<(), Error> {
    let mut text = serde_json::to_vec(&message)?;
    text.push(b'\n');
    if let Some(output) = &mut nearby.table().output {
        // When it fails, the other thread notices the silence.
        let _ = output.write_all(&text);
    }
    Ok(())
}

#[tauri::command(async)]
pub fn leave_nearby(nearby: State<'_, Nearby>) {
    nearby.leave();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_only_its_own_messages() {
        let read = |text| serde_json::from_str::<Message>(text).is_ok();
        assert!(read(r#"{"kind":"move","at":3,"uci":"e2e4"}"#));
        assert!(read(
            r#"{"kind":"state","game":1,"name":"Ann","you":"black","fen":null,"moves":["e2e4"],
                "time":{"white":1000.5,"black":0},"offer":null,
                "end":{"winner":"white","reason":"on time"}}"#
        ));
        assert!(!read(r#"{"kind":"move","at":-1,"uci":"e2e4"}"#));
        assert!(!read(r#"{"kind":"undo"}"#));
    }

    #[test]
    fn gives_up_on_a_line_without_an_end() {
        assert_eq!(read_line(&mut &b"one\ntwo\n"[..]).unwrap(), b"one\n");
        assert!(read_line(&mut &b"one"[..]).is_none());
        assert!(read_line(&mut &vec![b'x'; 100_000][..]).is_none());
    }
}
