use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
    thread::available_parallelism,
};

use chess::Position;
use engine::{Engine, EngineConfig, Update};
use tauri::{AppHandle, State, ipc::Channel};

use crate::error::Error;

#[derive(Default)]
pub struct Engines(Mutex<Option<Engine>>);

impl Engines {
    fn running(&self) -> MutexGuard<'_, Option<Engine>> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn shut_down(&self) {
        *self.running() = None;
    }
}

#[tauri::command(async)]
pub fn start_engine(
    app: AppHandle,
    engines: State<'_, Engines>,
    on_update: Channel<Update>,
) -> Result<(), Error> {
    let config = stockfish(program(&app)?);
    let mut running = engines.running();
    *running = None;
    *running = Some(Engine::start(&config, move |update| {
        // Fails only when the window is gone.
        let _ = on_update.send(update);
    })?);
    Ok(())
}

#[tauri::command]
pub fn analyse(engines: State<'_, Engines>, fen: &str) -> Result<(), Error> {
    // Parsed first, so a crafted string cannot reach the engine as a command.
    let fen = Position::from_fen(fen)?.fen();
    engines.running().as_ref().ok_or(Error::NoEngine)?.analyse(fen);
    Ok(())
}

fn stockfish(program: PathBuf) -> EngineConfig {
    let cores = available_parallelism().map_or(1, usize::from);
    let options = [("Threads", (cores / 2).max(1)), ("Hash", 256), ("MultiPV", 3)];
    EngineConfig {
        program,
        options: options.map(|(name, value)| (name.to_owned(), value.to_string())).into(),
    }
}

#[cfg(desktop)]
fn program(app: &AppHandle) -> Result<PathBuf, Error> {
    use tauri::Manager;
    Ok(app.path().app_data_dir()?.join("engines/stockfish"))
}

/// Android only runs programs shipped inside the app, next to its libraries.
#[cfg(mobile)]
fn program(_app: &AppHandle) -> Result<PathBuf, Error> {
    let maps = std::fs::read_to_string("/proc/self/maps").map_err(engine::Error::from)?;
    maps.lines()
        .filter_map(|line| line.find('/').map(|start| PathBuf::from(&line[start..])))
        .find(|path| path.ends_with("liben_passant.so"))
        .map(|path| path.with_file_name("libstockfish.so"))
        .ok_or(Error::NoEngine)
}
