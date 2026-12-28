//! What your phone and your computer tell each other about your training, as JSON that SQLite
//! writes and reads itself.

use games::Games;
use rusqlite::{Connection, params};
use serde::{Deserialize, Serialize};

use crate::{Error, Training};

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Shared {
    cards: String,
    answers: String,
    rushes: String,
}

impl Training {
    /// Mistakes belong to a game, which has another id on each device.
    fn beside(&self, games: &Games) -> Result<Connection, Error> {
        let connection = self.connect()?;
        connection.execute("ATTACH ? AS bulk", params![games.path().to_string_lossy()])?;
        Ok(connection)
    }

    pub fn share(&self, games: &Games) -> Result<Shared, Error> {
        let connection = self.beside(games)?;
        let read = |sql| connection.query_row(sql, [], |row| row.get(0));
        Ok(Shared {
            cards: read(
                "SELECT json_group_array(json_array(cards.kind, key, content, stability,
                     stability_fast, difficulty, reviewed, due, sources.kind, sources.name, link))
                 FROM cards LEFT JOIN bulk.sources ON sources.id = cards.source
                     LEFT JOIN bulk.games ON games.id =
                         CASE cards.kind WHEN 'mistake' THEN content ->> 'game' END",
            )?,
            answers: read(
                "SELECT json_group_array(json_array(at, kind, key, correct, fresh)) FROM answers",
            )?,
            rushes: read("SELECT json_group_array(json_array(mode, score, at)) FROM rushes")?,
        })
    }

    /// Whoever saw a card last knows best when to ask again. Mistakes whose game is not here yet
    /// come next time.
    pub fn take(&self, games: &Games, shared: &Shared) -> Result<(), Error> {
        let mut connection = self.beside(games)?;
        let change = connection.transaction()?;
        change.execute(
            "INSERT INTO cards (kind, key, content, source, stability, stability_fast, difficulty,
                 reviewed, due)
             SELECT new.value ->> 0, new.value ->> 1,
                 CASE new.value ->> 0 WHEN 'mistake'
                     THEN json_set(new.value ->> 2, '$.game', games.id) ELSE new.value ->> 2 END,
                 sources.id, new.value ->> 3, new.value ->> 4, new.value ->> 5, new.value ->> 6,
                 new.value ->> 7
             FROM json_each(?) AS new
                 LEFT JOIN bulk.sources ON sources.kind = new.value ->> 8
                     AND sources.name = new.value ->> 9
                 LEFT JOIN bulk.games ON games.source = sources.id AND link = new.value ->> 10
             WHERE new.value ->> 0 <> 'mistake' OR games.id IS NOT NULL
             ON CONFLICT (kind, key) DO UPDATE SET stability = excluded.stability,
                 stability_fast = excluded.stability_fast, difficulty = excluded.difficulty,
                 reviewed = excluded.reviewed, due = excluded.due
             WHERE excluded.reviewed > coalesce(reviewed, 0)",
            [&shared.cards],
        )?;
        change.execute(
            "INSERT INTO answers
             SELECT new.value ->> 0, new.value ->> 1, new.value ->> 2, new.value ->> 3,
                 new.value ->> 4
             FROM json_each(?) AS new WHERE NOT EXISTS (
                 SELECT 1 FROM answers WHERE at = new.value ->> 0 AND kind = new.value ->> 1
                     AND key = new.value ->> 2)",
            [&shared.answers],
        )?;
        change.execute(
            "INSERT INTO rushes
             SELECT new.value ->> 0, new.value ->> 1, new.value ->> 2
             FROM json_each(?) AS new WHERE NOT EXISTS (
                 SELECT 1 FROM rushes WHERE at = new.value ->> 2 AND mode = new.value ->> 0)",
            [&shared.rushes],
        )?;
        Ok(change.commit()?)
    }
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use chess::{Position, Score};
    use games::Kind as Site;

    use super::*;
    use crate::{Answer, Kind, Mistake, Mode};

    const NOW: i64 = 1_800_000_000;
    const PGN: &str = "[White \"Ann\"]\n[Black \"Bob\"]\n[Site \"https://lichess.org/abcdefgh\"]\n\
                       [Date \"2026.12.01\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n";

    struct Device {
        _folder: tempfile::TempDir,
        games: Games,
        training: Training,
        account: i64,
    }

    /// `others` databases come first, so the ids differ.
    fn device(others: usize) -> Device {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        for number in 0..others {
            let other = games.add_source(Site::Database, &number.to_string(), None).unwrap();
            games.import(other, PGN.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        }
        let person = games.add_person("Ann").unwrap();
        let account = games.add_source(Site::Lichess, "ann", Some(person)).unwrap();
        games.import(account, PGN.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        let training = Training::new(folder.path().to_owned(), vec![account], vec![]);
        Device { _folder: folder, games, training, account }
    }

    fn answer(device: &Device, kind: Kind, key: &str, now: i64) {
        let answer = Answer { kind, key: key.into(), correct: true, retention: 0.9 };
        device.training.answer(&answer, now).unwrap();
    }

    fn copy(from: &Device, to: &Device) {
        let shared = from.training.share(&from.games).unwrap();
        to.training.take(&to.games, &shared).unwrap();
    }

    fn count(device: &Device, sql: &str) -> i64 {
        device.training.connect().unwrap().query_row(sql, [], |row| row.get(0)).unwrap()
    }

    #[test]
    fn both_devices_end_up_with_the_same_training() {
        let (computer, phone) = (device(2), device(0));
        let start = Position::default();
        let mistake = Mistake {
            fen: start.fen(),
            san: "f3".into(),
            best: "e2e4".into(),
            score: Score::Centipawns(20),
            depth: 12,
            game: computer.games.own_games("white").unwrap()[0].id,
            title: "Ann vs Bob".into(),
        };
        computer.training.add_mistakes(computer.account, &[mistake]).unwrap();
        answer(&computer, Kind::Opening, "one", NOW);
        answer(&phone, Kind::Opening, "one", NOW + 900_000);
        answer(&phone, Kind::Opening, "two", NOW);
        computer.training.keep_sprint(Mode::Five, 12).unwrap();
        for _ in 0..2 {
            copy(&computer, &phone);
            copy(&phone, &computer);
        }
        for device in [&computer, &phone] {
            assert_eq!(count(device, "SELECT count(*) FROM cards"), 3);
            assert_eq!(count(device, "SELECT count(*) FROM answers"), 3);
            assert_eq!(count(device, "SELECT count(*) FROM rushes"), 1);
            let newest = "SELECT reviewed FROM cards WHERE key = 'one'";
            assert_eq!(count(device, newest), NOW + 900_000);
            let found = device.training.practise(Kind::Mistake, 9).unwrap().remove(0);
            let own = device.games.own_games("white").unwrap()[0].id;
            assert_eq!(found.mistake.unwrap().game, own);
        }
    }

    #[test]
    fn a_mistake_waits_for_its_game() {
        let (computer, phone) = (device(0), device(0));
        phone.games.remove_source(phone.account).unwrap();
        let mistake = Mistake {
            fen: Position::default().fen(),
            san: "f3".into(),
            best: "e2e4".into(),
            score: Score::Mate(3),
            depth: 12,
            game: 1,
            title: String::new(),
        };
        computer.training.add_mistakes(computer.account, &[mistake]).unwrap();
        copy(&computer, &phone);
        assert_eq!(count(&phone, "SELECT count(*) FROM cards"), 0);
    }
}
