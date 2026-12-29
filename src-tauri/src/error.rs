use serde::{Serialize, Serializer};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Book(#[from] book::Error),
    #[error(transparent)]
    Chess(#[from] chess::Error),
    #[error(transparent)]
    Engine(#[from] engine::Error),
    #[error(transparent)]
    Install(#[from] engine::InstallError),
    #[error(transparent)]
    Library(#[from] library::Error),
    #[error(transparent)]
    Games(#[from] games::Error),
    #[error(transparent)]
    Human(#[from] human::Error),
    #[error(transparent)]
    Link(#[from] link::Error),
    #[error(
        "The other device did not answer. It has to wait for a player now, in the same network. Its firewall may be in the way: then create the game on this device instead, or open TCP port {} there.",
        link::GAME_PORT
    )]
    NoGame,
    #[error("Somebody is already in this game.")]
    GameFull,
    #[error("No computer is connected.")]
    NoComputer,
    #[error("Choose a port from 1024 to 65535.")]
    Port,
    #[error(transparent)]
    Net(#[from] net::Error),
    #[error(transparent)]
    Picture(#[from] picture::Error),
    #[error("There is no picture to paste.")]
    NoPicture,
    #[error(transparent)]
    Training(#[from] training::Error),
    #[error("No engine is running. Install one in Settings, under Engines.")]
    NoEngine,
    #[error("This engine is no longer installed.")]
    UnknownEngine,
    #[error("This does not look like an address, or not like a program.")]
    Address,
    #[error(
        "No engine answered at {0}. Check that you can log in there with ssh without typing a password, and that the program exists."
    )]
    Remote(String),
    #[error("This repertoire no longer exists.")]
    NoRepertoire,
    #[error("The file could not be read or saved: {0}.")]
    Io(#[from] std::io::Error),
    #[error("The settings could not be saved: {0}.")]
    Json(#[from] serde_json::Error),
    #[error("This file cannot be used.")]
    File,
    #[error("Copying failed: {0}.")]
    Clipboard(#[from] tauri_plugin_clipboard_manager::Error),
    #[error("The page could not be opened: {0}.")]
    Open(#[from] tauri_plugin_opener::Error),
    #[error(transparent)]
    Tauri(#[from] tauri::Error),
}

/// The interface only needs the message.
impl Serialize for Error {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_str(self)
    }
}
