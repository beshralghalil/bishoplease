use serde::Deserialize;
use shakmaty::{Bitboard, Board, ByColor, ByRole, Chess, Color, Piece, Position as _, san::San};

use crate::{Error, Position};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum By {
    /// These pieces on these squares. There may be others.
    Squares,
    /// Exactly these pieces, wherever they are and whichever side has them.
    Material,
}

/// Something to find in games.
#[derive(Debug, Clone)]
pub struct Pattern {
    by: By,
    squares: Vec<(Piece, Bitboard)>,
    material: ByColor<ByRole<u8>>,
    /// Games only lose pieces, so with fewer of them there is nothing more to find.
    count: usize,
}

impl Pattern {
    /// `placement` is the first part of a FEN. It needs no kings.
    pub fn new(placement: &str, by: By) -> Result<Self, Error> {
        let mut board = Board::from_ascii_board_fen(placement.as_bytes())
            .map_err(|_| Error::InvalidPosition)?;
        if board.occupied().is_empty() {
            return Err(Error::NoPieces);
        }
        if by == By::Material {
            // Every game has them.
            board =
                board.into_iter().filter(|(_, piece)| piece.role != shakmaty::Role::King).collect();
        }
        let mut material = board.material();
        let mut count = board.occupied().count();
        if by == By::Material {
            material.white.king = 1;
            material.black.king = 1;
            count += 2;
        }
        let squares = Color::ALL
            .iter()
            .flat_map(|&color| shakmaty::Role::ALL.map(|role| Piece { color, role }))
            .map(|piece| (piece, board.by_piece(piece)))
            .filter(|(_, squares)| squares.any())
            .collect();
        Ok(Self { by, squares, material, count })
    }

    /// How many moves are played when it is there for the first time. `moves` are in SAN, with
    /// spaces between them.
    pub fn find(&self, fen: Option<&str>, moves: &str) -> Option<usize> {
        let mut position = match fen {
            Some(fen) => Position::from_fen(fen).ok()?.0,
            None => Chess::default(),
        };
        let mut found = self.is_in(position.board()).then_some(0);
        for (played, san) in moves.split_ascii_whitespace().enumerate() {
            if found.is_some() && self.by == By::Squares {
                return found;
            }
            if position.board().occupied().count() < self.count {
                return None;
            }
            let san = San::from_ascii(san.trim_end_matches(['+', '#']).as_bytes()).ok()?;
            let next = san.to_move(&position).ok()?;
            position.play_unchecked(next);
            let changes = next.is_capture() || next.is_promotion();
            if self.by == By::Squares || changes {
                // In the middle of an exchange it does not count.
                found = self.is_in(position.board()).then_some(played + 1);
            } else if found.is_some() {
                return found;
            }
        }
        found
    }

    fn is_in(&self, board: &Board) -> bool {
        match self.by {
            By::Squares => self
                .squares
                .iter()
                .all(|&(piece, squares)| (squares & !board.by_piece(piece)).is_empty()),
            By::Material => {
                let there = board.material();
                there == self.material
                    || (there.white == self.material.black && there.black == self.material.white)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TRADES: &str = "e4 d5 exd5 Qxd5 Nc3 Qxg2 Bxg2 Bh3 Bxh3 e6";

    fn find(placement: &str, by: By, moves: &str) -> Option<usize> {
        Pattern::new(placement, by).unwrap().find(None, moves)
    }

    #[test]
    fn finds_pieces_on_their_squares() {
        let knight = "8/8/8/8/8/2N5/8/8";
        assert_eq!(find(knight, By::Squares, TRADES), Some(5));
        assert_eq!(find("8/8/8/3qN3/8/8/8/8", By::Squares, TRADES), None);
        assert_eq!(find("8/8/4p3/8/8/7B/8/8", By::Squares, TRADES), Some(10));
        assert_eq!(find("8/8/8/8/8/8/PPPP4/8", By::Squares, TRADES), Some(0));
    }

    #[test]
    fn finds_material_for_either_side() {
        // Black lost a queen and a bishop for a pawn, and each side one more pawn.
        let ending = "rnb1k1nr/ppp1pppp/8/8/8/8/PPPP1P1P/R1BQKBNR";
        assert_eq!(find(ending, By::Material, TRADES), None);
        let there = "rn2kbnr/ppp1pppp/8/8/8/8/PPPP1P1P/RNBQKBNR";
        assert_eq!(find(there, By::Material, TRADES), Some(9));
        let turned = "rnbqkbnr/pppp1p1p/8/8/8/8/PPP1PPPP/RN2KBNR";
        assert_eq!(find(turned, By::Material, TRADES), Some(9));
    }

    #[test]
    fn material_in_the_middle_of_an_exchange_does_not_count() {
        // White is a pawn up only until Black takes back.
        let pawn_up = "rnbqkbnr/ppp1pppp/8/8/8/8/PPPPPPPP/RNBQKBNR";
        assert_eq!(find(pawn_up, By::Material, "e4 d5 exd5 Qxd5 Nc3"), None);
        assert_eq!(find(pawn_up, By::Material, "e4 d5 exd5 Nf6 Nc3"), Some(3));
        assert_eq!(find(pawn_up, By::Material, "e4 d5 exd5"), Some(3));
    }

    #[test]
    fn starts_where_the_game_starts() {
        let pattern = Pattern::new("8/8/8/8/8/8/R7/8", By::Material).unwrap();
        assert_eq!(pattern.find(Some("4k3/8/8/8/8/8/r7/4K2R w - - 0 1"), "Kf1 Kd7"), None);
        assert_eq!(pattern.find(Some("4k3/8/8/8/8/8/r7/1K6 w - - 0 1"), "Kc1 Kd7"), Some(0));
        assert_eq!(pattern.find(Some("nonsense"), "Kc1"), None);
    }

    #[test]
    fn needs_a_piece() {
        assert!(Pattern::new("8/8/8/8/8/8/8/8", By::Squares).is_err());
        assert!(Pattern::new("8/8", By::Material).is_err());
    }
}
