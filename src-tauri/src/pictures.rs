//! Reads chess from pictures. The interface cuts them up.

use std::sync::{Arc, Mutex, PoisonError};

use picture::{Board, Photo, Screen};
use tauri::{
    AppHandle, State,
    ipc::{Channel, Response},
};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::{error::Error, people::models, tasks::progress};

/// Loaded on first use.
#[derive(Default)]
pub struct Pictures {
    screen: Slot<Screen>,
    photo: Slot<Photo>,
}

type Slot<T> = Mutex<Option<Arc<T>>>;

fn load_once<T>(slot: &Slot<T>, load: impl FnOnce() -> Result<T, Error>) -> Result<Arc<T>, Error> {
    let mut slot = slot.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(model) = slot.as_ref() {
        return Ok(model.clone());
    }
    let new = Arc::new(load()?);
    *slot = Some(new.clone());
    Ok(new)
}

/// The copied picture: its width in four bytes, then red, green, blue and alpha of each pixel.
/// Web views do not agree on how to paste one.
#[tauri::command(async)]
pub fn paste_picture(app: AppHandle) -> Result<Response, Error> {
    let picture = app.clipboard().read_image().map_err(|_| Error::NoPicture)?;
    let mut bytes = picture.width().to_le_bytes().to_vec();
    bytes.extend_from_slice(picture.rgba());
    Ok(Response::new(bytes))
}

/// The chances of each piece on each square of a drawn board.
#[tauri::command(async)]
pub fn read_squares(pictures: State<'_, Pictures>, squares: Vec<u8>) -> Result<Vec<f32>, Error> {
    Ok(load_once(&pictures.screen, || Ok(Screen::load()?))?.read(&squares)?)
}

#[tauri::command(async)]
pub fn has_photos(app: AppHandle) -> Result<bool, Error> {
    Ok(Photo::is_installed(&models(&app)?))
}

#[tauri::command(async)]
pub fn install_photos(app: AppHandle, on_progress: Channel<f64>) -> Result<(), Error> {
    Ok(Photo::install(&models(&app)?, progress(&app, "photos", on_progress))?)
}

/// Reads a photo of a real board, from each square with what stands on it.
#[tauri::command(async)]
pub fn read_photo(
    app: AppHandle,
    pictures: State<'_, Pictures>,
    pieces: Vec<u8>,
    light: Vec<u8>,
) -> Result<Board, Error> {
    let photo = load_once(&pictures.photo, || Ok(Photo::load(&models(&app)?)?))?;
    Ok(photo.read(&pieces, &light)?)
}
