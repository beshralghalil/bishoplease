use std::{
    io::{self, BufRead, BufReader, Read, Write},
    net::{Shutdown, TcpStream},
    sync::Arc,
    time::Duration,
};

use serde::{Serialize, de::DeserializeOwned};
use snow::StatelessTransportState;
use socket2::{SockRef, TcpKeepalive};

use crate::{Code, Error};

const NOISE: &str = "Noise_NNpsk0_25519_ChaChaPoly_SHA256";
/// Of one encrypted piece, as Noise wants it.
const PIECE: usize = 65_535;
const TAG: usize = 16;
/// Of one message. Protects the memory.
const LONGEST: u64 = 256 << 20;
const HANDSHAKE: Duration = Duration::from_secs(5);
/// The other side may have much to write down before it answers.
const PATIENCE: Duration = Duration::from_secs(60);

/// An encrypted connection. Carries JSON messages, or plain text once it is split.
pub struct Line {
    input: BufReader<Input>,
    output: Output,
}

pub struct Input {
    stream: TcpStream,
    noise: Arc<StatelessTransportState>,
    nonce: u64,
    piece: Vec<u8>,
    at: usize,
}

/// Hangs up when it is dropped.
pub struct Output {
    stream: TcpStream,
    noise: Arc<StatelessTransportState>,
    nonce: u64,
}

impl Line {
    /// `is_caller` for the side that connected.
    pub(crate) fn open(mut stream: TcpStream, code: &Code, is_caller: bool) -> Result<Self, Error> {
        stream.set_nodelay(true)?;
        stream.set_read_timeout(Some(HANDSHAKE))?;
        stream.set_write_timeout(Some(HANDSHAKE))?;
        // Notices when the other device is gone, also while nobody says anything.
        let probe = TcpKeepalive::new().with_time(Duration::from_secs(30));
        SockRef::from(&stream).set_tcp_keepalive(&probe)?;

        let key = code.key();
        let builder = snow::Builder::new(NOISE.parse()?).psk(0, &key)?;
        let mut noise =
            if is_caller { builder.build_initiator()? } else { builder.build_responder()? };
        let mut buffer = vec![0; PIECE];
        for is_ours in [is_caller, !is_caller] {
            if is_ours {
                let length = noise.write_message(&[], &mut buffer)?;
                write_piece(&mut stream, &buffer[..length])?;
            } else {
                // Who does not know the code hangs up.
                let piece = read_piece(&mut stream).ok().flatten().ok_or(Error::WrongCode)?;
                noise.read_message(&piece, &mut buffer).map_err(|_| Error::WrongCode)?;
            }
        }
        stream.set_read_timeout(Some(PATIENCE))?;
        stream.set_write_timeout(Some(PATIENCE))?;

        let noise = Arc::new(noise.into_stateless_transport_mode()?);
        let input = Input {
            stream: stream.try_clone()?,
            noise: Arc::clone(&noise),
            nonce: 0,
            piece: Vec::new(),
            at: 0,
        };
        Ok(Self { input: BufReader::new(input), output: Output { stream, noise, nonce: 0 } })
    }

    pub fn send(&mut self, message: &impl Serialize) -> Result<(), Error> {
        let mut text = serde_json::to_vec(message)?;
        text.push(b'\n');
        Ok(self.output.write_all(&text)?)
    }

    pub fn receive<T: DeserializeOwned>(&mut self) -> Result<T, Error> {
        let mut text = Vec::new();
        (&mut self.input).take(LONGEST).read_until(b'\n', &mut text)?;
        if text.last() != Some(&b'\n') {
            return Err(io::Error::from(io::ErrorKind::UnexpectedEof).into());
        }
        Ok(serde_json::from_slice(&text)?)
    }

    /// For text in both directions at once. Gives up after silence of this length, if there is one.
    pub fn split(self, patience: Option<Duration>) -> Result<(BufReader<Input>, Output), Error> {
        self.output.stream.set_read_timeout(patience)?;
        Ok((self.input, self.output))
    }
}

impl Read for Input {
    fn read(&mut self, target: &mut [u8]) -> io::Result<usize> {
        while self.at == self.piece.len() {
            let Some(secret) = read_piece(&mut self.stream)? else { return Ok(0) };
            self.piece.resize(secret.len(), 0);
            let length = self.noise.read_message(self.nonce, &secret, &mut self.piece);
            self.piece.truncate(length.map_err(io::Error::other)?);
            self.nonce += 1;
            self.at = 0;
        }
        let length = (&self.piece[self.at..]).read(target)?;
        self.at += length;
        Ok(length)
    }
}

impl Write for Output {
    fn write(&mut self, text: &[u8]) -> io::Result<usize> {
        let text = &text[..text.len().min(PIECE - TAG)];
        let mut secret = vec![0; text.len() + TAG];
        let length = self.noise.write_message(self.nonce, text, &mut secret);
        write_piece(&mut self.stream, &secret[..length.map_err(io::Error::other)?])?;
        self.nonce += 1;
        Ok(text.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl Drop for Output {
    fn drop(&mut self) {
        let _ = self.stream.shutdown(Shutdown::Both);
    }
}

fn write_piece(stream: &mut TcpStream, piece: &[u8]) -> io::Result<()> {
    let length = u16::try_from(piece.len()).map_err(io::Error::other)?;
    stream.write_all(&[&length.to_be_bytes(), piece].concat())
}

/// `None` when the other side hung up.
fn read_piece(stream: &mut TcpStream) -> io::Result<Option<Vec<u8>>> {
    let mut length = [0; 2];
    match stream.read_exact(&mut length) {
        Err(error) if error.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
        result => result?,
    }
    let mut piece = vec![0; usize::from(u16::from_be_bytes(length))];
    stream.read_exact(&mut piece)?;
    Ok(Some(piece))
}
