//! What the engine found in your games, one after the other, and what they have in common.

use chess::{Document, Eval, Played, Position, ROOT, Score};
use rusqlite::{OptionalExtension, Row, ToSql, params, types::Assign};
use serde::{Deserialize, Serialize};

use crate::{Error, Games, Pace};

/// Shorter games say nothing.
const MIN_MOVES: usize = 20;
const LISTED: usize = 12;

/// The opening moves and the result of one of your games.
#[derive(Debug, Clone, PartialEq)]
pub struct OwnGame {
    pub id: i64,
    /// 1 for a win, a half for a draw.
    pub points: f32,
    pub moves: Vec<String>,
}

impl OwnGame {
    /// What `read` needs, from `games` or `own`.
    pub(crate) const COLUMNS: &str = "id, moves, CASE result WHEN '1/2-1/2' THEN 0.5
        WHEN iif(you = 'white', '1-0', '0-1') THEN 1.0 ELSE 0.0 END";

    pub(crate) fn read(row: &Row<'_>) -> rusqlite::Result<Self> {
        let moves: String = row.get(1)?;
        let moves = moves.split(' ').map(str::to_owned).collect();
        Ok(Self { id: row.get(0)?, points: row.get(2)?, moves })
    }
}

/// A game that waits for its review.
#[derive(Debug, Serialize)]
pub struct Pending {
    pub id: i64,
    pub source: i64,
    pub you: String,
    /// `Ann vs Bob, 2026-12-24`.
    pub title: String,
    /// Starts with the start position.
    pub line: Vec<Played>,
    /// Games that wait, with this one.
    pub left: usize,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Phase {
    Opening,
    Middlegame,
    Endgame,
}

/// What kind of mistake it was.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Reason {
    AllowedMate,
    MissedMate,
    LostPiece,
    MissedCapture,
    Other,
}

impl ToSql for Phase {
    fn to_sql(&self, target: Assign) -> rusqlite::Result<()> {
        match self {
            Self::Opening => "opening",
            Self::Middlegame => "middlegame",
            Self::Endgame => "endgame",
        }
        .to_sql(target)
    }
}

impl ToSql for Reason {
    fn to_sql(&self, target: Assign) -> rusqlite::Result<()> {
        match self {
            Self::AllowedMate => "allowedMate",
            Self::MissedMate => "missedMate",
            Self::LostPiece => "lostPiece",
            Self::MissedCapture => "missedCapture",
            Self::Other => "other",
        }
        .to_sql(target)
    }
}

/// A mistake or a blunder of yours.
#[derive(Debug, Clone, Deserialize)]
pub struct Slip {
    /// Before the move.
    pub fen: String,
    pub san: String,
    /// What the engine wanted, as people write it.
    pub best: String,
    pub phase: Phase,
    pub reason: Reason,
}

/// What the engine said about a position. Short names, because a game has a hundred of them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Judged {
    pub fen: String,
    #[serde(rename = "s")]
    pub score: Score,
    #[serde(rename = "d")]
    pub depth: u32,
    #[serde(rename = "m")]
    pub moves: Vec<String>,
    #[serde(rename = "n", default)]
    pub second: Option<Score>,
}

impl Judged {
    pub(crate) fn new(position: &Position, eval: &Eval) -> Self {
        let Eval { score, depth, moves, second, .. } = eval.clone();
        Self { fen: position.fen(), score, depth, moves, second }
    }

    pub(crate) fn eval(self, position: &Position) -> Eval {
        let Self { score, depth, moves, second, .. } = self;
        Eval { second, ..Eval::new(position, score, depth, moves) }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Review {
    pub accuracy: Option<f64>,
    /// How many moves you made in each part of the game.
    pub opening: u32,
    pub middlegame: u32,
    pub endgame: u32,
    pub slips: Vec<Slip>,
}

/// What your mistakes have in common.
#[derive(Debug, Default, Serialize)]
pub struct Patterns {
    pub games: usize,
    pub waiting: usize,
    pub accuracy: Option<f64>,
    pub phases: Vec<Rate>,
    pub reasons: Vec<Rate>,
    /// Per game, the worst first.
    pub openings: Vec<Rate>,
    /// By speed.
    pub paces: Vec<Pace>,
    /// The same bad move in the same position, in more than one game.
    pub repeated: Vec<Repeated>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Rate {
    pub name: String,
    pub you: Option<String>,
    pub slips: u32,
    /// Moves in this part of the game, or games with this opening. All mistakes for reasons.
    pub of: u32,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Repeated {
    pub fen: String,
    pub san: String,
    pub best: String,
    pub times: u32,
    /// The newest of the games.
    pub game: i64,
}

/// Those of the active person, with their games.
const SLIPS: &str = "slips JOIN own ON own.id = slips.game";
/// `Ann vs Bob, 2026-12-24`.
pub(crate) const TITLE: &str = "white || ' vs ' || black || ', ' || substr(played, 1, 10)";
const WAITS: &str = "id NOT IN (SELECT game FROM reviews)";

impl Games {
    /// Your games with one colour, the newest first. Only those from the usual start.
    pub fn own_games(&self, you: &str) -> Result<Vec<OwnGame>, Error> {
        let connection = self.connect()?;
        let mut games = connection.prepare(&format!(
            "SELECT {} FROM own WHERE you = ? AND fen IS NULL ORDER BY played DESC, id DESC",
            OwnGame::COLUMNS
        ))?;
        let games = games.query_map([you], OwnGame::read)?;
        Ok(games.collect::<Result<_, _>>()?)
    }

    /// The newest of your games without a review. `among` leaves out the older games, and
    /// `is_automatic` the accounts that are not reviewed by themselves.
    pub fn next_review(
        &self,
        among: Option<usize>,
        is_automatic: bool,
    ) -> Result<Option<Pending>, Error> {
        // SQLite reads a negative limit as none.
        let among = among.map_or(-1, |among| i64::try_from(among).unwrap_or(i64::MAX));
        loop {
            let connection = self.connect()?;
            let sql = format!(
                "SELECT id, source, you, {TITLE}, count(*) OVER () FROM (
                     SELECT * FROM own WHERE NOT (?2 AND source IN (
                         SELECT id FROM sources WHERE rules ->> 'skipReviews'))
                     ORDER BY played DESC, id DESC LIMIT ?1)
                 WHERE {WAITS} ORDER BY played DESC, id DESC LIMIT 1"
            );
            let next = connection.query_row(&sql, params![among, is_automatic], |row| {
                Ok(Pending {
                    id: row.get(0)?,
                    source: row.get(1)?,
                    you: row.get(2)?,
                    title: row.get(3)?,
                    line: Vec::new(),
                    left: row.get(4)?,
                })
            });
            let Some(mut next) = next.optional()? else { return Ok(None) };
            let game = chess::read_games(&self.game(next.id)?.pgn, 1)?.into_iter().next();
            next.line = game.map(|game| main_line(&game)).transpose()?.unwrap_or_default();
            if next.line.len() > MIN_MOVES {
                return Ok(Some(next));
            }
            let nothing =
                Review { accuracy: None, opening: 0, middlegame: 0, endgame: 0, slips: vec![] };
            self.keep_review(next.id, &nothing)?;
        }
    }

    /// Keeps nothing if the game was removed in the meantime. Returns whether it is still there.
    pub fn keep_review(&self, game: i64, review: &Review) -> Result<bool, Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        let kept = change.execute(
            "INSERT OR REPLACE INTO reviews (game, accuracy, opening, middlegame, endgame)
             SELECT id, ?, ?, ?, ? FROM games WHERE id = ?",
            params![review.accuracy, review.opening, review.middlegame, review.endgame, game],
        )?;
        if kept == 0 {
            return Ok(false);
        }
        for Slip { fen, san, best, phase, reason } in &review.slips {
            let key = Position::from_fen(fen)?.key();
            change.execute(
                "INSERT INTO slips VALUES (?, ?, ?, ?, ?, ?, ?)",
                params![game, fen, key, san, best, phase, reason],
            )?;
        }
        change.commit()?;
        Ok(true)
    }

    /// Before there was a cache, they were kept with the reviews.
    pub(crate) fn old_evals(&self) -> Result<Vec<Judged>, Error> {
        let connection = self.connect()?;
        let mut evals = connection.prepare("SELECT evals FROM reviews WHERE evals IS NOT NULL")?;
        let evals = evals.query_map([], |row| row.get::<_, String>(0))?;
        let evals = evals.collect::<Result<Vec<_>, _>>()?;
        let read = |text: &String| serde_json::from_str::<Vec<Judged>>(text).unwrap_or_default();
        Ok(evals.iter().flat_map(read).collect())
    }

    pub(crate) fn forget_old_evals(&self) -> Result<(), Error> {
        let sql = "UPDATE reviews SET evals = NULL WHERE evals IS NOT NULL";
        self.connect()?.execute(sql, [])?;
        Ok(())
    }

    pub fn patterns(&self) -> Result<Patterns, Error> {
        let connection = self.connect()?;
        let rates = |sql: &str| -> Result<Vec<Rate>, Error> {
            let mut query = connection.prepare(sql)?;
            let rows = query.query_map([], |row| {
                let (name, you) = (row.get(0)?, row.get(1)?);
                Ok(Rate { name, you, slips: row.get(2)?, of: row.get(3)? })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        };
        let (games, accuracy) = connection.query_row(
            "SELECT count(*), avg(accuracy) FROM own JOIN reviews ON game = id
             WHERE accuracy IS NOT NULL",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )?;
        let waiting = format!("SELECT count(*) FROM own WHERE {WAITS}");
        let waiting = connection.query_row(&waiting, [], |row| row.get(0))?;
        let phase = |name| {
            format!(
                "SELECT '{name}', NULL, (SELECT count(*) FROM {SLIPS} WHERE phase = '{name}'),
                 coalesce(sum(reviews.{name}), 0) FROM own JOIN reviews ON game = id"
            )
        };
        let phases = ["opening", "middlegame", "endgame"].map(phase).join(" UNION ALL ");
        let mut repeated = connection.prepare(&format!(
            "SELECT slips.fen, san, best, count(DISTINCT slips.game), slips.game, max(played)
             FROM {SLIPS} GROUP BY key, san
             HAVING count(DISTINCT slips.game) > 1 ORDER BY 4 DESC, 6 DESC LIMIT {LISTED}"
        ))?;
        // SQLite takes the other columns from the row that has the maximum.
        let repeated = repeated.query_map([], |row| {
            Ok(Repeated {
                fen: row.get("fen")?,
                san: row.get("san")?,
                best: row.get("best")?,
                times: row.get(3)?,
                game: row.get(4)?,
            })
        })?;
        Ok(Patterns {
            games,
            waiting,
            accuracy,
            phases: rates(&phases)?,
            reasons: rates(&format!(
                "SELECT reason, NULL, count(*), (SELECT count(*) FROM {SLIPS}) FROM {SLIPS}
                 GROUP BY 1 ORDER BY 3 DESC"
            ))?,
            openings: rates(&format!(
                "SELECT family, you, sum((SELECT count(*) FROM slips WHERE game = id)), count(*)
                 FROM own JOIN reviews ON game = id
                 WHERE accuracy IS NOT NULL AND family <> '' GROUP BY 1, 2
                 HAVING count(*) > 1 ORDER BY 1.0 * sum(
                     (SELECT count(*) FROM slips WHERE game = id)) / count(*) DESC LIMIT {LISTED}"
            ))?,
            paces: self.paces()?,
            repeated: repeated.collect::<Result<_, _>>()?,
        })
    }
}

fn main_line(document: &Document) -> Result<Vec<Played>, Error> {
    let game = document.game();
    let mut node = game.node(ROOT)?;
    let mut line = vec![node.played.clone()];
    while let Some(&child) = node.children.first() {
        node = game.node(child)?;
        line.push(node.played.clone());
    }
    Ok(line)
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use super::*;
    use crate::{Cache, Kind, store::tests::games};

    /// Ann's account with the same long game three times, and a short one.
    fn long_games() -> (tempfile::TempDir, Games, i64) {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let person = games.add_person("Ann").unwrap();
        let ann = games.add_source(Kind::Lichess, "ann", Some(person)).unwrap();
        let shuffle = "Nf3 Nf6 Ng1 Ng8 ".repeat(6);
        let game = |day: usize, moves: &str| {
            format!(
                "[White \"Ann\"]\n[Black \"Bob\"]\n[Date \"2026.12.0{day}\"]\n\
                 [Opening \"Reti Opening\"]\n[Result \"1-0\"]\n\n{moves} 1-0\n\n"
            )
        };
        let pgn = [game(1, &shuffle), game(2, &shuffle), game(3, &shuffle), game(4, "e4 e5")];
        games.import(ann, pgn.concat().as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        (folder, games, ann)
    }

    fn slip(phase: Phase, reason: Reason) -> Slip {
        let fen = Position::default().fen();
        Slip { fen, san: "Nf3".into(), best: "e4".into(), phase, reason }
    }

    fn judged() -> Judged {
        let score = Score::Centipawns(20);
        let (fen, moves) = (Position::default().fen(), vec!["e2e4".into()]);
        Judged { fen, score, depth: 12, moves, second: Some(Score::Centipawns(18)) }
    }

    fn review(slips: Vec<Slip>) -> Review {
        Review { accuracy: Some(80.0), opening: 10, middlegame: 2, endgame: 0, slips }
    }

    #[test]
    fn hands_out_every_long_game_once() {
        let (_folder, games, ann) = long_games();
        let first = games.next_review(None, false).unwrap().unwrap();
        assert_eq!((first.source, first.you.as_str(), first.left), (ann, "white", 3));
        assert_eq!(first.title, "Ann vs Bob, 2026-12-03");
        assert_eq!((first.line.len(), first.line[1].san.as_str()), (25, "Nf3"));
        // The newest game is a short one.
        assert!(games.next_review(Some(1), false).unwrap().is_none());
        assert_eq!(games.next_review(Some(3), false).unwrap().unwrap().left, 2);
        for _ in 0..3 {
            let id = games.next_review(None, false).unwrap().unwrap().id;
            assert!(games.keep_review(id, &review(vec![])).unwrap());
        }
        assert!(games.next_review(None, false).unwrap().is_none());
        assert_eq!(games.patterns().unwrap().games, 3);
        assert!(!games.keep_review(99, &review(vec![])).unwrap());
    }

    #[test]
    fn old_evals_move_to_the_cache() {
        let (folder, games, _) = long_games();
        let id = games.next_review(None, false).unwrap().unwrap().id;
        games.keep_review(id, &review(vec![])).unwrap();
        let old = serde_json::to_string(&[judged()]).unwrap();
        games.connect().unwrap().execute("UPDATE reviews SET evals = ?", [old]).unwrap();
        let cache = Cache::new(folder.path().join("evals.db"));
        cache.adopt(&games).unwrap();
        let found = cache.find_all(&[Position::default()]).unwrap().remove(0);
        assert_eq!(found.unwrap().san, ["e4"]);
        assert_eq!(games.old_evals().unwrap(), []);
    }

    #[test]
    fn finds_what_mistakes_have_in_common() {
        let (_folder, games, ann) = long_games();
        for slips in [
            vec![slip(Phase::Opening, Reason::LostPiece), slip(Phase::Middlegame, Reason::Other)],
            vec![slip(Phase::Opening, Reason::LostPiece)],
        ] {
            let id = games.next_review(None, false).unwrap().unwrap().id;
            games.keep_review(id, &review(slips)).unwrap();
        }
        let patterns = games.patterns().unwrap();
        assert_eq!((patterns.games, patterns.waiting, patterns.accuracy), (2, 1, Some(80.0)));
        let phases: Vec<_> = patterns.phases.iter().map(|rate| (rate.slips, rate.of)).collect();
        assert_eq!(phases, [(2, 20), (1, 4), (0, 0)]);
        assert_eq!(
            (patterns.reasons[0].name.as_str(), patterns.reasons[0].slips),
            ("lostPiece", 2)
        );
        assert_eq!((patterns.openings[0].slips, patterns.openings[0].of), (3, 2));
        assert_eq!((patterns.repeated.len(), patterns.repeated[0].times), (1, 2));

        games.remove_source(ann).unwrap();
        let patterns = games.patterns().unwrap();
        assert_eq!((patterns.games, patterns.repeated.len()), (0, 0));
    }

    #[test]
    fn own_games_know_how_they_ended() {
        let (_folder, games, _) = games();
        let points = |you| {
            let own = games.own_games(you).unwrap();
            own.iter().map(|game| (game.points, game.moves.len())).collect::<Vec<_>>()
        };
        assert_eq!((points("white"), points("black")), (vec![(0.5, 5)], vec![(0.0, 4)]));
    }
}
