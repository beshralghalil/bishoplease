//! Tells which piece stands on each square of a picture, and which moves are written on a
//! scoresheet. The interface cuts the pictures up.

mod photo;
mod screen;
mod sheet;

pub use photo::{Board, Photo};
pub use screen::Screen;
pub use sheet::{Cell, Choice, ReadMove, Sheet, find_game};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error("The model for these pictures is not installed.")]
    Missing,
    #[error("The picture could not be cut up.")]
    Size,
    #[error("The model for pictures could not be used: {0}.")]
    Model(String),
}

fn broken(error: impl std::fmt::Display) -> Error {
    Error::Model(error.to_string())
}
