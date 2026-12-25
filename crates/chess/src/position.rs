use std::collections::BTreeMap;

use serde::Serialize;
use shakmaty::{CastlingMode, Chess, EnPassantMode, Move, Position as _, fen::Fen, san::SanPlus};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("this position is not valid")]
    InvalidPosition,
    #[error("this move is not legal")]
    IllegalMove,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Position(Chess);

/// What a board needs to draw a position and offer its moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PositionView {
    pub fen: String,
    pub turn: &'static str,
    pub check: bool,
    pub destinations: BTreeMap<String, Vec<String>>,
}

/// A move and the position it leads to.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Played {
    pub san: String,
    pub uci: String,
    pub fen: String,
}

impl Position {
    pub fn from_fen(fen: &str) -> Result<Self, Error> {
        let fen: Fen = fen.parse().map_err(|_| Error::InvalidPosition)?;
        let position = fen.into_position(CastlingMode::Standard);
        position.map(Self).map_err(|_| Error::InvalidPosition)
    }

    pub fn fen(&self) -> String {
        Fen::from_position(&self.0, EnPassantMode::Legal).to_string()
    }

    pub fn view(&self) -> PositionView {
        let mut destinations = BTreeMap::<String, Vec<String>>::new();
        for legal in self.0.legal_moves() {
            let uci = uci(legal);
            let targets = destinations.entry(uci[..2].to_owned()).or_default();
            let target = uci[2..4].to_owned();
            // The four promotions share one target square.
            if !targets.contains(&target) {
                targets.push(target);
            }
        }
        PositionView {
            fen: self.fen(),
            turn: self.0.turn().fold_wb("white", "black"),
            check: self.0.is_check(),
            destinations,
        }
    }

    /// Plays a move given by its squares. Pawns promote to a queen.
    pub fn play(&self, from: &str, to: &str) -> Result<Played, Error> {
        let (plain, queen) = (format!("{from}{to}"), format!("{from}{to}q"));
        let legal = self.0.legal_moves().into_iter().find(|&legal| {
            let uci = uci(legal);
            uci == plain || uci == queen
        });
        Ok(self.apply(legal.ok_or(Error::IllegalMove)?).0)
    }

    pub(crate) fn replies(&self) -> Vec<(Played, Self)> {
        self.0.legal_moves().into_iter().map(|legal| self.apply(legal)).collect()
    }

    fn apply(&self, legal: Move) -> (Played, Self) {
        let mut next = self.0.clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut next, legal).to_string();
        let next = Self(next);
        (Played { san, uci: uci(legal), fen: next.fen() }, next)
    }
}

fn uci(legal: Move) -> String {
    legal.to_uci(CastlingMode::Standard).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn start_has_twenty_moves() {
        let view = Position::default().view();
        assert_eq!(view.destinations.values().map(Vec::len).sum::<usize>(), 20);
    }

    #[test]
    fn castling_is_offered_as_a_king_move() {
        let position = Position::from_fen("4k3/8/8/8/8/8/8/4K2R w K - 0 1").unwrap();
        assert!(position.view().destinations["e1"].contains(&"g1".to_owned()));
        assert_eq!(position.play("e1", "g1").unwrap().san, "O-O");
    }

    #[test]
    fn pawns_promote_to_a_queen() {
        let position = Position::from_fen("8/P6k/8/8/8/8/8/K7 w - - 0 1").unwrap();
        assert_eq!(position.view().destinations["a7"], ["a8"]);
        assert_eq!(position.play("a7", "a8").unwrap().san, "a8=Q");
    }

    #[test]
    fn bad_input_is_an_error() {
        let start = Position::default();
        assert_eq!(start.play("e2", "e5"), Err(Error::IllegalMove));
        assert_eq!(start.play("", ""), Err(Error::IllegalMove));
        assert_eq!(Position::from_fen("8/8\nquit"), Err(Error::InvalidPosition));
    }
}
