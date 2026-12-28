//! Games against the clock, such as the puzzle sprint. Only the scores are kept.

use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{
    ToSql, params,
    types::{Assign, FromSql, FromSqlError, FromSqlResult, ValueRef},
};
use serde::{Deserialize, Serialize};

use crate::{Error, Training};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Mode {
    /// Minutes.
    Three,
    Five,
    /// Without a clock, until three mistakes.
    Survival,
    /// Until the first mistake.
    Streak,
    /// Finding squares by their name.
    Coordinates,
    /// Questions about squares and moves, without a board.
    Vision,
}

impl Mode {
    const ALL: [(Self, &str); 6] = [
        (Self::Three, "three"),
        (Self::Five, "five"),
        (Self::Survival, "survival"),
        (Self::Streak, "streak"),
        (Self::Coordinates, "coordinates"),
        (Self::Vision, "vision"),
    ];
}

impl ToSql for Mode {
    fn to_sql(&self, target: Assign) -> rusqlite::Result<()> {
        let name = Self::ALL.iter().find(|(mode, _)| mode == self).map_or("", |(_, name)| name);
        name.to_sql(target)
    }
}

impl FromSql for Mode {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = value.as_str()?;
        let found = Self::ALL.iter().find(|(_, name)| *name == text);
        found.map(|(mode, _)| *mode).ok_or(FromSqlError::InvalidType)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Best {
    pub mode: Mode,
    pub score: u32,
}

impl Training {
    pub fn keep_sprint(&self, mode: Mode, score: u32) -> Result<(), Error> {
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
        self.connect()?.execute(
            "INSERT INTO rushes (mode, score, at) VALUES (?, ?, ?)",
            params![mode, score, now.as_secs().cast_signed()],
        )?;
        Ok(())
    }

    pub fn sprint_bests(&self) -> Result<Vec<Best>, Error> {
        let connection = self.connect()?;
        let mut bests = connection.prepare("SELECT mode, max(score) FROM rushes GROUP BY mode")?;
        let bests =
            bests.query_map([], |row| Ok(Best { mode: row.get(0)?, score: row.get(1)? }))?;
        Ok(bests.collect::<Result<_, _>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::training;

    #[test]
    fn keeps_the_best_score_of_each_kind() {
        let (_folder, training) = training();
        assert_eq!(training.sprint_bests().unwrap(), []);
        for (mode, score) in
            [(Mode::Three, 4), (Mode::Three, 9), (Mode::Three, 7), (Mode::Streak, 2)]
        {
            training.keep_sprint(mode, score).unwrap();
        }
        let bests = training.sprint_bests().unwrap();
        assert_eq!(bests.len(), 2);
        assert!(bests.contains(&Best { mode: Mode::Three, score: 9 }));
    }

    #[test]
    fn an_older_file_gets_a_place_for_scores() {
        let (_folder, training) = training();
        let old = "DROP TABLE rushes; PRAGMA user_version = 1;";
        training.connect().unwrap().execute_batch(old).unwrap();
        training.keep_sprint(Mode::Five, 1).unwrap();
        assert_eq!(training.sprint_bests().unwrap().len(), 1);
    }
}
