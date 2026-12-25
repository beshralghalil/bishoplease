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

/// One for what you are waiting for, and one that works in the background.
#[derive(Default)]
pub struct Judges {
    front: Judge,
    back: Judge,
}

impl Judges {
    pub fn leave(&self) {
        self.front.leave();
        self.back.leave();
    }

    fn pick(&self, background: bool) -> &Judge {
        if background { &self.back } else { &self.front }
    }
}

impl Judge {
    fn analyst(&self) -> MutexGuard<'_, Option<Analyst>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leave(&self) {
        *self.analyst() = None;
    }

    /// `None` after checkmate, which needs no judge. The background gets one thread, so the
    /// computer stays free for you.
    fn ask(
        &self,
        app: &AppHandle,
        position: &Position,
        milliseconds: u32,
        background: bool,
    ) -> Result<Option<Eval>, Error> {
        match position.ending() {
            Some("whiteMates" | "blackMates") => return Ok(None),
            Some(_) => return Ok(Some(Eval::new(position, Score::Centipawns(0), 0, Vec::new()))),
            None => {}
        }
        let mut analyst = self.analyst();
        if analyst.is_none() {
            let mut config = engines::launch(&engines::find(app, None)?);
            let is_extra = |name: &str| name == "MultiPV" || background && name == "Threads";
            config.options.retain(|(name, _)| !is_extra(name));
            // The second line tells whether there was only one good move.
            config.options.push(("MultiPV".into(), "2".into()));
            *analyst = Some(Analyst::start(&config)?);
        }
        let limit = Limit::Milliseconds(milliseconds.clamp(*TIME.start(), *TIME.end()));
        let search = Search { fen: position.fen(), limit };
        let answer = analyst.as_ref().ok_or(Error::NoEngine)?.ask(search);
        if answer.is_err() {
            // It stopped. The next question starts a new one.
            *analyst = None;
        }
        let (lines, _) = answer?;
        let mut lines = lines.into_iter();
        let best = lines.next();
        let second = lines.next().map(|line| engines::translate_score(position, line.score));
        Ok(best.map(|best| {
            let score = engines::translate_score(position, best.score);
            Eval { second, ..Eval::new(position, score, best.depth, best.moves) }
        }))
    }
}

/// Judges a position of the open game and keeps the answer with it.
#[tauri::command(async)]
pub fn evaluate(
    app: AppHandle,
    judges: State<'_, Judges>,
    workspace: State<'_, Workspace>,
    fen: &str,
    milliseconds: u32,
) -> Result<Option<Eval>, Error> {
    let eval = judges.front.ask(&app, &Position::from_fen(fen)?, milliseconds, false)?;
    if let Some(eval) = &eval {
        workspace.record(fen, eval.clone());
    }
    Ok(eval)
}

/// Judges any position.
#[tauri::command(async)]
pub fn judge_position(
    app: AppHandle,
    judges: State<'_, Judges>,
    fen: &str,
    milliseconds: u32,
    background: bool,
) -> Result<Option<Eval>, Error> {
    let position = Position::from_fen(fen)?;
    judges.pick(background).ask(&app, &position, milliseconds, background)
}

#[tauri::command(async)]
pub fn stop_judge(judges: State<'_, Judges>, background: bool) {
    judges.pick(background).leave();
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
