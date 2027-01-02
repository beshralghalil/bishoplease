use std::{
    path::{Path, PathBuf},
    time::Duration,
};

use chess::Position;
use fsrs::{FSRS, MemoryState};
use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{Error, Exercise, Kind, Mistake, puzzles::Puzzle};

pub(crate) const DAY: i64 = 86_400;

/// Each one brings the file from one version to the next. Only ever add to the end.
const STEPS: [&str; 2] = [
    "
    CREATE TABLE cards (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        content TEXT NOT NULL,
        source INTEGER,
        stability REAL,
        stability_fast REAL,
        difficulty REAL,
        reviewed INTEGER,
        due INTEGER,
        UNIQUE (kind, key)
    );
    CREATE INDEX cards_due ON cards (due);
    CREATE TABLE answers (
        at INTEGER NOT NULL,
        kind TEXT NOT NULL,
        key TEXT NOT NULL,
        correct INTEGER NOT NULL,
        fresh INTEGER NOT NULL
    );
    CREATE INDEX answers_at ON answers (at);
    ",
    "CREATE TABLE rushes (mode TEXT NOT NULL, score INTEGER NOT NULL, at INTEGER NOT NULL)",
];

/// Your progress, in one SQLite file. Puzzles are in a second one that can be replaced.
#[derive(Debug, Clone)]
pub struct Training {
    folder: PathBuf,
    /// The accounts whose mistakes to train.
    accounts: Vec<i64>,
    /// Games in them that are left out.
    hidden: Vec<i64>,
}

/// How you did on a card. The first answer of the day counts.
#[derive(Debug, Clone, Deserialize)]
pub struct Answer {
    pub kind: Kind,
    pub key: String,
    pub correct: bool,
    /// The chance to still know it when it comes back, from 0 to 1.
    pub retention: f32,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Totals {
    /// Ready to use offline.
    pub puzzles: usize,
    /// Puzzles you got wrong once.
    pub failed: usize,
    pub mistakes: usize,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Day {
    pub right: u32,
    pub wrong: u32,
}

struct Card {
    id: i64,
    memory: Option<MemoryState>,
    reviewed: i64,
    due: i64,
}

impl Training {
    pub fn new(folder: PathBuf, accounts: Vec<i64>, hidden: Vec<i64>) -> Self {
        Self { folder, accounts, hidden }
    }

    /// An SQL condition: mistakes only from these accounts, and not from hidden games.
    fn own(&self) -> String {
        let list = |ids: &[i64]| ids.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
        format!(
            "CASE WHEN kind = 'mistake' THEN source IN ({})
                 AND content ->> 'game' NOT IN ({}) ELSE TRUE END",
            list(&self.accounts),
            list(&self.hidden)
        )
    }

    pub(crate) fn folder(&self) -> &Path {
        &self.folder
    }

    pub(crate) fn connect(&self) -> Result<Connection, Error> {
        std::fs::create_dir_all(&self.folder)?;
        let mut connection = Connection::open(self.folder.join("training.db"))?;
        connection.busy_timeout(Duration::from_secs(10))?;
        connection.pragma_update(None, "journal_mode", "WAL")?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        let version = |connection: &Connection| {
            connection.query_row("PRAGMA user_version", [], |row| row.get::<_, usize>(0))
        };
        if version(&connection)? < STEPS.len() {
            let change =
                connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            // Read again, because two connections may get here together.
            for step in STEPS.iter().skip(version(&change)?) {
                change.execute_batch(step)?;
            }
            change.pragma_update(None, "user_version", STEPS.len())?;
            change.commit()?;
        }
        Ok(connection)
    }

    /// Plans the next review. `now` is in seconds since 1970.
    pub fn answer(&self, answer: &Answer, now: i64) -> Result<(), Error> {
        let Answer { kind, key, correct, retention } = answer;
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        let find = |change: &Connection| {
            let sql = "SELECT id, stability, stability_fast, difficulty, reviewed, due
                       FROM cards WHERE kind = ? AND key = ?";
            change.query_row(sql, params![kind, key], read_card).optional()
        };
        let mut card = find(&change)?;
        let is_fresh = card.as_ref().is_none_or(|card| card.memory.is_none());
        change.execute(
            "INSERT INTO answers VALUES (?, ?, ?, ?, ?)",
            params![now, kind, key, correct, is_fresh],
        )?;
        if card.is_none() {
            let content = match kind {
                Kind::Opening => Some(String::new()),
                // A puzzle you solve at once does not need to come back.
                Kind::Puzzle if !correct => {
                    let puzzle = self.puzzle(key)?;
                    puzzle.map(|puzzle| serde_json::to_string(&puzzle)).transpose()?
                }
                _ => None,
            };
            if let Some(content) = content {
                let sql = "INSERT INTO cards (kind, key, content) VALUES (?, ?, ?)";
                change.execute(sql, params![kind, key, content])?;
                card = find(&change)?;
            }
        }
        if let Some(card) = card
            && now - card.reviewed > DAY / 2
            // Knowing it early says little.
            && !(*correct && card.due > now + DAY)
        {
            let days = (now - card.reviewed) as f32 / DAY as f32;
            let elapsed = if card.memory.is_some() { days } else { 0.0 };
            let retention = retention.clamp(0.7, 0.98);
            let next =
                FSRS::default().next_states_with_elapsed_days(card.memory, retention, elapsed)?;
            let next = if *correct { next.good } else { next.again };
            let due = now + next.interval.round().max(1.0) as i64 * DAY;
            let MemoryState { stability, stability_fast, difficulty } = next.memory;
            change.execute(
                "UPDATE cards SET stability = ?, stability_fast = ?, difficulty = ?, reviewed = ?,
                 due = ? WHERE id = ?",
                params![stability, stability_fast, difficulty, now, due, card.id],
            )?;
        }
        Ok(change.commit()?)
    }

    /// Remembers your mistakes in a game. `source` is the account it is from.
    pub fn add_mistakes(&self, source: i64, mistakes: &[Mistake]) -> Result<(), Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        for mistake in mistakes {
            let key = Position::from_fen(&mistake.fen)?.key().to_string();
            change.execute(
                "INSERT OR IGNORE INTO cards (kind, key, content, source) VALUES (?, ?, ?, ?)",
                params![Kind::Mistake, key, serde_json::to_string(mistake)?, source],
            )?;
        }
        Ok(change.commit()?)
    }

    /// Drops the mistakes from an account that was removed.
    pub fn forget(&self, source: i64) -> Result<(), Error> {
        self.connect()?.execute("DELETE FROM cards WHERE source = ?", [source])?;
        Ok(())
    }

    pub fn totals(&self) -> Result<Totals, Error> {
        let connection = self.connect()?;
        let count = |kind| {
            let sql = format!("SELECT count(*) FROM cards WHERE kind = ? AND {}", self.own());
            connection.query_row(&sql, [kind], |row| row.get(0))
        };
        Ok(Totals {
            puzzles: self.puzzle_count()?,
            failed: count(Kind::Puzzle)?,
            mistakes: count(Kind::Mistake)?,
        })
    }

    /// The endgames and missed wins that went well at least once.
    pub fn solved_endgames(&self) -> Result<Vec<String>, Error> {
        let connection = self.connect()?;
        let mut keys = connection
            .prepare("SELECT DISTINCT key FROM answers WHERE kind = ? AND correct ORDER BY key")?;
        let keys = keys.query_map([Kind::Endgame], |row| row.get(0))?;
        Ok(keys.collect::<Result<_, _>>()?)
    }

    /// How many answers were right and wrong on each of the last days, the oldest first.
    /// `day` is when today began, in seconds since 1970.
    pub fn progress(&self, day: i64, days: usize) -> Result<Vec<Day>, Error> {
        let connection = self.connect()?;
        let mut found = vec![Day::default(); days];
        let mut query = connection.prepare(
            "SELECT (?1 + ?2 - 1 - at) / ?2, sum(correct), count(*) FROM answers
             WHERE at >= ?1 - ?2 * (?3 - 1) AND at < ?1 + ?2 GROUP BY 1",
        )?;
        let mut rows = query.query(params![day, DAY, days])?;
        while let Some(row) = rows.next()? {
            let (ago, right, all) = (row.get::<_, usize>(0)?, row.get(1)?, row.get::<_, u32>(2)?);
            if let Some(day) = days.checked_sub(ago + 1).and_then(|index| found.get_mut(index)) {
                *day = Day { right, wrong: all - right };
            }
        }
        Ok(found)
    }

    /// Failed puzzles or mistakes, whether they are due or not. The shakiest come first.
    pub fn practise(&self, kind: Kind, count: usize) -> Result<Vec<Exercise>, Error> {
        self.cards(kind, "TRUE ORDER BY coalesce(stability, 0), random()", count)
    }

    /// `rest` is the end of an SQL query. Cards that no longer make sense are left out.
    pub(crate) fn cards(
        &self,
        kind: Kind,
        rest: &str,
        count: usize,
    ) -> Result<Vec<Exercise>, Error> {
        let connection = self.connect()?;
        let sql = format!(
            "SELECT content FROM cards WHERE kind = ? AND {} AND {rest} LIMIT ?",
            self.own()
        );
        let mut cards = connection.prepare(&sql)?;
        let cards = cards.query_map(params![kind, count], |row| row.get::<_, String>(0))?;
        let mut exercises = Vec::new();
        for content in cards {
            let content = content?;
            exercises.extend(match kind {
                Kind::Puzzle => serde_json::from_str::<Puzzle>(&content)?.exercise(),
                Kind::Mistake => serde_json::from_str::<Mistake>(&content)?.exercise(),
                Kind::Opening | Kind::Master | Kind::Endgame => None,
            });
        }
        Ok(exercises)
    }
}

fn read_card(row: &Row<'_>) -> rusqlite::Result<Card> {
    let memory = match (row.get(1)?, row.get(2)?, row.get(3)?) {
        (Some(stability), Some(stability_fast), Some(difficulty)) => {
            Some(MemoryState { stability, stability_fast, difficulty })
        }
        _ => None,
    };
    let time = |at| Ok::<_, rusqlite::Error>(row.get::<_, Option<i64>>(at)?.unwrap_or(0));
    Ok(Card { id: row.get(0)?, memory, reviewed: time(4)?, due: time(5)? })
}

#[cfg(test)]
pub(crate) mod tests {
    use chess::Score;

    use super::*;

    pub const NOW: i64 = 1_800_000_000;

    pub fn training() -> (tempfile::TempDir, Training) {
        let folder = tempfile::tempdir().unwrap();
        let training = Training::new(folder.path().join("data"), vec![1], vec![]);
        (folder, training)
    }

    pub fn mistake(fen: &str, best: &str) -> Mistake {
        Mistake {
            fen: fen.to_owned(),
            san: "h4".into(),
            best: best.to_owned(),
            score: Score::Centipawns(20),
            depth: 12,
            game: 7,
            title: "Ann vs Bob".into(),
        }
    }

    pub fn answer(training: &Training, kind: Kind, key: &str, correct: bool, now: i64) {
        let answer = Answer { kind, key: key.to_owned(), correct, retention: 0.9 };
        training.answer(&answer, now).unwrap();
    }

    fn due_in_days(training: &Training, key: &str, now: i64) -> i64 {
        let sql = "SELECT due FROM cards WHERE key = ?";
        let due: i64 = training.connect().unwrap().query_row(sql, [key], |row| row.get(0)).unwrap();
        (due - now) / DAY
    }

    #[test]
    fn known_cards_wait_longer_each_time_and_failed_ones_come_back_tomorrow() {
        let (_folder, training) = training();
        let mut now = NOW;
        let mut waits = Vec::new();
        for _ in 0..4 {
            answer(&training, Kind::Opening, "white:1", true, now);
            waits.push(due_in_days(&training, "white:1", now));
            now += waits.last().unwrap() * DAY;
        }
        assert!(waits[0] >= 1 && waits.is_sorted() && waits[3] > waits[0] * 4, "{waits:?}");
        answer(&training, Kind::Opening, "white:1", false, now);
        let wait = due_in_days(&training, "white:1", now);
        assert!(wait < waits[3] / 4, "{wait} after {waits:?}");
    }

    #[test]
    fn mistakes_in_hidden_games_are_not_asked() {
        let (_folder, mut training) = training();
        let fen = Position::default().fen();
        training.add_mistakes(1, &[mistake(&fen, "e2e4")]).unwrap();
        answer(&training, Kind::Opening, "white:1", true, NOW);
        assert_eq!(training.totals().unwrap().mistakes, 1);
        training.hidden = vec![7];
        assert_eq!(training.totals().unwrap().mistakes, 0);
        assert!(training.practise(Kind::Mistake, 5).unwrap().is_empty());
    }

    #[test]
    fn counts_the_answers_of_each_day() {
        let (_folder, training) = training();
        for (key, correct, at) in [
            ("1", true, NOW),
            ("2", false, NOW + DAY - 1),
            ("1", true, NOW - 1),
            ("3", true, NOW - 2 * DAY),
            ("4", true, NOW - 2 * DAY - 1),
        ] {
            answer(&training, Kind::Opening, key, correct, at);
        }
        let day = |right, wrong| Day { right, wrong };
        assert_eq!(training.progress(NOW, 3).unwrap(), [day(1, 0), day(1, 0), day(1, 1)]);
    }

    #[test]
    fn only_the_first_answer_of_the_day_counts() {
        let (_folder, training) = training();
        answer(&training, Kind::Opening, "white:1", false, NOW);
        let wait = due_in_days(&training, "white:1", NOW);
        answer(&training, Kind::Opening, "white:1", true, NOW + 60);
        assert_eq!(due_in_days(&training, "white:1", NOW), wait);
    }

    #[test]
    fn knowing_a_card_early_changes_nothing() {
        let (_folder, training) = training();
        for days in [0, 5] {
            answer(&training, Kind::Opening, "white:1", true, NOW + days * DAY);
        }
        let wait = due_in_days(&training, "white:1", NOW);
        assert!(wait > 8, "{wait}");
        answer(&training, Kind::Opening, "white:1", true, NOW + 6 * DAY);
        assert_eq!(due_in_days(&training, "white:1", NOW), wait);
    }

    #[test]
    fn mistakes_go_with_their_account() {
        let (_folder, training) = training();
        let start = Position::default().fen();
        let known = mistake(&start, "e2e4");
        training.add_mistakes(1, &[known.clone(), known]).unwrap();
        assert_eq!(training.totals().unwrap().mistakes, 1);
        let exercise = training.practise(Kind::Mistake, 9).unwrap().remove(0);
        assert_eq!((exercise.steps[0].played.san.as_str(), exercise.from), ("e4", 0));
        training.forget(2).unwrap();
        assert_eq!(training.totals().unwrap().mistakes, 1);
        training.forget(1).unwrap();
        assert_eq!(training.totals().unwrap().mistakes, 0);
        // It may be on screen while it is removed.
        answer(&training, Kind::Mistake, &exercise.key, false, NOW);
        assert_eq!(training.totals().unwrap(), Totals::default());
    }

    #[test]
    fn endgames_are_only_remembered_when_solved() {
        let (_folder, training) = training();
        for (key, correct) in [("rook", false), ("queen", true), ("queen", false)] {
            answer(&training, Kind::Endgame, key, correct, NOW);
        }
        assert_eq!(training.solved_endgames().unwrap(), ["queen"]);
        assert!(training.practise(Kind::Endgame, 9).unwrap().is_empty());
    }
}
