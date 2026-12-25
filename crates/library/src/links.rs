use std::{collections::HashMap, time::Duration};

use chess::{Document, Game, Position, ROOT};
use serde::Deserialize;

use crate::Error;

/// A game on a website.
#[derive(Debug, PartialEq, Eq)]
pub enum Link {
    Lichess(String),
    ChessCom { kind: &'static str, id: String },
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ChessComGame {
    pgn_headers: HashMap<String, serde_json::Value>,
    #[serde(default)]
    move_list: String,
}

impl Link {
    pub fn parse(text: &str) -> Option<Self> {
        let address = text.strip_prefix("https://").or(text.strip_prefix("http://"))?;
        let address = address.strip_prefix("www.").unwrap_or(address);
        let (host, path) = address.split_once('/')?;
        let path = path.split(['?', '#']).next()?;
        let mut parts = path.split('/').filter(|part| !part.is_empty());
        match host {
            "lichess.org" => {
                // Players get a longer id, which starts with the public one.
                let id = parts.next().filter(|id| matches!(id.len(), 8 | 12))?;
                let id = id.get(..8).filter(|id| id.chars().all(|c| c.is_ascii_alphanumeric()))?;
                Some(Self::Lichess(id.to_owned()))
            }
            "chess.com" => {
                let parts: Vec<_> = parts.collect();
                let is_number = |part: &&&str| part.bytes().all(|b| b.is_ascii_digit());
                let id = parts.iter().find(is_number)?;
                let kind = if parts.contains(&"daily") { "daily" } else { "live" };
                parts.contains(&"game").then(|| Self::ChessCom { kind, id: (*id).to_owned() })
            }
            _ => None,
        }
    }

    pub fn download(&self) -> Result<Document, Error> {
        match self {
            Self::Lichess(id) => {
                let pgn = fetch(
                    &format!("https://lichess.org/game/export/{id}"),
                    "application/x-chess-pgn",
                )?;
                let game = chess::read_games(&pgn, 1)?.into_iter().next();
                game.ok_or(Error::NoGameAtLink)
            }
            // The page's own data. Chess.com's public API cannot look up a game by its id.
            Self::ChessCom { kind, id } => {
                let url = format!("https://www.chess.com/callback/{kind}/game/{id}");
                read_chess_com(&fetch(&url, "application/json")?)
            }
        }
    }
}

fn fetch(url: &str, accept: &str) -> Result<String, Error> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(20)))
        .user_agent("bishoplease")
        .build()
        .into();
    let request = agent.get(url).header("Accept", accept);
    let mut response = request.call().map_err(|error| match error {
        ureq::Error::StatusCode(404) => Error::NoGameAtLink,
        error => Error::Download(Box::new(error)),
    })?;
    Ok(response.body_mut().read_to_string().map_err(Box::new)?)
}

fn read_chess_com(json: &str) -> Result<Document, Error> {
    #[derive(Deserialize)]
    struct Answer {
        game: ChessComGame,
    }
    let Answer { game: found } = serde_json::from_str(json).map_err(|_| Error::NoGameAtLink)?;
    let headers: HashMap<_, _> = found
        .pgn_headers
        .into_iter()
        .map(|(name, value)| {
            let text = value.as_str().map_or_else(|| value.to_string(), str::to_owned);
            (name, text)
        })
        .collect();
    if let Some(variant) = headers.get("Variant") {
        return Err(chess::Error::Variant(variant.clone()).into());
    }

    let mut position = match headers.get("FEN") {
        Some(fen) => Position::from_fen(fen)?,
        None => Position::default(),
    };
    let mut game = Game::new(&position);
    // Sorted, so the same game always saves the same way.
    let mut names: Vec<_> =
        headers.keys().filter(|name| *name != "FEN" && *name != "SetUp").collect();
    names.sort();
    for name in names {
        game.set_header(name, &headers[name]);
    }
    let mut at = ROOT;
    for uci in read_tcn(&found.move_list).ok_or(Error::NoGameAtLink)? {
        let played = position.play_uci(&uci)?;
        position = Position::from_fen(&played.fen)?;
        at = game.add(at, played)?;
    }
    Ok(Document::new(game))
}

/// Chess.com's own notation: two letters per move, one for each square.
/// A second letter past the 64 squares is a promotion.
fn read_tcn(text: &str) -> Option<Vec<String>> {
    const LETTERS: &[u8] =
        b"abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!?{~}(^)[_]@#$,./&-*++=";
    let index = |letter: u8| LETTERS.iter().position(|&known| known == letter);
    let square = |index: usize| {
        let file = char::from(b"abcdefgh"[index % 8]);
        format!("{file}{}", index / 8 + 1)
    };
    let read_move = |pair: &[u8]| {
        let &[from, to] = pair else { return None };
        let (from, to) = (index(from).filter(|&from| from < 64)?, index(to)?);
        if to < 64 {
            return Some(square(from) + &square(to));
        }
        let piece = char::from(*b"qnrb".get((to - 64) / 3)?);
        // Straight ahead, or a capture to either side.
        let ahead = if from < 16 { from.checked_sub(8)? } else { from + 8 };
        let target = (ahead + (to - 1) % 3).checked_sub(1).filter(|&target| target < 64)?;
        Some(format!("{}{}{piece}", square(from), square(target)))
    };
    text.as_bytes().chunks(2).map(read_move).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recognises_links() {
        let lichess = |id: &str| Some(Link::Lichess(id.into()));
        let chess_com = |kind, id: &str| Some(Link::ChessCom { kind, id: id.into() });
        for (text, expected) in [
            ("https://lichess.org/q7ZvsdUF", lichess("q7ZvsdUF")),
            ("https://lichess.org/q7ZvsdUF/black#23", lichess("q7ZvsdUF")),
            ("https://lichess.org/q7ZvsdUFabcd", lichess("q7ZvsdUF")),
            ("https://www.chess.com/game/live/97964360993", chess_com("live", "97964360993")),
            (
                "https://www.chess.com/live/game/97964360993?move=3",
                chess_com("live", "97964360993"),
            ),
            ("https://chess.com/game/97964360993", chess_com("live", "97964360993")),
            ("https://www.chess.com/analysis/game/live/12/review", chess_com("live", "12")),
            ("https://www.chess.com/game/daily/12", chess_com("daily", "12")),
            ("https://lichess.org/training", lichess("training")),
            ("https://lichess.org/@/someone", None),
            ("https://example.com/q7ZvsdUF", None),
            ("e4 e5", None),
        ] {
            assert_eq!(Link::parse(text), expected, "{text}");
        }
    }

    /// Nakamura against Maitreia, 2 January 2024, with a promotion.
    #[test]
    fn reads_a_chess_com_game() {
        let moves = "gv!Tjr2Ucj92lB8!muXPfm6XegYIkAIBvB5QBkZJbl46mvJAlAQGvX7dadGXkzWGjT2TzJPHAP6\
            kPZ94ZT0TJT!2TCkidZX7fdGyryHypF7QCMQKZY3VMS2TS7yqnDijDKTK71KC1RCuRAumAjqjdf4aY0ml0Xl\
            kgnafnfj~XbkbfmbkmukjuB";
        let json = serde_json::json!({ "game": {
            "pgnHeaders": { "White": "Hikaru", "WhiteElo": 3200, "Result": "1-0" },
            "moveList": moves,
        }});
        let document = read_chess_com(&json.to_string()).unwrap();
        let pgn = document.to_pgn();
        assert!(pgn.contains("[WhiteElo \"3200\"]"), "{pgn}");
        assert!(pgn.contains("b1=Q+"), "{pgn}");
        assert_eq!(document.game().nodes().count(), moves.len() / 2 + 1);
    }

    #[test]
    fn refuses_broken_answers() {
        for json in ["", r#"{"message":"Game is not found."}"#] {
            assert!(matches!(read_chess_com(json), Err(Error::NoGameAtLink)));
        }
        for moves in ["m", "mé", "=="] {
            assert_eq!(read_tcn(moves), None, "{moves}");
        }
    }

    #[test]
    #[ignore = "needs the internet"]
    fn downloads_from_both_sites() {
        for link in ["https://lichess.org/q7ZvsdUF", "https://www.chess.com/game/live/97964360993"]
        {
            let game = Link::parse(link).unwrap().download().unwrap();
            assert!(game.game().nodes().count() > 20, "{link}");
        }
    }
}
