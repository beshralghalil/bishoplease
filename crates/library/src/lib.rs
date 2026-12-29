//! Saved games, and games from files, pasted text and links.

mod files;
mod import;
mod links;
mod sync;

pub use files::{Entry, Library};
pub use import::{read_text, title};
pub use links::Link;
pub use sync::{Changes, Copies, Copy, Plan, Seen, fingerprint, plan, remember};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error("The file could not be read or saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error(transparent)]
    Download(net::Error),
    #[error("No finished game was found at this link.")]
    NoGameAtLink,
    #[error(
        "This link does not lead to a game. Open the game on Lichess or Chess.com and copy the link from there."
    )]
    UnknownLink,
    #[error(
        "There are more than {0} games in it. Add it in Downloads, Databases, to search them all."
    )]
    TooMany(usize),
    #[error("“{0}” cannot be used as a name.")]
    Name(String),
    #[error("Move or delete the games in this folder first.")]
    FolderInUse,
    #[error("This file holds several games. Use Import to open them.")]
    SeveralGames,
}

impl From<net::Error> for Error {
    fn from(error: net::Error) -> Self {
        match error {
            net::Error::NotFound => Self::NoGameAtLink,
            error => Self::Download(error),
        }
    }
}
