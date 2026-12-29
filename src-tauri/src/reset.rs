//! Makes the app as good as new. Open files cannot be deleted everywhere, so it only leaves a
//! mark, and the next start does it before anything is opened.

use std::{fs, io, path::Path};

use tauri::{AppHandle, Manager, State};

use crate::{
    config::{Configuration, read, write},
    error::Error,
};

/// Everything the app writes, without endings. The web view, and on a phone the system, keep
/// their own files in the same folders.
const OURS: [&str; 12] = [
    "config", "settings", "secrets", "sync", "reset", "games", "evals", "openings", "training",
    "puzzles", "engines", "models",
];
const MARK: &str = "reset.json";

/// Where the app keeps its data, without the saved games.
#[tauri::command]
pub fn data_folders(app: AppHandle) -> Result<Vec<String>, Error> {
    let paths = app.path();
    let mut folders = vec![paths.app_data_dir()?, paths.app_config_dir()?, paths.app_cache_dir()?];
    folders.dedup();
    Ok(folders.iter().map(|folder| folder.display().to_string()).collect())
}

/// Starts the app again without its data. A phone can only close it.
#[tauri::command]
pub fn clear_data(app: AppHandle, with_games: bool) -> Result<(), Error> {
    write(&app.path().app_data_dir()?.join(MARK), &Some(with_games))?;
    if cfg!(mobile) {
        app.exit(0);
    } else {
        app.request_restart();
    }
    Ok(())
}

/// Whether nobody was welcomed yet. Only the first call says yes.
#[tauri::command]
pub fn is_first_start(app: AppHandle, config: State<'_, Configuration>) -> Result<bool, Error> {
    config.update(&app, |config| Ok(!std::mem::replace(&mut config.welcomed, true)))
}

/// Does what the last run was asked to. Needs the configuration, for the folder of the games.
pub fn finish(app: &AppHandle) -> Result<(), Error> {
    let data = app.path().app_data_dir()?;
    let mark = data.join(MARK);
    let Some(with_games) = read::<Option<bool>>(&mark) else { return Ok(()) };
    // First, so a file that cannot be deleted does not empty the app at every start.
    fs::remove_file(mark)?;
    let games = if with_games {
        app.state::<Configuration>().library(app)?.clear().map_err(Error::from)
    } else {
        Ok(())
    };
    clear(&data)?;
    clear(&app.path().app_config_dir()?)?;
    clear(&app.path().app_cache_dir()?)?;
    games
}

/// Goes on after a file that cannot be deleted, and returns the last error.
fn clear(folder: &Path) -> io::Result<()> {
    let files = match fs::read_dir(folder) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        files => files?,
    };
    let mut result = Ok(());
    for file in files {
        let file = file?;
        let name = file.file_name();
        let stem = name.to_str().and_then(|name| name.split('.').next());
        if !stem.is_some_and(|stem| OURS.contains(&stem)) {
            continue;
        }
        let done = if file.file_type()?.is_dir() {
            fs::remove_dir_all(file.path())
        } else {
            fs::remove_file(file.path())
        };
        result = done.and(result);
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deletes_only_what_the_app_wrote() {
        let folder = std::env::temp_dir().join(format!("bishoplease-reset-{}", std::process::id()));
        for name in ["engines/stockfish", "models", "localstorage", "shared_prefs", "files"] {
            fs::create_dir_all(folder.join(name)).unwrap();
        }
        let ours =
            ["config.json", "config.damaged.json", "games.db", "games.db-wal", "puzzles.new"];
        for name in ours.into_iter().chain(["hsts-storage.sqlite", "engines/stockfish/run"]) {
            fs::write(folder.join(name), "").unwrap();
        }
        clear(&folder).unwrap();
        let left = fs::read_dir(&folder).unwrap().map(|file| file.unwrap().file_name());
        let mut left: Vec<_> = left.collect();
        left.sort();
        assert_eq!(left, ["files", "hsts-storage.sqlite", "localstorage", "shared_prefs"]);
        fs::remove_dir_all(&folder).unwrap();
        clear(&folder).unwrap();
    }
}
