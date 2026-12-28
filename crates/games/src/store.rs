use std::{
    collections::HashSet,
    io::Read,
    ops::ControlFlow,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
    time::Duration,
};

use chess::Record;
use rusqlite::{
    Connection, OptionalExtension, Row, ToSql, Transaction, params,
    types::{Assign, FromSql, FromSqlError, FromSqlResult, ValueRef},
};
use serde::{Deserialize, Serialize};

use crate::{Error, Rules, rules};

/// Games written in one step. More is faster but needs more memory.
const BATCH: usize = 5_000;
/// Games between two reports of progress.
const TOLD: usize = 20;

/// Each one brings the file from one version to the next. Only ever add to the end.
const STEPS: [&str; 7] = [
    "
    CREATE TABLE sources (
        id INTEGER PRIMARY KEY,
        kind TEXT NOT NULL,
        name TEXT NOT NULL COLLATE NOCASE,
        synced INTEGER,
        UNIQUE (kind, name)
    );
    CREATE TABLE games (
        id INTEGER PRIMARY KEY,
        source INTEGER NOT NULL REFERENCES sources ON DELETE CASCADE,
        link TEXT,
        white TEXT NOT NULL,
        black TEXT NOT NULL,
        white_elo INTEGER,
        black_elo INTEGER,
        event TEXT NOT NULL,
        played TEXT NOT NULL,
        result TEXT NOT NULL,
        speed TEXT NOT NULL,
        opening TEXT NOT NULL,
        family TEXT NOT NULL,
        you TEXT,
        fen TEXT,
        moves TEXT NOT NULL,
        saved TEXT,
        UNIQUE (source, link)
    );
    CREATE INDEX games_played ON games (played);
    CREATE TABLE positions (
        key INTEGER NOT NULL,
        game INTEGER NOT NULL,
        ply INTEGER NOT NULL,
        san TEXT NOT NULL,
        PRIMARY KEY (key, game, ply)
    ) WITHOUT ROWID;
    ",
    "
    CREATE TABLE reviews (
        game INTEGER PRIMARY KEY REFERENCES games ON DELETE CASCADE,
        accuracy REAL,
        opening INTEGER NOT NULL,
        middlegame INTEGER NOT NULL,
        endgame INTEGER NOT NULL
    );
    CREATE TABLE slips (
        game INTEGER NOT NULL REFERENCES reviews ON DELETE CASCADE,
        fen TEXT NOT NULL,
        key INTEGER NOT NULL,
        san TEXT NOT NULL,
        best TEXT NOT NULL,
        phase TEXT NOT NULL,
        reason TEXT NOT NULL
    );
    CREATE INDEX slips_game ON slips (game);
    ",
    // Accounts that are already linked become those of one person.
    "
    CREATE TABLE people (
        id INTEGER PRIMARY KEY,
        name TEXT NOT NULL UNIQUE COLLATE NOCASE,
        active INTEGER NOT NULL DEFAULT 0
    );
    INSERT INTO people (name, active)
        SELECT name, 1 FROM sources WHERE kind <> 'database' ORDER BY id LIMIT 1;
    ALTER TABLE sources ADD COLUMN person INTEGER REFERENCES people ON DELETE CASCADE;
    UPDATE sources SET person = (SELECT id FROM people) WHERE kind <> 'database';
    ALTER TABLE games ADD COLUMN control TEXT;
    ALTER TABLE games ADD COLUMN clocks TEXT;
    ALTER TABLE reviews ADD COLUMN evals TEXT;
    -- So the next round reads the known games again and adds their clocks.
    UPDATE sources SET synced = NULL WHERE kind <> 'database';
    -- The games of the person the statistics and the training are about.
    CREATE VIEW own AS SELECT * FROM games WHERE you IS NOT NULL AND source IN (
        SELECT sources.id FROM sources JOIN people ON people.id = person WHERE active
    );
    ",
    "
    ALTER TABLE games ADD COLUMN white_title TEXT;
    ALTER TABLE games ADD COLUMN black_title TEXT;
    ",
    "
    ALTER TABLE games ADD COLUMN termination TEXT;
    -- So the next round reads the known games again and adds how they ended.
    UPDATE sources SET synced = NULL WHERE kind <> 'database';
    ",
    // What each account keeps. `rated` is empty where nobody said.
    "
    ALTER TABLE sources ADD COLUMN rules TEXT;
    ALTER TABLE games ADD COLUMN hidden INTEGER NOT NULL DEFAULT 0;
    ALTER TABLE games ADD COLUMN rated INTEGER;
    UPDATE games SET rated = 0 WHERE event LIKE 'casual %'
        AND source IN (SELECT id FROM sources WHERE kind = 'lichess');
    DROP VIEW own;
    CREATE VIEW own AS SELECT * FROM games WHERE you IS NOT NULL AND NOT hidden AND source IN (
        SELECT sources.id FROM sources JOIN people ON people.id = person WHERE active
    );
    ",
    // To count the games of a source without reading them.
    "
    CREATE INDEX games_shown ON games (source, hidden);
    -- An update that was stopped could leave a gap. The next round fills it.
    UPDATE sources SET synced = NULL WHERE kind <> 'database';
    ",
];

/// An import only knows how to go on or stop, so the reason is kept beside it.
pub(crate) fn go_on(
    told: Result<(), net::Error>,
    stopped: &mut Option<net::Error>,
) -> ControlFlow<()> {
    *stopped = told.err();
    if stopped.is_some() { ControlFlow::Break(()) } else { ControlFlow::Continue(()) }
}

/// Where games come from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Lichess,
    ChessCom,
    Database,
}

impl Kind {
    const ALL: [(Self, &str); 3] =
        [(Self::Lichess, "lichess"), (Self::ChessCom, "chesscom"), (Self::Database, "database")];
}

impl ToSql for Kind {
    fn to_sql(&self, target: Assign) -> rusqlite::Result<()> {
        let name = Self::ALL.iter().find(|(kind, _)| kind == self).map_or("", |(_, name)| name);
        name.to_sql(target)
    }
}

impl FromSql for Kind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = value.as_str()?;
        let found = Self::ALL.iter().find(|(_, name)| *name == text);
        found.map(|(kind, _)| *kind).ok_or(FromSqlError::InvalidType)
    }
}

/// An account or a database.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Source {
    pub id: i64,
    pub kind: Kind,
    pub name: String,
    pub games: i64,
    /// Games its rules leave out.
    pub hidden: i64,
    /// When it was last brought up to date, in seconds since 1970.
    pub synced: Option<i64>,
    /// Whose account it is. Databases belong to nobody.
    pub person: Option<i64>,
    pub rules: Rules,
    /// Of an account, the highest first.
    pub ratings: Vec<Rating>,
}

/// The rating after the last game at one speed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Rating {
    pub speed: String,
    pub rating: u16,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Imported {
    pub added: usize,
    /// Including the ones that were already there.
    pub read: usize,
}

/// What it takes to open a game.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredGame {
    pub pgn: String,
    /// The file it was saved to when it was opened before.
    pub saved: Option<String>,
}

/// The database file. Opens a connection for each task, so a long import never blocks a search.
#[derive(Debug, Clone)]
pub struct Games {
    path: PathBuf,
}

impl Games {
    pub fn new(path: PathBuf) -> Self {
        Self { path }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(Path::new("."))
    }

    pub(crate) fn connect(&self) -> Result<Connection, Error> {
        std::fs::create_dir_all(self.folder())?;
        let mut connection = open(&self.path)?;
        connection.pragma_update(None, "synchronous", "NORMAL")?;
        connection.pragma_update(None, "foreign_keys", true)?;
        connection.pragma_update(None, "cache_size", -64_000)?;
        // Checked again inside, because two connections may get here together.
        if version(&connection)? < STEPS.len() {
            let change =
                connection.transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)?;
            for step in STEPS.iter().skip(version(&change)?) {
                change.execute_batch(step)?;
            }
            change.pragma_update(None, "user_version", STEPS.len())?;
            change.commit()?;
        }
        Ok(connection)
    }

    pub fn sources(&self) -> Result<Vec<Source>, Error> {
        let connection = self.connect()?;
        let mut query = connection.prepare(
            "SELECT id, kind, name, synced, person, rules,
                 (SELECT count(*) FROM games WHERE source = sources.id AND NOT hidden),
                 (SELECT count(*) FROM games WHERE source = sources.id AND hidden)
             FROM sources ORDER BY id",
        )?;
        let sources = query.query_map([], |row| {
            Ok(Source {
                id: row.get(0)?,
                kind: row.get(1)?,
                name: row.get(2)?,
                synced: row.get(3)?,
                person: row.get(4)?,
                rules: rules::read(row.get(5)?),
                games: row.get(6)?,
                hidden: row.get(7)?,
                ratings: Vec::new(),
            })
        })?;
        let mut sources: Vec<_> = sources.collect::<Result<_, _>>()?;

        // SQLite takes the other columns from the row that has the maximum.
        let mut ratings = connection.prepare(
            "SELECT speed, iif(you = 'white', white_elo, black_elo) AS rating, max(played)
             FROM games WHERE source = ? AND NOT hidden AND you IS NOT NULL AND rating IS NOT NULL
                 AND speed <> ''
             GROUP BY speed ORDER BY rating DESC",
        )?;
        for source in sources.iter_mut().filter(|source| source.kind != Kind::Database) {
            let ratings = ratings.query_map([source.id], |row| {
                Ok(Rating { speed: row.get(0)?, rating: row.get(1)? })
            })?;
            source.ratings = ratings.collect::<Result<_, _>>()?;
        }
        Ok(sources)
    }

    /// `person` is whose account it is, and `None` for a database.
    pub fn add_source(&self, kind: Kind, name: &str, person: Option<i64>) -> Result<i64, Error> {
        let connection = self.connect()?;
        let added = connection.execute(
            "INSERT OR IGNORE INTO sources (kind, name, person) VALUES (?, ?, ?)",
            params![kind, name, person],
        )?;
        if added == 0 { Err(Error::Known) } else { Ok(connection.last_insert_rowid()) }
    }

    pub fn remove_source(&self, id: i64) -> Result<(), Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        change.execute(
            "DELETE FROM positions WHERE game IN (SELECT id FROM games WHERE source = ?)",
            [id],
        )?;
        change.execute("DELETE FROM sources WHERE id = ?", [id])?;
        change.commit()?;
        Ok(shrink(&connection)?)
    }

    pub(crate) fn mark_synced(&self, id: i64) -> Result<(), Error> {
        self.connect()?.execute("UPDATE sources SET synced = unixepoch() WHERE id = ?", [id])?;
        Ok(())
    }

    /// The id of the last game that was added.
    pub(crate) fn last_id(&self) -> Result<i64, Error> {
        let sql = "SELECT coalesce(max(id), 0) FROM games";
        Ok(self.connect()?.query_row(sql, [], |row| row.get(0))?)
    }

    /// How many games came after another and are not left out.
    pub(crate) fn added_since(&self, source: i64, id: i64) -> Result<usize, Error> {
        let sql = "SELECT count(*) FROM games WHERE source = ? AND id > ? AND NOT hidden";
        Ok(self.connect()?.query_row(sql, [source, id], |row| row.get(0))?)
    }

    /// When the newest game of an account was played, in seconds since 1970.
    /// Adds games to a source and leaves out the ones it has. `on_progress` gets the number
    /// of games so far and can stop the import. What was read until then stays.
    pub fn import(
        &self,
        source: i64,
        pgn: impl Read,
        mut on_progress: impl FnMut(usize) -> ControlFlow<()>,
    ) -> Result<Imported, Error> {
        let mut connection = self.connect()?;
        let owner = connection
            .query_row("SELECT kind, name FROM sources WHERE id = ?", [source], |row| {
                Ok((row.get::<_, Kind>(0)?, row.get::<_, String>(1)?))
            })
            .optional()?;
        // It was removed while its games were on their way.
        let Some((kind, name)) = owner else { return Ok(Imported::default()) };
        let you = (kind != Kind::Database).then_some(name);

        let mut done = Imported::default();
        let mut batch = Vec::with_capacity(BATCH);
        let mut failed = None;
        let mut write = |batch: &mut Vec<Record>| -> Result<usize, Error> {
            let change = connection.transaction()?;
            let added = add(&change, source, you.as_deref(), batch)?;
            change.commit()?;
            batch.clear();
            Ok(added)
        };
        chess::read_records(pgn, |record| {
            done.read += 1;
            // Games that ended before they began say nothing.
            if record.moves.len() > 1 {
                batch.push(record);
            }
            if batch.len() == BATCH {
                match write(&mut batch) {
                    Ok(added) => done.added += added,
                    Err(error) => {
                        failed = Some(error);
                        return ControlFlow::Break(());
                    }
                }
            }
            if done.read.is_multiple_of(TOLD) {
                on_progress(done.read)
            } else {
                ControlFlow::Continue(())
            }
        })?;
        if let Some(error) = failed {
            return Err(error);
        }
        done.added += write(&mut batch)?;
        Ok(done)
    }

    pub fn game(&self, id: i64) -> Result<StoredGame, Error> {
        let sql = "SELECT white, black, white_elo, black_elo, white_title, black_title, event, played, result, opening, link,
                   fen, moves, saved, control, clocks, termination
                   FROM games WHERE id = ?";
        let game = self.connect()?.query_row(sql, [id], |row| {
            Ok(StoredGame { pgn: to_pgn(row)?, saved: row.get("saved")? })
        });
        game.optional()?.ok_or(Error::NoSuchGame)
    }

    /// A game from the databases that a strong player won, neither very short nor very long.
    pub fn master_game(&self) -> Result<Option<StoredGame>, Error> {
        let sql = "SELECT id FROM games
                   WHERE source IN (SELECT id FROM sources WHERE kind = 'database')
                   AND result IN ('1-0', '0-1') AND fen IS NULL AND length(moves) BETWEEN 180 AND 500
                   AND iif(result = '1-0', white_elo, black_elo) >= 2400
                   ORDER BY random() LIMIT 1";
        let id = self.connect()?.query_row(sql, [], |row| row.get(0)).optional()?;
        id.map(|id| self.game(id)).transpose()
    }

    /// Remembers the file a game was saved to, so it opens with your notes next time.
    pub fn set_saved(&self, id: i64, name: &str) -> Result<(), Error> {
        self.connect()?.execute("UPDATE games SET saved = ? WHERE id = ?", params![name, id])?;
        Ok(())
    }

    pub fn rename_saved(&self, old: &str, new: &str) -> Result<(), Error> {
        self.connect()?.execute("UPDATE games SET saved = ? WHERE saved = ?", [new, old])?;
        Ok(())
    }
}

fn version(connection: &Connection) -> rusqlite::Result<usize> {
    connection.query_row("PRAGMA user_version", [], |row| row.get(0))
}

/// Several connections can read while one writes.
pub(crate) fn open(path: &Path) -> Result<Connection, rusqlite::Error> {
    /// SQLite does not wait for others while it changes the mode of a new file.
    static OPENING: Mutex<()> = Mutex::new(());
    let _turn = OPENING.lock().unwrap_or_else(PoisonError::into_inner);
    let connection = Connection::open(path)?;
    connection.busy_timeout(Duration::from_secs(30))?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    Ok(connection)
}

/// Gives space back to the disk once a quarter of the file is empty. That copies the whole file, so
/// it is not worth it for less. New games fill what is left.
pub(crate) fn shrink(connection: &Connection) -> rusqlite::Result<()> {
    let is_worth_it = connection.query_row(
        "SELECT freelist_count * 4 > page_count FROM pragma_freelist_count, pragma_page_count",
        [],
        |row| row.get(0),
    )?;
    if is_worth_it { connection.execute_batch("VACUUM") } else { Ok(()) }
}

fn add(
    change: &Transaction<'_>,
    source: i64,
    you: Option<&str>,
    batch: &[Record],
) -> Result<usize, Error> {
    let mut insert = change.prepare_cached(
        "INSERT OR IGNORE INTO games (source, link, white, black, white_elo, black_elo, event,
         played, result, speed, opening, family, you, fen, moves, control, clocks, white_title, black_title,
         termination, rated)
         VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )?;
    let mut fill = change.prepare_cached(
        "UPDATE games SET control = coalesce(control, ?), clocks = coalesce(clocks, ?),
         termination = coalesce(termination, ?)
         WHERE source = ? AND link = ? AND (clocks IS NULL OR termination IS NULL)",
    )?;
    let mut positions = Vec::new();
    let mut added = 0;
    for record in batch {
        let text = |name| record.tag(name).unwrap_or_default();
        let elo = |name| record.tag(name).and_then(|elo| elo.parse::<u16>().ok());
        let (white, black) = (text("White"), text("Black"));
        let you = you.and_then(|you| {
            let is_you = |name: &str| name.eq_ignore_ascii_case(you);
            if is_you(white) { Some("white") } else { is_you(black).then_some("black") }
        });
        let opening = opening(record);
        let control = record.tag("TimeControl");
        let clocks: Vec<_> = record.clocks.iter().map(u32::to_string).collect();
        let clocks = (!clocks.is_empty()).then(|| clocks.join(" "));
        let termination = record.tag("Termination");
        let new = insert.execute(params![
            source,
            link(record),
            white,
            black,
            elo("WhiteElo"),
            elo("BlackElo"),
            text("Event"),
            played(record),
            record.tag("Result").unwrap_or("*"),
            speed(control),
            opening,
            family(&opening),
            you,
            record.tag("FEN"),
            record.moves.join(" "),
            control,
            clocks,
            title(record, "WhiteTitle"),
            title(record, "BlackTitle"),
            termination,
            rated(text("Event")),
        ])?;
        if new == 0 {
            if clocks.is_some() || termination.is_some() {
                // It came from an older version, which did not keep all of it.
                fill.execute(params![control, clocks, termination, source, link(record)])?;
            }
            continue;
        }
        added += 1;
        let game = change.last_insert_rowid();
        let next = record.moves.iter().map(String::as_str).chain([""]);
        // A position that comes back counts once for each game.
        let mut seen = HashSet::new();
        for (ply, (&key, san)) in record.keys.iter().zip(next).enumerate() {
            if seen.insert(key) {
                positions.push((key, game, ply, san));
            }
        }
    }
    // In the order of the table, which is many times faster.
    positions.sort_unstable();
    let mut insert = change.prepare_cached("INSERT INTO positions VALUES (?, ?, ?, ?)")?;
    for (key, game, ply, san) in positions {
        insert.execute(params![key, game, ply, san])?;
    }
    Ok(added)
}

/// `GM`, `WIM` and so on. Some files write anything there.
fn title<'a>(record: &'a Record, tag: &str) -> Option<&'a str> {
    record
        .tag(tag)
        .filter(|title| title.len() <= 3 && title.bytes().all(|b| b.is_ascii_uppercase()))
}

/// Lichess writes `rated blitz game` or `casual blitz game`. Others do not say.
fn rated(event: &str) -> Option<bool> {
    let first = event.split(' ').next()?;
    if first.eq_ignore_ascii_case("rated") {
        return Some(true);
    }
    first.eq_ignore_ascii_case("casual").then_some(false)
}

/// The address of the game. Without one, the same game can be added twice.
fn link(record: &Record) -> Option<&str> {
    let tags = ["Link", "GameURL", "Site"].into_iter().filter_map(|name| record.tag(name));
    tags.into_iter().find(|link| link.starts_with("https://") && link.matches('/').count() > 2)
}

/// `2026-12-24 11:41:27`. Unknown days become the first, and unknown times midnight.
fn played(record: &Record) -> String {
    let date = record.tag("UTCDate").or(record.tag("Date")).unwrap_or_default();
    let mut parts = date.split('.');
    let mut part = |length: usize| {
        let part = parts.next().unwrap_or_default();
        (part.len() == length && part.bytes().all(|b| b.is_ascii_digit())).then_some(part)
    };
    let Some(year) = part(4) else { return String::new() };
    let (month, day) = (part(2).unwrap_or("01"), part(2).unwrap_or("01"));
    format!("{year}-{month}-{day} {}", record.tag("UTCTime").unwrap_or("00:00:00"))
}

/// From `600+5`, the way Lichess names speeds.
fn speed(time_control: Option<&str>) -> &'static str {
    let Some(control) = time_control else { return "" };
    if control.contains('/') {
        return "correspondence";
    }
    let (base, increment) = control.split_once('+').unwrap_or((control, "0"));
    let (Ok(base), Ok(increment)) = (base.parse::<u32>(), increment.parse::<u32>()) else {
        return "";
    };
    match base.saturating_add(increment.saturating_mul(40)) {
        0..180 => "bullet",
        180..480 => "blitz",
        480..1500 => "rapid",
        _ => "classical",
    }
}

fn opening(record: &Record) -> String {
    if let Some(name) = record.tag("Opening") {
        return name.to_owned();
    }
    // Chess.com only has it in an address: `.../openings/Sicilian-Defense-2.Nf3`.
    let address = record.tag("ECOUrl").and_then(|url| url.rsplit('/').next()).unwrap_or_default();
    let words = address.split('-').take_while(|word| !word.contains(|c: char| c.is_ascii_digit()));
    words.collect::<Vec<_>>().join(" ")
}

/// The part of the name that both sites share: `Sicilian Defense`.
fn family(opening: &str) -> String {
    const LAST_WORDS: [&str; 7] =
        ["Defense", "Opening", "Game", "Gambit", "Attack", "System", "Countergambit"];
    let name = opening.split([':', ',']).next().unwrap_or_default();
    let mut words = Vec::new();
    for word in name.split_whitespace() {
        words.push(word);
        if LAST_WORDS.contains(&word) {
            break;
        }
    }
    words.join(" ").replace('\'', "")
}

fn to_pgn(row: &Row<'_>) -> rusqlite::Result<String> {
    let mut pgn = String::new();
    let mut tag = |name: &str, value: String| {
        if !value.is_empty() {
            let value = value.replace('\\', "\\\\").replace('"', "\\\"");
            pgn.push_str(&format!("[{name} \"{value}\"]\n"));
        }
    };
    let text = |name| row.get::<_, Option<String>>(name).map(Option::unwrap_or_default);
    let number = |name| {
        let elo = row.get::<_, Option<u16>>(name)?;
        Ok::<_, rusqlite::Error>(elo.map(|elo| elo.to_string()).unwrap_or_default())
    };
    tag("Event", text("event")?);
    tag("Site", text("link")?);
    tag("Date", text("played")?.get(..10).unwrap_or_default().replace('-', "."));
    tag("White", text("white")?);
    tag("Black", text("black")?);
    tag("Result", text("result")?);
    tag("WhiteElo", number("white_elo")?);
    tag("BlackElo", number("black_elo")?);
    tag("WhiteTitle", text("white_title")?);
    tag("BlackTitle", text("black_title")?);
    tag("Opening", text("opening")?);
    tag("TimeControl", text("control")?);
    tag("Termination", text("termination")?);
    tag("FEN", text("fen")?);
    let (moves, clocks) = (text("moves")?, text("clocks")?);
    let mut clocks = clocks.split(' ').filter_map(|clock| clock.parse().ok());
    let moves = moves.split(' ').map(|san| match clocks.next() {
        Some(clock) => format!("{san} {{ [%clk {}] }}", chess::show_clock(clock)),
        None => san.to_owned(),
    });
    Ok(format!("{pgn}\n{} {}\n", moves.collect::<Vec<_>>().join(" "), text("result")?))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::Person;

    pub const TWO_GAMES: &str = "\
[Event \"Rated blitz game\"]
[Site \"https://lichess.org/aaaaaaaa\"]
[White \"Ann\"]
[Black \"bob\"]
[Result \"1-0\"]
[UTCDate \"2026.12.24\"]
[UTCTime \"11:41:27\"]
[WhiteElo \"1500\"]
[WhiteTitle \"WGM\"]
[BlackTitle \"Boss of all\"]
[BlackElo \"1600\"]
[TimeControl \"180+2\"]
[Opening \"Sicilian Defense: Old Sicilian\"]

1. e4 c5 2. Nf3 Nc6 1-0

[Event \"Live Chess\"]
[Link \"https://www.chess.com/game/live/1\"]
[White \"Bob\"]
[Black \"Cy \\\"C\\\"\"]
[Result \"1/2-1/2\"]
[UTCDate \"2026.12.25\"]
[UTCTime \"08:00:00\"]
[WhiteElo \"1610\"]
[BlackElo \"1400\"]
[TimeControl \"600\"]
[ECOUrl \"https://www.chess.com/openings/Sicilian-Defense-Open-2...Nc6-3.d4\"]

1. Nf3 c5 2. e4 Nc6 3. d4 1/2-1/2
";

    /// Bob's account with two games, and an empty database.
    pub fn games() -> (tempfile::TempDir, Games, i64) {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("data/games.db"));
        let bob =
            games.add_source(Kind::Lichess, "bob", Some(games.add_person("Bob").unwrap())).unwrap();
        let go_on = |_| ControlFlow::Continue(());
        let done = games.import(bob, TWO_GAMES.as_bytes(), go_on).unwrap();
        assert_eq!(done, Imported { added: 2, read: 2 });
        (folder, games, bob)
    }

    #[test]
    fn importing_again_adds_nothing() {
        let (_folder, games, bob) = games();
        let go_on = |_| ControlFlow::Continue(());
        let again = games.import(bob, TWO_GAMES.as_bytes(), go_on).unwrap();
        assert_eq!(again, Imported { added: 0, read: 2 });
        assert!(matches!(games.add_source(Kind::Lichess, "BOB", None), Err(Error::Known)));
    }

    #[test]
    fn an_older_file_is_brought_up_to_date() {
        let (_folder, games, _) = games();
        let old = "DROP INDEX games_shown; DROP VIEW own; ALTER TABLE sources DROP COLUMN person; DROP TABLE people;
                   ALTER TABLE games DROP COLUMN control; ALTER TABLE games DROP COLUMN clocks;
                   DROP TABLE slips; DROP TABLE reviews;
                   ALTER TABLE games DROP COLUMN white_title; ALTER TABLE games DROP COLUMN black_title;
                   ALTER TABLE games DROP COLUMN termination; ALTER TABLE games DROP COLUMN hidden;
                   ALTER TABLE games DROP COLUMN rated; ALTER TABLE sources DROP COLUMN rules;
                   PRAGMA user_version = 1;";
        games.connect().unwrap().execute_batch(old).unwrap();
        assert_eq!(games.patterns().unwrap().waiting, 2);
        let person = Person { id: 1, name: "bob".into(), active: true };
        assert_eq!(games.people().unwrap(), [person]);
        assert_eq!(games.sources().unwrap()[0].games, 2);
    }

    #[test]
    fn a_new_file_can_be_opened_many_times_at_once() {
        for _ in 0..20 {
            let folder = tempfile::tempdir().unwrap();
            let games = Games::new(folder.path().join("games.db"));
            std::thread::scope(|scope| {
                let opened: Vec<_> = (0..8).map(|_| scope.spawn(|| games.sources())).collect();
                for sources in opened {
                    assert_eq!(sources.join().unwrap().unwrap(), []);
                }
            });
        }
    }

    #[test]
    fn known_games_get_the_clocks_and_the_ending_they_lack() {
        let (_folder, games, bob) = games();
        let timed = TWO_GAMES.replace("1. e4 c5", "1. e4 {[%clk 0:02:59]} c5 {[%clk 0:02:58.5]}");
        let timed = timed.replace("[UTCTime", "[Termination \"Ann won on time\"]\n[UTCTime");
        let done = games.import(bob, timed.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        assert_eq!(done.added, 0);
        let read = chess::read_games(&games.game(1).unwrap().pgn, 1).unwrap().remove(0);
        let clocks: Vec<_> = read.game().nodes().map(|node| node.clock).collect();
        assert_eq!(clocks, [None, Some(179_000), Some(178_500), None, None]);
        assert_eq!(read.game().header("TimeControl"), Some("180+2"));
        assert_eq!(read.game().header("Termination"), Some("Ann won on time"));
    }

    #[test]
    fn a_stored_game_can_be_opened() {
        let (_folder, games, _) = games();
        let stored = games.game(2).unwrap();
        let read = chess::read_games(&stored.pgn, 1).unwrap().remove(0);
        assert_eq!(read.game().header("Black"), Some("Cy \"C\""));
        assert_eq!(read.game().header("Date"), Some("2026.12.25"));
        let titled = chess::read_games(&games.game(1).unwrap().pgn, 1).unwrap().remove(0);
        assert_eq!(titled.game().header("WhiteTitle"), Some("WGM"));
        assert_eq!(titled.game().header("BlackTitle"), None);
        assert_eq!(read.game().nodes().count(), 6);
        games.set_saved(2, "Mine").unwrap();
        games.rename_saved("Mine", "Folder/Mine").unwrap();
        assert_eq!(games.game(2).unwrap().saved.as_deref(), Some("Folder/Mine"));
        assert!(matches!(games.game(9), Err(Error::NoSuchGame)));
    }

    #[test]
    fn removing_a_source_removes_its_games() {
        let (_folder, games, bob) = games();
        games.remove_source(bob).unwrap();
        assert_eq!(games.sources().unwrap(), []);
        let count = |table: &str| {
            let sql = format!("SELECT count(*) FROM {table}");
            games.connect().unwrap().query_row(&sql, [], |row| row.get::<_, i64>(0)).unwrap()
        };
        assert_eq!((count("games"), count("positions")), (0, 0));
    }

    #[test]
    fn names_speeds_and_openings_like_the_sites() {
        for (control, name) in [
            ("60", "bullet"),
            ("180+2", "blitz"),
            ("600", "rapid"),
            ("1800+20", "classical"),
            ("1/86400", "correspondence"),
            ("?", ""),
        ] {
            assert_eq!(speed(Some(control)), name, "{control}");
        }
        assert_eq!(family("Queen's Pawn Game: London System"), "Queens Pawn Game");
        assert_eq!(family("Sicilian Defense Open Najdorf Variation"), "Sicilian Defense");
        assert_eq!(family("Ruy Lopez"), "Ruy Lopez");
    }
}
