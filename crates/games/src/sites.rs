use serde::{Deserialize, Serialize};

use crate::{Error, Games, Imported, Kind, Source, store::go_on};

const PGN: &str = "application/x-chess-pgn";
/// Everything but the variants.
const LICHESS_SPEEDS: &str = "ultraBullet,bullet,blitz,rapid,classical,correspondence";

/// A website with public games. Reading them needs only the name of the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Lichess,
    ChessCom,
}

/// How far the reading of an account is.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Reading {
    pub games: usize,
    /// The share that is done, from 0 to 1, if the site says how much there is.
    pub done: Option<f64>,
}

#[derive(Deserialize)]
struct Player {
    username: String,
    /// Only Lichess has it.
    count: Option<Count>,
    #[serde(default)]
    disabled: bool,
}

#[derive(Deserialize)]
struct Count {
    all: usize,
}

impl Site {
    pub fn of(kind: Kind) -> Option<Self> {
        match kind {
            Kind::Lichess => Some(Self::Lichess),
            Kind::ChessCom => Some(Self::ChessCom),
            Kind::Database => None,
        }
    }

    /// The name as the site writes it, if there is such a player.
    pub fn find(self, name: &str) -> Result<String, Error> {
        let name = name.trim();
        let missing = || Error::NoSuchPlayer(name.to_owned());
        // It becomes part of an address.
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || "-_".contains(c)) {
            return Err(missing());
        }
        let url = match self {
            Self::Lichess => format!("https://lichess.org/api/user/{name}"),
            Self::ChessCom => {
                format!("https://api.chess.com/pub/player/{}", name.to_lowercase())
            }
        };
        match net::json::<Player>(&url) {
            Ok(player) if !player.disabled => Ok(player.username),
            Ok(_) | Err(net::Error::NotFound) => Err(missing()),
            Err(error) => Err(error.into()),
        }
    }

    /// Adds the games played since last time, or the newest `first` games the first time.
    pub fn sync(
        self,
        games: &Games,
        source: &Source,
        first: usize,
        on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
    ) -> Result<usize, Error> {
        // Without a finished first time, start over. Known games are left out anyway.
        let since = if source.synced.is_some() { games.newest(source.id)? } else { None };
        let added = match self {
            Self::Lichess => lichess(games, source, since, first, on_progress)?,
            Self::ChessCom => chess_com(games, source, since, first, on_progress)?,
        };
        games.mark_synced(source.id)?;
        Ok(added)
    }
}

fn lichess(
    games: &Games,
    source: &Source,
    since: Option<i64>,
    first: usize,
    mut on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
) -> Result<usize, Error> {
    let (range, expected) = match since {
        Some(time) => (format!("since={}", time * 1000), None),
        None => {
            let player =
                net::json::<Player>(&format!("https://lichess.org/api/user/{}", source.name));
            let count = player.ok().and_then(|player| player.count);
            (format!("max={first}"), count.map(|count| count.all.min(first)))
        }
    };
    let url = format!(
        "https://lichess.org/api/games/user/{}?{range}&perfType={LICHESS_SPEEDS}&opening=true&clocks=true",
        source.name
    );
    let mut stopped = None;
    let done = games.import(source.id, net::stream(&url, PGN)?, |games| {
        // Variants are counted but not read, so it can end early.
        let done = expected.map(|expected| (games as f64 / expected.max(1) as f64).min(1.0));
        go_on(on_progress(Reading { games, done }), &mut stopped)
    })?;
    stopped.map_or(Ok(done.added), |error| Err(error.into()))
}

/// Chess.com has one file for each month.
fn chess_com(
    games: &Games,
    source: &Source,
    since: Option<i64>,
    first: usize,
    mut on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
) -> Result<usize, Error> {
    #[derive(Deserialize)]
    struct Archives {
        archives: Vec<String>,
    }
    let player = format!("https://api.chess.com/pub/player/{}", source.name.to_lowercase());
    let Archives { archives } = net::json(&format!("{player}/games/archives"))?;
    let oldest = since.map(month);

    let months: Vec<_> = archives
        .iter()
        .rev()
        .filter_map(|archive| month_of(archive))
        .take_while(|month| oldest.as_ref().is_none_or(|oldest| month >= oldest))
        .collect();

    let mut total = Imported::default();
    let mut stopped = None;
    for (index, month) in months.iter().enumerate() {
        let pgn = net::stream(&format!("{player}/games/{month}/pgn"), PGN)?;
        let by_month = index as f64 / months.len() as f64;
        let done = games.import(source.id, pgn, |read| {
            let games = total.read + read;
            // The first time it ends with the months or with enough games.
            let by_games = if oldest.is_none() { games as f64 / first.max(1) as f64 } else { 0.0 };
            let reading = Reading { games, done: Some(by_month.max(by_games).min(1.0)) };
            go_on(on_progress(reading), &mut stopped)
        })?;
        if let Some(error) = stopped {
            return Err(error.into());
        }
        total.read += done.read;
        total.added += done.added;
        if oldest.is_none() && total.read >= first {
            break;
        }
    }
    Ok(total.added)
}

/// `2026/12` from the end of an address.
fn month_of(archive: &str) -> Option<String> {
    let mut parts = archive.rsplit('/');
    let (month, year) = (parts.next()?, parts.next()?);
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit());
    (is_number(month) && is_number(year)).then(|| format!("{year}/{month}"))
}

/// `2026/12` for seconds since 1970.
fn month(seconds: i64) -> String {
    // Days to date, by Howard Hinnant's `civil_from_days`. Only for years after 1970.
    let days = seconds / 86_400 + 719_468;
    let era = days / 146_097;
    let day = days % 146_097;
    let year = (day - day / 1460 + day / 36_524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (month, next) = if month < 10 { (month + 3, 0) } else { (month - 9, 1) };
    format!("{}/{month:02}", era * 400 + year + next)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_month() {
        for (seconds, name) in [
            (0, "1970/01"),
            (951_782_400, "2000/02"),
            (951_868_800, "2000/03"),
            (1_798_185_600, "2026/12"),
            (1_798_761_600, "2027/01"),
        ] {
            assert_eq!(month(seconds), name);
        }
    }

    #[test]
    fn reads_the_month_from_an_address() {
        assert_eq!(month_of("https://x/games/2026/12").as_deref(), Some("2026/12"));
        assert_eq!(month_of("https://x/games/2026/../me"), None);
    }

    #[test]
    fn refuses_names_that_change_the_address() {
        for name in ["", "a/b", "a?b", "../x", "a b"] {
            assert!(matches!(Site::Lichess.find(name), Err(Error::NoSuchPlayer(_))), "{name}");
        }
    }

    #[test]
    #[ignore = "needs the internet"]
    fn reads_games_from_both_sites() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        for (kind, name) in [(Kind::Lichess, "Thibault"), (Kind::ChessCom, "Erik")] {
            let site = Site::of(kind).unwrap();
            let id = games.add_source(kind, &site.find(name).unwrap(), None).unwrap();
            let source = || games.sources().unwrap().into_iter().find(|s| s.id == id).unwrap();
            let last = std::cell::Cell::new(None);
            let mut go_on = |reading: Reading| {
                last.set(reading.done);
                Ok(())
            };
            assert!(site.sync(&games, &source(), 20, &mut go_on).unwrap() > 5, "{name}");
            let first = last.get();
            // The second time there is little or nothing new.
            assert!(site.sync(&games, &source(), 20, &mut go_on).unwrap() < 5, "{name}");
            assert_eq!(first, Some(1.0), "{name}");
        }
        assert!(games.profile(crate::Period::All, "").unwrap().total.won > 0);
        assert!(matches!(Site::ChessCom.find("a-b-c-d-e-f-0"), Err(Error::NoSuchPlayer(_))));
    }
}
