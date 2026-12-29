//! The engine that judges moves for game reports. Separate from the one that analyses, so
//! looking around in a game does not disturb a report.

use std::sync::{
    Mutex, MutexGuard, PoisonError,
    atomic::{AtomicBool, Ordering},
};

use chess::{Eval, Gain, Played, Position, Score, explain};
use engine::{Analyst, EngineConfig, Limit, Search};
use games::{Cache, Limits};
use tauri::{AppHandle, Manager, State};

use crate::{collection, engines, error::Error, workspace::Workspace};

const TIME: std::ops::RangeInclusive<u32> = 50..=60_000;

/// The engine that runs, and what it was started with.
#[derive(Default)]
pub struct Judge(Mutex<Option<(EngineConfig, Analyst)>>);

/// Whether answers are kept for the next time.
pub struct Keeping(AtomicBool);

impl Default for Keeping {
    fn default() -> Self {
        Self(AtomicBool::new(true))
    }
}

/// `None` while nothing is kept.
pub fn cache(app: &AppHandle) -> Result<Option<Cache>, Error> {
    let is_on = app.state::<Keeping>().0.load(Ordering::Relaxed);
    Ok(if is_on { Some(cache_file(app)?) } else { None })
}

fn cache_file(app: &AppHandle) -> Result<Cache, Error> {
    Ok(Cache::new(app.path().app_cache_dir()?.join("evals.db")))
}

/// What needs no engine: `Some(None)` after checkmate, and a draw.
fn settled(position: &Position) -> Option<Option<Eval>> {
    match position.ending()? {
        "whiteMates" | "blackMates" => Some(None),
        _ => Some(Some(Eval::new(position, Score::Centipawns(0), 0, Vec::new()))),
    }
}

/// What is known about these positions without asking an engine.
pub fn known(app: &AppHandle, positions: &[Position]) -> Result<Vec<Option<Eval>>, Error> {
    let Some(cache) = cache(app)? else { return Ok(vec![None; positions.len()]) };
    let found = cache.find_all(positions)?.into_iter().zip(positions);
    Ok(found.map(|(eval, position)| eval.or_else(|| settled(position).flatten())).collect())
}

/// Sets how long and how much to keep, and drops the rest. No days means to keep nothing.
#[tauri::command(async)]
pub fn limit_cache(app: AppHandle, days: u32, megabytes: u32) -> Result<(), Error> {
    app.state::<Keeping>().0.store(days > 0, Ordering::Relaxed);
    let cache = cache_file(&app)?;
    cache.adopt(&collection::games(&app)?)?;
    Ok(cache.clean(Limits { days, megabytes })?)
}

/// In bytes.
#[tauri::command(async)]
pub fn cache_size(app: AppHandle) -> Result<u64, Error> {
    Ok(cache_file(&app)?.size()?)
}

#[tauri::command(async)]
pub fn clear_cache(app: AppHandle) -> Result<(), Error> {
    Ok(cache_file(&app)?.clear()?)
}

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
    fn analyst(&self) -> MutexGuard<'_, Option<(EngineConfig, Analyst)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn leave(&self) {
        *self.analyst() = None;
    }

    /// `None` after checkmate. A fresh answer does not come from the cache. The background gets
    /// one thread, so the computer stays free for you.
    fn ask(
        &self,
        app: &AppHandle,
        position: &Position,
        milliseconds: u32,
        background: bool,
        fresh: bool,
    ) -> Result<Option<Eval>, Error> {
        if let Some(eval) = settled(position) {
            return Ok(eval);
        }
        let milliseconds = milliseconds.clamp(*TIME.start(), *TIME.end());
        let (engine, cache) = (engines::find(app, None)?, cache(app)?);
        if let (Some(cache), false) = (&cache, fresh)
            && let Some(eval) = cache.find(position, &engine.name, milliseconds)?
        {
            return Ok(Some(eval));
        }
        let mut config = engines::launch(&engine);
        let is_extra = |name: &str| name == "MultiPV" || background && name == "Threads";
        config.options.retain(|(name, _)| !is_extra(name));
        // The second line tells whether there was only one good move.
        config.options.push(("MultiPV".into(), "2".into()));
        let mut running = self.analyst();
        // The person may have chosen another engine since the last question.
        if running.as_ref().is_none_or(|(old, _)| *old != config) {
            *running = None;
            *running = Some((config.clone(), Analyst::start(config)?));
        }
        let limit = Limit::Milliseconds(milliseconds);
        let search = Search { fen: position.fen(), limit };
        let answer = running.as_mut().ok_or(Error::NoEngine)?.1.ask(search);
        if answer.is_err() {
            // It stopped. The next question starts a new one.
            *running = None;
        }
        let (lines, _) = answer?;
        let mut lines = lines.into_iter();
        let best = lines.next();
        let second = lines.next().map(|line| engines::translate_score(position, line.score));
        let eval = best.map(|best| {
            let score = engines::translate_score(position, best.score);
            Eval { second, ..Eval::new(position, score, best.depth, best.moves) }
        });
        if let (Some(cache), Some(eval)) = (&cache, &eval) {
            cache.keep(position, &engine.name, milliseconds, eval)?;
        }
        Ok(eval)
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
    fresh: bool,
) -> Result<Option<Eval>, Error> {
    let position = Position::from_fen(fen)?;
    let eval = judges.front.ask(&app, &position, milliseconds, false, fresh)?;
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
    judges.pick(background).ask(&app, &position, milliseconds, background, false)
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

/// What a line wins, to explain a move.
#[tauri::command]
pub fn explain_line(fen: &str, moves: Vec<String>) -> Result<Option<Gain>, Error> {
    Ok(explain(&Position::from_fen(fen)?, &moves))
}

/// Tries a move without adding it to the game. Accepts the same text as the move box.
#[tauri::command]
pub fn try_move(fen: &str, text: &str) -> Result<Played, Error> {
    Ok(Position::from_fen(fen)?.play_text(text)?)
}
