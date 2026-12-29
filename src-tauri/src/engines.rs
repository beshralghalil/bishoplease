//! Installed engines, and the one that analyses.

use std::{
    collections::BTreeMap,
    fs,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use chess::{Eval, Position, Score};
use engine::{Engine, EngineConfig, Limit, Line, Offer, OptionKind, Search, Update};
use games::Cloud;
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_dialog::DialogExt;

use crate::{
    config::{Configuration, EngineEntry},
    error::Error,
    review::Judges,
    tasks::progress,
    workspace::Workspace,
};

/// Longer lines are never read to the end.
const LINE_LENGTH: usize = 24;
/// The id of the engine that a phone borrows.
pub const COMPUTER: &str = "computer";

#[derive(Default)]
pub struct Engines {
    main: Running,
    second: Running,
}

#[derive(Default)]
struct Running(Mutex<Option<(Engine, Limit)>>);

impl Running {
    fn get(&self) -> MutexGuard<'_, Option<(Engine, Limit)>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Stopping takes a moment, so it happens after the lock is free.
    fn shut_down(&self) {
        let old = self.get().take();
        drop(old);
    }
}

impl Engines {
    fn pick(&self, second: bool) -> &Running {
        if second { &self.second } else { &self.main }
    }

    pub fn shut_down(&self) {
        self.main.shut_down();
        self.second.shut_down();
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
    second: Option<String>,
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
    let EngineEntry { program, args, computer, .. } = entry.clone();
    EngineConfig { program, args, computer, options: options.into_iter().collect() }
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
        second: config.second_engine,
        offers: engine::offers(),
    }
}

/// Starts the active or the second engine again, with its current settings.
#[tauri::command(async)]
pub fn start_engine(
    app: AppHandle,
    engines: State<'_, Engines>,
    second: bool,
    on_update: Channel<AnalysisUpdate>,
) -> Result<(), Error> {
    let running = engines.pick(second);
    running.shut_down();
    let config = app.state::<Configuration>().get();
    let id = if second { config.second_engine.as_deref() } else { None };
    if second && id.is_none() {
        return Ok(());
    }
    let entry = find(&app, id)?;
    let mut setup = launch(&entry);
    if config.second_engine.is_some() && !entry.options.contains_key("Threads") {
        share_threads(&mut setup);
    }
    let handle = app.clone();
    let new = Engine::start(&setup, move |update| {
        // Fails only when the window is gone.
        let _ = on_update.send(translate(&handle, update, !second));
    })?;
    let old = running.get().replace((new, entry.limit));
    drop(old);
    Ok(())
}

/// Two engines get half of the threads each.
fn share_threads(setup: &mut EngineConfig) {
    let threads = setup.options.iter_mut().find(|(name, _)| name == "Threads");
    if let Some((_, value)) = threads
        && let Ok(count) = value.parse::<usize>()
    {
        *value = (count / 2).max(1).to_string();
    }
}

/// Analyses a position, or what the opponent threatens in it. Returns the position
/// that updates will name.
#[tauri::command]
pub fn analyse(
    engines: State<'_, Engines>,
    fen: &str,
    threat: bool,
    second: bool,
) -> Result<String, Error> {
    // Parsed first, so a crafted string cannot reach the engine as a command.
    let position = to_analyse(Position::from_fen(fen)?, threat);
    let fen = position.fen();
    let running = engines.pick(second).get();
    let (engine, limit) = running.as_ref().ok_or(Error::NoEngine)?;
    // Some engines crash when there is no legal move.
    if position.ending().is_some() {
        engine.stop();
    } else {
        engine.search(Search { fen: fen.clone(), limit: *limit });
    }
    Ok(fen)
}

/// The position with the opponent to move, for a threat, if they have a move there.
fn to_analyse(position: Position, threat: bool) -> Position {
    let passed = if threat { position.pass() } else { None };
    passed.filter(|passed| passed.ending().is_none()).unwrap_or(position)
}

#[tauri::command]
pub fn stop_analysis(engines: State<'_, Engines>, second: bool) {
    if let Some((engine, _)) = engines.pick(second).get().as_ref() {
        engine.stop();
    }
}

/// What an engine on the internet knows about a position. `None` if nobody analysed it there.
#[tauri::command(async)]
pub fn cloud_analysis(
    app: AppHandle,
    source: Cloud,
    fen: String,
) -> Result<Option<AnalysisUpdate>, Error> {
    let found = games::cloud(source, &fen)?;
    let Some(best) = found.first() else { return Ok(None) };
    let depth = best.depth;
    let second = found.get(1).map(|line| line.score);
    // Without a depth, nobody can tell if it is better than the score that is kept.
    if depth > 0 {
        app.state::<Workspace>().record(&fen, Eval { second, ..best.clone() });
    }
    let lines = found.into_iter().map(|Eval { score, moves, san, .. }| AnalysisLine {
        score,
        chances: None,
        moves,
        san,
    });
    Ok(Some(AnalysisUpdate::Lines { fen, depth, nps: 0, lines: lines.collect() }))
}

/// The scores of the second engine are only shown. Engines count depth in their own way, so
/// mixing them would make labels unfair.
fn translate(app: &AppHandle, update: Update, is_kept: bool) -> AnalysisUpdate {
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
        && is_kept
    {
        let second = lines.get(1).map(|line| line.score);
        let eval = Eval { second, ..Eval::new(&position, best.score, depth, best.moves.clone()) };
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
    add(&app, id.to_owned(), EngineConfig { program, ..EngineConfig::default() }, None)
}

/// Lets the person pick a program. It is added only if it answers like an engine.
#[tauri::command(async)]
pub fn add_engine(app: AppHandle) -> Result<bool, Error> {
    let Some(picked) = app.dialog().file().blocking_pick_file() else { return Ok(false) };
    let program = picked.into_path().map_err(|_| Error::File)?;
    let id = program.to_string_lossy().into_owned();
    add(&app, id, EngineConfig { program, ..EngineConfig::default() }, None)?;
    Ok(true)
}

/// Uses an engine on another computer that the person can reach with `ssh`.
#[tauri::command(async)]
pub fn add_remote_engine(app: AppHandle, address: &str, program: &str) -> Result<(), Error> {
    let args = engine::ssh_args(address, program).ok_or(Error::Address)?;
    let threads = engine::remote_cores(&args);
    // This computer says nothing about the memory of that one.
    let mut options = vec![("Hash".to_owned(), "512".to_owned())];
    options.extend(threads.map(|cores| ("Threads".to_owned(), cores.to_string())));
    let setup = EngineConfig { program: engine::SSH.into(), args, options, computer: None };
    add(&app, format!("{address}:{program}"), setup, Some(address)).map_err(|error| match error {
        Error::Engine(_) => Error::Remote(address.to_owned()),
        error => error,
    })
}

/// Uses the engine of the computer that this phone belongs to.
#[tauri::command(async)]
pub fn use_computer_engine(app: AppHandle) -> Result<(), Error> {
    let computer = app.state::<Configuration>().get().secrets.computer.ok_or(Error::NoComputer)?;
    let (options, _) = engine::borrow(&computer)?;
    let setup = EngineConfig { options, computer: Some(computer), ..EngineConfig::default() };
    add(&app, COMPUTER.into(), setup, Some("your computer"))?;
    use_engine(app.clone(), app.state(), COMPUTER.into())
}

fn add(app: &AppHandle, id: String, setup: EngineConfig, place: Option<&str>) -> Result<(), Error> {
    let probe = Engine::start(&setup, |_| {})?;
    let identity = probe.identity().clone();
    drop(probe);
    app.state::<Configuration>().update(app, |config| {
        // Adding it again keeps its settings.
        let old = config.engines.iter().position(|engine| engine.id == id);
        let old = old.map(|index| config.engines.remove(index));
        let mut available = identity.options;
        if setup.computer.is_some() {
            // Texts are files there, which a phone may not choose.
            available.retain(|option| !matches!(option.kind, OptionKind::Text { .. }));
        }
        let (options, limit) = old.map(|old| (old.options, old.limit)).unwrap_or_else(|| {
            let is_known = |name: &String| available.iter().any(|option| option.name == *name);
            let known = setup.options.into_iter().filter(|(name, _)| is_known(name));
            (known.collect(), Limit::default())
        });
        let mut name = if identity.name.is_empty() { id.clone() } else { identity.name };
        if let Some(place) = place {
            name = format!("{name} on {place}");
        }
        let EngineConfig { program, args, computer, .. } = setup;
        let entry = EngineEntry {
            id: id.clone(),
            name,
            program,
            args,
            computer,
            available,
            options,
            limit,
        };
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
    judges: State<'_, Judges>,
    id: &str,
) -> Result<(), Error> {
    let entry = find(&app, Some(id))?;
    // Windows cannot delete a program that is running.
    engines.shut_down();
    judges.leave();
    config.update(&app, |config| {
        config.engines.retain(|engine| engine.id != id);
        if config.active_engine.as_deref() == Some(id) {
            config.active_engine = config.engines.first().map(|engine| engine.id.clone());
        }
        if config
            .second_engine
            .as_deref()
            .is_some_and(|second| second == id || config.active_engine.as_deref() == Some(second))
        {
            config.second_engine = None;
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
        if config.second_engine.as_ref() == Some(&id) {
            config.second_engine = config.active_engine.take();
        }
        config.active_engine = Some(id);
        Ok(())
    })
}

/// Lets another engine analyse next to the active one. `None` stops that.
#[tauri::command(async)]
pub fn use_second_engine(
    app: AppHandle,
    config: State<'_, Configuration>,
    id: Option<String>,
) -> Result<(), Error> {
    if let Some(id) = &id {
        find(&app, Some(id))?;
    }
    config.update(&app, |config| {
        config.second_engine = id.filter(|id| config.active_engine.as_ref() != Some(id));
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
            option.is_some_and(|option| option.accepts(value))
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
    add(app, "stockfish".into(), EngineConfig { program, ..EngineConfig::default() }, None)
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

    #[test]
    fn shows_a_threat_only_if_the_opponent_can_move() {
        let after = |fen: &str| to_analyse(Position::from_fen(fen).unwrap(), true).fen();
        assert_eq!(after("k7/8/8/8/8/8/8/7K b - - 0 1"), "k7/8/8/8/8/8/8/7K b - - 0 1");
        assert_eq!(after("k7/8/8/8/8/8/p7/7K b - - 0 1"), "k7/8/8/8/8/8/p7/7K w - - 0 1");
        // White would be stalemated.
        let stalemate = "k7/8/8/8/8/8/5q2/7K b - - 0 1";
        assert_eq!(after(stalemate), stalemate);
    }
}
