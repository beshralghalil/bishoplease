use std::sync::mpsc::{self, Receiver};

use crate::{Engine, EngineConfig, Error, Line, Search, Update};

/// An engine that answers one question at a time.
pub struct Analyst {
    engine: Engine,
    updates: Receiver<Update>,
}

impl Analyst {
    pub fn start(config: &EngineConfig) -> Result<Self, Error> {
        let (sender, updates) = mpsc::channel();
        let engine = Engine::start(config, move |update| {
            let _ = sender.send(update);
        })?;
        Ok(Self { engine, updates })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Blocks until the search ends. Returns the last lines and the move the engine
    /// picked, which is `None` when the game is over.
    pub fn ask(&self, search: Search) -> Result<(Vec<Line>, Option<String>), Error> {
        self.engine.search(search);
        let mut lines = Vec::new();
        loop {
            match self.updates.recv().map_err(|_| Error::Stopped)? {
                Update::Analysis { lines: latest, .. } => lines = latest,
                Update::BestMove { best, .. } => return Ok((lines, best)),
                Update::Exited => return Err(Error::Stopped),
            }
        }
    }
}
