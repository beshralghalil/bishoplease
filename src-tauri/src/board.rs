use chess::{Node, Played, Position, PositionView};

use crate::error::Error;

#[tauri::command]
pub fn view_position(fen: &str) -> Result<PositionView, Error> {
    Ok(Position::from_fen(fen)?.view())
}

#[tauri::command]
pub fn play_move(fen: &str, from: &str, to: &str) -> Result<Played, Error> {
    Ok(Position::from_fen(fen)?.play(from, to)?)
}

#[tauri::command(async)]
pub fn sample_tree(size: usize) -> Vec<Node> {
    chess::sample_tree(size)
}
