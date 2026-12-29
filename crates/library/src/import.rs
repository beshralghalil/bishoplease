use chess::{Document, Game, Position};

use crate::{Error, Link};

/// Each game becomes a file. More of them belong in a database.
pub(crate) const MAX_GAMES: usize = 200;

/// Reads a link, a FEN or PGN, whichever the text is.
pub fn read_text(text: &str) -> Result<Vec<Document>, Error> {
    let text = text.trim().trim_start_matches('\u{feff}');
    if let Some(link) = Link::parse(text) {
        return link.download();
    }
    if ["https://", "http://"].iter().any(|start| text.starts_with(start)) {
        return Err(Error::UnknownLink);
    }
    if let Ok(position) = Position::from_fen(text) {
        return Ok(vec![Document::new(Game::new(&position))]);
    }
    read_pgn(text)
}

pub(crate) fn read_pgn(text: &str) -> Result<Vec<Document>, Error> {
    let games = chess::read_games(text, MAX_GAMES + 1)?;
    if games.len() > MAX_GAMES { Err(Error::TooMany(MAX_GAMES)) } else { Ok(games) }
}

/// A name for a game, from who played it and when.
pub fn title(game: &Game) -> String {
    let known = |name| game.header(name).filter(|value| !value.is_empty() && *value != "?");
    let date = known("Date").and_then(|date| date.get(..4)).filter(|year| !year.contains('?'));
    let players = match (known("White"), known("Black")) {
        (None, None) => known("Event").unwrap_or("Analysis").to_owned(),
        (white, black) => format!("{} vs {}", white.unwrap_or("?"), black.unwrap_or("?")),
    };
    date.map_or(players.clone(), |year| format!("{players} {year}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_a_position() {
        let games = read_text("8/8/8/8/8/4k3/4p3/4K3 w - - 0 1").unwrap();
        assert_eq!(title(games[0].game()), "Analysis");
    }

    #[test]
    fn names_games_after_the_players() {
        let games = read_text("[White \"Ann\"]\n[Black \"Bo\"]\n[Date \"2026.12.25\"]\n\n1. e4 *");
        assert_eq!(title(games.unwrap()[0].game()), "Ann vs Bo 2026");
    }

    #[test]
    fn says_when_there_are_too_many_games() {
        let games = |count| "[White \"Ann\"]\n\n1. e4 *\n\n".repeat(count);
        assert_eq!(read_text(&games(MAX_GAMES)).unwrap().len(), MAX_GAMES);
        assert!(matches!(read_text(&games(MAX_GAMES + 1)), Err(Error::TooMany(_))));
    }

    #[test]
    fn explains_links_without_a_game() {
        for link in ["https://www.chess.com/events", "https://example.com/game/1"] {
            assert!(matches!(read_text(link), Err(Error::UnknownLink)), "{link}");
        }
    }

    #[test]
    fn refuses_text_that_is_not_chess() {
        assert!(matches!(read_text("hello"), Err(Error::Chess(chess::Error::NoGame))));
    }
}
