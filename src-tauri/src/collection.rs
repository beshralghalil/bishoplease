//! Games in bulk: linked accounts and downloaded databases.

use std::{
    fs::File,
    ops::ControlFlow,
    sync::{Mutex, TryLockError},
};

use games::{
    Endgame, Games, Kind, Next, Offer, Page, Period, Person, Profile, Query, Scope, Site, Source,
};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use tauri_plugin_dialog::DialogExt;

use crate::{coach, error::Error};

/// Held while accounts are read, because two rounds at once would only be slower.
#[derive(Default)]
pub struct Syncing(Mutex<()>);

#[derive(Default, Serialize)]
pub struct Synced {
    added: usize,
    /// One account can fail while the others work.
    problems: Vec<String>,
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

/// Forgets an account or a database, with its games and your mistakes in them. Your saved copies stay.
#[tauri::command(async)]
pub fn remove_source(app: AppHandle, id: i64) -> Result<(), Error> {
    games(&app)?.remove_source(id)?;
    Ok(coach::store(&app)?.forget(id)?)
}

/// Adds new games from every account. Returns nothing if it is already running.
#[tauri::command(async)]
pub fn sync_accounts(
    app: AppHandle,
    syncing: State<'_, Syncing>,
    first: usize,
    on_progress: Channel<usize>,
) -> Result<Option<Synced>, Error> {
    let _running = match syncing.0.try_lock() {
        Err(TryLockError::WouldBlock) => return Ok(None),
        Err(TryLockError::Poisoned(poisoned)) => poisoned.into_inner(),
        Ok(running) => running,
    };
    let games = games(&app)?;
    let mut done = Synced::default();
    for source in games.sources()? {
        let Some(site) = Site::of(source.kind) else { continue };
        let result = site.sync(&games, &source, first, |read| {
            let _ = on_progress.send(read);
            ControlFlow::Continue(())
        });
        match result {
            Ok(added) => done.added += added,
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
    let mut last = 0.0;
    let done = games(&app)?.install(id, |done| {
        if done - last >= 0.01 {
            last = done;
            let _ = on_progress.send(done);
        }
    })?;
    Ok(done.added)
}

/// Lets the person pick a PGN file of any size and adds it as a database.
#[tauri::command(async)]
pub fn import_database(app: AppHandle, on_progress: Channel<usize>) -> Result<usize, Error> {
    let picked = app.dialog().file().add_filter("Chess games", &["pgn"]).blocking_pick_file();
    let Some(picked) = picked else { return Ok(0) };
    let path = picked.into_path().map_err(|_| Error::File)?;
    let name = path.file_stem().unwrap_or_default().to_string_lossy();
    let done = games(&app)?.add_database(&name, File::open(&path)?, |read| {
        let _ = on_progress.send(read);
    })?;
    Ok(done.added)
}

#[tauri::command(async)]
pub fn search_games(app: AppHandle, query: Query) -> Result<Page, Error> {
    Ok(games(&app)?.search(&query)?)
}

#[tauri::command(async)]
pub fn explore(app: AppHandle, fen: &str, scope: Scope) -> Result<Vec<Next>, Error> {
    Ok(games(&app)?.explore(fen, scope)?)
}

#[tauri::command(async)]
pub fn endgame(fen: &str) -> Result<Option<Endgame>, Error> {
    Ok(games::endgame(fen)?)
}

#[tauri::command(async)]
pub fn profile(app: AppHandle, period: Period, speed: &str) -> Result<Profile, Error> {
    Ok(games(&app)?.profile(period, speed)?)
}
