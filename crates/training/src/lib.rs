//! What you practise and when: openings, puzzles and your own mistakes.

mod exercise;
mod puzzles;
mod repertoire;
mod session;
mod sprint;
mod store;
mod sync;

pub use exercise::{Exercise, Kind, Mistake, Side, Step};
pub use puzzles::THEMES;
pub use repertoire::{Departure, Gap, Repertoire, Reply, departures, from_habits, gaps, lines};
pub use session::{Plan, Session};
pub use sprint::{Best, Mode};
pub use store::{Answer, Day, Totals, Training};
pub use sync::Shared;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error("Your training could not be read or saved: {0}.")]
    Sqlite(#[from] rusqlite::Error),
    #[error("The puzzles could not be saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error("Your training could not be saved: {0}.")]
    Json(#[from] serde_json::Error),
    #[error("The next review could not be planned: {0}.")]
    Schedule(#[from] fsrs::FSRSError),
}
