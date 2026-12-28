use chess::Position;
use rusqlite::{Row, ToSql, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::{Error, Games};

const PAGE: usize = 100;
const ANYWHERE: &str =
    "instr(lower(concat_ws(char(10), white, black, opening, event, played)), ?) > 0";

/// Whose games to look at.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Scope {
    #[default]
    All,
    /// Of the active person.
    Accounts,
    Databases,
}

impl Scope {
    fn condition(self) -> &'static str {
        match self {
            Self::All => "TRUE",
            Self::Accounts => "id IN (SELECT id FROM own)",
            Self::Databases => "source IN (SELECT id FROM sources WHERE kind = 'database')",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Outcome {
    White,
    Black,
    Draw,
    /// By you. Only games from your accounts have these two.
    Won,
    Lost,
}

/// Everything that is set must match.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Query {
    pub scope: Scope,
    /// Only this account or database, whatever the scope is.
    pub source: Option<i64>,
    /// Somewhere in the players, the opening, the event or the day. Every word must be there.
    pub text: String,
    pub player: String,
    pub event: String,
    pub opening: String,
    /// Both players have at least this rating.
    pub min_rating: Option<u16>,
    pub outcome: Option<Outcome>,
    /// Games that reached this position, in any move order.
    pub fen: Option<String>,
    pub skip: usize,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Found {
    pub id: i64,
    pub source: i64,
    pub white: String,
    pub black: String,
    pub white_elo: Option<u16>,
    pub black_elo: Option<u16>,
    pub white_title: Option<String>,
    pub black_title: Option<String>,
    pub event: String,
    /// `2026-12-24 11:41:27` in UTC, or empty.
    pub played: String,
    pub result: String,
    pub speed: String,
    pub opening: String,
    pub you: Option<String>,
    /// Of you, if the game was reviewed.
    pub accuracy: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct Page {
    pub total: usize,
    pub games: Vec<Found>,
}

/// A move people played in a position, and how their games ended.
#[derive(Debug, PartialEq, Serialize)]
pub struct Next {
    pub san: String,
    pub white: u64,
    pub draws: u64,
    pub black: u64,
    /// The average of the players.
    pub rating: Option<u16>,
}

impl Games {
    /// Newest first, a page at a time.
    pub fn search(&self, query: &Query) -> Result<Page, Error> {
        let any = query.source.map(|_| "TRUE");
        let mut conditions = vec!["NOT hidden", any.unwrap_or_else(|| query.scope.condition())];
        let mut values: Vec<Box<dyn ToSql>> = Vec::new();
        let mut add = |condition, value: Box<dyn ToSql>| {
            conditions.push(condition);
            values.push(value);
        };
        if let Some(source) = query.source {
            add("source = ?", Box::new(source));
        }
        let contains = |text: &str| Box::new(text.trim().to_lowercase());
        for word in query.text.split_whitespace() {
            add(ANYWHERE, contains(word));
        }
        if !query.player.trim().is_empty() {
            add("instr(lower(white || char(10) || black), ?) > 0", contains(&query.player));
        }
        if !query.event.trim().is_empty() {
            add("instr(lower(event), ?) > 0", contains(&query.event));
        }
        if !query.opening.trim().is_empty() {
            add("instr(lower(opening), ?) > 0", contains(&query.opening));
        }
        if let Some(rating) = query.min_rating {
            add("min(white_elo, black_elo) >= ?", Box::new(rating));
        }
        if let Some(fen) = &query.fen {
            let key = Position::from_fen(fen)?.key();
            add("id IN (SELECT game FROM positions WHERE key = ?)", Box::new(key));
        }
        conditions.extend(query.outcome.map(|outcome| match outcome {
            Outcome::White => "result = '1-0'",
            Outcome::Black => "result = '0-1'",
            Outcome::Draw => "result = '1/2-1/2'",
            Outcome::Won => WON,
            Outcome::Lost => LOST,
        }));

        let filter = conditions.join(" AND ");
        let connection = self.connect()?;
        // Text is slow to compare, so then one pass finds the page and the number of matches. Without
        // it the index has the page at once.
        let texts = [&query.text, &query.player, &query.event, &query.opening];
        let once = if texts.iter().all(|text| text.trim().is_empty()) { "NOT" } else { "" };
        let mut page = connection.prepare(&format!(
            "WITH hits AS {once} MATERIALIZED (SELECT id, played FROM games WHERE {filter})
             SELECT games.*, (SELECT count(*) FROM hits) AS total,
                 (SELECT accuracy FROM reviews WHERE game = games.id) AS accuracy
             FROM (SELECT id FROM hits ORDER BY played DESC, id DESC LIMIT {PAGE} OFFSET {}) AS page
                 JOIN games ON games.id = page.id
             ORDER BY games.played DESC, games.id DESC",
            query.skip
        ))?;
        let mut total = 0;
        let games = page.query_map(params_from_iter(&values), |row| {
            total = row.get("total")?;
            found(row)
        })?;
        let games = games.collect::<Result<_, _>>()?;
        Ok(Page { total, games })
    }

    pub fn explore(&self, fen: &str, scope: Scope) -> Result<Vec<Next>, Error> {
        let key = Position::from_fen(fen)?.key();
        let connection = self.connect()?;
        let mut moves = connection.prepare(&format!(
            "SELECT san, sum(result = '1-0'), sum(result = '1/2-1/2'), sum(result = '0-1'),
                 CAST(avg((white_elo + black_elo) / 2) AS INTEGER)
             FROM positions JOIN games ON games.id = game
             WHERE key = ? AND san <> '' AND NOT hidden AND {} GROUP BY san ORDER BY count(*) DESC",
            scope.condition()
        ))?;
        let moves = moves.query_map([key], |row| {
            Ok(Next {
                san: row.get(0)?,
                white: row.get(1)?,
                draws: row.get(2)?,
                black: row.get(3)?,
                rating: row.get(4)?,
            })
        })?;
        Ok(moves.collect::<Result<_, _>>()?)
    }
}

pub(crate) const WON: &str =
    "((you = 'white' AND result = '1-0') OR (you = 'black' AND result = '0-1'))";
pub(crate) const LOST: &str =
    "((you = 'white' AND result = '0-1') OR (you = 'black' AND result = '1-0'))";

fn found(row: &Row<'_>) -> rusqlite::Result<Found> {
    Ok(Found {
        id: row.get("id")?,
        source: row.get("source")?,
        white: row.get("white")?,
        black: row.get("black")?,
        white_elo: row.get("white_elo")?,
        black_elo: row.get("black_elo")?,
        white_title: row.get("white_title")?,
        black_title: row.get("black_title")?,
        event: row.get("event")?,
        played: row.get("played")?,
        result: row.get("result")?,
        speed: row.get("speed")?,
        opening: row.get("opening")?,
        you: row.get("you")?,
        accuracy: row.get("accuracy")?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::games;

    #[test]
    fn finds_games_by_what_is_in_them() {
        let (_folder, games, bob) = games();
        let count = |query: Query| games.search(&query).unwrap().total;
        let any = Query::default;
        assert_eq!(count(any()), 2);
        assert_eq!(count(Query { player: " ANN".into(), ..any() }), 1);
        assert_eq!(count(Query { text: "sicilian ANN".into(), ..any() }), 1);
        assert_eq!(count(Query { text: "sicilian nobody".into(), ..any() }), 0);
        assert_eq!(count(Query { event: "blitz".into(), ..any() }), 1);
        assert_eq!(count(Query { opening: "sicilian".into(), ..any() }), 2);
        assert_eq!(count(Query { min_rating: Some(1500), ..any() }), 1);
        assert_eq!(count(Query { outcome: Some(Outcome::Lost), ..any() }), 1);
        assert_eq!(count(Query { outcome: Some(Outcome::Won), ..any() }), 0);
        assert_eq!(count(Query { scope: Scope::Databases, ..any() }), 0);
        assert_eq!(count(Query { source: Some(bob), ..any() }), 2);
        assert_eq!(count(Query { player: "' OR 1=1 --".into(), ..any() }), 0);
        assert_eq!(games.search(&any()).unwrap().games[0].played, "2026-12-25 08:00:00");
    }

    #[test]
    fn finds_a_position_in_any_move_order() {
        let (_folder, games, _) = games();
        let after = |moves: &[&str]| {
            let moves: Vec<_> = moves.iter().map(ToString::to_string).collect();
            Position::default().line(&moves).pop().unwrap().fen
        };
        let fen = after(&["g1f3", "c7c5", "e2e4", "b8c6"]);
        let query = Query { fen: Some(fen.clone()), ..Query::default() };
        assert_eq!(games.search(&query).unwrap().total, 2);
        // The first game ends there, so only the second has a next move.
        let explored = games.explore(&fen, Scope::Accounts).unwrap();
        assert_eq!(
            explored,
            [Next { san: "d4".into(), white: 0, draws: 1, black: 0, rating: Some(1505) }]
        );
        assert_eq!(games.explore(&fen, Scope::Databases).unwrap(), []);
        assert!(games.explore("nonsense", Scope::All).is_err());
    }
}
