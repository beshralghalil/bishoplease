//! Installs UCI chess engines and runs them as child processes.

mod bot;
mod catalog;
mod options;
mod session;
mod uci;

pub use bot::{Bot, Strength};
pub use catalog::{InstallError, Offer, install, offers};
pub use options::{EngineOption, OptionKind, automatic};
pub use session::{Engine, EngineConfig, Error, Identity, Update};
pub use uci::{Limit, Line, Score, Search};
