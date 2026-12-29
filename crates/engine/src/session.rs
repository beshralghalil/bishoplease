use std::{
    io::{self, BufRead, BufReader, Read, Write},
    path::PathBuf,
    process::{Child, ChildStdin, ChildStdout, Command, Stdio},
    sync::mpsc::{self, Receiver, RecvTimeoutError, Sender},
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use link::Computer;
use serde::Serialize;

use crate::{
    EngineOption, lent,
    uci::{self, Line, Message, Search},
};

const HANDSHAKE_TIMEOUT: Duration = Duration::from_secs(10);
const QUIT_TIMEOUT: Duration = Duration::from_secs(1);
/// Engines print far faster than anyone can read.
const UPDATE_INTERVAL: Duration = Duration::from_millis(50);

/// All it takes to add a UCI engine.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct EngineConfig {
    pub program: PathBuf,
    pub args: Vec<String>,
    pub options: Vec<(String, String)>,
    /// Lends its engine, so there is no program to start here.
    pub computer: Option<Computer>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Update {
    Analysis {
        fen: String,
        lines: Vec<Line>,
    },
    /// The search reached its limit.
    BestMove {
        fen: String,
        best: Option<String>,
    },
    Exited,
}

/// What an engine says about itself.
#[derive(Debug, Clone, Default)]
pub struct Identity {
    pub name: String,
    pub options: Vec<EngineOption>,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The engine could not start: {0}.")]
    Io(#[from] io::Error),
    #[error("This program is not a UCI chess engine.")]
    NotUci,
    #[error("This engine cannot play at a chosen rating.")]
    NoElo,
    #[error("The engine stopped unexpectedly.")]
    Stopped,
    #[error(transparent)]
    Link(#[from] link::Error),
}

/// Windows would open a terminal for every engine.
pub(crate) fn hide_window(command: &mut Command) -> &mut Command {
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(command, 0x0800_0000);
    command
}

/// Ends with its last owner.
pub(crate) struct Process(Child);

impl Process {
    pub(crate) fn spawn(config: &EngineConfig) -> Result<(Self, ChildStdin, ChildStdout), Error> {
        let mut command = Command::new(&config.program);
        let mut child = hide_window(&mut command)
            .args(&config.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()?;
        let pipes = (child.stdin.take(), child.stdout.take());
        let process = Self(child);
        let (Some(stdin), Some(stdout)) = pipes else { return Err(Error::NotUci) };
        Ok((process, stdin, stdout))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

enum Event {
    Search(Search),
    Stop,
    Quit,
    Output(Message),
    Closed,
}

/// A running engine. Dropping it stops the process.
pub struct Engine {
    identity: Identity,
    events: Sender<Event>,
    worker: Option<JoinHandle<()>>,
}

impl Engine {
    /// Blocks until the engine is ready. `on_update` runs on the engine's own thread.
    pub fn start(
        config: &EngineConfig,
        on_update: impl FnMut(Update) + Send + 'static,
    ) -> Result<Self, Error> {
        if let Some(computer) = &config.computer {
            let (_, line) = lent::borrow(computer)?;
            let (output, input) = line.split(None)?;
            return Self::over(input, output, (), &config.options, on_update);
        }
        let (process, stdin, stdout) = Process::spawn(config)?;
        Self::over(stdin, stdout, process, &config.options, on_update)
    }

    /// `process` is dropped when the engine is no longer needed, or did not answer.
    fn over(
        mut stdin: impl Write + Send + 'static,
        stdout: impl Read + Send + 'static,
        process: impl Send + 'static,
        options: &[(String, String)],
        on_update: impl FnMut(Update) + Send + 'static,
    ) -> Result<Self, Error> {
        let (events, inbox) = mpsc::channel();
        let identity = connect(&mut stdin, stdout, &events, &inbox, options)?;
        let worker = thread::spawn(move || {
            Session::new(stdin, on_update).run(&inbox);
            drop(process);
        });
        Ok(Self { identity, events, worker: Some(worker) })
    }

    pub fn identity(&self) -> &Identity {
        &self.identity
    }

    /// Replaces any search in progress.
    pub fn search(&self, search: Search) {
        let _ = self.events.send(Event::Search(search));
    }

    pub fn stop(&self) {
        let _ = self.events.send(Event::Stop);
    }
}

impl Drop for Engine {
    fn drop(&mut self) {
        let _ = self.events.send(Event::Quit);
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}

fn connect(
    stdin: &mut impl Write,
    stdout: impl Read + Send + 'static,
    events: &Sender<Event>,
    inbox: &Receiver<Event>,
    options: &[(String, String)],
) -> Result<Identity, Error> {
    let events = events.clone();
    thread::spawn(move || read_output(stdout, &events));

    writeln!(stdin, "uci")?;
    let mut identity = Identity::default();
    wait_for(inbox, &Message::UciOk, |message| match message {
        Message::Name(name) => identity.name = name,
        Message::Option(option) => identity.options.push(option),
        _ => {}
    })?;
    for (name, value) in options {
        stdin.write_all(uci::set_option(name, value).as_bytes())?;
    }
    writeln!(stdin, "isready")?;
    wait_for(inbox, &Message::ReadyOk, |_| {})?;
    Ok(identity)
}

fn read_output(stdout: impl Read, events: &Sender<Event>) {
    // Bytes, not `lines()`: some engines print names that are not UTF-8.
    for line in BufReader::new(stdout).split(b'\n').map_while(Result::ok) {
        if let Some(message) = uci::parse(&String::from_utf8_lossy(&line)) {
            let _ = events.send(Event::Output(message));
        }
    }
    let _ = events.send(Event::Closed);
}

fn wait_for(
    inbox: &Receiver<Event>,
    wanted: &Message,
    mut on_other: impl FnMut(Message),
) -> Result<(), Error> {
    let deadline = Instant::now() + HANDSHAKE_TIMEOUT;
    loop {
        match inbox.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
            Ok(Event::Output(message)) if message == *wanted => return Ok(()),
            Ok(Event::Output(message)) => on_other(message),
            Ok(Event::Closed) | Err(_) => return Err(Error::NotUci),
            Ok(_) => {}
        }
    }
}

/// Tracks one engine's searches. A new search waits for `bestmove`, so lines
/// from the old position are never mistaken for the new one.
struct Session<W, F> {
    stdin: W,
    on_update: F,
    current: Option<Search>,
    next: Option<Search>,
    stopping: bool,
    lines: Vec<Line>,
    unsent: bool,
    last_sent: Instant,
}

impl<W: Write, F: FnMut(Update)> Session<W, F> {
    fn new(stdin: W, on_update: F) -> Self {
        Self {
            stdin,
            on_update,
            current: None,
            next: None,
            stopping: false,
            lines: Vec::new(),
            unsent: false,
            last_sent: Instant::now(),
        }
    }

    fn run(mut self, inbox: &Receiver<Event>) {
        loop {
            let event = if self.unsent {
                inbox.recv_timeout(UPDATE_INTERVAL.saturating_sub(self.last_sent.elapsed()))
            } else {
                inbox.recv().map_err(RecvTimeoutError::from)
            };
            match event {
                Ok(Event::Quit) => break,
                Ok(Event::Closed) | Err(RecvTimeoutError::Disconnected) => {
                    (self.on_update)(Update::Exited);
                    return;
                }
                Ok(event) => self.handle(event),
                Err(RecvTimeoutError::Timeout) => {}
            }
            if self.unsent && self.last_sent.elapsed() >= UPDATE_INTERVAL {
                self.send_update();
            }
        }
        self.command("quit");
        while !matches!(inbox.recv_timeout(QUIT_TIMEOUT), Ok(Event::Closed) | Err(_)) {}
    }

    fn handle(&mut self, event: Event) {
        match event {
            Event::Search(search) => {
                self.next = Some(search);
                self.advance();
            }
            Event::Stop => {
                self.next = None;
                self.interrupt();
            }
            Event::Output(Message::BestMove(best)) => {
                if self.unsent {
                    self.send_update();
                }
                let finished = self.current.take();
                if let Some(Search { fen, .. }) = finished
                    && !self.stopping
                {
                    (self.on_update)(Update::BestMove { fen, best });
                }
                self.stopping = false;
                self.advance();
            }
            Event::Output(Message::Info(line)) if self.current.is_some() && !self.stopping => {
                self.lines.retain(|old| old.rank != line.rank);
                self.lines.push(line);
                self.lines.sort_by_key(|line| line.rank);
                self.unsent = true;
            }
            _ => {}
        }
    }

    fn advance(&mut self) {
        if self.current.is_some() {
            self.interrupt();
        } else if let Some(search) = self.next.take() {
            self.lines.clear();
            self.command(&search.command());
            self.current = Some(search);
        }
    }

    fn interrupt(&mut self) {
        if self.current.is_some() && !self.stopping {
            self.stopping = true;
            self.unsent = false;
            self.command("stop");
        }
    }

    /// A failed write means the engine died, which `Event::Closed` reports.
    fn command(&mut self, text: &str) {
        let _ = writeln!(self.stdin, "{text}").and_then(|()| self.stdin.flush());
    }

    fn send_update(&mut self) {
        self.unsent = false;
        self.last_sent = Instant::now();
        if let Some(search) = &self.current {
            let (fen, lines) = (search.fen.clone(), self.lines.clone());
            (self.on_update)(Update::Analysis { fen, lines });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Limit, Score};

    fn session() -> Session<Vec<u8>, impl FnMut(Update)> {
        Session::new(Vec::new(), |_| {})
    }

    fn sent<F>(session: &Session<Vec<u8>, F>) -> String {
        String::from_utf8(session.stdin.clone()).unwrap()
    }

    fn search(fen: &str) -> Event {
        Event::Search(Search { fen: fen.into(), limit: Limit::Never })
    }

    fn info(rank: usize) -> Event {
        let score = Score::Centipawns(0);
        Event::Output(Message::Info(Line {
            rank,
            depth: 1,
            score,
            chances: None,
            nps: 0,
            moves: vec![],
        }))
    }

    #[test]
    fn waits_for_the_old_search_before_starting_the_next() {
        let mut session = session();
        session.handle(search("A"));
        session.handle(search("B"));
        session.handle(search("C"));
        assert_eq!(sent(&session), "position fen A\ngo infinite\nstop\n");

        session.handle(Event::Output(Message::BestMove(None)));
        assert!(sent(&session).ends_with("stop\nposition fen C\ngo infinite\n"));
    }

    #[test]
    fn drops_late_lines_from_a_stopped_search() {
        let mut session = session();
        session.handle(search("A"));
        session.handle(search("B"));
        session.handle(info(1));
        assert!(!session.unsent);
    }

    #[test]
    fn keeps_one_line_per_rank_in_order() {
        let mut session = session();
        session.handle(search("A"));
        for rank in [2, 1, 2] {
            session.handle(info(rank));
        }
        let ranks: Vec<_> = session.lines.iter().map(|line| line.rank).collect();
        assert_eq!(ranks, [1, 2]);
    }

    #[test]
    fn reports_the_best_move_only_when_not_interrupted() {
        let found = std::cell::RefCell::new(Vec::new());
        let mut session = Session::new(Vec::new(), |update| {
            if let Update::BestMove { best, .. } = update {
                found.borrow_mut().push(best);
            }
        });
        let answer = |text: &str| Event::Output(Message::BestMove(Some(text.into())));
        session.handle(search("A"));
        session.handle(search("B"));
        session.handle(answer("a1a2"));
        session.handle(answer("b1b2"));
        assert_eq!(*found.borrow(), [Some("b1b2".to_owned())]);
    }

    #[test]
    fn stop_cancels_the_waiting_search() {
        let mut session = session();
        session.handle(search("A"));
        session.handle(search("B"));
        session.handle(Event::Stop);
        session.handle(Event::Output(Message::BestMove(None)));
        assert!(!sent(&session).contains("position fen B"));
    }
}
