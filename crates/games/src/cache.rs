//! What engines said about positions, so nothing is worked out twice. Safe to delete.

use std::path::PathBuf;

use chess::{Eval, Position};
use rusqlite::{Connection, OptionalExtension, params};

use crate::{Error, Games, Judged, store::open};

/// How much is kept after a cleanup, so the next one is not needed at once.
const FULL: f64 = 0.9;

/// How long and how much to keep.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Limits {
    /// Since it was last used.
    pub days: u32,
    pub megabytes: u32,
}

/// One row for each position, in a file of its own.
#[derive(Debug, Clone)]
pub struct Cache {
    path: PathBuf,
}

impl Cache {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    fn connect(&self) -> Result<Connection, Error> {
        if let Some(folder) = self.path.parent() {
            std::fs::create_dir_all(folder)?;
        }
        let connection = open(&self.path)?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        connection.execute_batch(
            "CREATE TABLE IF NOT EXISTS evals (
                 key INTEGER PRIMARY KEY,
                 engine TEXT NOT NULL,
                 time INTEGER NOT NULL,
                 eval TEXT NOT NULL,
                 used INTEGER NOT NULL DEFAULT (unixepoch())
             );
             CREATE INDEX IF NOT EXISTS evals_used ON evals (used);",
        )?;
        Ok(connection)
    }

    /// The answer this engine gave with at least this much time, in milliseconds. Not one from
    /// before the next best moves were kept.
    pub fn find(
        &self,
        position: &Position,
        engine: &str,
        time: u32,
    ) -> Result<Option<Eval>, Error> {
        let sql = "SELECT eval FROM evals WHERE key = ? AND engine = ? AND time >= ?";
        let connection = self.connect()?;
        let found = connection
            .query_row(sql, params![position.key(), engine, time], |row| row.get::<_, String>(0));
        let found = found.optional()?.map(|text| read(&connection, position, &text)).transpose()?;
        let found = found.flatten().filter(|judged| judged.others.is_some());
        Ok(found.map(|judged| judged.eval(position)))
    }

    /// Every answer there is, whichever engine gave it.
    pub fn find_all(&self, positions: &[Position]) -> Result<Vec<Option<Eval>>, Error> {
        let connection = self.connect()?;
        let mut query = connection.prepare("SELECT eval FROM evals WHERE key = ?")?;
        let mut find = |position: &Position| {
            let found = query.query_row([position.key()], |row| row.get::<_, String>(0));
            let found = found.optional()?.map(|text| read(&connection, position, &text));
            Ok(found.transpose()?.flatten().map(|judged| judged.eval(position)))
        };
        positions.iter().map(&mut find).collect()
    }

    /// A short look does not replace a longer one by the same engine.
    pub fn keep(
        &self,
        position: &Position,
        engine: &str,
        time: u32,
        eval: &Eval,
    ) -> Result<(), Error> {
        let judged = Judged::new(position, eval);
        self.connect()?.execute(
            "INSERT INTO evals (key, engine, time, eval) VALUES (?, ?, ?, ?)
             ON CONFLICT DO UPDATE SET engine = excluded.engine, time = excluded.time,
                 eval = excluded.eval, used = unixepoch()
             WHERE excluded.engine <> engine OR excluded.time >= time",
            params![position.key(), engine, time, serde_json::to_string(&judged)?],
        )?;
        Ok(())
    }

    /// Drops what was not used for long, and then the oldest until the rest fits.
    pub fn clean(&self, limits: Limits) -> Result<(), Error> {
        if limits.days == 0 {
            return self.clear();
        }
        let connection = self.connect()?;
        let mut dropped = connection
            .execute("DELETE FROM evals WHERE used < unixepoch() - 86400 * ?", [limits.days])?;
        let most = f64::from(limits.megabytes) * 1e6;
        let used: f64 = connection.query_row(
            "SELECT 1.0 * (page_count - freelist_count) * page_size
             FROM pragma_page_count, pragma_freelist_count, pragma_page_size",
            [],
            |row| row.get(0),
        )?;
        if used > most {
            dropped += connection.execute(
                "DELETE FROM evals WHERE key IN (SELECT key FROM evals ORDER BY used
                 LIMIT (SELECT CAST(count(*) * ? AS INTEGER) FROM evals))",
                [1.0 - FULL * most / used],
            )?;
        }
        if dropped > 0 { shrink(&connection) } else { Ok(()) }
    }

    pub fn clear(&self) -> Result<(), Error> {
        let connection = self.connect()?;
        connection.execute("DELETE FROM evals", [])?;
        shrink(&connection)
    }

    /// In bytes.
    pub fn size(&self) -> Result<u64, Error> {
        let sql = "SELECT iif(EXISTS (SELECT 1 FROM evals), page_count * page_size, 0)
                   FROM pragma_page_count, pragma_page_size";
        Ok(self.connect()?.query_row(sql, [], |row| row.get(0))?)
    }

    /// Takes over what older versions kept with the games.
    pub fn adopt(&self, games: &Games) -> Result<(), Error> {
        let old = games.old_evals()?;
        if old.is_empty() {
            return Ok(());
        }
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        for judged in &old {
            change.execute(
                "INSERT OR IGNORE INTO evals (key, engine, time, eval) VALUES (?, '', 0, ?)",
                params![Position::from_fen(&judged.fen)?.key(), serde_json::to_string(judged)?],
            )?;
        }
        change.commit()?;
        games.forget_old_evals()
    }
}

fn read(connection: &Connection, position: &Position, text: &str) -> Result<Option<Judged>, Error> {
    // Not on every use, because writing is slower than reading.
    connection.execute(
        "UPDATE evals SET used = unixepoch() WHERE key = ? AND used < unixepoch() - 86400",
        [position.key()],
    )?;
    // Something unreadable is as good as nothing.
    Ok(serde_json::from_str(text).ok())
}

fn shrink(connection: &Connection) -> Result<(), Error> {
    connection.execute_batch("VACUUM; PRAGMA wal_checkpoint(TRUNCATE)")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use chess::{Candidate, Score};

    use super::*;

    const ENGINE: &str = "Fish 1";

    fn cache() -> (tempfile::TempDir, Cache) {
        let folder = tempfile::tempdir().unwrap();
        let cache = Cache::new(folder.path().join("evals.db"));
        (folder, cache)
    }

    /// The start and every position after one move.
    fn positions() -> Vec<Position> {
        let start = Position::default();
        let after = start.replies().into_iter().map(|reply| Position::from_fen(&reply.fen));
        after.chain([Ok(start.clone())]).collect::<Result<_, _>>().unwrap()
    }

    fn eval(position: &Position) -> Eval {
        Eval::new(position, Score::Centipawns(20), 12, vec!["e2e4".into(), "e7e5".into()])
    }

    #[test]
    fn answers_only_if_the_engine_looked_long_enough() {
        let (_folder, cache) = cache();
        let start = Position::default();
        assert_eq!(cache.find(&start, ENGINE, 100).unwrap(), None);
        cache.keep(&start, ENGINE, 200, &eval(&start)).unwrap();
        assert_eq!(cache.find(&start, ENGINE, 200).unwrap(), Some(eval(&start)));
        assert_eq!(cache.find(&start, ENGINE, 201).unwrap(), None);
        assert_eq!(cache.find(&start, "Fish 2", 200).unwrap(), None);
        cache.keep(&start, ENGINE, 100, &Eval { depth: 3, ..eval(&start) }).unwrap();
        assert_eq!(cache.find(&start, ENGINE, 200).unwrap(), Some(eval(&start)));
        assert_eq!(cache.find_all(&positions()).unwrap().iter().flatten().count(), 1);
    }

    #[test]
    fn asks_again_where_the_next_best_moves_are_missing() {
        let (_folder, cache) = cache();
        let start = Position::default();
        let next = Candidate { uci: "d2d4".into(), score: Score::Centipawns(18) };
        let full = eval(&start).with_others(vec![next]);
        cache.keep(&start, ENGINE, 200, &full).unwrap();
        assert_eq!(cache.find(&start, ENGINE, 200).unwrap(), Some(full));
        let old = "UPDATE evals SET eval = json_remove(eval, '$.o')";
        cache.connect().unwrap().execute(old, []).unwrap();
        assert_eq!(cache.find(&start, ENGINE, 200).unwrap(), None);
        // Good enough for a report.
        let known = cache.find_all(&[start]).unwrap().remove(0).unwrap();
        assert_eq!(known.second, Some(Score::Centipawns(18)));
    }

    #[test]
    fn drops_the_old_and_then_what_does_not_fit() {
        let (_folder, cache) = cache();
        for position in positions() {
            cache.keep(&position, ENGINE, 200, &eval(&position)).unwrap();
        }
        let left = || cache.find_all(&positions()).unwrap().iter().flatten().count();
        let connection = cache.connect().unwrap();
        let start = Position::default().key();
        connection.execute("UPDATE evals SET used = 0 WHERE key = ?", [start]).unwrap();
        cache.clean(Limits { days: 30, megabytes: 1 }).unwrap();
        assert_eq!(left(), 20);
        cache.clean(Limits { days: 30, megabytes: 0 }).unwrap();
        assert_eq!((left(), cache.size().unwrap()), (0, 0));

        cache.keep(&Position::default(), ENGINE, 200, &eval(&Position::default())).unwrap();
        assert!(cache.size().unwrap() > 0);
        cache.clean(Limits { days: 0, megabytes: 1 }).unwrap();
        assert_eq!(left(), 0);
    }
}
