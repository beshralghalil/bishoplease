//! A private line between your phone and your computer, inside one network. Both know the code
//! that you typed, and everything is encrypted with it (Noise, NNpsk0).

mod code;
mod find;
mod line;
mod request;

pub use code::Code;
pub use find::{Computer, Listener, PORT, own_address};
pub use line::{Input, Line, Output};
pub use request::Request;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("A code has 16 letters and digits.")]
    Code,
    #[error(
        "Your computer did not answer. Open Bishop, Please there, turn on “Connect a phone”, and use the same network. A firewall on the computer has to let port {PORT} in."
    )]
    NoAnswer,
    #[error("Your computer does not know this code.")]
    WrongCode,
    #[error("The connection to the other device was lost: {0}.")]
    Lost(#[from] std::io::Error),
    #[error("The connection could not be encrypted: {0}.")]
    Noise(#[from] snow::Error),
    #[error("The other device sent something unknown: {0}. Update the app on both.")]
    Unknown(#[from] serde_json::Error),
    /// In the words of the other device.
    #[error("{0}")]
    Refused(String),
}
