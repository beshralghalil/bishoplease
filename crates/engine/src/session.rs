use std::{
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::Serialize;

use crate::uci::{self, Line, Message};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const QUIT_TIMEOUT: Duration = Duration::from_secs(1);
/// Engines print far faster than anyone can read.
const UPDATE_INTERVAL: Duration = Duration::from_millis(50);

/// All it takes to add a UCI engine.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub program: PathBuf,
    pub options: Vec<(String, String)>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Update {
    Analysis { fen: String, lines: Vec<Line> },
    Exited,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("could not run the engine: {0}")]
    Io(#[from] io::Error),
    #[error("this program does not answer like a UCI engine")]
    NotUci,
}

enum Event {
    Analyse(String),
    Stop,
    Quit,
    Output(Message),
    Closed,
}

/// A running engine. Dropping it stops the process.
pub struct Engine {
    events: Sender<Event>,
    worker: Option<JoinHandle<()>>,
}

impl Engine {
    /// Blocks until the engine is ready. `on_update` runs on the engine's own thread.
    pub fn start(
        config: &EngineConfig,
        on_update: impl FnMut(Update) + Send + 'static,
    ) -> Result<Self, Error> {
        let mut child = Command::new(&config.program)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let (events, inbox) = mpsc::channel();

        let stdin = match connect(&mut child, &events, &inbox, &config.options) {
            Ok(stdin) => stdin,
            Err(error) => {
                kill(&mut child);
                return Err(error);
            }
        };

        let worker = thread::spawn(move || {
            Session::new(stdin, on_update).run(&inbox);
            kill(&mut child);
        });
        Ok(Self { events, worker: Some(worker) })
    }

    /// Replaces any search in progress. `fen` must already be validated.
    pub fn analyse(&self, fen: String) {
        let _ = self.events.send(Event::Analyse(fen));
    }

    pub fn stop(&self) {
        let _ = self.events.send(Event::Stop);
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.events.send(Event::Quit);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn connect(
    child: &mut Child,
    events: &Sender<Event>,
    inbox: &Receiver<Event>,
    options: &[(String, String)],
) -> Result<ChildStdin, Error> {
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(Error::NotUci);
    };
    let events = events.clone();
    thread::spawn(move || read_output(stdout, &events));

    writeln!(stdin, "uci")?;
    wait_for(inbox, &Message::UciOk)?;
    for (name, value) in options {
        writeln!(stdin, "setoption name {name} value {value}")?;
    }
    writeln!(stdin, "isready")?;
    wait_for(inbox, &Message::ReadyOk)?;
    Ok(stdin)
}

fn read_output(stdout: impl Read, events: &Sender<Event>) {
    // Bytes, not `lines()`: some engines print names that are not UTF-8.
    for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
        if let Some(message) = uci::parse(&String::from_utf8_lossy(&line)) {
            let _ = events.send(Event::Output(message));
        }
    }
    let _ = events.send(Event::Closed);
}

fn wait_for(inbox: &Receiver<Event>, wanted: &Message) -> Result<(), Error> {
    let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    loop {
        match inbox.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Event::Output(message)) if message == *wanted => return Ok(()),
            Ok(Event::Closed) | Err(_) => return Err(Error::NotUci),
            Ok(_) => {}
        }
    }
}

fn kill(child: &mut Child) {
    let _ = child.kill();
    let _ = child.wait();
}

/// Tracks one engine's searches. A new search waits for `bestmove`, so lines
/// from the old position are never mistaken for the new one.
struct Session<W, F> {
    stdin: W,
    on_update: F,
    current: Option<String>,
    next: Option<String>,
    stopping: bool,
    lines: Vec<Line>,
    unsent: bool,
    last_sent: Instant,
}

impl<W: Write, F: FnMut(Update)> Session<W, F> {
    fn new(stdin: W, on_update: F) -> Self {
        Self {
            stdin,
            on_update,
            current: None,
            next: None,
            stopping: false,
            lines: Vec::new(),
            unsent: false,
            last_sent: Instant::now(),
        }
    }

    fn run(mut self, inbox: &Receiver<Event>) {
        loop {
            let event = if self.unsent {
                inbox.recv_timeout(UPDATE_INTERVAL.saturating_sub(self.last_sent.elapsed()))
            } else {
                inbox.recv().map_err(RecvTimeoutError::from)
            };
            match event {
                Ok(Event::Quit) => break,
                Ok(Event::Closed) | Err(RecvTimeoutError::Disconnected) => {
                    (self.on_update)(Update::Exited);
                    return;
                }
                Ok(event) => self.handle(event),
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.unsent && self.last_sent.elapsed() >= UPDATE_INTERVAL {
                self.send_update();
            }
        }
        self.command("quit");
        while !matches!(inbox.recv_timeout(QUIT_TIMEOUT), Ok(Event::Closed) | Err(_)) {}
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Analyse(fen) => {
                self.next = Some(fen);
                self.advance();
            }
            Event::Stop => {
                self.next = None;
                self.interrupt();
            }
            Event::Output(Message::BestMove) => {
                self.current = None;
                self.stopping = false;
                self.advance();
            }
            Event::Output(Message::Info(line)) if self.current.is_some() && !self.stopping => {
                self.lines.retain(|old| old.rank != line.rank);
                self.lines.push(line);
                self.lines.sort_by_key(|line| line.rank);
                self.unsent = true;
            }
            _ => {}
        }
    }

    fn advance(&mut self) {
        if self.current.is_some() {
            self.interrupt();
        } else if let Some(fen) = self.next.take() {
            self.lines.clear();
            self.command(&format!("position fen {fen}\ngo infinite"));
            self.current = Some(fen);
        }
    }

    fn interrupt(&mut self) {
        if self.current.is_some() && !self.stopping {
            self.stopping = true;
            self.unsent = false;
            self.command("stop");
        }
    }

    /// A failed write means the engine died, which `Event::Closed` reports.
    fn command(&mut self, text: &str) {
        let _ = writeln!(self.stdin, "{text}").and_then(|()| self.stdin.flush());
    }

    fn send_update(&mut self) {
        self.unsent = false;
        self.last_sent = Instant::now();
        if let Some(fen) = self.current.clone() {
            (self.on_update)(Update::Analysis { fen, lines: self.lines.clone() });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Score;

    fn session() -> Session<Vec<u8>, impl FnMut(Update)> {
        Session::new(Vec::new(), |_| {})
    }

    fn sent<F>(session: &Session<Vec<u8>, F>) -> String {
        String::from_utf8(session.stdin.clone()).unwrap()
    }

    fn info(rank: usize) -> Event {
        let score = Score::Centipawns(0);
        Event::Output(Message::Info(Line { rank, depth: 1, score, nps: 0, moves: vec![] }))
    }

    #[test]
    fn waits_for_the_old_search_before_starting_the_next() {
        let mut session = session();
        session.handle(Event::Analyse("A".into()));
        session.handle(Event::Analyse("B".into()));
        session.handle(Event::Analyse("C".into()));
        assert_eq!(sent(&session), "position fen A\ngo infinite\nstop\n");

        session.handle(Event::Output(Message::BestMove));
        assert!(sent(&session).ends_with("stop\nposition fen C\ngo infinite\n"));
    }

    #[test]
    fn drops_late_lines_from_a_stopped_search() {
        let mut session = session();
        session.handle(Event::Analyse("A".into()));
        session.handle(Event::Analyse("B".into()));
        session.handle(info(1));
        assert!(!session.unsent);
    }

    #[test]
    fn keeps_one_line_per_rank_in_order() {
        let mut session = session();
        session.handle(Event::Analyse("A".into()));
        for rank in [2, 1, 2] {
            session.handle(info(rank));
        }
        let ranks: Vec<_> = session.lines.iter().map(|line| line.rank).collect();
        assert_eq!(ranks, [1, 2]);
    }

    #[test]
    fn stop_cancels_the_waiting_search() {
        let mut session = session();
        session.handle(Event::Analyse("A".into()));
        session.handle(Event::Analyse("B".into()));
        session.handle(Event::Stop);
        session.handle(Event::Output(Message::BestMove));
        assert!(!sent(&session).contains("position fen B"));
    }
}
