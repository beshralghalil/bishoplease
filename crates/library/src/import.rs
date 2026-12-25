use chess::{Document, Game, Position};

use crate::{Error, Link};

/// Larger collections need the database planned for phase 2.
pub const MAX_GAMES: usize = 200;

/// Reads a link, a FEN or PGN, whichever the text is.
pub fn read_text(text: &str) -> Result<Vec<Document>, Error> {
    let text = text.trim().trim_start_matches('\u{feff}');
    if let Some(link) = Link::parse(text) {
        return Ok(vec![link.download()?]);
    }
    if let Ok(position) = Position::from_fen(text) {
        return Ok(vec![Document::new(Game::new(&position))]);
    }
    Ok(chess::read_games(text, MAX_GAMES)?)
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
    fn refuses_text_that_is_not_chess() {
        assert!(matches!(read_text("hello"), Err(Error::Chess(chess::Error::NoGame))));
    }
}
