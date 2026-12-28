use std::{
    collections::HashSet,
    fs,
    io::{BufRead, BufReader, Read},
    path::{Path, PathBuf},
};

use chess::Position;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{Error, Exercise, Kind, Side, Step, Training};

/// Made by Lichess from people's games. CC0. In random order, so the start is a fair sample.
const URL: &str = "https://database.lichess.org/lichess_db_puzzle.csv.zst";
/// About 30 of the 311 MB. shortcut: rare themes have a few hundred puzzles, raise it if people
/// run out.
const WANTED: usize = 300_000;
const MIN_POPULARITY: i32 = 90;
const MIN_PLAYS: u32 = 100;
/// How far from the wanted rating to look, until there are enough.
const REACH: [i64; 3] = [100, 300, 4000];

/// The place in this list is the bit in the database, so only ever add to the end.
pub const THEMES: [&str; 45] = [
    "opening",
    "middlegame",
    "endgame",
    "mate",
    "mateIn1",
    "mateIn2",
    "mateIn3",
    "mateIn4",
    "mateIn5",
    "fork",
    "pin",
    "skewer",
    "discoveredAttack",
    "discoveredCheck",
    "doubleCheck",
    "hangingPiece",
    "trappedPiece",
    "capturingDefender",
    "deflection",
    "attraction",
    "clearance",
    "interference",
    "intermezzo",
    "xRayAttack",
    "sacrifice",
    "quietMove",
    "defensiveMove",
    "zugzwang",
    "exposedKing",
    "kingsideAttack",
    "queensideAttack",
    "attackingF2F7",
    "advancedPawn",
    "promotion",
    "underPromotion",
    "enPassant",
    "castling",
    "backRankMate",
    "smotheredMate",
    "pawnEndgame",
    "knightEndgame",
    "bishopEndgame",
    "rookEndgame",
    "queenEndgame",
    "queenRookEndgame",
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Puzzle {
    pub id: String,
    /// Before the opponent's move, which is the first of the moves.
    pub fen: String,
    pub moves: String,
    pub rating: u16,
    pub themes: i64,
}

impl Puzzle {
    /// `None` if a move is not legal.
    pub fn exercise(self) -> Option<Exercise> {
        let position = Position::from_fen(&self.fen).ok()?;
        let moves: Vec<_> = self.moves.split(' ').map(str::to_owned).collect();
        let line = position.line(&moves);
        let is_whole = line.len() == moves.len() && line.len() > 1;
        is_whole.then(|| Exercise {
            kind: Kind::Puzzle,
            key: self.id,
            side: if position.is_white_to_move() { Side::Black } else { Side::White },
            fen: self.fen,
            steps: line.into_iter().map(Step::from).collect(),
            from: 1,
            path: Vec::new(),
            title: String::new(),
            rating: Some(self.rating),
            themes: names(self.themes),
            mistake: None,
        })
    }
}

fn names(themes: i64) -> Vec<&'static str> {
    let bits = THEMES.iter().enumerate();
    bits.filter(|(bit, _)| themes >> bit & 1 == 1).map(|(_, name)| *name).collect()
}

/// Unknown names are left out.
fn bits<'a>(names: impl IntoIterator<Item = &'a str>) -> i64 {
    let bit = |name| THEMES.iter().position(|known| *known == name);
    names.into_iter().filter_map(bit).fold(0, |bits, bit| bits | 1 << bit)
}

impl Training {
    fn puzzle_file(&self) -> PathBuf {
        self.folder().join("puzzles.db")
    }

    fn puzzles(&self) -> Result<Option<Connection>, Error> {
        let file = self.puzzle_file();
        if !file.is_file() {
            return Ok(None);
        }
        Ok(Some(Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?))
    }

    pub(crate) fn puzzle_count(&self) -> Result<usize, Error> {
        let Some(puzzles) = self.puzzles()? else { return Ok(0) };
        Ok(puzzles.query_row("SELECT count(*) FROM puzzles", [], |row| row.get(0))?)
    }

    pub(crate) fn puzzle(&self, id: &str) -> Result<Option<Puzzle>, Error> {
        let Some(puzzles) = self.puzzles()? else { return Ok(None) };
        let sql = "SELECT * FROM puzzles WHERE id = ?";
        Ok(puzzles.query_row(sql, [id], read).optional()?)
    }

    /// Downloads puzzles, or gets newer ones. `on_progress` gets the share that is done.
    pub fn install_puzzles(
        &self,
        on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<usize, Error> {
        let body = net::stream(URL, "*/*")?;
        self.read_puzzles(zstd::Decoder::new(body)?, WANTED, on_progress)
    }

    /// Reads into a new file first, so a broken download changes nothing.
    fn read_puzzles(
        &self,
        csv: impl Read,
        wanted: usize,
        on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<usize, Error> {
        fs::create_dir_all(self.folder())?;
        let new = self.folder().join("puzzles.new");
        if new.exists() {
            fs::remove_file(&new)?;
        }
        let count = write_puzzles(&new, csv, wanted, on_progress).inspect_err(|_| {
            let _ = fs::remove_file(&new);
        })?;
        fs::rename(new, self.puzzle_file())?;
        Ok(count)
    }

    /// Puzzles you have not seen, near a rating. They have any of the themes, or none is asked.
    pub fn new_puzzles(
        &self,
        themes: &[String],
        rating: u16,
        count: usize,
    ) -> Result<Vec<Exercise>, Error> {
        let Some(puzzles) = self.puzzles()? else { return Ok(Vec::new()) };
        let themes = bits(themes.iter().map(String::as_str));
        let mut seen: HashSet<String> = self
            .connect()?
            .prepare("SELECT key FROM answers WHERE kind = ?")?
            .query_map([Kind::Puzzle], |row| row.get(0))?
            .collect::<Result<_, _>>()?;
        let mut pick = puzzles.prepare(
            "SELECT * FROM puzzles WHERE id IN (
                 SELECT id FROM puzzles WHERE rating BETWEEN ?1 AND ?2
                 AND (?3 = 0 OR themes & ?3 <> 0) ORDER BY random() LIMIT ?4)",
        )?;
        let mut found = Vec::new();
        for reach in REACH {
            let (low, high) = (i64::from(rating) - reach, i64::from(rating) + reach);
            // Enough that some are left without the ones you have seen.
            let limit = count + seen.len().min(5_000);
            for puzzle in pick.query_map(params![low, high, themes, limit], read)? {
                let puzzle = puzzle?;
                if found.len() < count && seen.insert(puzzle.id.clone()) {
                    found.extend(puzzle.exercise());
                }
            }
            if found.len() >= count {
                break;
            }
        }
        Ok(found)
    }
}

fn write_puzzles(
    new: &Path,
    csv: impl Read,
    wanted: usize,
    mut on_progress: impl FnMut(f64) -> Result<(), net::Error>,
) -> Result<usize, Error> {
    let mut connection = Connection::open(new)?;
    // It is thrown away if anything goes wrong.
    connection.pragma_update(None, "journal_mode", "OFF")?;
    connection.pragma_update(None, "synchronous", "OFF")?;
    connection.execute_batch(
        "CREATE TABLE puzzles (id TEXT PRIMARY KEY, fen TEXT NOT NULL, moves TEXT NOT NULL,
         rating INTEGER NOT NULL, themes INTEGER NOT NULL) WITHOUT ROWID",
    )?;
    let change = connection.transaction()?;
    let mut count = 0;
    {
        let mut insert = change.prepare("INSERT INTO puzzles VALUES (?, ?, ?, ?, ?)")?;
        for line in BufReader::new(csv).lines() {
            let Some(Puzzle { id, fen, moves, rating, themes }) = parse(&line?) else {
                continue;
            };
            insert.execute(params![id, fen, moves, rating, themes])?;
            count += 1;
            if count % 1000 == 0 {
                on_progress(count as f64 / wanted as f64)?;
            }
            if count == wanted {
                break;
            }
        }
    }
    change.commit()?;
    connection.execute_batch("CREATE INDEX puzzles_rating ON puzzles (rating, themes)")?;
    connection.close().map_err(|(_, error)| error)?;
    if count == 0 { Err(net::Error::NotFound.into()) } else { Ok(count) }
}

fn read(row: &Row<'_>) -> rusqlite::Result<Puzzle> {
    Ok(Puzzle {
        id: row.get("id")?,
        fen: row.get("fen")?,
        moves: row.get("moves")?,
        rating: row.get("rating")?,
        themes: row.get("themes")?,
    })
}

/// A line of the file, if people liked the puzzle. No field has a comma in it.
fn parse(line: &str) -> Option<Puzzle> {
    let fields: Vec<_> = line.split(',').collect();
    let &[id, fen, moves, rating, _, popularity, plays, themes, ..] = fields.as_slice() else {
        return None;
    };
    let is_liked = popularity.parse::<i32>().ok()? >= MIN_POPULARITY
        && plays.parse::<u32>().ok()? >= MIN_PLAYS;
    is_liked.then_some(Puzzle {
        id: id.to_owned(),
        fen: fen.to_owned(),
        moves: moves.to_owned(),
        rating: rating.parse().ok()?,
        themes: bits(themes.split(' ')),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::store::tests::{NOW, answer, training};

    pub const CSV: &str = "\
PuzzleId,FEN,Moves,Rating,RatingDeviation,Popularity,NbPlays,Themes,GameUrl,OpeningTags,DailyDate
00sO1,1k1r4/pp3pp1/2p1p3/4b3/P3n1P1/8/KPP2PN1/3rBR1R b - - 2 31,b8c7 e1a5 b7b6 f1d1,998,85,94,293,advantage discoveredAttack master middlegame short,https://lichess.org/vsfFkG0s/black#62,,
00sJ9,r3r1k1/p4ppp/2p2n2/1p6/3P1qb1/2NQR3/PPB2PP1/R1B3K1 w - - 5 18,e3g3 e8e1 g1h2 e1c1 a1c1 f4h6 h2g1 h6c1,2671,105,97,325,advantage attraction fork middlegame sacrifice veryLong,https://lichess.org/gyFeQsOE#35,French_Defense,1607774862751
00sHx,q3k1nr/1pp1nQpp/3p4/1P2p3/4P3/B1PP1b2/B5PP/5K2 b k - 0 17,e8d7 a2e6 d7d8 f7f8,1760,80,83,72,mate mateIn2 middlegame short,https://lichess.org/yyznGmXs/black#34,Italian_Game,
";

    pub fn with_puzzles() -> (tempfile::TempDir, Training) {
        let (folder, training) = training();
        let count = training.read_puzzles(CSV.as_bytes(), 10, |_| Ok(())).unwrap();
        // The last one is not liked enough.
        assert_eq!(count, 2);
        (folder, training)
    }

    fn keys(training: &Training, themes: &[&str], rating: u16) -> Vec<String> {
        let themes: Vec<_> = themes.iter().map(ToString::to_string).collect();
        let found = training.new_puzzles(&themes, rating, 1).unwrap();
        found.into_iter().map(|puzzle| puzzle.key).collect()
    }

    #[test]
    fn finds_puzzles_by_theme_and_rating() {
        let (_folder, training) = with_puzzles();
        assert_eq!(keys(&training, &[], 1000), ["00sO1"]);
        assert_eq!(keys(&training, &[], 2600), ["00sJ9"]);
        assert_eq!(keys(&training, &["fork", "zugzwang"], 1000), ["00sJ9"]);
        assert_eq!(keys(&training, &["zugzwang"], 1000), Vec::<String>::new());
    }

    #[test]
    fn the_first_move_is_the_opponents() {
        let (_folder, training) = with_puzzles();
        let puzzle = training.new_puzzles(&[], 1000, 1).unwrap().remove(0);
        assert_eq!((puzzle.side, puzzle.from), (Side::White, 1));
        assert_eq!(puzzle.steps[1].played.san, "Ba5+");
        assert_eq!(puzzle.themes, ["middlegame", "discoveredAttack"]);
    }

    #[test]
    fn only_failed_puzzles_come_back() {
        let (_folder, training) = with_puzzles();
        answer(&training, Kind::Puzzle, "00sO1", true, NOW);
        assert_eq!(training.totals().unwrap().failed, 0);
        assert_eq!(keys(&training, &[], 1000), ["00sJ9"]);
        answer(&training, Kind::Puzzle, "00sJ9", false, NOW);
        assert_eq!(keys(&training, &[], 1000), Vec::<String>::new());
        // Also without the downloaded puzzles.
        fs::remove_file(training.puzzle_file()).unwrap();
        assert_eq!(training.practise(Kind::Puzzle, 9).unwrap()[0].key, "00sJ9");
    }

    #[test]
    fn a_bad_download_keeps_the_old_puzzles() {
        let (_folder, training) = with_puzzles();
        assert!(training.read_puzzles(&b"<html>"[..], 10, |_| Ok(())).is_err());
        assert!(!training.folder().join("puzzles.new").exists());
        assert_eq!(training.totals().unwrap().puzzles, 2);
    }

    #[test]
    #[ignore = "downloads 30 MB"]
    fn installs_puzzles() {
        let (_folder, training) = training();
        let start = std::time::Instant::now();
        assert_eq!(training.install_puzzles(|_| Ok(())).unwrap(), WANTED);
        let size = fs::metadata(training.puzzle_file()).unwrap().len() / 1_000_000;
        println!("installed in {:?}, {size} MB", start.elapsed());
        for (themes, rating) in [(vec![], 1500), (vec!["zugzwang".into(), "fork".into()], 900)] {
            let start = std::time::Instant::now();
            assert_eq!(training.new_puzzles(&themes, rating, 20).unwrap().len(), 20);
            println!("picked {themes:?} in {:?}", start.elapsed());
        }
    }
}
