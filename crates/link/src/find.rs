use std::{
    collections::HashSet,
    io,
    net::{IpAddr, Ipv4Addr, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket},
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use serde::{Deserialize, Serialize};

use crate::{Code, Error, Line};

pub const PORT: u16 = 17877;
const QUESTION: &[u8] = b"bishoplease?";
const ANSWER: &[u8] = b"bishoplease!";
const CONNECT: Duration = Duration::from_secs(3);
/// How long computers have to answer.
const SEARCH: Duration = Duration::from_secs(1);
/// How often the listener looks for somebody.
const PAUSE: Duration = Duration::from_millis(200);
/// Lines at once. An engine keeps one open.
const LINES: usize = 32;

/// The computer that a phone belongs to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computer {
    pub code: Code,
    /// Empty to look for it in the network.
    pub address: String,
}

impl Computer {
    pub fn connect(&self) -> Result<Line, Error> {
        let known = Some(self.address.trim()).filter(|address| !address.is_empty());
        let mut problem = Error::NoAnswer;
        for address in known.and_then(read_address).into_iter().chain(Search::default()) {
            let Ok(stream) = TcpStream::connect_timeout(&address, CONNECT) else { continue };
            match Line::open(stream, &self.code, true) {
                Ok(line) => return Ok(line),
                Err(error) => problem = error,
            }
        }
        Err(problem)
    }
}

fn read_address(text: &str) -> Option<SocketAddr> {
    let with_port = text.to_socket_addrs().ok().and_then(|mut found| found.next());
    with_port.or_else(|| (text, PORT).to_socket_addrs().ok()?.next())
}

/// Asks the whole network, but only once somebody wants to know.
#[derive(Default)]
struct Search {
    asked: Option<(UdpSocket, Instant)>,
    found: HashSet<SocketAddr>,
}

impl Search {
    fn next_answer(&mut self) -> io::Result<SocketAddr> {
        if self.asked.is_none() {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
            socket.set_broadcast(true)?;
            socket.send_to(QUESTION, (Ipv4Addr::BROADCAST, PORT))?;
            self.asked = Some((socket, Instant::now() + SEARCH));
        }
        let Some((socket, end)) = &self.asked else { return Err(io::ErrorKind::NotFound.into()) };
        loop {
            let left = end.saturating_duration_since(Instant::now());
            // Zero would mean forever.
            socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            let mut answer = [0; ANSWER.len()];
            let (length, from) = socket.recv_from(&mut answer)?;
            if &answer[..length] == ANSWER && self.found.insert(from) {
                return Ok(from);
            }
        }
    }
}

impl Iterator for Search {
    type Item = SocketAddr;

    fn next(&mut self) -> Option<SocketAddr> {
        self.next_answer().ok()
    }
}

/// Waits for phones that know the code. Dropping it stops that, but not the open lines.
pub struct Listener {
    is_over: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Listener {
    /// `on_line` runs on a thread of its own for each line.
    pub fn start(
        code: Code,
        port: u16,
        on_line: impl Fn(Line) + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let listener = TcpListener::bind((Ipv4Addr::UNSPECIFIED, port))?;
        listener.set_nonblocking(true)?;
        let questions = UdpSocket::bind(listener.local_addr()?)?;
        questions.set_nonblocking(true)?;
        let is_over = Arc::new(AtomicBool::new(false));
        let (stop, on_line) = (Arc::clone(&is_over), Arc::new(on_line));
        let thread = thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let mut question = [0; QUESTION.len()];
                while let Ok((length, from)) = questions.recv_from(&mut question) {
                    if &question[..length] == QUESTION {
                        let _ = questions.send_to(ANSWER, from);
                    }
                }
                while let Ok((stream, _)) = listener.accept() {
                    if Arc::strong_count(&on_line) > LINES {
                        continue;
                    }
                    let (code, on_line) = (code.clone(), Arc::clone(&on_line));
                    thread::spawn(move || {
                        // Some systems hand the setting of the listener down.
                        if stream.set_nonblocking(false).is_ok()
                            && let Ok(line) = Line::open(stream, &code, false)
                        {
                            on_line(line);
                        }
                    });
                }
                thread::sleep(PAUSE);
            }
        });
        Ok(Self { is_over, thread: Some(thread) })
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        self.is_over.store(true, Ordering::Relaxed);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// The address of this computer in its network, to type on the phone.
pub fn own_address() -> Option<IpAddr> {
    let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0)).ok()?;
    // Sends nothing. It only picks the way out. This address is reserved for examples.
    socket.connect(("192.0.2.1", PORT)).ok()?;
    socket.local_addr().ok().map(|address| address.ip())
}

#[cfg(test)]
mod tests {
    use std::io::{BufRead, Write};

    use super::*;

    /// Answers every message with itself, then every line of text too.
    fn echo(mut line: Line) {
        let message: String = line.receive().unwrap();
        line.send(&message).unwrap();
        let (input, mut output) = line.split().unwrap();
        for text in input.lines().map_while(Result::ok) {
            writeln!(output, "{text}").unwrap();
        }
    }

    fn free_port() -> u16 {
        TcpListener::bind(("127.0.0.1", 0)).unwrap().local_addr().unwrap().port()
    }

    #[test]
    fn carries_messages_and_text() {
        let (code, port) = (Code::random().unwrap(), free_port());
        let _listener = Listener::start(code.clone(), port, echo).unwrap();
        let mut line = Computer { code, address: format!("127.0.0.1:{port}") }.connect().unwrap();
        // Longer than one piece.
        let message = "Bishop, please\n".repeat(20_000);
        line.send(&message).unwrap();
        assert_eq!(line.receive::<String>().unwrap(), message);
        let (mut input, mut output) = line.split().unwrap();
        for word in ["uci", "isready"] {
            writeln!(output, "{word}").unwrap();
            let mut answer = String::new();
            input.read_line(&mut answer).unwrap();
            assert_eq!(answer.trim(), word);
        }
        drop(output);
        assert_eq!(input.read_line(&mut String::new()).unwrap(), 0);
    }

    #[test]
    fn refuses_another_code() {
        let port = free_port();
        let _listener =
            Listener::start(Code::random().unwrap(), port, |_| panic!("let in")).unwrap();
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        let line = Line::open(stream, &Code::random().unwrap(), true);
        assert!(matches!(line, Err(Error::WrongCode)));
    }

    #[test]
    fn frees_the_port_when_it_stops() {
        let port = free_port();
        for _ in 0..2 {
            drop(Listener::start(Code::random().unwrap(), port, |_| ()).unwrap());
        }
    }
}
