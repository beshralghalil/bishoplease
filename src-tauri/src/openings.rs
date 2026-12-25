//! Learning openings from the book.

use book::{Book, Opening, Reading, Variation};
use chess::{Document, Edit, ROOT};
use tauri::{AppHandle, Manager, ipc::Channel};
use training::{Exercise, Repertoire, Side};

use crate::{coach, error::Error, workspace};

fn book(app: &AppHandle) -> Result<Book, Error> {
    Ok(Book::new(&app.path().app_data_dir()?))
}

#[tauri::command(async)]
pub fn list_openings(app: AppHandle) -> Result<Vec<Opening>, Error> {
    Ok(book(&app)?.openings()?)
}

/// Whether the plans and main lines are downloaded.
#[tauri::command(async)]
pub fn has_book(app: AppHandle) -> Result<bool, Error> {
    Ok(book(&app)?.is_installed())
}

/// Returns the number of pages.
#[tauri::command(async)]
pub fn install_book(app: AppHandle, on_progress: Channel<f64>) -> Result<usize, Error> {
    Ok(book(&app)?.install(|done| {
        let _ = on_progress.send(done);
    })?)
}

#[tauri::command(async)]
pub fn opening_variations(app: AppHandle, opening: &str) -> Result<Vec<Variation>, Error> {
    Ok(book(&app)?.variations(opening)?)
}

/// What the book says after these moves.
#[tauri::command(async)]
pub fn read_opening(app: AppHandle, moves: Vec<String>) -> Result<Reading, Error> {
    Ok(book(&app)?.read(&moves)?)
}

#[tauri::command(async)]
pub fn practise_lines(
    title: String,
    side: Side,
    lines: Vec<Vec<String>>,
) -> Result<Vec<Exercise>, Error> {
    let mut document = Document::new(coach::empty(&title, side));
    for line in &lines {
        let moves = book::play(line).into_iter().map(|played| played.uci).collect();
        document.edit(ROOT, Edit::Play { node: ROOT, moves })?;
    }
    Ok(training::lines(&Repertoire { name: title, side, document })?)
}

/// Returns the name of the repertoire.
#[tauri::command(async)]
pub fn add_to_repertoire(
    app: AppHandle,
    title: &str,
    side: Side,
    lines: Vec<Vec<String>>,
) -> Result<String, Error> {
    workspace::add_lines(&app, title, side, &lines)
}
