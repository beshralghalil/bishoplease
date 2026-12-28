//! Games in bulk: linked accounts and downloaded databases.

use std::sync::{Mutex, TryLockError};

use games::{
    Endgame, Games, Habit, Kind, Next, Offer, Page, Period, Person, Profile, Query, Reading, Rules,
    Scope, Site, Source,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_dialog::DialogExt;
use training::Side;

use crate::{
    coach,
    error::Error,
    tasks::{progress, watch},
};

/// Held while accounts are read, because two rounds at once would only be slower.
#[derive(Default)]
pub struct Syncing(Mutex<()>);

#[derive(Default, Serialize)]
pub struct Synced {
    added: usize,
    /// One account can fail while the others work.
    problems: Vec<String>,
}

/// About one account.
#[derive(Clone, Serialize)]
pub struct Progress {
    source: i64,
    #[serde(flatten)]
    reading: Reading,
}

pub fn games(app: &AppHandle) -> Result<Games, Error> {
    Ok(Games::new(app.path().app_data_dir()?.join("games.db")))
}

#[tauri::command(async)]
pub fn list_sources(app: AppHandle) -> Result<Vec<Source>, Error> {
    Ok(games(&app)?.sources()?)
}

#[tauri::command(async)]
pub fn list_people(app: AppHandle) -> Result<Vec<Person>, Error> {
    Ok(games(&app)?.people()?)
}

/// Returns the id of the new person.
#[tauri::command(async)]
pub fn add_person(app: AppHandle, name: &str) -> Result<i64, Error> {
    Ok(games(&app)?.add_person(name)?)
}

#[tauri::command(async)]
pub fn rename_person(app: AppHandle, id: i64, name: &str) -> Result<(), Error> {
    Ok(games(&app)?.rename_person(id, name)?)
}

/// Makes the statistics and the training about somebody else.
#[tauri::command(async)]
pub fn use_person(app: AppHandle, id: i64) -> Result<(), Error> {
    Ok(games(&app)?.use_person(id)?)
}

/// Forgets a person, their accounts and the games in them.
#[tauri::command(async)]
pub fn remove_person(app: AppHandle, id: i64) -> Result<(), Error> {
    let games = games(&app)?;
    let (sources, training) = (games.sources()?, coach::store(&app)?);
    games.remove_person(id)?;
    for source in sources.iter().filter(|source| source.person == Some(id)) {
        training.forget(source.id)?;
    }
    Ok(())
}

/// Links an account by its public name. No password, because the games are public.
#[tauri::command(async)]
pub fn link_account(app: AppHandle, person: i64, kind: Kind, name: &str) -> Result<(), Error> {
    let site = Site::of(kind).ok_or(Error::File)?;
    games(&app)?.add_source(kind, &site.find(name)?, Some(person))?;
    Ok(())
}

/// What to keep from an account, and how often to read it.
#[tauri::command(async)]
pub fn set_rules(app: AppHandle, id: i64, rules: Rules) -> Result<(), Error> {
    Ok(games(&app)?.set_rules(id, &rules)?)
}

/// Forgets an account or a database, with its games and your mistakes in them. Your saved copies stay.
#[tauri::command(async)]
pub fn remove_source(app: AppHandle, id: i64) -> Result<(), Error> {
    games(&app)?.remove_source(id)?;
    Ok(coach::store(&app)?.forget(id)?)
}

/// Adds new games from these accounts. Returns nothing if it is already running.
#[tauri::command(async)]
pub fn sync_accounts(
    app: AppHandle,
    syncing: State<'_, Syncing>,
    accounts: Vec<i64>,
    first: usize,
    on_progress: Channel<Progress>,
) -> Result<Option<Synced>, Error> {
    let _running = match syncing.0.try_lock() {
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Ok(running) => running,
    };
    let games = games(&app)?;
    let check = watch(&app, "games");
    let mut done = Synced::default();
    for source in games.sources()?.into_iter().filter(|source| accounts.contains(&source.id)) {
        let Some(site) = Site::of(source.kind) else { continue };
        let tell = |reading| {
            let _ = on_progress.send(Progress { source: source.id, reading });
            check()
        };
        tell(Reading { games: 0, done: None })?;
        let result = site.sync(&games, &source, first, tell);
        match result {
            Ok(added) => done.added += added,
            Err(games::Error::Net(error @ net::Error::Stopped)) => return Err(error.into()),
            Err(error) => done.problems.push(format!("{}: {error}", source.name)),
        }
    }
    Ok(Some(done))
}

#[tauri::command(async)]
pub fn database_offers() -> Result<Vec<Offer>, Error> {
    Ok(games::offers()?)
}

/// Returns the number of games.
#[tauri::command(async)]
pub fn install_database(
    app: AppHandle,
    id: &str,
    on_progress: Channel<f64>,
) -> Result<usize, Error> {
    Ok(games(&app)?.install(id, progress(&app, "database", on_progress))?.added)
}

/// Lets the person pick a PGN file of any size and adds it as a database.
#[tauri::command(async)]
pub fn import_database(app: AppHandle, on_progress: Channel<f64>) -> Result<usize, Error> {
    let picked = app.dialog().file().add_filter("Chess games", &["pgn"]).blocking_pick_file();
    let Some(picked) = picked else { return Ok(0) };
    let path = picked.into_path().map_err(|_| Error::File)?;
    Ok(games(&app)?.add_file(&path, progress(&app, "database", on_progress))?.added)
}

/// How many games the databases have more than once.
#[tauri::command(async)]
pub fn count_duplicates(app: AppHandle) -> Result<usize, Error> {
    Ok(games(&app)?.count_duplicates()?)
}

#[tauri::command(async)]
pub fn remove_duplicates(app: AppHandle) -> Result<usize, Error> {
    Ok(games(&app)?.remove_duplicates()?)
}

#[tauri::command(async)]
pub fn search_games(app: AppHandle, query: Query) -> Result<Page, Error> {
    Ok(games(&app)?.search(&query)?)
}

#[tauri::command(async)]
pub fn explore(app: AppHandle, fen: &str, scope: Scope) -> Result<Vec<Next>, Error> {
    Ok(games(&app)?.explore(fen, scope)?)
}

/// How somebody plays with one colour.
#[derive(Serialize)]
pub struct Preparation {
    games: usize,
    usual: Vec<Line>,
    weak: Vec<Line>,
}

#[derive(Serialize)]
pub struct Line {
    #[serde(flatten)]
    habit: Habit,
    /// The last name on the way.
    opening: Option<&'static str>,
    fen: String,
    /// The same moves for the board.
    uci: Vec<String>,
}

impl Line {
    fn new(habit: Habit) -> Self {
        let played = book::play(&habit.moves);
        let mut names = played.iter().rev().filter_map(|played| played.opening);
        let opening = names.find(|name| !name.is_empty());
        let fen = played.last().map(|played| played.fen.clone()).unwrap_or_default();
        Self { habit, opening, fen, uci: played.into_iter().map(|played| played.uci).collect() }
    }
}

#[tauri::command(async)]
pub fn prepare(app: AppHandle, person: i64, side: Side) -> Result<Preparation, Error> {
    let habits = games(&app)?.habits(person, side.name())?;
    let named = |habits: Vec<Habit>| habits.into_iter().map(Line::new).collect();
    Ok(Preparation { games: habits.games, usual: named(habits.usual), weak: named(habits.weak) })
}

#[tauri::command(async)]
pub fn endgame(fen: &str) -> Result<Option<Endgame>, Error> {
    Ok(games::endgame(fen)?)
}

#[tauri::command(async)]
pub fn profile(app: AppHandle, period: Period, speed: &str) -> Result<Profile, Error> {
    Ok(games(&app)?.profile(period, speed)?)
}
