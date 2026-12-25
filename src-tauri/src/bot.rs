//! The engine you play against. Separate from the one that analyses.

use std::sync::{Mutex, MutexGuard, PoisonError};

use chess::Position;
use engine::{Bot, Strength};
use tauri::{AppHandle, State};

use crate::{engines, error::Error};

#[derive(Default)]
pub struct Opponent(Mutex<Option<Bot>>);

impl Opponent {
    fn bot(&self) -> MutexGuard<'_, Option<Bot>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn leave(&self) {
        *self.bot() = None;
    }
}

#[tauri::command(async)]
pub fn start_bot(
    app: AppHandle,
    opponent: State<'_, Opponent>,
    engine: &str,
    strength: Strength,
) -> Result<(), Error> {
    let entry = engines::find(&app, Some(engine))?;
    let bot = Bot::start(engines::launch(&entry), strength)?;
    *opponent.bot() = Some(bot);
    Ok(())
}

/// The bot's move as UCI. `None` when the game is over.
#[tauri::command(async)]
pub fn bot_move(
    opponent: State<'_, Opponent>,
    fen: &str,
    milliseconds: u32,
) -> Result<Option<String>, Error> {
    let fen = Position::from_fen(fen)?.fen();
    Ok(opponent.bot().as_ref().ok_or(Error::NoEngine)?.choose(fen, milliseconds)?)
}

#[tauri::command(async)]
pub fn stop_bot(opponent: State<'_, Opponent>) {
    opponent.leave();
}
