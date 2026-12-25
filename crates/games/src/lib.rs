//! Games in bulk: from your accounts and from downloaded databases. Kept in one SQLite file.

mod databases;
mod endgame;
mod profile;
mod reviews;
mod search;
mod sites;
mod store;

pub use databases::{Offer, offers};
pub use endgame::{Endgame, Verdict, endgame};
pub use profile::{Period, Profile};
pub use reviews::{OwnGame, Patterns, Pending, Phase, Reason, Review, Slip};
pub use search::{Found, Next, Outcome, Page, Query, Scope};
pub use sites::Site;
pub use store::{Games, Imported, Kind, Source, StoredGame};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error("The game database could not be used: {0}.")]
    Sqlite(#[from] rusqlite::Error),
    #[error("The games could not be read: {0}.")]
    Io(#[from] std::io::Error),
    #[error("There is no player called “{0}” on this site.")]
    NoSuchPlayer(String),
    #[error("This is already here.")]
    Known,
    #[error("This database is no longer offered.")]
    Unavailable,
    #[error("This game is no longer in the database.")]
    NoSuchGame,
    #[error(transparent)]
    Chess(#[from] chess::Error),
}
