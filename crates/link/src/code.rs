use serde::{Deserialize, Serialize};

use crate::Error;

/// Without letters that look like digits. 32 signs, so each one is worth 5 bits.
const SIGNS: &[u8; 32] = b"ABCDEFGHJKLMNPQRSTUVWXYZ23456789";
/// 80 bits: too many to try them all, also for somebody who recorded a connection.
const LENGTH: usize = 16;
/// Easy to type, but 30 bits are only enough for one game.
const SHORT: usize = 6;

/// What both devices know, and nobody else.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct Code(Vec<u8>);

impl Code {
    pub fn random() -> Result<Self, Error> {
        Self::of_length(LENGTH)
    }

    /// For one game. Never for anything that lasts.
    pub fn short() -> Result<Self, Error> {
        Self::of_length(SHORT)
    }

    fn of_length(length: usize) -> Result<Self, Error> {
        let mut bytes = vec![0; length];
        getrandom::fill(&mut bytes).map_err(std::io::Error::from)?;
        Ok(Self(bytes.iter().map(|byte| SIGNS[usize::from(byte % 32)]).collect()))
    }

    /// Spaces, dashes and small letters are fine.
    pub fn read(text: &str) -> Result<Self, Error> {
        Self::read_signs(text, LENGTH).ok_or(Error::Code)
    }

    pub fn read_short(text: &str) -> Result<Self, Error> {
        Self::read_signs(text, SHORT).ok_or(Error::ShortCode)
    }

    fn read_signs(text: &str, length: usize) -> Option<Self> {
        let signs = text.bytes().filter(|byte| !matches!(byte, b' ' | b'-'));
        let signs: Vec<_> = signs.map(|byte| byte.to_ascii_uppercase()).collect();
        let is_known = signs.iter().all(|sign| SIGNS.contains(sign));
        (is_known && signs.len() == length).then_some(Self(signs))
    }

    pub(crate) fn key(&self) -> [u8; 32] {
        let mut key = [0; 32];
        key[..self.0.len()].copy_from_slice(&self.0);
        key
    }
}

/// Keeps the code out of logs.
impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Code")
    }
}

/// In small groups, as people read it.
impl From<Code> for String {
    fn from(code: Code) -> Self {
        let size = if code.0.len() == SHORT { 3 } else { 4 };
        let groups = code.0.chunks(size).map(|group| String::from_utf8_lossy(group).into_owned());
        groups.collect::<Vec<_>>().join("-")
    }
}

impl TryFrom<String> for Code {
    type Error = Error;

    fn try_from(text: String) -> Result<Self, Error> {
        Self::read(&text)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_people_type() {
        let code = Code::random().unwrap();
        let shown = String::from(code.clone());
        assert_eq!(shown.len(), 19);
        assert_eq!(Code::read(&shown.to_lowercase().replace('-', " ")).unwrap(), code);
        assert_ne!(Code::random().unwrap(), code);
        for wrong in ["", "ABCD", "ABCD-ABCD-ABCD-ABC1", "ABCD-ABCD-ABCD-ABCDE"] {
            assert!(Code::read(wrong).is_err(), "{wrong}");
        }
    }

    #[test]
    fn short_codes_are_only_for_games() {
        let code = Code::short().unwrap();
        let shown = String::from(code.clone());
        assert_eq!(shown.len(), 7);
        assert_eq!(Code::read_short(&shown.to_lowercase()).unwrap(), code);
        assert!(Code::read(&shown).is_err());
        assert!(Code::read_short(&String::from(Code::random().unwrap())).is_err());
    }
}
