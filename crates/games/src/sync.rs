//! What your phone and your computer tell each other about your accounts and reviews. SQLite
//! writes and reads the lists itself, as JSON. Nothing is ever taken away.

use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::{Cache, Error, Games};

/// Newest engine answers to send. About 5 MB.
const EVALS: u32 = 20_000;

/// Lists of rows. Ids differ on each device, so rows name accounts and games by their links.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Shared {
    accounts: String,
    reviews: String,
}

impl Games {
    pub fn share(&self) -> Result<Shared, Error> {
        let connection = self.connect()?;
        let read = |sql| connection.query_row(sql, [], |row| row.get(0));
        Ok(Shared {
            accounts: read(
                "SELECT json_group_array(json_array(kind, sources.name, rules, people.name, active))
                 FROM sources JOIN people ON people.id = person",
            )?,
            reviews: read(
                "SELECT json_group_array(json_array(kind, name, link, accuracy,
                     reviews.opening, middlegame, endgame, json((
                         SELECT json_group_array(json_array(fen, key, san, best, phase, reason))
                         FROM slips WHERE slips.game = games.id))))
                 FROM reviews JOIN games ON games.id = reviews.game
                     JOIN sources ON sources.id = source
                 WHERE link IS NOT NULL AND kind <> 'database'",
            )?,
        })
    }

    /// Adds what is new. Reviews need their game, so those of a new account come next time.
    /// Returns how many accounts are new.
    pub fn take(&self, shared: &Shared) -> Result<usize, Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        // Somebody who only has another name here is not added again.
        change.execute(
            "INSERT OR IGNORE INTO people (name)
             SELECT DISTINCT new.value ->> 3 FROM json_each(?) AS new WHERE NOT EXISTS (
                 SELECT 1 FROM sources WHERE kind = new.value ->> 0 AND name = new.value ->> 1)",
            [&shared.accounts],
        )?;
        let added = change.execute(
            "INSERT OR IGNORE INTO sources (kind, name, rules, person)
             SELECT new.value ->> 0, new.value ->> 1, new.value ->> 2, people.id
             FROM json_each(?) AS new JOIN people ON people.name = new.value ->> 3
             WHERE new.value ->> 0 IN ('lichess', 'chesscom')",
            [&shared.accounts],
        )?;
        change.execute(
            "UPDATE people SET active = 1 WHERE NOT EXISTS (SELECT 1 FROM people WHERE active)
                 AND name = (SELECT new.value ->> 3 FROM json_each(?) AS new
                     ORDER BY new.value ->> 4 DESC LIMIT 1)",
            [&shared.accounts],
        )?;
        change.execute(
            "CREATE TEMP TABLE fresh AS SELECT games.id AS game, new.value AS review
             FROM json_each(?) AS new
                 JOIN sources ON kind = new.value ->> 0 AND name = new.value ->> 1
                 JOIN games ON source = sources.id AND link = new.value ->> 2
             WHERE games.id NOT IN (SELECT game FROM reviews)",
            [&shared.reviews],
        )?;
        change.execute_batch(
            "INSERT OR IGNORE INTO reviews (game, accuracy, opening, middlegame, endgame)
                 SELECT game, review ->> 3, review ->> 4, review ->> 5, review ->> 6 FROM fresh;
             INSERT INTO slips SELECT game, slip.value ->> 0, slip.value ->> 1, slip.value ->> 2,
                     slip.value ->> 3, slip.value ->> 4, slip.value ->> 5
                 FROM fresh, json_each(review, '$[7]') AS slip;
             DROP TABLE fresh;",
        )?;
        change.commit()?;
        Ok(added)
    }
}

impl Cache {
    pub fn share(&self) -> Result<String, Error> {
        Ok(self.connect()?.query_row(
            "SELECT json_group_array(json_array(key, engine, time, eval, used))
             FROM (SELECT * FROM evals ORDER BY used DESC LIMIT ?)",
            [EVALS],
            |row| row.get(0),
        )?)
    }

    /// What is known here stays as it is.
    pub fn take(&self, evals: &str) -> Result<(), Error> {
        self.connect()?.execute(
            "INSERT OR IGNORE INTO evals (key, engine, time, eval, used)
             SELECT value ->> 0, value ->> 1, value ->> 2, value ->> 3, value ->> 4
             FROM json_each(?)",
            params![evals],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use chess::{Eval, Position, Score};

    use super::*;
    use crate::{Kind, Phase, Reason, Review, Slip};

    const PGN: &str = "[White \"Ann\"]\n[Black \"Bob\"]\n[Site \"https://lichess.org/abcdefgh\"]\n\
                       [Date \"2026.12.01\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";

    fn device() -> (tempfile::TempDir, Games) {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        (folder, games)
    }

    #[test]
    fn a_phone_learns_accounts_and_then_reviews() {
        let ((_one, computer), (_two, phone)) = (device(), device());
        let ann = computer.add_person("Ann").unwrap();
        // So the ids differ.
        computer.add_source(Kind::Database, "Masters", None).unwrap();
        let source = computer.add_source(Kind::Lichess, "ann", Some(ann)).unwrap();
        let read = |games: &Games, source| {
            games.import(source, PGN.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        };
        read(&computer, source);
        let fen = Position::default().fen();
        let slip = Slip {
            fen: fen.clone(),
            san: "f3".into(),
            best: "e4".into(),
            phase: Phase::Opening,
            reason: Reason::Other,
        };
        let review = Review {
            accuracy: Some(91.25),
            opening: 1,
            middlegame: 0,
            endgame: 0,
            slips: vec![slip],
        };
        let game = computer.last_id().unwrap();
        assert!(computer.keep_review(game, &review).unwrap());

        assert_eq!(phone.take(&computer.share().unwrap()).unwrap(), 1);
        assert_eq!(phone.people().unwrap(), computer.people().unwrap());
        assert_eq!(phone.own_accounts().unwrap().len(), 1);
        read(&phone, phone.own_accounts().unwrap()[0]);
        for _ in 0..2 {
            assert_eq!(phone.take(&computer.share().unwrap()).unwrap(), 0);
        }
        let patterns = phone.patterns().unwrap();
        assert_eq!((patterns.games, patterns.accuracy), (1, Some(91.25)));
        let slips: (i64, i64) = phone
            .connect()
            .unwrap()
            .query_row("SELECT count(*), key FROM slips", [], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap();
        assert_eq!(slips, (1, Position::default().key()));
    }

    #[test]
    fn a_renamed_person_is_not_added_twice() {
        let ((_one, computer), (_two, phone)) = (device(), device());
        for (games, name) in [(&computer, "Ann"), (&phone, "Me")] {
            let person = games.add_person(name).unwrap();
            games.add_source(Kind::ChessCom, "ann", Some(person)).unwrap();
        }
        assert_eq!(phone.take(&computer.share().unwrap()).unwrap(), 0);
        assert_eq!(phone.people().unwrap().len(), 1);
    }

    #[test]
    fn shares_what_engines_said() {
        let folder = tempfile::tempdir().unwrap();
        let [here, there] = ["a.db", "b.db"].map(|name| Cache::new(folder.path().join(name)));
        let position = Position::default();
        let eval = Eval::new(&position, Score::Centipawns(30), 20, vec!["e2e4".into()]);
        here.keep(&position, "Stockfish", 300, &eval).unwrap();
        there.take(&here.share().unwrap()).unwrap();
        assert_eq!(there.find(&position, "Stockfish", 300).unwrap(), Some(eval));
    }
}
