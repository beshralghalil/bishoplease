//! Names of openings, from https://github.com/lichess-org/chess-openings (CC0).

use std::{collections::HashMap, sync::LazyLock};

use crate::Position;

/// Code, name and moves.
const LIST: &str = include_str!("../assets/openings.tsv");

/// By `Position::key`. Positions on the way to a named one have an empty name.
static BOOK: LazyLock<HashMap<i64, &str>> = LazyLock::new(|| {
    let mut book = HashMap::new();
    for (name, moves) in named_lines() {
        let mut position = Position::default();
        for san in moves {
            let Some(next) = position.after(san) else { break };
            position = next;
            book.entry(position.key()).or_default();
        }
        book.insert(position.key(), name);
    }
    book
});

/// Every named line: its name and its moves.
pub fn named_lines() -> impl Iterator<Item = (&'static str, Vec<&'static str>)> {
    LIST.lines().filter_map(|line| {
        let mut parts = line.split('\t').skip(1);
        let (name, moves) = (parts.next()?, parts.next()?);
        Some((name, moves.split(' ').filter(|word| !word.ends_with('.')).collect()))
    })
}

/// `None` when the position is in no known opening.
pub fn opening(position: &Position) -> Option<&'static str> {
    BOOK.get(&position.key()).copied()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn after(moves: &str) -> Position {
        moves.split(' ').fold(Position::default(), |position, san| position.after(san).unwrap())
    }

    #[test]
    fn every_line_is_legal() {
        for (_, moves) in named_lines() {
            assert!(opening(&after(&moves.join(" "))).is_some_and(|name| !name.is_empty()));
        }
    }

    #[test]
    fn knows_the_name_the_way_and_the_end() {
        assert_eq!(opening(&after("e4 c5")), Some("Sicilian Defense"));
        // The same position by another order of moves.
        assert_eq!(opening(&after("Nf3 d5 d4 Nf6 c4 e6")), opening(&after("d4 d5 c4 e6 Nf3 Nf6")));
        assert_eq!(opening(&after("e4 e5 a3 a6 a4 a5 h4")), None);
    }
}
