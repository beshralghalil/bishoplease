use std::{
    collections::HashSet,
    io, iter,
    net::{
        IpAddr, Ipv4Addr, Shutdown, SocketAddr, TcpListener, TcpStream, ToSocketAddrs, UdpSocket,
    },
    sync::{
        Arc, Weak,
        atomic::{AtomicBool, Ordering},
    },
    thread::{self, JoinHandle},
    time::{Duration, Instant},
};

use if_addrs::IfAddr;
use serde::{Deserialize, Serialize};

use crate::{Code, Error, Line, sign};

/// The usual one. Phones always ask here for computers, whatever port those use.
pub const PORT: u16 = 17877;
/// For a game, so a computer can wait for a player and for phones.
pub const GAME_PORT: u16 = 17878;
const QUESTION: &[u8] = b"bishoplease?";
/// The port follows, in two bytes.
const ANSWER: &[u8] = b"bishoplease!";
const CONNECT: Duration = Duration::from_secs(3);
/// How long computers have to answer.
const SEARCH: Duration = Duration::from_secs(1);
/// How often the listener looks for somebody.
const PAUSE: Duration = Duration::from_millis(200);
/// Lines at once. An engine keeps one open.
const LINES: usize = 32;
/// How Linux names the networks inside a computer, and Android the mobile ones. Nobody nearby is in
/// them.
const INSIDE: [&str; 7] = ["docker", "br-", "veth", "virbr", "rmnet", "ccmni", "v4-rmnet"];

/// Where to connect: the computer that a phone belongs to, or the other player.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Computer {
    pub code: Code,
    /// Or several with commas between them. Empty to look for it in the network.
    pub address: String,
}

impl Computer {
    pub fn connect(&self) -> Result<Line, Error> {
        self.connect_to(PORT, sign::computers())
    }

    /// The signs of games are read before, by `Lookout`.
    pub fn connect_to_game(&self) -> Result<Line, Error> {
        self.connect_to(GAME_PORT, iter::empty())
    }

    fn connect_to(
        &self,
        usual: u16,
        signs: impl Iterator<Item = SocketAddr>,
    ) -> Result<Line, Error> {
        let mut problem = Error::NoAnswer;
        let known = self.address.split(',').map(str::trim).filter(|address| !address.is_empty());
        let known = known.filter_map(|address| read_address(address, usual));
        let mut tried = HashSet::new();
        // The last search is for networks that stop multicast, and for computers before version 1.1.
        for address in known.chain(signs).chain(Search::new(usual)) {
            if !tried.insert(address) {
                continue;
            }
            let Ok(stream) = TcpStream::connect_timeout(&address, CONNECT) else { continue };
            match Line::open(stream, &self.code, true) {
                Ok(line) => return Ok(line),
                Err(error) => problem = error,
            }
        }
        Err(problem)
    }
}

fn read_address(text: &str, usual: u16) -> Option<SocketAddr> {
    let with_port = text.to_socket_addrs().ok().and_then(|mut found| found.next());
    with_port.or_else(|| (text, usual).to_socket_addrs().ok()?.next())
}

/// Asks the whole network, but only once somebody wants to know.
struct Search {
    port: u16,
    asked: Option<(UdpSocket, Instant)>,
}

impl Search {
    fn new(port: u16) -> Self {
        Self { port, asked: None }
    }

    fn next_answer(&mut self) -> io::Result<SocketAddr> {
        if self.asked.is_none() {
            let socket = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, 0))?;
            socket.set_broadcast(true)?;
            // The general one leaves only through the usual way out, which may be a VPN.
            for everyone in broadcasts().chain([Ipv4Addr::BROADCAST]) {
                let _ = socket.send_to(QUESTION, (everyone, self.port));
            }
            self.asked = Some((socket, Instant::now() + SEARCH));
        }
        let Some((socket, end)) = &self.asked else { return Err(io::ErrorKind::NotFound.into()) };
        loop {
            let left = end.saturating_duration_since(Instant::now());
            // Zero would mean forever.
            socket.set_read_timeout(Some(left.max(Duration::from_millis(1))))?;
            let mut answer = [0; ANSWER.len() + 2];
            let (length, from) = socket.recv_from(&mut answer)?;
            let Some(port) = answer[..length].strip_prefix(ANSWER) else { continue };
            // Before version 0.3, computers did not say it and had only this one.
            let port = port.try_into().map_or(self.port, u16::from_be_bytes);
            return Ok(SocketAddr::new(from.ip(), port));
        }
    }
}

impl Iterator for Search {
    type Item = SocketAddr;

    fn next(&mut self) -> Option<SocketAddr> {
        self.next_answer().ok()
    }
}

/// Waits for phones that know the code. Dropping it stops that and cuts the open lines.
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
        Self::start_on(code, port, PORT, on_line)
    }

    /// Waits for another player.
    pub fn for_game(
        code: Code,
        on_line: impl Fn(Line) + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        Self::start_on(code, GAME_PORT, GAME_PORT, on_line)
    }

    /// `usual` is where others ask who is there.
    fn start_on(
        code: Code,
        port: u16,
        usual: u16,
        on_line: impl Fn(Line) + Send + Sync + 'static,
    ) -> Result<Self, Error> {
        let listener =
            TcpListener::bind((Ipv4Addr::UNSPECIFIED, port)).map_err(|_| Error::Port(port))?;
        listener.set_nonblocking(true)?;
        // Without it, a phone still connects with the address.
        let questions = UdpSocket::bind((Ipv4Addr::UNSPECIFIED, usual)).ok();
        if let Some(questions) = &questions {
            questions.set_nonblocking(true)?;
        }
        let answer = [ANSWER, &port.to_be_bytes()].concat();
        let is_over = Arc::new(AtomicBool::new(false));
        let (stop, on_line) = (Arc::clone(&is_over), Arc::new(on_line));
        let thread = thread::spawn(move || {
            let mut open: Vec<Weak<TcpStream>> = Vec::new();
            while !stop.load(Ordering::Relaxed) {
                let mut question = [0; QUESTION.len()];
                while let Some(questions) = &questions
                    && let Ok((length, from)) = questions.recv_from(&mut question)
                {
                    if &question[..length] == QUESTION {
                        let _ = questions.send_to(&answer, from);
                    }
                }
                while let Ok((stream, _)) = listener.accept() {
                    open.retain(|line| line.strong_count() > 0);
                    if open.len() >= LINES {
                        continue;
                    }
                    let Ok(twin) = stream.try_clone().map(Arc::new) else { continue };
                    open.push(Arc::downgrade(&twin));
                    let (code, on_line) = (code.clone(), Arc::clone(&on_line));
                    thread::spawn(move || {
                        // Lives as long as the line, so it can be cut.
                        let _twin = twin;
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
            for line in open.iter().filter_map(Weak::upgrade) {
                let _ = line.shutdown(Shutdown::Both);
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

pub(crate) fn is_inside(network: &str) -> bool {
    INSIDE.iter().any(|name| network.starts_with(name))
}

/// Reaches everybody in each network of this device.
fn broadcasts() -> impl Iterator<Item = Ipv4Addr> {
    let networks = if_addrs::get_if_addrs().unwrap_or_default().into_iter();
    networks.filter_map(|network| match network.addr {
        IfAddr::V4(at) => at.broadcast,
        IfAddr::V6(_) => None,
    })
}

/// Where phones find this computer: cable, Wi-Fi, VPN. The likely one is first.
pub fn own_addresses() -> Vec<Ipv4Addr> {
    let networks = if_addrs::get_if_addrs().unwrap_or_default().into_iter();
    let found = networks.filter_map(|network| match network.addr {
        IfAddr::V4(at) if !is_inside(&network.name) => Some((at.ip, at.prefixlen)),
        _ => None,
    });
    likely_first(found.collect(), way_out())
}

/// Each address comes with the length of its network. A VPN is often the way out, but its network
/// has room for one computer or is not of the private kind that homes have.
fn likely_first(mut found: Vec<(Ipv4Addr, u8)>, way_out: Option<IpAddr>) -> Vec<Ipv4Addr> {
    found.retain(|(ip, _)| !ip.is_loopback() && !ip.is_link_local());
    found.sort_by_key(|&(ip, length)| {
        (!ip.is_private() || length > 30, Some(IpAddr::V4(ip)) != way_out, ip)
    });
    let mut found: Vec<_> = found.into_iter().map(|(ip, _)| ip).collect();
    found.dedup();
    found
}

/// The address that this computer uses for the internet.
fn way_out() -> Option<IpAddr> {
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
        let (input, mut output) = line.split(None).unwrap();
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
        // The first one does not exist.
        let address = format!("nobody.invalid, 127.0.0.1:{port}");
        let mut line = Computer { code, address }.connect().unwrap();
        // Longer than one piece.
        let message = "Bishop, please\n".repeat(20_000);
        line.send(&message).unwrap();
        assert_eq!(line.receive::<String>().unwrap(), message);
        let (mut input, mut output) = line.split(None).unwrap();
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
    #[ignore = "needs a network, and nobody else who waits for a player"]
    fn finds_a_game_without_an_address() {
        let code = Code::short().unwrap();
        let _listener = Listener::for_game(code.clone(), echo).unwrap();
        let mut line = Computer { code, address: String::new() }.connect_to_game().unwrap();
        line.send(&"Bishop").unwrap();
        assert_eq!(line.receive::<String>().unwrap(), "Bishop");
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
    fn puts_the_home_network_before_a_vpn() {
        let (vpn, home) = (Ipv4Addr::new(10, 2, 0, 2), Ipv4Addr::new(192, 168, 1, 20));
        let (cable, shared) = (Ipv4Addr::new(192, 168, 1, 7), Ipv4Addr::new(100, 85, 0, 1));
        let found =
            vec![(Ipv4Addr::LOCALHOST, 8), (vpn, 32), (shared, 24), (cable, 24), (home, 24)];
        assert_eq!(likely_first(found.clone(), Some(vpn.into())), [cable, home, vpn, shared]);
        assert_eq!(likely_first(found, Some(home.into())), [home, cable, vpn, shared]);
    }

    #[test]
    fn cuts_open_lines_when_it_stops() {
        let (code, port) = (Code::random().unwrap(), free_port());
        let listener = Listener::start(code.clone(), port, echo).unwrap();
        let mut line = Computer { code, address: format!("127.0.0.1:{port}") }.connect().unwrap();
        line.send(&"Bishop").unwrap();
        assert_eq!(line.receive::<String>().unwrap(), "Bishop");
        drop(listener);
        assert!(line.receive::<String>().is_err());
    }

    #[test]
    fn names_a_port_that_is_taken() {
        let taken = TcpListener::bind((Ipv4Addr::UNSPECIFIED, 0)).unwrap();
        let port = taken.local_addr().unwrap().port();
        let listener = Listener::start(Code::random().unwrap(), port, |_| ());
        assert!(matches!(listener, Err(Error::Port(found)) if found == port));
    }

    #[test]
    fn frees_the_port_when_it_stops() {
        let port = free_port();
        for _ in 0..2 {
            drop(Listener::start(Code::random().unwrap(), port, |_| ()).unwrap());
        }
    }
}
