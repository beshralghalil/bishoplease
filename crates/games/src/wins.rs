//! Games you should have won, and where to play on from.

use chess::{Position, Score};
use rusqlite::OptionalExtension;
use serde::Serialize;

use crate::{Cache, Error, Games, Judged, reviews::TITLE};

/// Centipawns. As much as a piece.
const WINNING: i32 = 300;

/// A game you did not win, and the last time it was your move and you should have.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct MissedWin {
    pub game: i64,
    pub title: String,
    pub drawn: bool,
    /// How many moves of both sides were played.
    pub at: usize,
    pub fen: String,
    pub score: Score,
}

impl Games {
    /// From your reviewed games, the newest first. Leaves out the positions in `solved`.
    pub fn missed_wins(
        &self,
        cache: &Cache,
        solved: &[String],
        count: usize,
    ) -> Result<Vec<MissedWin>, Error> {
        let (connection, cached) = (self.connect()?, cache.connect()?);
        // Does not count as used, or the cache would keep all of them for ever.
        let mut evals = cached.prepare("SELECT eval FROM evals WHERE key = ?")?;
        let mut games = connection.prepare(&format!(
            "SELECT id, {TITLE}, result = '1/2-1/2', you = 'white', fen, moves
             FROM own JOIN reviews ON game = id
             WHERE accuracy IS NOT NULL
                 AND result IN ('1/2-1/2', iif(you = 'white', '0-1', '1-0'))
             ORDER BY played DESC, id DESC"
        ))?;
        let mut rows = games.query([])?;
        let mut missed = Vec::new();
        while missed.len() < count
            && let Some(row) = rows.next()?
        {
            let (is_white, start, moves): (bool, Option<String>, String) =
                (row.get(3)?, row.get(4)?, row.get(5)?);
            let yours = positions(start.as_deref(), &moves).into_iter().enumerate().rev();
            for (at, position) in yours.filter(|(_, it)| it.is_white_to_move() == is_white) {
                let found = evals.query_row([position.key()], |row| row.get::<_, String>(0));
                let judged = found.optional()?.and_then(|text| serde_json::from_str(&text).ok());
                let Some(Judged { score, .. }) = judged else { continue };
                if !is_winning(score, is_white) {
                    continue;
                }
                let (game, title, drawn) = (row.get(0)?, row.get(1)?, row.get(2)?);
                let fen = restarted(&position.fen());
                if !solved.contains(&fen) {
                    missed.push(MissedWin { game, title, drawn, at, fen, score });
                }
                break;
            }
        }
        Ok(missed)
    }
}

/// Every position of a game, up to the first move that makes no sense.
fn positions(start: Option<&str>, moves: &str) -> Vec<Position> {
    let Ok(start) = start.map_or_else(|| Ok(Position::default()), Position::from_fen) else {
        return Vec::new();
    };
    let mut positions = vec![start.clone()];
    positions.extend(moves.split_ascii_whitespace().scan(start, |position, san| {
        *position = position.after(san)?;
        Some(position.clone())
    }));
    positions
}

fn is_winning(score: Score, is_white: bool) -> bool {
    let side = if is_white { 1 } else { -1 };
    match score {
        Score::Centipawns(value) => value * side >= WINNING,
        Score::Mate(moves) => moves * side > 0,
    }
}

/// Counts to the draw after fifty moves from here, or the new game could end at once.
fn restarted(fen: &str) -> String {
    let mut fields: Vec<_> = fen.split(' ').collect();
    if let Some(half_moves) = fields.get_mut(4) {
        *half_moves = "0";
    }
    fields.join(" ")
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use chess::Eval;

    use super::*;
    use crate::{Kind, Review};

    const MOVES: &str = "e4 e5 Nf3 Nc6 Bb5 a6 Ba4 Nf6";

    /// Ann's games with these players and results, all reviewed, the newest last.
    fn reviewed(games: &[(&str, &str, &str)]) -> (tempfile::TempDir, Games, Cache) {
        let folder = tempfile::tempdir().unwrap();
        let (store, cache) = (
            Games::new(folder.path().join("games.db")),
            Cache::new(folder.path().join("evals.db")),
        );
        let person = store.add_person("Ann").unwrap();
        let ann = store.add_source(Kind::Lichess, "ann", Some(person)).unwrap();
        let games = games.iter().enumerate().map(|(day, (white, black, result))| {
            format!(
                "[White \"{white}\"]\n[Black \"{black}\"]\n[Date \"2026.12.0{}\"]\n\
                 [Result \"{result}\"]\n\n{MOVES} {result}\n\n",
                day + 1
            )
        });
        let pgn = games.collect::<String>();
        store.import(ann, pgn.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        let review =
            Review { accuracy: Some(80.0), opening: 4, middlegame: 0, endgame: 0, slips: vec![] };
        for id in 1..=store.last_id().unwrap() {
            store.keep_review(id, &review).unwrap();
        }
        (folder, store, cache)
    }

    fn judge(cache: &Cache, at: usize, score: Score) {
        let position = &positions(None, MOVES)[at];
        cache.keep(position, "Fish", 100, &Eval::new(position, score, 12, vec![])).unwrap();
    }

    #[test]
    fn finds_the_last_time_you_were_winning_on_your_move() {
        let (_folder, games, cache) = reviewed(&[("Ann", "Bob", "0-1")]);
        judge(&cache, 2, Score::Mate(3));
        judge(&cache, 4, Score::Centipawns(300));
        judge(&cache, 5, Score::Centipawns(900));
        judge(&cache, 6, Score::Centipawns(299));
        let found = games.missed_wins(&cache, &[], 9).unwrap();
        let fen = "r1bqkbnr/pppp1ppp/2n5/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R w KQkq - 0 3".to_owned();
        let (title, score) = ("Ann vs Bob, 2026-12-01".to_owned(), Score::Centipawns(300));
        let expected = MissedWin { game: 1, title, drawn: false, at: 4, fen: fen.clone(), score };
        assert_eq!(found, [expected]);
        assert_eq!(games.missed_wins(&cache, &[fen], 9).unwrap(), []);
    }

    #[test]
    fn leaves_out_the_games_you_won_and_those_without_a_chance() {
        let all = [
            ("Ann", "Bob", "1-0"),
            ("Ann", "Bob", "1/2-1/2"),
            ("Bob", "Ann", "1-0"),
            ("Bob", "Ann", "0-1"),
        ];
        let (_folder, games, cache) = reviewed(&all);
        judge(&cache, 4, Score::Centipawns(500));
        let found = |count| -> Vec<_> {
            let missed = games.missed_wins(&cache, &[], count).unwrap();
            missed.into_iter().map(|it| (it.game, it.drawn, it.at)).collect()
        };
        assert_eq!(found(9), [(2, true, 4)]);
        judge(&cache, 7, Score::Mate(-2));
        assert_eq!(found(9), [(3, false, 7), (2, true, 4)]);
        assert_eq!(found(1), [(3, false, 7)]);
    }

    #[test]
    fn a_draw_after_fifty_moves_starts_to_count_again() {
        assert_eq!(
            restarted("4k3/8/8/8/8/8/8/R3K3 w - - 98 120"),
            "4k3/8/8/8/8/8/8/R3K3 w - - 0 120"
        );
    }
}
