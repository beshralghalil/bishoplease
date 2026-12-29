use std::sync::mpsc::{self, Receiver};

use crate::{Engine, EngineConfig, Error, Line, Search, Update};

type Answer = (Vec<Line>, Option<String>);

/// An engine that answers one question at a time.
pub struct Analyst {
    config: EngineConfig,
    engine: Engine,
    updates: Receiver<Update>,
}

impl Analyst {
    pub fn start(config: EngineConfig) -> Result<Self, Error> {
        let (sender, updates) = mpsc::channel();
        let engine = Engine::start(&config, move |update| {
            let _ = sender.send(update);
        })?;
        Ok(Self { config, engine, updates })
    }

    pub fn engine(&self) -> &Engine {
        &self.engine
    }

    /// Blocks until the search ends. Returns the last lines and the move the engine
    /// picked, which is `None` when the game is over.
    pub fn ask(&mut self, search: Search) -> Result<Answer, Error> {
        match self.try_ask(search.clone()) {
            // Phones cut the lines of apps in the background.
            Err(Error::Stopped) if self.config.computer.is_some() => {
                *self = Self::start(self.config.clone())?;
                self.try_ask(search)
            }
            answer => answer,
        }
    }

    fn try_ask(&self, search: Search) -> Result<Answer, Error> {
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

#[cfg(test)]
mod tests {
    use std::io::{BufRead, Write};

    use link::{Code, Computer, Listener};

    use super::*;
    use crate::Limit;

    #[test]
    fn borrows_the_engine_again_after_the_line_was_cut() {
        let (code, port) = (Code::random().unwrap(), 17_881);
        // An engine that hangs up after each answer.
        let _listener = Listener::start(code.clone(), port, |mut line| {
            line.request().unwrap();
            line.send(&Ok::<_, String>(Vec::<(String, String)>::new())).unwrap();
            let (input, mut output) = line.split(None).unwrap();
            for text in input.lines().map_while(Result::ok) {
                match text.split(' ').next() {
                    Some("uci") => writeln!(output, "uciok").unwrap(),
                    Some("isready") => writeln!(output, "readyok").unwrap(),
                    Some("go") => return writeln!(output, "bestmove e2e4").unwrap(),
                    _ => {}
                }
            }
        })
        .unwrap();
        let computer = Some(Computer { code, address: format!("127.0.0.1:{port}") });
        let mut analyst =
            Analyst::start(EngineConfig { computer, ..EngineConfig::default() }).unwrap();
        for _ in 0..3 {
            let search = Search { fen: "test".into(), limit: Limit::Depth(1) };
            assert_eq!(analyst.ask(search).unwrap().1.as_deref(), Some("e2e4"));
        }
    }
}
