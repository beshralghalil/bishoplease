//! Runs UCI chess engines as child processes.

mod session;
mod uci;

pub use session::{Engine, EngineConfig, Error, Update};
pub use uci::{Line, Score};
