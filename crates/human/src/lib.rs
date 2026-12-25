//! Predicts what people of a certain rating would play, with the Maia-3 network.

mod encoding;
mod model;

pub use model::{Guess, Human, RATINGS, install, is_installed, pick};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error("The human model could not be saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error("The human model is not installed.")]
    Missing,
    #[error("The human model could not be used: {0}.")]
    Model(String),
}
