//! The engine that judges moves for game reports. Separate from the one that analyses, so
//! looking around in a game does not disturb a report.

use std::sync::{Mutex, MutexGuard, PoisonError};

use chess::{Eval, Played, Position, Score};
use engine::{Analyst, Limit, Search};
use tauri::{AppHandle, State};

use crate::{engines, error::Error, workspace::Workspace};

const TIME: std::ops::RangeInclusive<u32> = 50..=60_000;

#[derive(Default)]
pub struct Judge(Mutex<Option<Analyst>>);

impl Judge {
    fn analyst(&self) -> MutexGuard<'_, Option<Analyst>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn leave(&self) {
        *self.analyst() = None;
    }
}

/// Judges a position of the open game. `None` after checkmate, which needs no judge.
#[tauri::command(async)]
pub fn evaluate(
    app: AppHandle,
    judge: State<'_, Judge>,
    workspace: State<'_, Workspace>,
    fen: &str,
    milliseconds: u32,
) -> Result<Option<Eval>, Error> {
    let position = Position::from_fen(fen)?;
    match position.ending() {
        Some("whiteMates" | "blackMates") => return Ok(None),
        Some(_) => {
            let draw = Eval::new(&position, Score::Centipawns(0), 0, Vec::new());
            workspace.record(fen, draw.clone());
            return Ok(Some(draw));
        }
        None => {}
    }
    let mut judge = judge.analyst();
    if judge.is_none() {
        let mut config = engines::launch(&engines::find(&app, None)?);
        config.options.retain(|(name, _)| name != "MultiPV");
        *judge = Some(Analyst::start(&config)?);
    }
    let analyst = judge.as_ref().ok_or(Error::NoEngine)?;
    let time = milliseconds.clamp(*TIME.start(), *TIME.end());
    let limit = Limit::Milliseconds(time);
    let answer = analyst.ask(Search { fen: position.fen(), limit });
    if answer.is_err() {
        // It stopped. The next question starts a new one.
        *judge = None;
    }
    let (lines, _) = answer?;
    let Some(best) = lines.into_iter().next() else { return Ok(None) };
    let score = engines::translate_score(&position, best.score);
    let eval = Eval::new(&position, score, best.depth, best.moves);
    workspace.record(fen, eval.clone());
    Ok(Some(eval))
}

#[tauri::command(async)]
pub fn stop_judge(judge: State<'_, Judge>) {
    judge.leave();
}

/// The positions along a line, to show it on the board.
#[tauri::command]
pub fn play_line(fen: &str, moves: Vec<String>) -> Result<Vec<Played>, Error> {
    Ok(Position::from_fen(fen)?.line(&moves))
}

/// Tries a move without adding it to the game. Accepts the same text as the move box.
#[tauri::command]
pub fn try_move(fen: &str, text: &str) -> Result<Played, Error> {
    Ok(Position::from_fen(fen)?.play_text(text)?)
}
