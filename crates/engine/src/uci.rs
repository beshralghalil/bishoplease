use serde::{Deserialize, Serialize};

use crate::EngineOption;

/// From the side to move's point of view.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Score {
    Centipawns(i32),
    Mate(i32),
}

/// When an engine stops thinking.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Limit {
    #[default]
    Never,
    Depth(u32),
    Milliseconds(u32),
}

/// `fen` must already be validated.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Search {
    pub fen: String,
    pub limit: Limit,
}

impl Search {
    pub(crate) fn command(&self) -> String {
        let go = match self.limit {
            Limit::Never => "infinite".to_owned(),
            Limit::Depth(depth) => format!("depth {depth}"),
            Limit::Milliseconds(time) => format!("movetime {time}"),
        };
        format!("position fen {}\ngo {go}", self.fen)
    }
}

/// The command that changes a setting, with the end of its line.
pub(crate) fn set_option(name: &str, value: &str) -> String {
    // A line break would start a new command.
    format!("setoption name {name} value {value}").replace(['\n', '\r'], " ") + "\n"
}

/// One candidate line.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Line {
    pub rank: usize,
    pub depth: u32,
    pub score: Score,
    /// Chances out of 1000: win, draw, loss.
    pub chances: Option<[u32; 3]>,
    pub nps: u64,
    pub moves: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Message {
    UciOk,
    ReadyOk,
    Name(String),
    Option(EngineOption),
    /// `None` when there is no legal move.
    BestMove(Option<String>),
    Info(Line),
}

pub(crate) fn parse(text: &str) -> Option<Message> {
    let text = text.trim();
    let (first, rest) = text.split_once(char::is_whitespace).unwrap_or((text, ""));
    let mut words = rest.split_whitespace();
    match first {
        "uciok" => Some(Message::UciOk),
        "readyok" => Some(Message::ReadyOk),
        "id" => Some(Message::Name(rest.trim().strip_prefix("name ")?.trim().to_owned())),
        "option" => EngineOption::parse(rest).map(Message::Option),
        "bestmove" => {
            let best = words.next().filter(|best| !matches!(*best, "(none)" | "0000"));
            Some(Message::BestMove(best.map(str::to_owned)))
        }
        "info" => parse_info(words).map(Message::Info),
        _ => None,
    }
}

/// `None` for anything that is not a finished line: progress, free text, bounds.
fn parse_info<'a>(mut words: impl Iterator<Item = &'a str>) -> Option<Line> {
    let (mut rank, mut depth, mut nps, mut score, mut chances) = (1, 0, 0, None, None);
    while let Some(word) = words.next() {
        match word {
            "string" | "lowerbound" | "upperbound" => return None,
            "multipv" => rank = words.next()?.parse().ok()?,
            "depth" => depth = words.next()?.parse().ok()?,
            "nps" => nps = words.next()?.parse().ok()?,
            "wdl" => {
                let mut next = || words.next()?.parse().ok();
                chances = Some([next()?, next()?, next()?]);
            }
            "score" => {
                let kind = words.next()?;
                let value = words.next()?.parse().ok()?;
                score = Some(match kind {
                    "cp" => Score::Centipawns(value),
                    "mate" => Score::Mate(value),
                    _ => return None,
                });
            }
            "pv" => {
                let moves = words.map(str::to_owned).collect();
                return Some(Line { rank, depth, score: score?, chances, nps, moves });
            }
            _ => {}
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_full_line() {
        let text = "info depth 24 seldepth 31 multipv 2 score cp -35 wdl 40 850 110 \
                    nodes 912 nps 1500000 hashfull 12 tbhits 0 time 640 pv e7e5 g1f3";
        let expected = Line {
            rank: 2,
            depth: 24,
            score: Score::Centipawns(-35),
            chances: Some([40, 850, 110]),
            nps: 1_500_000,
            moves: vec!["e7e5".into(), "g1f3".into()],
        };
        assert_eq!(parse(text), Some(Message::Info(expected)));
    }

    #[test]
    fn parses_the_best_move() {
        assert_eq!(
            parse("bestmove e2e4 ponder e7e5"),
            Some(Message::BestMove(Some("e2e4".into())))
        );
        assert_eq!(parse("bestmove (none)"), Some(Message::BestMove(None)));
    }

    #[test]
    fn parses_mate_scores() {
        let Some(Message::Info(line)) = parse("info depth 5 score mate -3 pv a1a2") else {
            panic!("expected a line");
        };
        assert_eq!(line.score, Score::Mate(-3));
    }

    #[test]
    fn ignores_what_is_not_a_finished_line() {
        for text in [
            "",
            "Stockfish 19 by the Stockfish developers",
            "info string NNUE evaluation using nn.nnue",
            "info depth 30 currmove e2e4 currmovenumber 1",
            "info depth 30 score cp 20 lowerbound nodes 5 pv e2e4",
            "info depth x score cp 20 pv e2e4",
        ] {
            assert_eq!(parse(text), None, "{text}");
        }
    }
}
