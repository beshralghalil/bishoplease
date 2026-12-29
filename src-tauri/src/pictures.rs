//! Reads chess from pictures. The interface cuts them up.

use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex, PoisonError},
};

use picture::{Board, Cell, Photo, ReadMove, Screen, Sheet, find_game};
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
    sheet: Slot<Sheet>,
    /// Of the scoresheet that was read last, so a correction needs no new look at it.
    cells: Mutex<Vec<Cell>>,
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

#[tauri::command(async)]
pub fn has_sheets(app: AppHandle) -> Result<bool, Error> {
    Ok(Sheet::is_installed(&models(&app)?))
}

#[tauri::command(async)]
pub fn install_sheets(app: AppHandle, on_progress: Channel<f64>) -> Result<(), Error> {
    Ok(Sheet::install(&models(&app)?, progress(&app, "sheets", on_progress))?)
}

/// Reads the game from the cells of a scoresheet.
#[tauri::command(async)]
pub fn read_sheet(
    app: AppHandle,
    pictures: State<'_, Pictures>,
    cells: Vec<u8>,
) -> Result<Vec<ReadMove>, Error> {
    let sheet = load_once(&pictures.sheet, || Ok(Sheet::load(&models(&app)?)?))?;
    let cells = sheet.read(&cells)?;
    let moves = find_game(&cells, &BTreeMap::new());
    *pictures.cells.lock().unwrap_or_else(PoisonError::into_inner) = cells;
    Ok(moves)
}

/// The same game again, with the moves that you corrected.
#[tauri::command(async)]
pub fn correct_sheet(
    pictures: State<'_, Pictures>,
    fixed: BTreeMap<usize, String>,
) -> Vec<ReadMove> {
    find_game(&pictures.cells.lock().unwrap_or_else(PoisonError::into_inner), &fixed)
}
