//! Finds moves that give up a piece on purpose.

use shakmaty::{Chess, Move, Position as _, Role, Square};

/// The least a sacrifice gives up, in pawns. Two is a rook for a knight or a bishop.
const LEAST: i32 = 2;

pub(crate) fn value(role: Role) -> i32 {
    match role {
        Role::Pawn => 1,
        Role::Knight | Role::Bishop => 3,
        Role::Rook => 5,
        Role::Queen => 9,
        Role::King => 100,
    }
}

/// What the side to move wins by taking on this square, if both sides take well.
fn gain(position: &Chess, square: Square) -> i32 {
    let moves = position.legal_moves();
    let takes = moves.iter().filter(|m| m.is_capture() && m.to() == square);
    let Some(take) = takes.min_by_key(|m| value(m.role())) else { return 0 };
    let mut next = position.clone();
    next.play_unchecked(*take);
    (take.capture().map_or(0, value) - gain(&next, square)).max(0)
}

/// What a move gives up: the most the other side can take, less what the move took.
fn cost(position: &Chess, played: Move) -> i32 {
    let mut next = position.clone();
    next.play_unchecked(played);
    let pieces = next.legal_moves().into_iter().filter(|m| {
        // Pawns are cheap, and people do not call that a sacrifice.
        m.capture().is_some_and(|role| role != Role::Pawn)
    });
    let mut squares: Vec<_> = pieces.map(|m| m.to()).collect();
    squares.sort_unstable();
    squares.dedup();
    let lost = squares.into_iter().map(|square| gain(&next, square)).max().unwrap_or(0);
    lost - played.capture().map_or(0, value)
}

/// Whether a move lets the other side win a piece, although another move would not have.
pub fn is_sacrifice(position: &Chess, played: Move) -> bool {
    cost(position, played) >= LEAST
        && position.legal_moves().into_iter().any(|other| cost(position, other) < LEAST)
}

#[cfg(test)]
mod tests {
    use crate::Position;

    fn gives(fen: &str, san: &str) -> bool {
        Position::from_fen(fen).unwrap().play_text(san).unwrap().sacrifice
    }

    #[test]
    fn tells_sacrifices_from_trades() {
        let start = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
        assert!(!gives(start, "O-O"));
        assert!(gives(start, "Bxf7"), "a bishop for a pawn");
        let trade = "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 3";
        assert!(!gives(trade, "Bxc6"));
    }

    #[test]
    fn a_piece_that_is_lost_anyway_is_no_sacrifice() {
        // The knight forks king and queen.
        assert!(!gives("4k3/8/8/8/8/3n4/8/Q3K3 w - - 0 1", "Ke2"));
        // The knight on b3 forks two rooks.
        assert!(!gives("4k3/8/8/8/8/1n6/8/R2RK3 w - - 0 1", "Rab1"));
    }
}
