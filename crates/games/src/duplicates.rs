use crate::{Error, Games, store::shrink};

/// Games of databases that are there more than once: same day, moves, result and last names. Names
/// are written in many ways, such as `Carlsen,M` and `Carlsen, Magnus`. The one that knows more
/// stays, and so does every game you saved.
const DUPLICATES: &str = "
    SELECT id FROM (
        SELECT id, saved, row_number() OVER (
            PARTITION BY substr(played, 1, 10), moves, result,
                lower(substr(white, 1, instr(white || ',', ',') - 1)),
                lower(substr(black, 1, instr(black || ',', ',') - 1))
            ORDER BY saved IS NULL, clocks IS NULL, white_elo IS NULL, id
        ) AS place
        FROM games WHERE source IN (SELECT id FROM sources WHERE kind = 'database')
    ) WHERE place > 1 AND saved IS NULL";

impl Games {
    pub fn count_duplicates(&self) -> Result<usize, Error> {
        let sql = format!("SELECT count(*) FROM ({DUPLICATES})");
        Ok(self.connect()?.query_row(&sql, [], |row| row.get(0))?)
    }

    /// Returns how many there were.
    pub fn remove_duplicates(&self) -> Result<usize, Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        change.execute_batch(&format!("CREATE TEMP TABLE doomed AS {DUPLICATES}"))?;
        change.execute("DELETE FROM positions WHERE game IN (SELECT id FROM doomed)", [])?;
        let removed =
            change.execute("DELETE FROM games WHERE id IN (SELECT id FROM doomed)", [])?;
        change.execute_batch("DROP TABLE doomed")?;
        change.commit()?;
        shrink(&connection)?;
        Ok(removed)
    }
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use crate::{Games, Kind};

    fn pgn(white: &str, day: &str, moves: &str) -> String {
        format!(
            "[White \"{white}\"]\n[Black \"Bob\"]\n[Date \"{day}\"]\n[Result \"1-0\"]\n\n{moves} 1-0\n\n"
        )
    }

    #[test]
    fn finds_the_same_game_in_two_databases() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let add = |name: &str, kind, text: String| {
            let id = games.add_source(kind, name, None).unwrap();
            games.import(id, text.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        };
        let (day, moves) = ("2026.12.01", "1. e4 e5 2. Nf3");
        add("one", Kind::Database, pgn("Carlsen,M", day, moves) + &pgn("Ann", day, moves));
        add(
            "two",
            Kind::Database,
            pgn("Carlsen, Magnus", day, moves) + &pgn("Ann", "2026.12.02", moves),
        );
        // Your own games are never touched.
        add("Ann", Kind::Lichess, pgn("Ann", day, moves));

        assert_eq!(games.count_duplicates().unwrap(), 1);
        assert_eq!(games.remove_duplicates().unwrap(), 1);
        assert_eq!(games.count_duplicates().unwrap(), 0);
        assert_eq!(games.search(&crate::Query::default()).unwrap().total, 4);
        let start = chess::Position::default().fen();
        let played = games.explore(&start, crate::Scope::All).unwrap();
        assert_eq!(played[0].white, 4);
    }
}
