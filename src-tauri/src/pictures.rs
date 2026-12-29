//! Reads chess from pictures. The interface cuts them up.

use std::sync::{Arc, Mutex, PoisonError};

use picture::Screen;
use tauri::{AppHandle, State, ipc::Response};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::error::Error;

/// Loaded on first use.
#[derive(Default)]
pub struct Pictures(Mutex<Option<Arc<Screen>>>);

impl Pictures {
    fn screen(&self) -> Result<Arc<Screen>, Error> {
        let mut screen = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(screen) = screen.as_ref() {
            return Ok(screen.clone());
        }
        let new = Arc::new(Screen::load()?);
        *screen = Some(new.clone());
        Ok(new)
    }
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
    Ok(pictures.screen()?.read(&squares)?)
}
