//! What a line wins, and by which trick. Only what the line itself proves.

use serde::Serialize;
use shakmaty::{Bitboard, Chess, Color, Move, Position as _, Role, Square, attacks, uci::UciMove};

use crate::{Position, sacrifice::value};

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Gain {
    /// Whether the side that moves first wins something, or the other side.
    pub yours: bool,
    pub loot: Loot,
    /// The first move of the side that wins, as people write it.
    pub san: String,
    pub trick: Option<Trick>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Loot {
    Pawns {
        count: usize,
    },
    Piece {
        role: &'static str,
    },
    /// A rook for a knight or a bishop.
    Exchange,
    /// A pawn becomes a queen.
    Promotion,
    /// Several things at once.
    Material,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Trick {
    /// One piece attacks several, and takes one of them.
    Fork { targets: Vec<Target> },
    /// It takes something nobody protects.
    Loose { target: Target },
    /// A piece cannot leave without giving up the one behind it.
    Pin { target: Target, behind: &'static str },
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Target {
    pub role: &'static str,
    pub square: String,
}

struct Step {
    before: Chess,
    after: Chess,
    played: Move,
}

/// `None` when nothing is won, or when the line ends in the middle of a trade.
pub fn explain(start: &Position, line: &[String]) -> Option<Gain> {
    let steps = play(&start.0, line);
    // Later moves are taken only if nobody takes back.
    let quiet = (0..steps.len()).rev().find(|&at| {
        let goes_on = steps.get(at + 1).map(|next| next.played.is_capture());
        goes_on.map_or(!steps[at].played.is_capture(), |goes_on| !goes_on)
    })?;
    let steps = &steps[..=quiet];
    let you = start.0.turn();
    let (yours, theirs) = (taken(steps, you), taken(steps, !you));
    let (yours, loot) = match loot(&yours, &theirs) {
        Some(loot) => (true, loot),
        None => (false, loot(&theirs, &yours)?),
    };
    let winner = if yours { you } else { !you };
    let key = steps.iter().position(|step| step.before.turn() == winner)?;
    // Something won much later is not what this move is about.
    let mut soon = steps[key..].iter().step_by(2).take(2);
    if !soon.any(|step| step.played.is_capture() || step.played.is_promotion()) {
        return None;
    }
    let san = start.to_san(line).into_iter().nth(key)?;
    Some(Gain { yours, loot, san, trick: trick(&steps[key..]) })
}

fn play(start: &Chess, line: &[String]) -> Vec<Step> {
    let mut before = start.clone();
    let mut steps = Vec::with_capacity(line.len());
    for text in line {
        let Some(played) = text.parse::<UciMove>().ok().and_then(|uci| uci.to_move(&before).ok())
        else {
            break;
        };
        let mut after = before.clone();
        after.play_unchecked(played);
        steps.push(Step { before: std::mem::replace(&mut before, after.clone()), after, played });
    }
    steps
}

struct Taken {
    /// The most valuable first.
    roles: Vec<Role>,
    promotions: usize,
}

fn taken(steps: &[Step], side: Color) -> Taken {
    let moves = || steps.iter().filter(|step| step.before.turn() == side).map(|step| step.played);
    let mut roles: Vec<_> = moves().filter_map(|played| played.capture()).collect();
    roles.sort_unstable_by_key(|&role| std::cmp::Reverse(value(role)));
    Taken { roles, promotions: moves().filter(|played| played.promotion().is_some()).count() }
}

/// What one side has more than the other after everything of the same value is traded.
fn loot(won: &Taken, lost: &Taken) -> Option<Loot> {
    let mut left = lost.roles.clone();
    let mut extra = won.roles.clone();
    extra.retain(|&role| {
        let same = left.iter().position(|&other| value(other) == value(role));
        same.map(|at| left.remove(at)).is_none()
    });
    let worth = |roles: &[Role]| roles.iter().map(|&role| value(role)).sum::<i32>();
    let promotions = won.promotions.saturating_sub(lost.promotions);
    let new_queens = i32::try_from(promotions).unwrap_or(0) * (value(Role::Queen) - 1);
    if lost.promotions > won.promotions || worth(&extra) + new_queens <= worth(&left) {
        return None;
    }
    if promotions > 0 {
        return Some(Loot::Promotion);
    }
    let pieces: Vec<_> = extra.iter().copied().filter(|&role| role != Role::Pawn).collect();
    Some(match (pieces.as_slice(), left.as_slice()) {
        ([], []) => Loot::Pawns { count: extra.len() },
        ([role], []) => Loot::Piece { role: name(*role) },
        ([Role::Rook], [Role::Knight | Role::Bishop]) => Loot::Exchange,
        _ => Loot::Material,
    })
}

/// How the first move of these steps wins something later in them.
fn trick(steps: &[Step]) -> Option<Trick> {
    let first = steps.first()?;
    let (board, side) = (first.after.board(), first.before.turn());
    let (from, them) = (first.played.to(), board.by_color(!side));
    let target = |square: Square| {
        let role = board.role_at(square)?;
        Some(Target { role: name(role), square: square.to_string() })
    };
    let piece = board.role_at(from)?;

    // The piece that moved takes something later, before it goes anywhere else.
    let next = steps
        .iter()
        .skip(1)
        .find(|step| step.before.turn() == side && step.played.from() == Some(from));
    let prey = next.filter(|step| step.played.is_capture()).map(|step| step.played.to());
    let is_worth_it = |&square: &Square| {
        board.role_at(square).is_some_and(|role| {
            let guards = board.attacks_to(square, !side, board.occupied());
            role != Role::Pawn && (value(role) > value(piece) || guards.is_empty())
        })
    };
    let targets: Vec<_> =
        (board.attacks_from(from) & them).into_iter().filter(is_worth_it).collect();
    if targets.len() > 1 && prey.is_some_and(|prey| targets.contains(&prey)) {
        let targets = targets.into_iter().filter_map(target).collect();
        return Some(Trick::Fork { targets });
    }

    if let Some(role) = first.played.capture() {
        let guards = board.attacks_to(from, !side, board.occupied());
        let target = Target { role: name(role), square: from.to_string() };
        let is_reason = guards.is_empty() && value(piece) >= value(role);
        return is_reason.then_some(Trick::Loose { target });
    }

    let taken = |square: Square| {
        steps.iter().skip(1).any(|step| {
            step.before.turn() == side && step.played.is_capture() && step.played.to() == square
        })
    };
    let slides = matches!(piece, Role::Bishop | Role::Rook | Role::Queen);
    (board.attacks_from(from) & them).into_iter().filter(|_| slides).find_map(|square| {
        let role = board.role_at(square)?;
        let through = board.occupied() ^ Bitboard::from(square);
        let line =
            attacks::ray(from, square) & attacks::attacks(from, board.piece_at(from)?, through);
        let behind = (line & them)
            .into_iter()
            .find(|&other| other != square && attacks::between(from, other).contains(square))?;
        let hidden = board.role_at(behind)?;
        (value(hidden) > value(role) && taken(square))
            .then(|| target(square).map(|target| Trick::Pin { target, behind: name(hidden) }))
            .flatten()
    })
}

fn name(role: Role) -> &'static str {
    match role {
        Role::Pawn => "pawn",
        Role::Knight => "knight",
        Role::Bishop => "bishop",
        Role::Rook => "rook",
        Role::Queen => "queen",
        Role::King => "king",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn at(fen: &str, line: &str) -> Option<Gain> {
        let line: Vec<_> = line.split(' ').map(str::to_owned).collect();
        explain(&Position::from_fen(fen).unwrap(), &line)
    }

    fn target(role: &'static str, square: &str) -> Target {
        Target { role, square: square.to_owned() }
    }

    #[test]
    fn a_fork_names_what_it_attacks() {
        let found = at("r3k3/8/8/3N4/8/8/8/4K3 w - - 0 1", "d5c7 e8d7 c7a8 d7c6").unwrap();
        assert_eq!((found.yours, found.loot), (true, Loot::Piece { role: "rook" }));
        assert_eq!(found.san, "Nc7+");
        let targets = vec![target("rook", "a8"), target("king", "e8")];
        assert_eq!(found.trick, Some(Trick::Fork { targets }));
    }

    #[test]
    fn a_blunder_is_explained_by_the_answer() {
        // The queen steps in front of a pawn.
        let found = at("4k3/8/2p5/8/8/8/3Q4/4K3 w - - 0 1", "d2d5 c6d5 e1d2 e8d7").unwrap();
        assert_eq!((found.yours, found.loot), (false, Loot::Piece { role: "queen" }));
        assert_eq!(found.san, "cxd5");
        assert_eq!(found.trick, None);
    }

    #[test]
    fn a_piece_nobody_protects_is_loose() {
        let found = at("4k3/8/8/3n4/8/1B6/8/4K3 w - - 0 1", "b3d5 e8e7 e1e2 e7d6").unwrap();
        let target = target("knight", "d5");
        assert_eq!(found.trick, Some(Trick::Loose { target }));
    }

    #[test]
    fn a_pin_wins_the_piece_in_front() {
        let found = at("4k3/8/8/4n3/8/8/8/3K3R w - - 0 1", "h1e1 e8d7 e1e5 d7d6").unwrap();
        let target = target("knight", "e5");
        assert_eq!(found.trick, Some(Trick::Pin { target, behind: "king" }));
    }

    #[test]
    fn trades_and_open_ends_say_nothing() {
        let trade = "r1bqkbnr/pppp1ppp/2n5/1B2p3/4P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 2 3";
        assert_eq!(at(trade, "b5c6 d7c6 e1g1 g8f6"), None);
        assert_eq!(at(trade, "b5c6"), None);
        assert_eq!(at(trade, "d2d3 g8f6"), None);
    }

    #[test]
    fn a_gain_far_away_says_nothing() {
        let fen = "4k3/8/8/4n3/8/8/3P4/4K3 w - - 0 1";
        let line = "e1e2 e8e7 e2e3 e7e6 d2d4 e6d6 d4e5 d6e7";
        assert_eq!(at(fen, line), None);
        let soon = at(fen, "d2d4 e8e7 d4e5 e7e6").unwrap();
        assert_eq!(soon.loot, Loot::Piece { role: "knight" });
    }

    #[test]
    fn a_rook_for_a_bishop_is_the_exchange() {
        let found = at("4k3/8/8/3r4/8/1B6/P7/4K3 w - - 0 1", "b3d5 e8e7 d5b3 e7d6").unwrap();
        assert_eq!(found.loot, Loot::Piece { role: "rook" });
        let fen = "4k3/8/4p3/3r4/8/1B6/P7/4K3 w - - 0 1";
        let found = at(fen, "b3d5 e6d5 e1e2 e8e7").unwrap();
        assert_eq!((found.loot, found.trick), (Loot::Exchange, None));
    }

    #[test]
    fn a_new_queen_is_a_gain() {
        let found = at("7k/P7/8/8/8/8/8/K7 w - - 0 1", "a7a8q h8g7").unwrap();
        assert_eq!(found.loot, Loot::Promotion);
    }
}
