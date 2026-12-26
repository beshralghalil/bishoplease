use std::{
    cell::Cell,
    collections::HashMap,
    fs::File,
    io::{self, Read},
    path::Path,
};

use serde::Serialize;

use crate::{Error, Games, Imported, Kind, store::go_on};

/// Of an import, how much is the download. The rest is reading the games.
const DOWNLOAD_SHARE: f64 = 0.4;

/// Where databases come from. A new one needs a list and a way to read its files.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Collection {
    /// Tournament games that Lichess collected. CC BY-SA 4.0.
    Broadcasts,
    /// Tournament games of a week, by Mark Crowther. Free for personal use.
    Twic,
    /// Games between strong players on Lichess, without bullet. CC0, picked by Nikonoel.
    Elite,
}

/// A month or a week of games.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Offer {
    /// Also the name of the file.
    pub id: String,
    pub collection: Collection,
    /// What the database will be called.
    pub title: String,
    /// `2026-11`, or `2026-11-23` for a week.
    pub date: String,
    /// Not every collection says.
    pub games: Option<usize>,
    #[serde(skip)]
    sha256: Option<String>,
}

impl Collection {
    const ALL: [Self; 3] = [Self::Broadcasts, Self::Twic, Self::Elite];

    fn of(id: &str) -> Self {
        let is = |start| id.starts_with(start);
        if is("lichess_elite_") {
            Self::Elite
        } else if is("twic") {
            Self::Twic
        } else {
            Self::Broadcasts
        }
    }

    fn folder(self) -> &'static str {
        match self {
            Self::Broadcasts => "https://database.lichess.org/broadcast",
            Self::Twic => "https://theweekinchess.com/zips",
            Self::Elite => "https://database.nikonoel.fr",
        }
    }

    /// Newest first.
    pub fn offers(self) -> Result<Vec<Offer>, Error> {
        let read = |name: &str| net::text(&format!("{}/{name}", self.folder()), "text/*");
        let mut offers = match self {
            Self::Broadcasts => read_broadcasts(&read("counts.txt")?, &read("sha256sums.txt")?),
            Self::Twic => read_twic(&net::text("https://theweekinchess.com/twic", "text/*")?),
            Self::Elite => read_elite(&read("")?),
        };
        offers.sort_by(|a, b| b.date.cmp(&a.date));
        offers.dedup_by(|a, b| a.id == b.id);
        Ok(offers)
    }
}

/// The names of these files become part of an address.
fn is_month(text: &str) -> bool {
    text.len() == 7
        && text
            .bytes()
            .enumerate()
            .all(|(at, b)| if at == 4 { b == b'-' } else { b.is_ascii_digit() })
}

fn read_broadcasts(counts: &str, checksums: &str) -> Vec<Offer> {
    let checksums: HashMap<_, _> = checksums
        .lines()
        .filter_map(|line| line.split_once(char::is_whitespace))
        .map(|(sha256, file)| (file.trim(), sha256))
        .collect();
    let read = |line: &str| {
        let (file, games) = line.split_once(' ')?;
        let month = file.strip_prefix("lichess_db_broadcast_")?.strip_suffix(".pgn.zst")?;
        is_month(month).then(|| Offer {
            id: file.to_owned(),
            collection: Collection::Broadcasts,
            title: format!("Tournaments {month}"),
            date: month.to_owned(),
            games: games.trim().parse().ok(),
            sha256: checksums.get(file).map(|&sha256| sha256.to_owned()),
        })
    };
    // Without a checksum, nobody can tell whether the file is whole.
    counts.lines().filter_map(read).filter(|offer| offer.sha256.is_some()).collect()
}

/// From the table on the page: number, date, links and how many games. The files have checksums
/// inside.
fn read_twic(page: &str) -> Vec<Offer> {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    let read = |row: &str| {
        let cells: Vec<_> = row
            .split("<td>")
            .skip(1)
            .filter_map(|cell| cell.split("</td>").next())
            .map(str::trim)
            .collect();
        let &[number, date, _, _, _, games, ..] = cells.as_slice() else { return None };
        let is_date = date.len() == 10 && date.split('-').all(is_number);
        (is_number(number) && is_date).then(|| Offer {
            id: format!("twic{number}g.zip"),
            collection: Collection::Twic,
            title: format!("The Week in Chess {number}"),
            date: date.to_owned(),
            games: games.parse().ok(),
            sha256: None,
        })
    };
    page.split("<tr").filter_map(read).collect()
}

/// From the links on the page. The files have checksums inside.
fn read_elite(page: &str) -> Vec<Offer> {
    let read = |link: &str| {
        let month = link.get(..7).filter(|month| is_month(month))?;
        link.get(7..)?.starts_with(".zip").then(|| Offer {
            id: format!("lichess_elite_{month}.zip"),
            collection: Collection::Elite,
            title: format!("Lichess Elite {month}"),
            date: month.to_owned(),
            games: None,
            sha256: None,
        })
    };
    page.split("/lichess_elite_").skip(1).filter_map(read).collect()
}

/// Counts what is read, to say how much is done.
struct Metered<'a, R> {
    inner: R,
    done: &'a Cell<u64>,
}

impl<R: Read> Read for Metered<'_, R> {
    fn read(&mut self, buffer: &mut [u8]) -> io::Result<usize> {
        let read = self.inner.read(buffer)?;
        self.done.set(self.done.get() + read as u64);
        Ok(read)
    }
}

/// Newest first, one collection after the other. One that cannot be reached is left out.
pub fn offers() -> Result<Vec<Offer>, Error> {
    let mut found = Vec::new();
    let mut failed = None;
    for collection in Collection::ALL {
        match collection.offers() {
            Ok(offers) => found.extend(offers),
            Err(error) => failed = Some(error),
        }
    }
    failed.filter(|_| found.is_empty()).map_or(Ok(found), Err)
}

impl Games {
    /// Downloads a month and adds its games. `on_progress` gets the share that is done.
    pub fn install(
        &self,
        id: &str,
        mut on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<Imported, Error> {
        let collection = Collection::of(id);
        let offer = collection.offers()?.into_iter().find(|offer| offer.id == id);
        let Offer { title, sha256, .. } = offer.ok_or(Error::Unavailable)?;
        std::fs::create_dir_all(self.folder())?;
        let file = tempfile::NamedTempFile::new_in(self.folder())?;
        let url = format!("{}/{id}", collection.folder());
        net::download(&url, sha256.as_deref(), file.path(), |done| {
            on_progress(done * DOWNLOAD_SHARE)
        })?;
        let file = File::open(file.path())?;
        let done = Cell::new(0);
        let mut add = |pgn: &mut dyn Read, size: u64| {
            self.add_database(&title, pgn, |_| {
                let share = (done.get() as f64 / size.max(1) as f64).min(1.0);
                on_progress(DOWNLOAD_SHARE + (1.0 - DOWNLOAD_SHARE) * share)
            })
        };
        match collection {
            Collection::Broadcasts => {
                let size = file.metadata()?.len();
                add(&mut zstd::Decoder::new(Metered { inner: file, done: &done })?, size)
            }
            Collection::Twic | Collection::Elite => {
                let mut archive = zip::ZipArchive::new(file).map_err(io::Error::other)?;
                let inner = archive.by_index(0).map_err(io::Error::other)?;
                let size = inner.size();
                add(&mut Metered { inner, done: &done }, size)
            }
        }
    }

    /// Adds a PGN file of any size. `on_progress` gets the share that is done.
    pub fn add_file(
        &self,
        path: &Path,
        mut on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<Imported, Error> {
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        let (inner, done) = (File::open(path)?, Cell::new(0));
        let size = inner.metadata()?.len().max(1);
        self.add_database(&name, Metered { inner, done: &done }, |_| {
            on_progress((done.get() as f64 / size as f64).min(1.0))
        })
    }

    /// Adds games of any number as a database. A failed or stopped import leaves nothing behind.
    fn add_database(
        &self,
        name: &str,
        pgn: impl io::Read,
        mut on_progress: impl FnMut(usize) -> Result<(), net::Error>,
    ) -> Result<Imported, Error> {
        let source = self.add_source(Kind::Database, name, None)?;
        let mut stopped = None;
        let done = self.import(source, pgn, |read| go_on(on_progress(read), &mut stopped));
        match stopped.map_or(done, |error| Err(error.into())) {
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
        let offers = read_broadcasts(counts, sums);
        assert_eq!(offers.len(), 2);
        assert_eq!((offers[0].date.as_str(), offers[0].games), ("2026-10", Some(35430)));
        assert_eq!(offers[1].sha256.as_deref(), Some("aa"));
    }

    #[test]
    fn finds_the_months_on_a_page() {
        let link = |month: &str| format!("<a href=\"https://x/lichess_elite_{month}.zip\">Yes</a>");
        let page = [link("2025-11"), link("2025-1x"), link("../../"), link("2025-10")].concat();
        let ids: Vec<_> = read_elite(&page).into_iter().map(|offer| offer.id).collect();
        assert_eq!(ids, ["lichess_elite_2025-11.zip", "lichess_elite_2025-10.zip"]);
    }

    #[test]
    fn finds_the_weeks_in_a_table() {
        let row = |number: &str| {
            let link = "<a href=\"x\">PGN</a>";
            format!(
                "<tr>\n<td>{number}</td>\n<td>2026-12-21</td>\n<td>{link}</td>\n<td>{link}</td>\n\
                 <td>{link}</td>\n<td>12839</td>\n<td>66</td>\n</tr>"
            )
        };
        let page = ["<tr><th>TWIC</th></tr>", &row("1676"), &row("../x")].concat();
        let offers = read_twic(&page);
        assert_eq!(offers.len(), 1);
        assert_eq!((offers[0].id.as_str(), offers[0].games), ("twic1676g.zip", Some(12839)));
        assert_eq!(Collection::of(&offers[0].id), Collection::Twic);
    }

    #[test]
    #[ignore = "downloads 3 MB"]
    fn installs_a_week() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let offers = Collection::Twic.offers().unwrap();
        let done = games.install(&offers[0].id, |_| Ok(())).unwrap();
        println!("{} weeks, {done:?}", offers.len());
        assert!(done.added > 1000);
        let found = games.search(&crate::Query::default()).unwrap();
        assert!(found.games.iter().any(|game| game.white_title.as_deref() == Some("GM")));
    }

    #[test]
    fn a_file_without_games_leaves_nothing_behind() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        assert!(games.add_database("Empty", &b"hello"[..], |_| Ok(())).is_err());
        assert_eq!(games.sources().unwrap(), []);
        let file = folder.path().join("Two.pgn");
        std::fs::write(&file, TWO_GAMES).unwrap();
        assert_eq!(games.add_file(&file, |_| Ok(())).unwrap().added, 2);
        assert_eq!(games.sources().unwrap()[0].name, "Two");
        let many = TWO_GAMES.repeat(10);
        let stopped = games.add_database("Many", many.as_bytes(), |_| Err(net::Error::Stopped));
        assert!(matches!(stopped, Err(Error::Net(net::Error::Stopped))));
        assert_eq!(games.sources().unwrap().len(), 1);
    }

    #[test]
    #[ignore = "downloads 80 MB and needs 1 GB"]
    fn installs_strong_games() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let start = std::time::Instant::now();
        let mut last = 0.0;
        let done = games
            .install("lichess_elite_2025-10.zip", |done| {
                last = done;
                Ok(())
            })
            .unwrap();
        let size = std::fs::metadata(folder.path().join("games.db")).unwrap().len() / 1_000_000;
        println!("{done:?} in {:?}, {size} MB, {last}", start.elapsed());
        assert!(done.added > 100_000 && last > 0.99);
    }

    #[test]
    #[ignore = "downloads 23 MB"]
    fn installs_a_month() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let start = std::time::Instant::now();
        let done = games.install("lichess_db_broadcast_2026-11.pgn.zst", |_| Ok(())).unwrap();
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
