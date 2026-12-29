//! The model that knows how people of each rating play.

use std::{
    path::PathBuf,
    sync::{Arc, Mutex, PoisonError},
};

use chess::Position;
use human::{Guess, Human};
use tauri::{AppHandle, Manager, State, ipc::Channel};

use crate::{error::Error, tasks::progress};

/// Loaded on first use, because that takes a second.
#[derive(Default)]
pub struct People(Mutex<Option<Arc<Human>>>);

impl People {
    pub fn model(&self, app: &AppHandle) -> Result<Arc<Human>, Error> {
        let mut model = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(model) = model.as_ref() {
            return Ok(model.clone());
        }
        let new = Arc::new(Human::load(&models(app)?)?);
        *model = Some(new.clone());
        Ok(new)
    }
}

/// Where every downloaded model is.
pub fn models(app: &AppHandle) -> Result<PathBuf, Error> {
    Ok(app.path().app_data_dir()?.join("models"))
}

#[tauri::command(async)]
pub fn has_people(app: AppHandle) -> Result<bool, Error> {
    Ok(human::is_installed(&models(&app)?))
}

#[tauri::command(async)]
pub fn install_people(app: AppHandle, on_progress: Channel<f64>) -> Result<(), Error> {
    Ok(human::install(&models(&app)?, progress(&app, "people", on_progress))?)
}

/// How games between people with this rating end from here: White wins, draw, Black wins.
#[tauri::command(async)]
pub fn people_chances(
    app: AppHandle,
    people: State<'_, People>,
    fen: &str,
    rating: u16,
) -> Result<[f32; 3], Error> {
    let position = Position::from_fen(fen)?;
    Ok(people.model(&app)?.chances(&position, rating)?)
}

/// What people with this rating would play, the likeliest first.
#[tauri::command(async)]
pub fn guess_moves(
    app: AppHandle,
    people: State<'_, People>,
    fen: &str,
    rating: u16,
) -> Result<Vec<Guess>, Error> {
    let position = Position::from_fen(fen)?;
    Ok(people.model(&app)?.guess(&position, rating)?)
}
