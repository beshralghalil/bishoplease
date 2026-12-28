//! Perfect endgames, looked up on Lichess. Only the position is sent.

use chess::Position;
use serde::{Deserialize, Serialize};

use crate::Error;

const TABLEBASE: &str = "https://tablebase.lichess.org/standard";

/// For the side to move, or for the side that plays the move.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Verdict {
    Win,
    /// Also wins and losses that the fifty-move rule stops.
    Draw,
    Loss,
    Unknown,
}

/// The perfect answer for a position with few pieces.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Endgame {
    pub verdict: Verdict,
    /// Moves until mate with best play, if known.
    pub mate: Option<u32>,
    pub moves: Vec<EndgameMove>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct EndgameMove {
    pub san: String,
    pub verdict: Verdict,
    pub mate: Option<u32>,
}

#[derive(Deserialize)]
struct Probe {
    category: String,
    dtm: Option<i32>,
    #[serde(default)]
    moves: Vec<ProbeMove>,
}

#[derive(Deserialize)]
struct ProbeMove {
    san: String,
    category: String,
    dtm: Option<i32>,
}

/// `None` when there are more than seven pieces.
pub fn endgame(fen: &str) -> Result<Option<Endgame>, Error> {
    let encoded = encode(fen)?;
    let pieces = encoded.split("%20").next().unwrap_or_default();
    if pieces.chars().filter(char::is_ascii_alphabetic).count() > 7 {
        return Ok(None);
    }
    Ok(Some(judge(net::json(&format!("{TABLEBASE}?fen={encoded}"))?)))
}

fn judge(Probe { category, dtm, moves }: Probe) -> Endgame {
    // Counted in half moves. The last one is the mate.
    let mate = |dtm: Option<i32>| dtm.map(|plies| plies.unsigned_abs().div_ceil(2));
    // The site judges each move for the side that plays next.
    let flip = |verdict| match verdict {
        Verdict::Win => Verdict::Loss,
        Verdict::Loss => Verdict::Win,
        same => same,
    };
    let moves = moves.into_iter().map(|ProbeMove { san, category, dtm }| EndgameMove {
        san,
        verdict: flip(verdict(&category)),
        mate: mate(dtm),
    });
    Endgame { verdict: verdict(&category), mate: mate(dtm), moves: moves.collect() }
}

fn verdict(category: &str) -> Verdict {
    match category {
        "win" => Verdict::Win,
        "loss" => Verdict::Loss,
        "draw" | "cursed-win" | "blessed-loss" => Verdict::Draw,
        _ => Verdict::Unknown,
    }
}

/// Checks a FEN and makes it fit an address.
pub(crate) fn encode(fen: &str) -> Result<String, Error> {
    Ok(Position::from_fen(fen)?.fen().replace(' ', "%20"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn judges_moves_for_the_side_that_plays_them() {
        let json = r#"{"category":"win","dtm":43,"moves":[
            {"san":"Kd2","category":"loss","dtm":-42},
            {"san":"e4","category":"draw","dtm":0},
            {"san":"e3","category":"maybe-win","dtm":null}]}"#;
        let found = judge(serde_json::from_str(json).unwrap());
        assert_eq!((found.verdict, found.mate), (Verdict::Win, Some(22)));
        let verdicts: Vec<_> = found.moves.iter().map(|m| (m.verdict, m.mate)).collect();
        assert_eq!(
            verdicts,
            [(Verdict::Win, Some(21)), (Verdict::Draw, Some(0)), (Verdict::Unknown, None)]
        );
    }

    #[test]
    fn asks_only_about_small_positions() {
        assert_eq!(endgame(&Position::default().fen()).unwrap(), None);
        assert!(endgame("8/8 nonsense&x=1").is_err());
    }

    #[test]
    #[ignore = "needs the internet"]
    fn asks_lichess() {
        let pawn = endgame("4k3/8/8/8/8/8/4P3/4K3 w - - 0 1").unwrap().unwrap();
        assert_eq!(pawn.verdict, Verdict::Win);
    }
}
