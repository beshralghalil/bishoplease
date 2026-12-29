use std::collections::HashMap;

use chess::{Document, Game, Position, ROOT};
use serde::Deserialize;

use crate::{Error, import::read_pgn};

/// What a link to Lichess or Chess.com leads to.
#[derive(Debug, PartialEq, Eq)]
pub enum Link {
    Lichess(String),
    /// One chapter, or all of them. A game of a broadcast is a chapter too.
    Study {
        id: String,
        chapter: Option<String>,
    },
    /// All games of one round.
    Broadcast(String),
    ChessCom {
        kind: &'static str,
        id: String,
    },
    /// A game of a tournament that Chess.com shows. The path to it, such as `event/11/Ann-Bo`.
    Event(String),
    /// A position to analyse, as FEN.
    Position(String),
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
        let address = text.strip_prefix("https://").or(text.strip_prefix("http://"));
        let address = address.unwrap_or(text);
        let address = address.strip_prefix("www.").unwrap_or(address);
        let (host, rest) = address.split_once('/')?;
        let rest = rest.split('#').next()?;
        let (path, query) = rest.split_once('?').unwrap_or((rest, ""));
        let parts: Vec<_> = path.split('/').filter(|part| !part.is_empty()).collect();
        match host {
            "lichess.org" => Self::on_lichess(&parts),
            "chess.com" => Self::on_chess_com(&parts, query),
            _ => None,
        }
    }

    fn on_lichess(parts: &[&str]) -> Option<Self> {
        let id = |text: &str| is_id(text).then(|| text.to_owned());
        match parts {
            ["study", "embed", id_, chapter] | ["study", id_, chapter] => {
                Some(Self::Study { id: id(id_)?, chapter: Some(id(chapter)?) })
            }
            ["study", id_] => Some(Self::Study { id: id(id_)?, chapter: None }),
            ["broadcast", _, _, round, game] => {
                Some(Self::Study { id: id(round)?, chapter: Some(id(game)?) })
            }
            ["broadcast", _, _, round] => Some(Self::Broadcast(id(round)?)),
            ["analysis" | "editor", rest @ ..] if rest.len() >= 8 => {
                // The name of a variant may come before the eight rows.
                let rows = rest.get(rest.len() - 8..)?;
                Some(Self::Position(decode(&rows.join("/")).replace('_', " ")))
            }
            ["embed", "game", game, ..] | ["game", "export", game] | [game, ..] => {
                // Players get a longer id, which starts with the public one.
                let game = Some(game).filter(|game| matches!(game.len(), 8 | 12))?;
                Some(Self::Lichess(id(game.get(..8)?)?))
            }
            [] => None,
        }
    }

    fn on_chess_com(parts: &[&str], query: &str) -> Option<Self> {
        let is_name = |text: &&str| {
            text.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
                && !text.starts_with('.')
        };
        if let ["events", event @ ..] = parts
            && event.len() == 3
        {
            return event.iter().all(is_name).then(|| Self::Event(event.join("/")));
        }
        if let Some(fen) = query.split('&').find_map(|pair| pair.strip_prefix("fen=")) {
            return Some(Self::Position(decode(&fen.replace('+', " "))));
        }
        let is_number = |part: &&&str| part.bytes().all(|b| b.is_ascii_digit());
        let id = parts.iter().find(is_number)?;
        let kind = if parts.contains(&"daily") { "daily" } else { "live" };
        parts.contains(&"game").then(|| Self::ChessCom { kind, id: (*id).to_owned() })
    }

    /// Several games only for a whole study or round.
    pub fn download(&self) -> Result<Vec<Document>, Error> {
        let lichess = |path: &str| {
            let url = format!("https://lichess.org/{path}");
            read_pgn(&net::text(&url, "application/x-chess-pgn")?).map_err(|error| match error {
                Error::Chess(chess::Error::NoGame) => Error::NoGameAtLink,
                error => error,
            })
        };
        match self {
            Self::Lichess(id) => lichess(&format!("game/export/{id}")),
            Self::Study { id, chapter: Some(chapter) } => {
                lichess(&format!("api/study/{id}/{chapter}.pgn"))
            }
            Self::Study { id, chapter: None } => lichess(&format!("api/study/{id}.pgn")),
            Self::Broadcast(round) => lichess(&format!("api/broadcast/round/{round}.pgn")),
            // The page's own data. Chess.com's public API cannot look up a game by its id.
            Self::ChessCom { kind, id } => {
                let url = format!("https://www.chess.com/callback/{kind}/game/{id}");
                Ok(vec![read_chess_com(&net::text(&url, "application/json")?)?])
            }
            // The page's own data too.
            Self::Event(path) => {
                let url = format!("https://www.chess.com/events/v1/api/game/{path}");
                let round = path.split('/').nth(1).unwrap_or("?");
                read_pgn(&net::post_json::<EventGame>(&url)?.to_pgn(round))
            }
            Self::Position(fen) => {
                let position = Position::from_fen(fen).map_err(|_| Error::UnknownLink)?;
                Ok(vec![Document::new(Game::new(&position))])
            }
        }
    }
}

fn is_id(text: &str) -> bool {
    text.len() == 8 && text.bytes().all(|byte| byte.is_ascii_alphanumeric())
}

/// Turns `%20` into a space, and so on.
fn decode(text: &str) -> String {
    let mut parts = text.split('%');
    let mut bytes = parts.next().unwrap_or_default().as_bytes().to_vec();
    for part in parts {
        match part.get(..2).and_then(|code| u8::from_str_radix(code, 16).ok()) {
            Some(byte) => {
                bytes.push(byte);
                bytes.extend(&part.as_bytes()[2..]);
            }
            None => bytes.extend([b"%", part.as_bytes()].concat()),
        }
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// What Chess.com says about a game of a tournament.
#[derive(Deserialize)]
struct EventGame {
    game: EventInfo,
    room: Room,
    moves: Vec<EventMove>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct EventInfo {
    white: Player,
    black: Player,
    white_elo: Option<u32>,
    black_elo: Option<u32>,
    white_title: Option<String>,
    black_title: Option<String>,
    result: Option<String>,
    site: Option<String>,
    start_at: Option<String>,
}

#[derive(Deserialize)]
struct Player {
    name: String,
}

#[derive(Deserialize)]
struct Room {
    slug: String,
}

#[derive(Deserialize)]
struct EventMove {
    ply: usize,
    /// Such as `g1f3_Nf3`.
    cbn: String,
    /// What is left after the move, in milliseconds.
    clock: Option<u64>,
}

impl EventGame {
    fn to_pgn(&self, round: &str) -> String {
        let Self { game, room, moves } = self;
        let date =
            game.start_at.as_deref().and_then(|at| at.get(..10)).map(|d| d.replace('-', "."));
        let number = |value: Option<u32>| value.map(|value| value.to_string());
        let result = game
            .result
            .clone()
            .filter(|result| matches!(result.as_str(), "1-0" | "0-1" | "1/2-1/2"));
        let result = result.unwrap_or_else(|| "*".into());
        let headers = [
            // The room is often only called "Open".
            ("Event", Some(room.slug.replace('-', " "))),
            ("Site", game.site.clone()),
            ("Date", date),
            ("Round", Some(round.to_owned())),
            ("White", Some(game.white.name.clone())),
            ("Black", Some(game.black.name.clone())),
            ("Result", Some(result.clone())),
            ("WhiteElo", number(game.white_elo)),
            ("BlackElo", number(game.black_elo)),
            ("WhiteTitle", game.white_title.clone()),
            ("BlackTitle", game.black_title.clone()),
        ];
        let mut pgn = String::new();
        for (name, value) in headers {
            let value =
                value.unwrap_or_else(|| "?".into()).replace('\\', "\\\\").replace('"', "\\\"");
            pgn += &format!("[{name} \"{value}\"]\n");
        }
        for EventMove { ply, cbn, clock } in moves {
            let san = cbn.split_once('_').map_or(cbn.as_str(), |(_, san)| san);
            let dots = if ply % 2 == 0 { "." } else { "..." };
            pgn += &format!("\n{}{dots} {san}", ply / 2 + 1);
            if let Some(seconds) = clock.map(|clock| clock / 1000) {
                let (hours, minutes) = (seconds / 3600, seconds / 60 % 60);
                pgn += &format!(" {{[%clk {hours}:{minutes:02}:{:02}]}}", seconds % 60);
            }
        }
        pgn + "\n" + &result
    }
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
        let study = |id: &str, chapter: Option<&str>| {
            Some(Link::Study { id: id.into(), chapter: chapter.map(Into::into) })
        };
        let position = |fen: &str| Some(Link::Position(fen.into()));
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
            ("lichess.org/embed/game/q7ZvsdUF?theme=auto", lichess("q7ZvsdUF")),
            ("https://lichess.org/study/abcd1234/efgh5678#7", study("abcd1234", Some("efgh5678"))),
            ("https://lichess.org/study/abcd1234", study("abcd1234", None)),
            (
                "https://lichess.org/broadcast/some-event/round-3/abcd1234/efgh5678",
                study("abcd1234", Some("efgh5678")),
            ),
            (
                "https://lichess.org/broadcast/some-event/round-3/abcd1234#boards",
                Some(Link::Broadcast("abcd1234".into())),
            ),
            (
                "https://lichess.org/analysis/standard/8/8/8/8/8/4k3/4p3/4K3_w_-_-_0_1?color=black",
                position("8/8/8/8/8/4k3/4p3/4K3 w - - 0 1"),
            ),
            (
                "https://www.chess.com/analysis?fen=8%2F8/8/8/8/4k3/4p3/4K3%20w+-+-+0+1&flip=true",
                position("8/8/8/8/8/4k3/4p3/4K3 w - - 0 1"),
            ),
            (
                "https://www.chess.com/events/2026-fide-open/11/Ponomariov_Ruslan-Pranav_V",
                Some(Link::Event("2026-fide-open/11/Ponomariov_Ruslan-Pranav_V".into())),
            ),
            ("https://www.chess.com/events/2026-fide-open/../secret", None),
            ("https://www.chess.com/events/2026-fide-open", None),
            ("https://lichess.org/analysis", lichess("analysis")),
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
    fn reads_a_game_of_an_event() {
        let game: EventGame = serde_json::from_value(serde_json::json!({
            "game": {
                "white": { "name": "Ponomariov, Ruslan" },
                "black": { "name": "Pranav \"V\"" },
                "whiteElo": 2666, "blackElo": null, "whiteTitle": "GM",
                "result": "0-1", "site": "Istanbul, TR", "startAt": "2026-12-28T12:41:17.057Z",
            },
            "room": { "slug": "2026-rapid-open" },
            "moves": [
                { "ply": 0, "cbn": "g1f3_Nf3", "clock": 919_000 },
                { "ply": 1, "cbn": "d7d5_d5", "clock": null },
                { "ply": 2, "cbn": "c2c4_c4", "clock": 3_727_000 },
            ],
        }))
        .unwrap();
        let games = read_pgn(&game.to_pgn("11")).unwrap();
        let pgn = games[0].to_pgn();
        for part in [
            "[Event \"2026 rapid open\"]",
            "[Date \"2026.12.28\"]",
            "[Round \"11\"]",
            "[Black \"Pranav \\\"V\\\"\"]",
            "[Result \"0-1\"]",
            "[WhiteElo \"2666\"]",
            "[%clk 0:15:19]",
            "[%clk 1:02:07]",
        ] {
            assert!(pgn.contains(part), "{part} is missing in {pgn}");
        }
        assert_eq!(games[0].game().nodes().count(), 4);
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
        for link in [
            "https://lichess.org/q7ZvsdUF",
            "https://lichess.org/broadcast/tcec-leagues-season-30-entrance-league/round-30/XUjV3Sq5/YbT58e8g",
            "https://lichess.org/broadcast/tcec-leagues-season-30-entrance-league/round-30/XUjV3Sq5",
            "https://www.chess.com/game/live/97964360993",
            "https://www.chess.com/events/2026-fide-world-rapid-championships-open/11/Ponomariov_Ruslan-Pranav_V",
        ] {
            let games = Link::parse(link).unwrap().download().unwrap();
            println!("{link}: {}\n{}", games.len(), &games[0].to_pgn()[..500]);
            assert!(games[0].game().nodes().count() > 20, "{link}");
        }
    }
}
