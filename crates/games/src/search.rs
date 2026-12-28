use chess::Position;
use rusqlite::{Row, ToSql, named_params, params_from_iter};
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
    Person(i64),
}

impl Scope {
    fn condition(self) -> String {
        match self {
            Self::All => "TRUE".into(),
            Self::Accounts => "id IN (SELECT id FROM own)".into(),
            Self::Databases => "source IN (SELECT id FROM sources WHERE kind = 'database')".into(),
            Self::Person(id) => format!("source IN (SELECT id FROM sources WHERE person = {id})"),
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

/// A game that must not be compared with itself.
#[derive(Debug, Clone, Copy, Default)]
pub struct Itself<'a> {
    pub id: Option<i64>,
    /// The file it was saved to.
    pub saved: Option<&'a str>,
    /// The other sources may have it too, with the same names and the same end.
    pub white: &'a str,
    pub black: &'a str,
}

/// Where a game leaves what others played.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Novelty {
    /// How many moves of the line were played before, counted by one side at a time.
    pub known: usize,
    /// The games that got to the position before the new move.
    pub games: u64,
}

impl Games {
    /// The first position of a line that no other game reached. `line` begins with the start.
    pub fn novelty(
        &self,
        line: &[Position],
        scope: Scope,
        itself: Itself<'_>,
    ) -> Result<Option<Novelty>, Error> {
        let (Some(last), connection) = (line.last(), self.connect()?) else { return Ok(None) };
        // Later positions than the new one only repeat the answer, so this asks one by one.
        let mut reached = connection.prepare(&format!(
            "SELECT count(*) FROM (
                 SELECT 1 FROM positions JOIN games ON games.id = game
                 WHERE key = :key AND NOT hidden AND {}
                     AND id IS NOT :id AND (saved IS NULL OR saved IS NOT :saved)
                     AND NOT (white = :white AND black = :black AND EXISTS (
                         SELECT 1 FROM positions AS ends
                         WHERE ends.key = :last AND ends.game = games.id AND ends.san = ''))
                 LIMIT :limit)",
            scope.condition()
        ))?;
        let mut count = |position: &Position, limit: i64| {
            reached.query_row(
                named_params! {
                    ":key": position.key(), ":id": itself.id, ":saved": itself.saved,
                    ":white": itself.white, ":black": itself.black, ":last": last.key(),
                    ":limit": limit,
                },
                |row| row.get::<_, u64>(0),
            )
        };
        for (known, pair) in line.windows(2).enumerate() {
            let [before, after] = pair else { continue };
            if count(after, 1)? == 0 {
                return Ok(Some(Novelty { known, games: count(before, -1)? }));
            }
        }
        Ok(None)
    }

    /// Newest first, a page at a time.
    pub fn search(&self, query: &Query) -> Result<Page, Error> {
        let scope = if query.source.is_some() { Scope::All } else { query.scope }.condition();
        let mut conditions = vec!["NOT hidden", &scope];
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
        let person = games.people().unwrap()[0].id;
        assert_eq!(count(Query { scope: Scope::Person(person), ..any() }), 2);
        assert_eq!(count(Query { scope: Scope::Person(person + 1), ..any() }), 0);
        assert_eq!(count(Query { player: "' OR 1=1 --".into(), ..any() }), 0);
        assert_eq!(games.search(&any()).unwrap().games[0].played, "2026-12-25 08:00:00");
    }

    #[test]
    fn finds_the_first_new_move() {
        let (_folder, games, _) = games();
        let line = |moves: &[&str]| {
            let mut line = vec![Position::default()];
            for san in moves {
                let fen = line.last().unwrap().play_text(san).unwrap().fen;
                line.push(Position::from_fen(&fen).unwrap());
            }
            line
        };
        let find = |moves: &[&str], itself| {
            let found = games.novelty(&line(moves), Scope::All, itself).unwrap();
            found.map(|Novelty { known, games }| (known, games))
        };
        let nobody = Itself::default();
        assert_eq!(find(&["e4", "c5", "Nf3", "Nc6", "Bb5"], nobody), Some((4, 2)));
        assert_eq!(find(&["e4", "c5", "Nf3"], nobody), None);
        assert_eq!(find(&[], nobody), None);
        // The game itself is in there, but it says nothing.
        let itself = Itself { white: "Ann", black: "bob", ..nobody };
        let ann = ["e4", "c5", "Nf3", "Nc6"];
        assert_eq!(find(&ann, nobody), None);
        assert_eq!(find(&ann, itself), Some((0, 1)));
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
