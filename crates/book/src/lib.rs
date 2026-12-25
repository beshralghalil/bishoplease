//! The opening book: names and variations from Lichess, which come with the app, and the plans
//! and main lines from Wikibooks, which are downloaded.

mod catalogue;
mod store;
mod wiki;

use chess::{Played, Position};

pub use catalogue::{Line, Opening, Variation};
pub use store::{Book, Next, Reading};
pub use wiki::{Block, Page, Run};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error("The opening book could not be read or saved: {0}.")]
    Sqlite(#[from] rusqlite::Error),
    #[error("The opening book could not be saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error("The opening book could not be saved: {0}.")]
    Json(#[from] serde_json::Error),
}

/// Plays moves from the usual start, up to the first one that is not legal.
pub fn play<S: AsRef<str>>(moves: &[S]) -> Vec<Played> {
    play_on(&Position::default(), moves)
}

fn play_on<S: AsRef<str>>(start: &Position, moves: &[S]) -> Vec<Played> {
    let mut position = start.clone();
    let mut line = Vec::with_capacity(moves.len());
    for san in moves {
        let Ok(played) = position.play_text(san.as_ref()) else { break };
        let Ok(next) = Position::from_fen(&played.fen) else { break };
        line.push(played);
        position = next;
    }
    line
}
