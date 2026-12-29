//! Who you play against: an engine, separate from the one that analyses, or a model of people.

use std::sync::{Mutex, MutexGuard, PoisonError};

use chess::Position;
use engine::{Bot, Strength};
use tauri::{AppHandle, State};

use crate::{engines, error::Error, people::People};

enum Player {
    Engine(Box<Bot>),
    /// Plays like people with this rating.
    Person(u16),
}

#[derive(Default)]
pub struct Opponent(Mutex<Option<Player>>);

impl Opponent {
    fn player(&self) -> MutexGuard<'_, Option<Player>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn leave(&self) {
        *self.player() = None;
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
    *opponent.player() = Some(Player::Engine(Box::new(bot)));
    Ok(())
}

#[tauri::command(async)]
pub fn start_person(
    app: AppHandle,
    opponent: State<'_, Opponent>,
    people: State<'_, People>,
    rating: u16,
) -> Result<(), Error> {
    // Loaded now, so the first move does not wait for it.
    people.model(&app)?;
    *opponent.player() = Some(Player::Person(rating));
    Ok(())
}

/// The bot's move as UCI. `None` when the game is over.
#[tauri::command(async)]
pub fn bot_move(
    app: AppHandle,
    opponent: State<'_, Opponent>,
    people: State<'_, People>,
    fen: &str,
    milliseconds: u32,
) -> Result<Option<String>, Error> {
    let position = Position::from_fen(fen)?;
    // Some engines crash when there is no legal move.
    if position.ending().is_some() {
        return Ok(None);
    }
    match opponent.player().as_mut().ok_or(Error::NoEngine)? {
        Player::Engine(bot) => Ok(bot.choose(position.fen(), milliseconds)?),
        Player::Person(rating) => {
            let guesses = people.model(&app)?.guess(&position, *rating)?;
            Ok(human::pick(&guesses, engine::random()).map(|guess| guess.uci.clone()))
        }
    }
}

#[tauri::command(async)]
pub fn stop_bot(opponent: State<'_, Opponent>) {
    opponent.leave();
}
