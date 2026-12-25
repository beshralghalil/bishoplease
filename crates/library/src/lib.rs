//! Saved games, and games from files, pasted text and links.

mod files;
mod import;
mod links;

pub use files::{Entry, Library};
pub use import::{MAX_GAMES, read_text, title};
pub use links::Link;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error("The file could not be read or saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error("The game could not be downloaded. Check your connection and the link. ({0})")]
    Download(#[from] Box<ureq::Error>),
    #[error("No finished game was found at this link.")]
    NoGameAtLink,
    #[error("“{0}” cannot be used as a name.")]
    Name(String),
    #[error("This file holds several games. Use Import to open them.")]
    SeveralGames,
}
