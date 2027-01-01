//! Games in bulk: from your accounts and from downloaded databases. Kept in one SQLite file.

mod cache;
mod cloud;
mod databases;
mod duplicates;
mod endgame;
mod pace;
mod people;
mod prepare;
mod profile;
mod reviews;
mod rules;
mod search;
mod sites;
mod store;
mod sync;
mod wins;

pub use cache::{Cache, Limits};
pub use cloud::{Cloud, cloud};
pub use databases::{Collection, Offer, offers};
pub use endgame::{Endgame, Verdict, endgame};
pub use pace::Pace;
pub use people::Person;
pub use prepare::{Habit, Habits};
pub use profile::{Period, Profile};
pub use reviews::{Judged, OwnGame, Patterns, Pending, Phase, Reason, Review, Slip};
pub use rules::{Every, Keep, Rules};
pub use search::{Found, Itself, Next, Novelty, Outcome, Page, Query, Scope, Shown};
pub use sites::{Reading, Site};
pub use store::{Games, Imported, Kind, Rating, Source, StoredGame};
pub use sync::Shared;
pub use wins::MissedWin;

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
    #[error("Choose a name with up to 60 letters.")]
    Name,
    #[error("Choose at least one game, a full date and speeds from the list.")]
    Rules,
    #[error("This database is no longer offered.")]
    Unavailable,
    #[error("The search stopped. Try again.")]
    Stopped,
    #[error("This game is no longer in the database.")]
    NoSuchGame,
    #[error("An engine answer could not be kept: {0}.")]
    Json(#[from] serde_json::Error),
    #[error(transparent)]
    Chess(#[from] chess::Error),
}
