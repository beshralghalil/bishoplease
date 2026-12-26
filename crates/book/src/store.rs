use std::{
    cmp::Reverse,
    fs,
    path::{Path, PathBuf},
};

use chess::{Played, Position, named_lines, opening};
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

use crate::{Error, Line, Opening, Page, Variation, catalogue, play, wiki};

/// Whole pages at once. By CC BY-SA 4.0, so the source is shown next to the text.
const URL: &str = "https://en.wikibooks.org/w/api.php?format=json&formatversion=2&action=query\
    &generator=allpages&gaplimit=500&gapfilterredir=nonredirects&export=1\
    &gapprefix=Chess%20Opening%20Theory%2F";
const SITE: &str = "https://en.wikibooks.org/wiki/";
/// About how many pages there are. Only the progress depends on it.
const PAGES: f64 = 2800.0;
/// Seven are enough. Stops a site that never ends.
const REQUESTS: usize = 40;
/// No opening starts later, in half moves.
const START: usize = 10;

pub struct Book {
    file: PathBuf,
}

/// A move that has a name or a page.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Next {
    pub san: String,
    /// Empty on the way to a named line.
    pub name: String,
}

/// What there is to know about a position.
#[derive(Debug, Serialize)]
pub struct Reading {
    pub fen: String,
    /// Up to the first move that is not legal.
    pub line: Vec<Played>,
    pub page: Option<Page>,
    pub url: Option<String>,
    /// The ones with the most behind them first.
    pub next: Vec<Next>,
}

#[derive(Deserialize)]
struct Answer {
    query: Query,
    #[serde(rename = "continue")]
    more: Option<More>,
}

#[derive(Deserialize)]
struct Query {
    export: String,
}

#[derive(Deserialize)]
struct More {
    gapcontinue: String,
}

impl Book {
    pub fn new(folder: &Path) -> Self {
        Self { file: folder.join("openings.db") }
    }

    pub fn is_installed(&self) -> bool {
        self.file.is_file()
    }

    /// Nothing before it is downloaded.
    fn connect(&self) -> Result<Option<Connection>, Error> {
        if !self.is_installed() {
            return Ok(None);
        }
        Ok(Some(Connection::open_with_flags(&self.file, OpenFlags::SQLITE_OPEN_READ_ONLY)?))
    }

    /// Downloads the book, or a newer one. Returns the number of pages.
    pub fn install(
        &self,
        mut on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<usize, Error> {
        let mut pages = Vec::new();
        let mut from = String::new();
        for _ in 0..REQUESTS {
            let Answer { query, more } = net::json(&format!("{URL}{from}"))?;
            pages.extend(read_export(&query.export));
            on_progress((pages.len() as f64 / PAGES).min(0.99))?;
            let Some(More { gapcontinue }) = more else { break };
            from = format!("&gapcontinue={}", encode(&gapcontinue));
        }
        self.write(&pages)
    }

    /// Writes a new file first, so a broken download changes nothing.
    fn write(&self, pages: &[(String, String)]) -> Result<usize, Error> {
        if let Some(folder) = self.file.parent() {
            fs::create_dir_all(folder)?;
        }
        let new = self.file.with_extension("new");
        if new.exists() {
            fs::remove_file(&new)?;
        }
        let mut connection = Connection::open(&new)?;
        connection.execute_batch(
            "CREATE TABLE pages (moves TEXT PRIMARY KEY, key INTEGER NOT NULL, title TEXT NOT NULL,
                 page TEXT NOT NULL) WITHOUT ROWID;
             CREATE TABLE lines (opening TEXT NOT NULL, line TEXT NOT NULL);
             CREATE INDEX pages_key ON pages (key);",
        )?;
        let change = connection.transaction()?;
        let mut count = 0;
        for (title, text) in pages {
            let Some(moves) = wiki::moves(title) else { continue };
            let Some(last) = play(&moves).pop() else { continue };
            let at = Position::from_fen(&last.fen)?;
            let (page, lines) = wiki::read(title, text, &at);
            if !page.blocks.is_empty() {
                change.execute(
                    "INSERT OR REPLACE INTO pages VALUES (?, ?, ?, ?)",
                    params![moves.join(" "), at.key(), title, serde_json::to_string(&page)?],
                )?;
                count += 1;
            }
            for mut line in lines {
                // The ones from a table go on from here, the others start at the beginning.
                if !line.moves.starts_with(&moves) {
                    line.moves.splice(0..0, moves.iter().cloned());
                }
                if let Some(opening) = name_of(&line.moves) {
                    change.execute(
                        "INSERT INTO lines VALUES (?, ?)",
                        params![opening, serde_json::to_string(&line)?],
                    )?;
                }
            }
        }
        change.commit()?;
        connection.close().map_err(|(_, error)| error)?;
        if count == 0 {
            fs::remove_file(new)?;
            return Err(net::Error::NotFound.into());
        }
        fs::rename(new, &self.file)?;
        Ok(count)
    }

    /// Every opening. One whose usual start has no page starts at the first page about it.
    pub fn openings(&self) -> Result<Vec<Opening>, Error> {
        let mut openings = catalogue::openings().to_vec();
        let Some(connection) = self.connect()? else { return Ok(openings) };
        let mut pages = Vec::new();
        let mut query = connection.prepare("SELECT moves, length(page) FROM pages")?;
        for row in query.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get(1)?)))? {
            let (moves, size): (_, usize) = row?;
            let moves: Vec<_> = moves.split(' ').map(str::to_owned).collect();
            if moves.len() > START {
                continue;
            }
            let Some(last) = play(&moves).pop() else { continue };
            let name = opening(&Position::from_fen(&last.fen)?).unwrap_or_default();
            pages.push((moves, size, name, last.fen));
        }
        pages.sort_by_key(|(moves, size, ..)| (moves.len(), Reverse(*size)));
        for opening in &mut openings {
            let is_about = |name| catalogue::variation(name, &opening.name).is_some();
            let has_page = pages.iter().any(|(moves, ..)| *moves == opening.moves);
            let first = pages.iter().find(|(_, _, name, _)| is_about(name));
            if let (false, Some((moves, _, _, fen))) = (has_page, first) {
                opening.moves.clone_from(moves);
                opening.fen.clone_from(fen);
            }
        }
        Ok(openings)
    }

    /// The variations of an opening. Without the download, only the named lines.
    pub fn variations(&self, opening: &str) -> Result<Vec<Variation>, Error> {
        let mut written = Vec::new();
        if let Some(connection) = self.connect()? {
            let mut lines = connection.prepare("SELECT opening, line FROM lines ORDER BY rowid")?;
            let rows = lines.query_map([], |row| Ok((row.get(0)?, row.get::<_, String>(1)?)))?;
            for row in rows {
                let (opening, line): (String, _) = row?;
                written.push((opening, serde_json::from_str::<Line>(&line)?));
            }
        }
        Ok(catalogue::variations(opening, written))
    }

    pub fn read(&self, moves: &[String]) -> Result<Reading, Error> {
        let line = play(moves);
        let position = match line.last() {
            Some(played) => Position::from_fen(&played.fen)?,
            None => Position::default(),
        };
        let path: Vec<_> = line.iter().map(|played| played.san.as_str()).collect();
        let connection = self.connect()?;
        let mut found = None;
        let mut pages: Vec<(String, i64)> = Vec::new();
        if let Some(connection) = &connection {
            let read = |row: &Row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?));
            // The page of this order of moves if there is one, and the fullest of the others if not.
            let sql = "SELECT title, page FROM pages WHERE key = ?
                       ORDER BY moves = ? DESC, length(page) DESC LIMIT 1";
            found = connection
                .query_row(sql, params![position.key(), path.join(" ")], read)
                .optional()?;
            pages = connection
                .prepare("SELECT moves, key FROM pages")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<Result<_, _>>()?;
        }
        let known: Vec<Vec<&str>> = named_lines()
            .map(|(_, moves)| moves)
            .chain(pages.iter().map(|(moves, _)| moves.split(' ').collect()))
            .collect();
        let behind = |start: &[&str]| known.iter().filter(|moves| moves.starts_with(start)).count();
        let mut next = Vec::new();
        for reply in position.replies() {
            let after = Position::from_fen(&reply.fen)?;
            let name = opening(&after);
            // The book may get there by another order of moves.
            let other = pages.iter().find(|(_, key)| *key == after.key());
            let other = other.map_or(0, |(moves, _)| behind(&moves.split(' ').collect::<Vec<_>>()));
            let count = behind(&[&path[..], &[&reply.san]].concat()).max(other);
            if count > 0 || name.is_some() {
                let name = name.unwrap_or_default().to_owned();
                next.push((count, Next { san: reply.san, name }));
            }
        }
        next.sort_by_key(|(count, _)| Reverse(*count));
        let (url, page) = match found {
            Some((title, page)) => (
                Some(format!("{SITE}{}", encode(&title.replace(' ', "_")))),
                Some(serde_json::from_str(&page)?),
            ),
            None => (None, None),
        };
        Ok(Reading {
            fen: position.fen(),
            line,
            page,
            url,
            next: next.into_iter().map(|(_, next)| next).collect(),
        })
    }
}

/// The last named position on the way.
fn name_of(moves: &[String]) -> Option<&'static str> {
    let line = play(moves);
    line.iter().rev().find_map(|played| {
        opening(&Position::from_fen(&played.fen).ok()?).filter(|name| !name.is_empty())
    })
}

/// Titles and texts from what MediaWiki exports.
fn read_export(xml: &str) -> Vec<(String, String)> {
    let between = |text: &str, start: &str, end: &str| -> Option<String> {
        let rest = &text[text.find(start)? + start.len()..];
        // The text can have attributes.
        let rest = if start.ends_with('>') { rest } else { &rest[rest.find('>')? + 1..] };
        Some(unescape(&rest[..rest.find(end)?]))
    };
    let pages = xml.split("<page>").skip(1);
    pages
        .filter_map(|page| {
            Some((between(page, "<title>", "</title>")?, between(page, "<text", "</text>")?))
        })
        .collect()
}

fn unescape(text: &str) -> String {
    // The last one could make new ones.
    let signs = [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#039;", "'"), ("&amp;", "&")];
    signs.iter().fold(text.to_owned(), |text, (from, to)| text.replace(from, to))
}

/// For an address. A slash stays readable.
fn encode(text: &str) -> String {
    let mut encoded = String::with_capacity(text.len());
    for byte in text.bytes() {
        if byte.is_ascii_alphanumeric() || b"-_./".contains(&byte) {
            encoded.push(byte.into());
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    encoded
}

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = "<mediawiki><page><title>Chess Opening Theory/1. d4/1...Nf6/2. c4/2...g6\
        </title><text bytes=\"9\">== 2...g6 ==\nBlack &amp;amp; the &lt;b&gt;king&lt;/b&gt;.\n\
        {{Chess/theory table\n|name1=Classical\n|line1=3. Nc3 Bg7 4. e4 d6 5. Nf3 O-O 6. Be2 e5\n}}\
        </text></page><page><title>Chess Opening Theory/How to</title><text /></page></mediawiki>";

    fn sans(line: &str) -> Vec<String> {
        line.split(' ').map(str::to_owned).collect()
    }

    fn book() -> (tempfile::TempDir, Book) {
        let folder = tempfile::tempdir().unwrap();
        let book = Book::new(folder.path());
        assert_eq!(book.write(&read_export(XML)).unwrap(), 1);
        (folder, book)
    }

    #[test]
    fn works_before_the_download() {
        let folder = tempfile::tempdir().unwrap();
        let reading = Book::new(folder.path()).read(&sans("d4 Nf6")).unwrap();
        assert!(reading.page.is_none());
        assert_eq!(reading.next[0].san, "c4");
    }

    #[test]
    fn finds_a_page_by_any_order_of_moves() {
        let (_folder, book) = book();
        for moves in ["d4 Nf6 c4 g6", "c4 g6 d4 Nf6"] {
            let reading = book.read(&sans(moves)).unwrap();
            assert!(serde_json::to_string(&reading.page).unwrap().contains("Black & the king."));
            assert!(reading.url.unwrap().ends_with("/1._d4/1...Nf6/2._c4/2...g6"));
        }
        assert!(book.read(&sans("c4 g6 d4")).unwrap().next.iter().any(|next| next.san == "Nf6"));
    }

    #[test]
    fn main_lines_go_to_their_variation() {
        let (_folder, book) = book();
        let main = sans("d4 Nf6 c4 g6 Nc3 Bg7 e4 d6 Nf3 O-O Be2 e5");
        assert_eq!(name_of(&main), Some("King's Indian Defense: Orthodox Variation"));
        let variations = book.variations("King's Indian Defense").unwrap();
        let orthodox = variations.iter().find(|variation| variation.name == "Orthodox Variation");
        assert!(orthodox.unwrap().lines.iter().any(|line| line.moves.starts_with(&main)));
    }

    #[test]
    fn an_opening_starts_where_there_is_a_page() {
        let folder = tempfile::tempdir().unwrap();
        let book = Book::new(folder.path());
        let page = ("Chess Opening Theory/1. d4/1...d5/2. Bf4".into(), "Solid.".into());
        book.write(&[page]).unwrap();
        let openings = book.openings().unwrap();
        let london = openings.iter().find(|opening| opening.name == "London System").unwrap();
        assert_eq!(london.moves, sans("d4 d5 Bf4"));
        assert!(!london.is_black);
    }

    #[test]
    fn a_failed_download_keeps_the_old_book() {
        let (_folder, book) = book();
        assert!(book.write(&[]).is_err());
        assert!(book.is_installed());
    }

    /// Reads the real book. Run with `cargo test -p book -- --ignored`.
    #[test]
    #[ignore = "needs the internet"]
    fn reads_the_real_book() {
        let folder = tempfile::tempdir().unwrap();
        let book = Book::new(folder.path());
        assert!(book.install(|_| Ok(())).unwrap() > 1500);
        for name in ["King's Indian Defense", "London System"] {
            assert!(book.variations(name).unwrap().len() > 3);
        }
    }
}
