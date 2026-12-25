use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error(transparent)]
    Engine(#[from] engine::Error),
    #[error("no engine is running")]
    NoEngine,
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

/// The interface only needs the message.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
