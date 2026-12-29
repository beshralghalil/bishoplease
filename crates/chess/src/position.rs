use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use shakmaty::{
    CastlingMode, Chess, EnPassantMode, KnownOutcome, Move, Position as _, PositionErrorKinds,
    fen::Fen, san::SanPlus, uci::UciMove, zobrist::Zobrist64,
};

use crate::{openings::opening, sacrifice::is_sacrifice};

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    #[error("This position is not valid.")]
    InvalidPosition,
    #[error("Put at least one piece on the board.")]
    NoPieces,
    #[error("{0}")]
    Impossible(&'static str),
    #[error("“{0}” is not a legal move here.")]
    IllegalMove(String),
    #[error("This move no longer exists.")]
    NoSuchMove,
    #[error("No game found in this text.")]
    NoGame,
    #[error("Only standard chess is supported, not {0}.")]
    Variant(String),
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Position(pub(crate) Chess);

/// What a board needs to draw a position and offer its moves.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PositionView {
    pub fen: String,
    pub turn: &'static str,
    pub check: bool,
    pub destinations: BTreeMap<String, Vec<String>>,
}

/// A move and the position it leads to.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Played {
    pub san: String,
    pub uci: String,
    pub fen: String,
    /// Gives up a piece without having to.
    pub sacrifice: bool,
    /// The name of the opening. Empty on the way to one, and `None` outside of them.
    pub opening: Option<&'static str>,
}

/// From White's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Score {
    Centipawns(i32),
    Mate(i32),
}

/// What an engine said about a position.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Eval {
    pub score: Score,
    pub depth: u32,
    /// How it expects the game to go on, as UCI and as people write it.
    pub moves: Vec<String>,
    pub san: Vec<String>,
    /// The score of the second-best move, if there is one and the engine looked.
    pub second: Option<Score>,
}

impl Eval {
    /// Long enough to show why a move fails.
    const LINE_LENGTH: usize = 10;

    /// Drops the moves from the first one that is not legal.
    pub fn new(position: &Position, score: Score, depth: u32, mut moves: Vec<String>) -> Self {
        moves.truncate(Self::LINE_LENGTH);
        let san = position.to_san(&moves);
        moves.truncate(san.len());
        Self { score, depth, moves, san, second: None }
    }
}

impl Position {
    pub fn from_fen(fen: &str) -> Result<Self, Error> {
        let fen: Fen = fen.trim().parse().map_err(|_| Error::InvalidPosition)?;
        let position = fen.into_position(CastlingMode::Standard);
        position.map(Self).map_err(|error| Error::Impossible(why_impossible(error.kinds())))
    }

    pub fn fen(&self) -> String {
        Fen::from_position(&self.0, EnPassantMode::Legal).to_string()
    }

    /// The same number for the same position, however it was reached.
    pub fn key(&self) -> i64 {
        let Zobrist64(hash) = self.0.zobrist_hash(EnPassantMode::Legal);
        hash.cast_signed()
    }

    pub fn is_white_to_move(&self) -> bool {
        self.0.turn().is_white()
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

    /// Plays UCI, such as `e7e8n`. Pawns promote to a queen if nothing else is given.
    pub fn play_uci(&self, text: &str) -> Result<Played, Error> {
        let illegal = || Error::IllegalMove(text.to_owned());
        let queen = format!("{text}q");
        let legal = [text, &queen].into_iter().find_map(|text| {
            let parsed: UciMove = text.parse().ok()?;
            parsed.to_move(&self.0).ok()
        });
        Ok(self.apply(legal.ok_or_else(illegal)?).0)
    }

    /// Plays what a person types: `Nf3`, `nf3`, `0-0`, `e2e4`.
    pub fn play_text(&self, text: &str) -> Result<Played, Error> {
        let text = text.trim();
        let castling = text.replace(['0', 'o'], "O");
        let mut capital = text.to_owned();
        if let Some(first) = capital.get_mut(..1) {
            first.make_ascii_uppercase();
        }
        // As typed first: `bxc3` is a pawn move, `Bxc3` a bishop move.
        self.play_san(text)
            .or_else(|| self.play_san(&castling))
            // Before the capital: `b8c6` is a move by square, not bishop 8 to c6.
            .or_else(|| self.play_uci(&text.to_ascii_lowercase()).ok())
            .or_else(|| self.play_san(&capital))
            .ok_or_else(|| Error::IllegalMove(text.to_owned()))
    }

    fn play_san(&self, text: &str) -> Option<Played> {
        let san: SanPlus = text.parse().ok()?;
        Some(self.apply(san.san.to_move(&self.0).ok()?).0)
    }

    /// The moves in notation people read. Stops at the first one that is not legal.
    pub fn to_san(&self, moves: &[String]) -> Vec<String> {
        let mut position = self.0.clone();
        let mut line = Vec::with_capacity(moves.len());
        for text in moves {
            let parsed = text.parse::<UciMove>().ok().and_then(|uci| uci.to_move(&position).ok());
            let Some(legal) = parsed else { break };
            line.push(SanPlus::from_move_and_play_unchecked(&mut position, legal).to_string());
        }
        line
    }

    /// The same position with the other side to move. `None` while in check.
    pub fn pass(&self) -> Option<Self> {
        if self.0.is_check() {
            return None;
        }
        self.0.clone().swap_turn().ok().map(Self)
    }

    /// Why the game is over, from the rules that need only this position.
    pub fn ending(&self) -> Option<&'static str> {
        match self.0.outcome().known() {
            Some(KnownOutcome::Decisive { winner }) => {
                Some(winner.fold_wb("whiteMates", "blackMates"))
            }
            Some(KnownOutcome::Draw) if self.0.is_stalemate() => Some("stalemate"),
            Some(KnownOutcome::Draw) => Some("insufficientMaterial"),
            None if self.0.halfmoves() >= 100 => Some("fiftyMoves"),
            None => None,
        }
    }

    /// Plays a line and says where each move leads. Stops at the first one that is not legal.
    pub fn line(&self, moves: &[String]) -> Vec<Played> {
        let mut position = self.clone();
        let mut line = Vec::with_capacity(moves.len());
        for text in moves {
            let parsed = text.parse::<UciMove>().ok().and_then(|uci| uci.to_move(&position.0).ok());
            let Some(legal) = parsed else { break };
            let (played, next) = position.apply(legal);
            line.push(played);
            position = next;
        }
        line
    }

    /// Every legal move, without what `apply` finds out about it.
    pub fn replies(&self) -> Vec<Played> {
        self.0.legal_moves().into_iter().map(|legal| self.step(legal).0).collect()
    }

    /// The position after a move people write as `san`.
    pub(crate) fn after(&self, san: &str) -> Option<Self> {
        let san: SanPlus = san.parse().ok()?;
        Some(self.step(san.san.to_move(&self.0).ok()?).1)
    }

    pub(crate) fn apply(&self, legal: Move) -> (Played, Self) {
        let (played, next) = self.step(legal);
        let (sacrifice, opening) = (is_sacrifice(&self.0, legal), opening(&next));
        (Played { sacrifice, opening, ..played }, next)
    }

    fn step(&self, legal: Move) -> (Played, Self) {
        let mut next = self.0.clone();
        let san = SanPlus::from_move_and_play_unchecked(&mut next, legal).to_string();
        let next = Self(next);
        (Played { san, uci: uci(legal), fen: next.fen(), ..Played::default() }, next)
    }
}

/// Only the first reason, so there is one thing to fix at a time.
fn why_impossible(kinds: PositionErrorKinds) -> &'static str {
    use PositionErrorKinds as Kinds;
    let reasons = [
        (Kinds::EMPTY_BOARD, "The board is empty."),
        (Kinds::MISSING_KING, "Each side needs a king."),
        (Kinds::TOO_MANY_KINGS, "Each side can have only one king."),
        (Kinds::PAWNS_ON_BACKRANK, "Pawns cannot stand on the first or the last rank."),
        (Kinds::OPPOSITE_CHECK, "The side that just moved is in check."),
        (
            Kinds::INVALID_CASTLING_RIGHTS,
            "To castle, king and rook must be on their first squares.",
        ),
        (Kinds::INVALID_EP_SQUARE, "No pawn can be taken en passant there."),
        (Kinds::TOO_MUCH_MATERIAL, "One side has more pieces than possible."),
        (Kinds::IMPOSSIBLE_CHECK, "No move can give check like this."),
    ];
    let first = reasons.into_iter().find(|&(kind, _)| kinds.contains(kind));
    first.map_or("This position is not possible.", |(_, reason)| reason)
}

fn uci(legal: Move) -> String {
    legal.to_uci(CastlingMode::Standard).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(fen: &str) -> Position {
        Position::from_fen(fen).unwrap()
    }

    #[test]
    fn start_has_twenty_moves() {
        let view = Position::default().view();
        assert_eq!(view.destinations.values().map(Vec::len).sum::<usize>(), 20);
    }

    #[test]
    fn castling_is_offered_as_a_king_move() {
        let position = at("4k3/8/8/8/8/8/8/4K2R w K - 0 1");
        assert!(position.view().destinations["e1"].contains(&"g1".to_owned()));
        assert_eq!(position.play_uci("e1g1").unwrap().san, "O-O");
    }

    #[test]
    fn pawns_promote_to_a_queen_unless_told_otherwise() {
        let position = at("8/P6k/8/8/8/8/8/K7 w - - 0 1");
        assert_eq!(position.view().destinations["a7"], ["a8"]);
        assert_eq!(position.play_uci("a7a8").unwrap().san, "a8=Q");
        assert_eq!(position.play_uci("a7a8n").unwrap().san, "a8=N");
    }

    #[test]
    fn typed_moves_are_forgiving() {
        let start = Position::default();
        for text in ["Nf3", "nf3", " Nf3 ", "g1f3", "G1F3"] {
            assert_eq!(start.play_text(text).unwrap().san, "Nf3", "{text}");
        }
        assert_eq!(at("4k3/8/8/8/8/8/8/4K2R w K - 0 1").play_text("0-0").unwrap().san, "O-O");
    }

    #[test]
    fn a_small_b_is_a_pawn_first() {
        let both = at("4k3/8/8/8/8/2n5/1P1B4/4K3 w - - 0 1");
        assert_eq!(both.play_text("bxc3").unwrap().san, "bxc3");
        assert_eq!(both.play_text("Bxc3").unwrap().san, "Bxc3");
    }

    #[test]
    fn bad_input_is_an_error() {
        let start = Position::default();
        for text in ["", "e5", "é", "hello", "e2e5"] {
            assert!(start.play_text(text).is_err(), "{text}");
        }
        assert_eq!(Position::from_fen("8/8\nquit"), Err(Error::InvalidPosition));
    }

    #[test]
    fn an_impossible_position_says_why() {
        for (fen, reason) in [
            ("8/8/8/8/8/8/8/8 w - - 0 1", "empty"),
            ("4k3/8/8/8/8/8/8/8 w - - 0 1", "needs a king"),
            ("4k3/8/8/8/8/8/8/P3K3 w - - 0 1", "Pawns"),
            ("4k3/8/8/8/8/8/8/K3R3 w - - 0 1", "in check"),
            ("4k3/8/8/8/8/8/8/4K3 w K - 0 1", "castle"),
        ] {
            let error = Position::from_fen(fen).unwrap_err().to_string();
            assert!(error.contains(reason), "{fen}: {error}");
        }
    }

    #[test]
    fn engine_lines_become_readable() {
        let moves = ["e2e4", "e7e5", "g1f3", "a1a8"].map(String::from);
        assert_eq!(Position::default().to_san(&moves), ["e4", "e5", "Nf3"]);
    }

    #[test]
    fn nobody_can_pass_in_check() {
        assert!(Position::default().pass().is_some());
        assert!(at("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1").pass().is_none());
    }

    #[test]
    fn a_move_by_square_is_never_read_as_a_bishop_move() {
        let position = Position::from_fen("bn2k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap();
        assert_eq!(position.play_text("b8c6").unwrap().san, "Nc6");
        assert_eq!(position.play_text("bc6").unwrap().san, "Bc6");
    }
}
