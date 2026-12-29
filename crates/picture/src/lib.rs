//! Tells which piece stands on each square of a picture. The interface finds the board.

mod screen;

pub use screen::Screen;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The picture could not be cut into squares.")]
    Size,
    #[error("The model for pictures could not be used: {0}.")]
    Model(String),
}

fn broken(error: impl std::fmt::Display) -> Error {
    Error::Model(error.to_string())
}
