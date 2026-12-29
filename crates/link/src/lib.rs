//! A private line between two devices inside one network: your phone and your computer, or two
//! players. Both know the code that you typed, and everything is encrypted with it (Noise, NNpsk0).

mod code;
mod find;
mod line;
mod request;
mod sign;

pub use code::Code;
pub use find::{Computer, GAME_PORT, Listener, PORT, own_addresses};
pub use line::{Input, Line, Output};
pub use request::Request;
pub use sign::{Lookout, Sign, Waiting};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("A code has 16 letters and digits.")]
    Code,
    #[error("The code of a game has 6 letters and digits.")]
    ShortCode,
    #[error(
        "Your computer did not answer. Open Bishop, Please there, press “Start” in Settings under Phone, and use the same network. A firewall on the computer has to let the TCP port in that you see there."
    )]
    NoAnswer,
    #[error("Port {0} cannot be used, because another program may have it. Choose another one.")]
    Port(u16),
    #[error("Your computer does not know this code.")]
    WrongCode,
    #[error("The connection to the other device was lost: {0}.")]
    Lost(#[from] std::io::Error),
    #[error("The connection could not be encrypted: {0}.")]
    Noise(#[from] snow::Error),
    #[error("Games nearby cannot be found: {0}.")]
    Search(#[from] mdns_sd::Error),
    #[error("The other device sent something unknown: {0}. Update the app on both.")]
    Unknown(#[from] serde_json::Error),
    /// In the words of the other device.
    #[error("{0}")]
    Refused(String),
}
