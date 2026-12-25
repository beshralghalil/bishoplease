//! How Maia-3 sees a board. It always plays up the board, so Black's positions are mirrored.

use chess::Position;

pub const SQUARES: usize = 64;
pub const PIECES: usize = 12;
/// Every pair of squares, then promotions by file, file and piece.
pub const MOVES: usize = SQUARES * SQUARES + 8 * 8 * 4;

/// One row for each square from a1 to h8, with a 1 for the piece on it. Yours come first.
pub fn board(position: &Position) -> Vec<f32> {
    let is_white = position.is_white_to_move();
    let mut board = vec![0.0; SQUARES * PIECES];
    let fen = position.fen();
    let placement = fen.split(' ').next().unwrap_or_default();
    for (row, pieces) in placement.split('/').enumerate() {
        let rank = if is_white { 7 - row } else { row };
        let mut file = 0;
        for letter in pieces.chars() {
            if let Some(empty) = letter.to_digit(10) {
                file += empty as usize;
                continue;
            }
            let kind = "pnbrqk".find(letter.to_ascii_lowercase()).unwrap_or_default();
            let is_yours = letter.is_ascii_uppercase() == is_white;
            board[(rank * 8 + file) * PIECES + kind + if is_yours { 0 } else { 6 }] = 1.0;
            file += 1;
        }
    }
    board
}

/// Where the network answers for a move, such as `e7e8q`.
pub fn index(uci: &str, is_white: bool) -> Option<usize> {
    let bytes = uci.as_bytes();
    let file = |at: usize| Some(usize::from(bytes.get(at)?.checked_sub(b'a')?));
    let rank = |at: usize| {
        let rank = usize::from(bytes.get(at)?.checked_sub(b'1')?);
        if is_white { Some(rank) } else { 7_usize.checked_sub(rank) }
    };
    let (from, to) = (file(0)?, file(2)?);
    let index = match bytes.get(4) {
        Some(piece) => {
            let piece = b"qrbn".iter().position(|known| known == piece)?;
            SQUARES * SQUARES + from * 32 + to * 4 + piece
        }
        None => (rank(1)? * 8 + from) * SQUARES + rank(3)? * 8 + to,
    };
    (index < MOVES).then_some(index)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_sides_see_the_same_start() {
        let white = board(&Position::default());
        let mut fen = Position::default().fen();
        fen = fen.replace(" w ", " b ");
        assert_eq!(white, board(&Position::from_fen(&fen).unwrap()));
        assert_eq!(white.iter().sum::<f32>(), 32.0);
        // Your king on e1, and theirs on e8.
        assert_eq!((white[4 * PIECES + 5], white[60 * PIECES + 11]), (1.0, 1.0));
    }

    #[test]
    fn mirrors_moves_for_black() {
        assert_eq!(index("e2e4", true), Some(796));
        assert_eq!(index("e7e5", false), Some(796));
        assert_eq!(index("a7a8q", true), Some(4096));
        assert_eq!(index("h2g1n", false), Some(4096 + 7 * 32 + 6 * 4 + 3));
        assert_eq!(index("e2", true), None);
    }
}
