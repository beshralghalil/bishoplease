//! Installs UCI chess engines and runs them as child processes, or on another computer.

mod analyst;
mod bot;
mod catalog;
mod lent;
mod options;
mod remote;
mod session;
mod uci;

pub use analyst::Analyst;
pub use bot::{Bot, Strength, random};
pub use catalog::{InstallError, Offer, install, offers};
pub use lent::{borrow, lend};
pub use options::{EngineOption, OptionKind, automatic};
pub use remote::{SSH, remote_cores, ssh_args};
pub use session::{Engine, EngineConfig, Error, Identity, Update};
pub use uci::{Limit, Line, Score, Search};
