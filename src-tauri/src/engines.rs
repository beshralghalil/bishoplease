//! Installed engines, and the one that analyses.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use chess::{Candidate, Eval, Position, Score};
use engine::{Engine, EngineConfig, Limit, Line, Offer, OptionKind, Search, Update};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_dialog::DialogExt;

use crate::{
    config::{Configuration, EngineEntry},
    error::Error,
    tasks::progress,
    workspace::Workspace,
};

/// Longer lines are never read to the end.
const LINE_LENGTH: usize = 24;

#[derive(Default)]
pub struct Engines(Mutex<Option<(Engine, Limit)>>);

impl Engines {
    fn running(&self) -> MutexGuard<'_, Option<(Engine, Limit)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stopping takes a moment, so it happens after the lock is free.
    pub fn shut_down(&self) {
        let old = self.running().take();
        drop(old);
    }
}

/// What the interface hears while an engine thinks. Scores are from White's side.
#[derive(Clone, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum AnalysisUpdate {
    Lines { fen: String, depth: u32, nps: u64, lines: Vec<AnalysisLine> },
    Finished { fen: String },
    Exited,
}

#[derive(Clone, Serialize)]
pub struct AnalysisLine {
    score: Score,
    /// Out of 1000: White wins, draw, Black wins.
    chances: Option<[u32; 3]>,
    moves: Vec<String>,
    san: Vec<String>,
}

#[derive(Serialize)]
pub struct EnginesView {
    engines: Vec<EngineView>,
    active: Option<String>,
    offers: Vec<Offer>,
}

#[derive(Serialize)]
struct EngineView {
    #[serde(flatten)]
    entry: EngineEntry,
    automatic: BTreeMap<String, String>,
}

pub fn find(app: &AppHandle, id: Option<&str>) -> Result<EngineEntry, Error> {
    let config = app.state::<Configuration>().get();
    let id = id.or(config.active_engine.as_deref()).ok_or(Error::NoEngine)?;
    let found = config.engines.iter().find(|engine| engine.id == id);
    found.cloned().ok_or(Error::UnknownEngine)
}

/// Automatic settings, then what the person changed. Used for analysis and for bots.
pub fn launch(entry: &EngineEntry) -> EngineConfig {
    let mut options: BTreeMap<_, _> = engine::automatic(&entry.available).into_iter().collect();
    if entry.available.iter().any(|option| option.name == "UCI_ShowWDL") {
        options.insert("UCI_ShowWDL".into(), "true".into());
    }
    options.extend(entry.options.clone());
    EngineConfig { program: entry.program.clone(), options: options.into_iter().collect() }
}

#[tauri::command(async)]
pub fn list_engines(config: State<'_, Configuration>) -> EnginesView {
    let config = config.get();
    let view = |entry: EngineEntry| EngineView {
        automatic: engine::automatic(&entry.available).into_iter().collect(),
        entry,
    };
    EnginesView {
        engines: config.engines.into_iter().map(view).collect(),
        active: config.active_engine,
        offers: engine::offers(),
    }
}

/// Starts the active engine again, with its current settings.
#[tauri::command(async)]
pub fn start_engine(
    app: AppHandle,
    engines: State<'_, Engines>,
    on_update: Channel<AnalysisUpdate>,
) -> Result<(), Error> {
    engines.shut_down();
    let entry = find(&app, None)?;
    let handle = app.clone();
    let new = Engine::start(&launch(&entry), move |update| {
        // Fails only when the window is gone.
        let _ = on_update.send(translate(&handle, update));
    })?;
    let old = engines.running().replace((new, entry.limit));
    drop(old);
    Ok(())
}

/// Analyses a position, or what the opponent threatens in it. Returns the position
/// that updates will name.
#[tauri::command]
pub fn analyse(engines: State<'_, Engines>, fen: &str, threat: bool) -> Result<String, Error> {
    // Parsed first, so a crafted string cannot reach the engine as a command.
    let mut position = Position::from_fen(fen)?;
    if threat && let Some(passed) = position.pass() {
        position = passed;
    }
    let fen = position.fen();
    let running = engines.running();
    let (engine, limit) = running.as_ref().ok_or(Error::NoEngine)?;
    engine.search(Search { fen: fen.clone(), limit: *limit });
    Ok(fen)
}

#[tauri::command]
pub fn stop_analysis(engines: State<'_, Engines>) {
    if let Some((engine, _)) = engines.running().as_ref() {
        engine.stop();
    }
}

fn translate(app: &AppHandle, update: Update) -> AnalysisUpdate {
    let (fen, lines) = match update {
        Update::Analysis { fen, lines } => (fen, lines),
        Update::BestMove { fen, .. } => return AnalysisUpdate::Finished { fen },
        Update::Exited => return AnalysisUpdate::Exited,
    };
    let position = Position::from_fen(&fen).unwrap_or_default();
    let (depth, nps) = lines.first().map_or((0, 0), |best| (best.depth, best.nps));
    let lines: Vec<_> = lines.into_iter().map(|line| translate_line(&position, line)).collect();
    if let Some(best) = lines.first()
        && depth > 0
    {
        let others = lines.iter().skip(1).filter_map(|line| {
            Some(Candidate { uci: line.moves.first()?.clone(), score: line.score })
        });
        let eval = Eval::new(&position, best.score, depth, best.moves.clone())
            .with_others(others.collect());
        app.state::<Workspace>().record(&fen, eval);
    }
    AnalysisUpdate::Lines { fen, depth, nps, lines }
}

/// Engines speak for the side to move. The app always speaks for White.
pub fn translate_score(position: &Position, score: engine::Score) -> Score {
    let sign = if position.is_white_to_move() { 1 } else { -1 };
    match score {
        engine::Score::Centipawns(value) => Score::Centipawns(sign * value),
        engine::Score::Mate(moves) => Score::Mate(sign * moves),
    }
}

fn translate_line(position: &Position, line: Line) -> AnalysisLine {
    let white = position.is_white_to_move();
    let score = translate_score(position, line.score);
    let chances = line.chances.map(
        |[win, draw, loss]| {
            if white { [win, draw, loss] } else { [loss, draw, win] }
        },
    );
    let mut moves = line.moves;
    moves.truncate(LINE_LENGTH);
    let san = position.to_san(&moves);
    moves.truncate(san.len());
    AnalysisLine { score, chances, moves, san }
}

/// Downloads an engine and makes it ready. It becomes the active one if there is none.
#[tauri::command(async)]
pub fn install_engine(app: AppHandle, id: &str, on_progress: Channel<f64>) -> Result<(), Error> {
    let progress = progress(&app, "engine", on_progress);
    let program = engine::install(id, &engines_folder(&app)?, progress)?;
    add(&app, id.to_owned(), program)
}

/// Lets the person pick a program. It is added only if it answers like an engine.
#[tauri::command(async)]
pub fn add_engine(app: AppHandle) -> Result<bool, Error> {
    let Some(picked) = app.dialog().file().blocking_pick_file() else { return Ok(false) };
    let program = picked.into_path().map_err(|_| Error::File)?;
    add(&app, program.to_string_lossy().into_owned(), program)?;
    Ok(true)
}

fn add(app: &AppHandle, id: String, program: PathBuf) -> Result<(), Error> {
    let probe = Engine::start(&EngineConfig { program: program.clone(), options: vec![] }, |_| {})?;
    let identity = probe.identity().clone();
    drop(probe);
    app.state::<Configuration>().update(app, |config| {
        // Adding it again keeps its settings.
        let old = config.engines.iter().position(|engine| engine.id == id);
        let old = old.map(|index| config.engines.remove(index));
        let (options, limit) = old.map(|old| (old.options, old.limit)).unwrap_or_default();
        let name = if identity.name.is_empty() { id.clone() } else { identity.name };
        let available = identity.options;
        let entry = EngineEntry { id: id.clone(), name, program, available, options, limit };
        config.engines.push(entry);
        config.active_engine.get_or_insert(id);
        Ok(())
    })
}

/// Deletes the program only if this app installed it.
#[tauri::command(async)]
pub fn remove_engine(
    app: AppHandle,
    config: State<'_, Configuration>,
    engines: State<'_, Engines>,
    id: &str,
) -> Result<(), Error> {
    let entry = find(&app, Some(id))?;
    if config.get().active_engine.as_deref() == Some(id) {
        // Windows cannot delete a program that is running.
        engines.shut_down();
    }
    config.update(&app, |config| {
        config.engines.retain(|engine| engine.id != id);
        if config.active_engine.as_deref() == Some(id) {
            config.active_engine = config.engines.first().map(|engine| engine.id.clone());
        }
        Ok(())
    })?;
    if entry.program.starts_with(engines_folder(&app)?) {
        fs::remove_file(entry.program)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn use_engine(
    app: AppHandle,
    config: State<'_, Configuration>,
    id: String,
) -> Result<(), Error> {
    find(&app, Some(&id))?;
    config.update(&app, |config| {
        config.active_engine = Some(id);
        Ok(())
    })
}

/// Saves what differs from the automatic settings. Restart the engine to apply it.
#[tauri::command(async)]
pub fn configure_engine(
    app: AppHandle,
    config: State<'_, Configuration>,
    id: &str,
    options: BTreeMap<String, String>,
    limit: Limit,
) -> Result<(), Error> {
    config.update(&app, |config| {
        let entry = config.engines.iter_mut().find(|engine| engine.id == id);
        let entry = entry.ok_or(Error::UnknownEngine)?;
        let is_allowed = |name: &String, value: &String| {
            let option = entry.available.iter().find(|option| option.name == *name);
            option.is_some_and(|option| match &option.kind {
                OptionKind::Check { .. } => matches!(value.as_str(), "true" | "false"),
                OptionKind::Spin { min, max, .. } => {
                    value.parse::<i64>().is_ok_and(|value| (*min..=*max).contains(&value))
                }
                OptionKind::Combo { choices, .. } => choices.contains(value),
                OptionKind::Text { .. } => true,
            })
        };
        entry.options = options.into_iter().filter(|(n, v)| is_allowed(n, v)).collect();
        entry.limit = limit;
        Ok(())
    })
}

fn engines_folder(app: &AppHandle) -> Result<PathBuf, Error> {
    Ok(app.path().app_data_dir()?.join("engines"))
}

/// Android only runs programs shipped inside the app, next to its libraries.
#[cfg(mobile)]
pub fn add_bundled(app: &AppHandle) -> Result<(), Error> {
    let maps = fs::read_to_string("/proc/self/maps")?;
    let program = maps
        .lines()
        .filter_map(|line| line.find('/').map(|start| PathBuf::from(&line[start..])))
        .find(|path| path.ends_with("libbishoplease_lib.so"))
        .map(|path| path.with_file_name("libstockfish.so"))
        .ok_or(Error::NoEngine)?;
    add(app, "stockfish".into(), program)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shows_scores_from_whites_side() {
        let position =
            Position::from_fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq - 0 1");
        let line = Line {
            rank: 1,
            depth: 9,
            score: engine::Score::Centipawns(-30),
            chances: Some([100, 700, 200]),
            nps: 1,
            moves: vec!["e7e5".into(), "g1f3".into(), "a1a8".into()],
        };
        let shown = translate_line(&position.unwrap(), line);
        assert_eq!(shown.score, Score::Centipawns(30));
        assert_eq!(shown.chances, Some([200, 700, 100]));
        assert_eq!(shown.san, ["e5", "Nf3"]);
        assert_eq!(shown.moves.len(), 2);
    }
}
