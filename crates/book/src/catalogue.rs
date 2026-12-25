//! Sorts the named lines into openings and their variations.

use std::{
    cmp::Reverse,
    collections::{BTreeMap, HashSet},
    sync::LazyLock,
};

use chess::named_lines;
use serde::{Deserialize, Serialize};

const MAIN: &str = "Main line";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Line {
    /// Empty if it has no name of its own.
    pub name: String,
    /// From the start, as people write them.
    pub moves: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Variation {
    pub name: String,
    pub lines: Vec<Line>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opening {
    pub name: String,
    /// Whether it is an opening for Black.
    pub is_black: bool,
    /// How it starts.
    pub moves: Vec<String>,
    pub fen: String,
    /// The names of the variations, for the search.
    pub variations: Vec<String>,
    /// How many named lines there are, which says how much there is to learn.
    pub lines: usize,
}

/// `French Defense` in `French Defense: Winawer Variation, Positional Variation`.
fn head(name: &str) -> &str {
    split(name).0
}

/// The opening, and the variations in it.
fn split(name: &str) -> (&str, Vec<&str>) {
    match name.split_once(": ") {
        Some((head, rest)) => (head, rest.split(", ").collect()),
        None => {
            let mut parts = name.split(", ");
            (parts.next().unwrap_or(name), parts.collect())
        }
    }
}

static HEADS: LazyLock<HashSet<&str>> =
    LazyLock::new(|| named_lines().map(|(name, _)| head(name)).collect());

/// Some openings are also reached from others: `Queen's Pawn Game: London System`.
fn guest(name: &str) -> Option<&'static str> {
    let (_, parts) = split(name);
    let first = parts.first()?;
    let is_end = |head: &&&str| {
        first.strip_suffix(**head).is_some_and(|rest| rest.is_empty() || rest.ends_with(' '))
    };
    HEADS.iter().filter(is_end).max_by_key(|head| head.len()).copied()
}

/// The variation of `opening` a name stands for. `None` if it is another opening.
pub(crate) fn variation<'a>(name: &'a str, opening: &str) -> Option<&'a str> {
    let (head, parts) = split(name);
    if head == opening {
        return Some(parts.first().copied().unwrap_or(MAIN));
    }
    if guest(name) != Some(opening) {
        return None;
    }
    let first = parts.first().copied().filter(|first| *first != opening);
    Some(first.or(parts.get(1).copied()).unwrap_or(MAIN))
}

/// Every opening, the ones with the most to learn first.
pub fn openings() -> &'static [Opening] {
    static OPENINGS: LazyLock<Vec<Opening>> = LazyLock::new(|| {
        let mut found: BTreeMap<&str, Vec<(&str, Vec<&str>)>> = BTreeMap::new();
        for (name, moves) in named_lines() {
            for opening in HashSet::from([Some(head(name)), guest(name)]).into_iter().flatten() {
                found.entry(opening).or_default().push((name, moves.clone()));
            }
        }
        let mut openings: Vec<_> =
            found.into_iter().map(|(name, lines)| describe(name, &lines)).collect();
        openings.sort_by_key(|opening| Reverse(opening.lines));
        openings
    });
    &OPENINGS
}

fn describe(name: &str, lines: &[(&str, Vec<&str>)]) -> Opening {
    let shortest = lines.iter().min_by_key(|(line, moves)| (*line != name, moves.len()));
    let moves: Vec<_> =
        shortest.into_iter().flat_map(|(_, moves)| moves).map(ToString::to_string).collect();
    let mut variations: Vec<_> =
        lines.iter().filter_map(|(line, _)| variation(line, name)).map(str::to_owned).collect();
    variations.sort();
    variations.dedup();
    Opening {
        name: name.to_owned(),
        // Many defences are only named after White's next move.
        is_black: name.contains("Defense") || moves.len() % 2 == 0,
        fen: crate::play(&moves).pop().map(|played| played.fen).unwrap_or_default(),
        moves,
        variations,
        lines: lines.len(),
    }
}

/// The variations of an opening with their lines. `written` are main lines from the book, each
/// with the named line it belongs to.
pub(crate) fn variations(opening: &str, written: Vec<(String, Line)>) -> Vec<Variation> {
    let named = named_lines().map(|(name, moves)| {
        let name = name.to_owned();
        let moves = moves.into_iter().map(str::to_owned).collect();
        (name.clone(), Line { name, moves })
    });
    let mut found: BTreeMap<String, Vec<Line>> = BTreeMap::new();
    // The written ones come first, because they go on where the named ones stop.
    for (name, line) in written.into_iter().chain(named) {
        if let Some(variation) = variation(&name, opening) {
            found.entry(variation.to_owned()).or_default().push(line);
        }
    }
    let mut variations: Vec<_> =
        found.into_iter().map(|(name, lines)| Variation { name, lines: longest(lines) }).collect();
    variations.sort_by_key(|variation| (variation.name != MAIN, Reverse(variation.lines.len())));
    variations
}

/// Without the lines that another one starts with.
fn longest(lines: Vec<Line>) -> Vec<Line> {
    let mut kept: Vec<Line> = Vec::new();
    for line in lines {
        if kept.iter().any(|known| known.moves.starts_with(&line.moves)) {
            continue;
        }
        kept.retain(|known| !line.moves.starts_with(&known.moves));
        kept.push(line);
    }
    kept
}

#[cfg(test)]
mod tests {
    use super::*;

    fn find(name: &str) -> &'static Opening {
        openings().iter().find(|opening| opening.name == name).unwrap()
    }

    #[test]
    fn knows_who_plays_an_opening() {
        for name in ["King's Indian Defense", "Sicilian Defense", "French Defense"] {
            assert!(find(name).is_black, "{name}");
        }
        for name in ["London System", "Ruy Lopez", "Italian Game", "English Opening"] {
            assert!(!find(name).is_black, "{name}");
        }
    }

    #[test]
    fn finds_an_opening_inside_others() {
        let name = "Queen's Pawn Game: Accelerated London System, Steinitz Countergambit";
        assert_eq!(variation(name, "London System"), Some("Accelerated London System"));
        assert_eq!(variation(name, "Sicilian Defense"), None);
        assert_eq!(variation("London System", "London System"), Some(MAIN));
        assert_eq!(variation("King's Indian Defense: Sämisch Variation", "Indian Defense"), None);
    }

    #[test]
    fn a_longer_line_replaces_its_start() {
        let line = |moves: &str| Line {
            name: String::new(),
            moves: moves.split(' ').map(str::to_owned).collect(),
        };
        let kept = longest(vec![line("d4 d5"), line("d4 d5 Bf4"), line("d4"), line("e4")]);
        assert_eq!(kept, [line("d4 d5 Bf4"), line("e4")]);
    }

    #[test]
    fn written_lines_join_their_variation() {
        let written = Line { name: "Classical".into(), moves: vec!["d4".into(), "Nf6".into()] };
        let name = "King's Indian Defense: Orthodox Variation".to_owned();
        let found = variations("King's Indian Defense", vec![(name, written)]);
        assert!(found.len() > 10);
        assert!(found.iter().all(|variation| !variation.lines.is_empty()));
    }
}
