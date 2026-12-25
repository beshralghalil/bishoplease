use std::ops::ControlFlow;

use serde::Deserialize;

use crate::{Error, Games, Imported, Kind, Source};

const PGN: &str = "application/x-chess-pgn";
/// Everything but the variants.
const LICHESS_SPEEDS: &str = "ultraBullet,bullet,blitz,rapid,classical,correspondence";

/// A website with public games. Reading them needs only the name of the player.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Site {
    Lichess,
    ChessCom,
}

#[derive(Deserialize)]
struct Player {
    username: String,
    #[serde(default)]
    disabled: bool,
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
    /// `on_progress` gets the number of games so far and can stop it.
    pub fn sync(
        self,
        games: &Games,
        source: &Source,
        first: usize,
        on_progress: impl FnMut(usize) -> ControlFlow<()>,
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
    on_progress: impl FnMut(usize) -> ControlFlow<()>,
) -> Result<usize, Error> {
    let range = match since {
        Some(time) => format!("since={}", time * 1000),
        None => format!("max={first}"),
    };
    let url = format!(
        "https://lichess.org/api/games/user/{}?{range}&perfType={LICHESS_SPEEDS}&opening=true&clocks=true",
        source.name
    );
    Ok(games.import(source.id, net::stream(&url, PGN)?, on_progress)?.added)
}

/// Chess.com has one file for each month.
fn chess_com(
    games: &Games,
    source: &Source,
    since: Option<i64>,
    first: usize,
    mut on_progress: impl FnMut(usize) -> ControlFlow<()>,
) -> Result<usize, Error> {
    #[derive(Deserialize)]
    struct Archives {
        archives: Vec<String>,
    }
    let player = format!("https://api.chess.com/pub/player/{}", source.name.to_lowercase());
    let Archives { archives } = net::json(&format!("{player}/games/archives"))?;
    let oldest = since.map(month);

    let mut total = Imported::default();
    for archive in archives.iter().rev() {
        let mut parts = archive.rsplit('/');
        let (Some(month), Some(year)) = (parts.next(), parts.next()) else { continue };
        let is_number = |part: &str| part.bytes().all(|b| b.is_ascii_digit());
        if !is_number(month) || !is_number(year) {
            continue;
        }
        let name = format!("{year}/{month}");
        if oldest.as_ref().is_some_and(|oldest| name < *oldest) {
            break;
        }
        let pgn = net::stream(&format!("{player}/games/{name}/pgn"), PGN)?;
        let mut stopped = false;
        let done = games.import(source.id, pgn, |read| {
            let flow = on_progress(total.read + read);
            stopped = flow.is_break();
            flow
        })?;
        total.read += done.read;
        total.added += done.added;
        if stopped || (oldest.is_none() && total.read >= first) {
            break;
        }
    }
    Ok(total.added)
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
            let go_on = |_| ControlFlow::Continue(());
            assert!(site.sync(&games, &source(), 20, go_on).unwrap() > 5, "{name}");
            // The second time there is little or nothing new.
            assert!(site.sync(&games, &source(), 20, go_on).unwrap() < 5, "{name}");
        }
        assert!(games.profile(crate::Period::All, "").unwrap().total.won > 0);
        assert!(matches!(Site::ChessCom.find("a-b-c-d-e-f-0"), Err(Error::NoSuchPlayer(_))));
    }
}
