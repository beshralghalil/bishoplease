use std::{collections::HashMap, fs::File, io, ops::ControlFlow};

use serde::Serialize;

use crate::{Error, Games, Imported, Kind};

const FOLDER: &str = "https://database.lichess.org/broadcast";
const MONTHS: usize = 24;
/// Of an import, how much is the download. The rest is reading the games.
const DOWNLOAD_SHARE: f64 = 0.4;

/// A month of tournament games that Lichess collected. CC BY-SA 4.0.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    /// `2026-11`.
    pub month: String,
    pub games: usize,
    #[serde(skip)]
    sha256: String,
}

/// Newest first.
pub fn offers() -> Result<Vec<Offer>, Error> {
    let read = |name: &str| net::text(&format!("{FOLDER}/{name}"), "text/plain");
    Ok(read_offers(&read("counts.txt")?, &read("sha256sums.txt")?))
}

fn read_offers(counts: &str, checksums: &str) -> Vec<Offer> {
    let checksums: HashMap<_, _> = checksums
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .map(|(sha256, file)| (file.trim(), sha256))
        .collect();
    let read = |line: &str| {
        let (file, games) = line.split_once(' ')?;
        let month = file.strip_prefix("lichess_db_broadcast_")?.strip_suffix(".pgn.zst")?;
        let is_month = month.len() == 7 && month.bytes().all(|b| b.is_ascii_digit() || b == b'-');
        let sha256 = (*checksums.get(file)?).to_owned();
        let games = games.trim().parse().ok()?;
        is_month.then(|| Offer { month: month.to_owned(), games, sha256 })
    };
    let mut offers: Vec<_> = counts.lines().filter_map(read).collect();
    offers.sort_by(|a, b| b.month.cmp(&a.month));
    offers.truncate(MONTHS);
    offers
}

impl Games {
    /// Downloads a month and adds its games. `on_progress` gets the share that is done.
    pub fn install(
        &self,
        month: &str,
        mut on_progress: impl FnMut(f64),
    ) -> Result<Imported, Error> {
        let offer = offers()?.into_iter().find(|offer| offer.month == month);
        let Offer { month, games, sha256 } = offer.ok_or(Error::Unavailable)?;
        std::fs::create_dir_all(self.folder())?;
        let file = tempfile::NamedTempFile::new_in(self.folder())?;
        let url = format!("{FOLDER}/lichess_db_broadcast_{month}.pgn.zst");
        net::download(&url, &sha256, file.path(), |done| on_progress(done * DOWNLOAD_SHARE))?;
        let pgn = zstd::Decoder::new(File::open(file.path())?)?;
        self.add_database(&format!("Tournaments {month}"), pgn, |read| {
            let share = (read as f64 / games.max(1) as f64).min(1.0);
            on_progress(DOWNLOAD_SHARE + (1.0 - DOWNLOAD_SHARE) * share);
        })
    }

    /// Adds a file of any size as a database. A failed import leaves nothing behind.
    pub fn add_database(
        &self,
        name: &str,
        pgn: impl io::Read,
        mut on_progress: impl FnMut(usize),
    ) -> Result<Imported, Error> {
        let source = self.add_source(Kind::Database, name)?;
        let done = self.import(source, pgn, |read| {
            on_progress(read);
            ControlFlow::Continue(())
        });
        match done {
            Ok(done) if done.added > 0 => {
                self.mark_synced(source)?;
                Ok(done)
            }
            other => {
                self.remove_source(source)?;
                other.and(Err(chess::Error::NoGame.into()))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::TWO_GAMES;

    #[test]
    fn reads_the_list() {
        let counts = "lichess_db_broadcast_2026-10.pgn.zst 35430\n\
                      lichess_db_broadcast_2026-11.pgn.zst 36537\n\
                      lichess_db_broadcast_../../x.pgn.zst 1\n";
        let sums = "aa  lichess_db_broadcast_2026-11.pgn.zst\n\
                    bb  lichess_db_broadcast_2026-10.pgn.zst\n\
                    cc  lichess_db_broadcast_../../x.pgn.zst\n";
        let offers = read_offers(counts, sums);
        assert_eq!(offers.len(), 2);
        assert_eq!((offers[0].month.as_str(), offers[0].games), ("2026-11", 36537));
        assert_eq!(offers[0].sha256, "aa");
    }

    #[test]
    fn a_file_without_games_leaves_nothing_behind() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        assert!(games.add_database("Empty", &b"hello"[..], |_| {}).is_err());
        assert_eq!(games.sources().unwrap(), []);
        assert_eq!(games.add_database("Two", TWO_GAMES.as_bytes(), |_| {}).unwrap().added, 2);
    }

    #[test]
    #[ignore = "downloads 23 MB"]
    fn installs_a_month() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let start = std::time::Instant::now();
        let done = games.install("2026-11", |_| {}).unwrap();
        let size = std::fs::metadata(folder.path().join("games.db")).unwrap().len() / 1_000_000;
        println!("{done:?} in {:?}, {size} MB", start.elapsed());
        assert!(done.added > 30_000);
        let start = std::time::Instant::now();
        let fen = chess::Position::default().fen();
        let explored = games.explore(&fen, crate::Scope::Databases).unwrap();
        println!("explored the start in {:?}", start.elapsed());
        assert_eq!(explored.len(), 20);
        let start = std::time::Instant::now();
        let query = crate::Query { player: "carlsen".into(), ..Default::default() };
        println!("found {} in {:?}", games.search(&query).unwrap().total, start.elapsed());
    }
}
