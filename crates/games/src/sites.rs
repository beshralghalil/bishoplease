use std::io::BufReader;

use serde::{Deserialize, Serialize};

use crate::{Error, Games, Keep, Kind, Rules, Source, store::go_on};

const PGN: &str = "application/x-chess-pgn";
/// Games of long time controls may arrive late.
const OVERLAP: i64 = 86_400;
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

    /// Adds the games played since last time. The first time it takes as many as the rules of the
    /// account want, or the newest `first` games if they do not say. Returns how many are new and
    /// not left out.
    pub fn sync(
        self,
        games: &Games,
        source: &Source,
        first: usize,
        on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
    ) -> Result<usize, Error> {
        let since = since(source.synced);
        let first = match source.rules.keep {
            None => Some(first),
            Some(Keep::Newest(count)) => Some(count),
            Some(Keep::All | Keep::Since(_)) => None,
        };
        let last = games.last_id()?;
        let done = match self {
            Self::Lichess => lichess(games, source, since, first, on_progress),
            Self::ChessCom => chess_com(games, source, since, first, on_progress),
        };
        // Also for what came before it was stopped.
        games.apply_rules(source.id)?;
        done?;
        games.mark_synced(source.id)?;
        games.added_since(source.id, last)
    }
}

/// From the last update that finished, not from the newest game: the sites send the newest first,
/// so one that stopped half way has a gap behind it. Known games are left out anyway.
fn since(synced: Option<i64>) -> Option<i64> {
    synced.map(|at| at - OVERLAP)
}

fn lichess(
    games: &Games,
    source: &Source,
    since: Option<i64>,
    first: Option<usize>,
    mut on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
) -> Result<(), Error> {
    let Rules { speeds, rated_only, .. } = &source.rules;
    let mut wishes = format!("perfType={}", lichess_speeds(speeds));
    if *rated_only {
        wishes += "&rated=true";
    }
    let mut expected = None;
    if let Some(time) = since {
        wishes += &format!("&since={}", time * 1000);
    } else {
        if let Some(day) = source.rules.since() {
            wishes += &format!("&since={}", games.start_of(day)? * 1000);
        }
        if let Some(first) = first {
            wishes += &format!("&max={first}");
        }
        // The site only counts all games together.
        if speeds.is_empty() && !rated_only && source.rules.since().is_none() {
            let url = format!("https://lichess.org/api/user/{}", source.name);
            let count = net::json::<Player>(&url).ok().and_then(|player| player.count);
            expected = count.map(|count| first.map_or(count.all, |first| count.all.min(first)));
        }
    }
    let url = format!(
        "https://lichess.org/api/games/user/{}?{wishes}&opening=true&clocks=true",
        source.name
    );
    let mut stopped = None;
    games.import(source.id, net::stream(&url, PGN)?, |games| {
        // Variants are counted but not read, so it can end early.
        let done = expected.map(|expected| (games as f64 / expected.max(1) as f64).min(1.0));
        go_on(on_progress(Reading { games, done }), &mut stopped)
    })?;
    stopped.map_or(Ok(()), |error| Err(error.into()))
}

/// The same speeds as Lichess calls them, without the variants.
fn lichess_speeds(speeds: &[String]) -> String {
    const ALL: [&str; 5] = ["ultraBullet,bullet", "blitz", "rapid", "classical", "correspondence"];
    let is_wanted = |name: &&str| {
        speeds.is_empty() || speeds.iter().any(|speed| name.split(',').any(|name| name == speed))
    };
    ALL.into_iter().filter(is_wanted).collect::<Vec<_>>().join(",")
}

/// Chess.com has one file for each month.
fn chess_com(
    games: &Games,
    source: &Source,
    since: Option<i64>,
    first: Option<usize>,
    mut on_progress: impl FnMut(Reading) -> Result<(), net::Error>,
) -> Result<(), Error> {
    #[derive(Deserialize)]
    struct Archives {
        archives: Vec<String>,
    }
    let player = format!("https://api.chess.com/pub/player/{}", source.name.to_lowercase());
    let Archives { archives } = net::json(&format!("{player}/games/archives"))?;
    let day = source.rules.since();
    let oldest = since.map(month).or_else(|| Some(day?.get(..7)?.replace('-', "/")));
    // Only the first time it ends with enough games. After that it has to reach the last ones.
    let enough = if since.is_none() { first } else { None };

    let months: Vec<_> = archives
        .iter()
        .rev()
        .filter_map(|archive| month_of(archive))
        .take_while(|month| oldest.as_ref().is_none_or(|oldest| month >= oldest))
        .collect();

    let is_plain = source.rules.speeds.is_empty() && !source.rules.rated_only;
    let mut read = 0;
    let mut stopped = None;
    for (index, month) in months.iter().enumerate() {
        let url = format!("{player}/games/{month}");
        let pgn = net::stream(&format!("{url}/pgn"), PGN)?;
        let by_month = index as f64 / months.len() as f64;
        let done = games.import(source.id, pgn, |now| {
            // With other rules nobody knows how many of them will fit.
            let by_games = match enough {
                Some(enough) if is_plain => (read + now) as f64 / enough.max(1) as f64,
                _ => 0.0,
            };
            let done = Some(by_month.max(by_games).min(1.0));
            let reading = Reading { games: read + now, done };
            go_on(on_progress(reading), &mut stopped)
        })?;
        if let Some(error) = stopped {
            return Err(error.into());
        }
        read += done.read;
        if source.rules.rated_only {
            games.mark_casual(source.id, &casual(&url)?)?;
        }
        let fitting = games.fitting(source.id, &source.rules, &month.replace('/', "-"))?;
        if enough.is_some_and(|enough| fitting >= enough) {
            break;
        }
    }
    Ok(on_progress(Reading { games: read, done: Some(1.0) })?)
}

/// The links of the games of a month that were not rated. Only the longer list says so.
fn casual(month: &str) -> Result<Vec<String>, Error> {
    let body = net::stream(month, "application/json")?;
    let Month { games } = serde_json::from_reader(BufReader::new(body))?;
    let casual = games.iter().filter(|game| !game.rated);
    Ok(casual.filter_map(|game| link_in(&game.pgn)).map(str::to_owned).collect())
}

#[derive(Deserialize)]
struct Month {
    games: Vec<Listed>,
}

#[derive(Deserialize)]
struct Listed {
    #[serde(default = "yes")]
    rated: bool,
    /// Has the same link as the other file. The one beside it can be a different one.
    #[serde(default)]
    pgn: String,
}

fn yes() -> bool {
    true
}

fn link_in(pgn: &str) -> Option<&str> {
    pgn.split_once("[Link \"")?.1.split('"').next()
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
    use std::ops::ControlFlow;

    use super::*;
    use crate::Query;
    use crate::store::tests::games;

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
    fn an_update_that_stopped_leaves_no_gap() {
        let (_folder, games, bob) = games();
        let synced = || games.sources().unwrap()[0].synced;
        assert_eq!(since(synced()), None);
        games.mark_synced(bob).unwrap();
        let finished = synced().unwrap();
        // Only the newest of many new games arrives.
        let newest = "[Site \"https://lichess.org/bbbbbbbb\"]\n[White \"bob\"]\n[Black \"Cy\"]\n\
                      [UTCDate \"2099.01.01\"]\n\n1. e4 e5 *\n";
        games.import(bob, newest.as_bytes(), |_| ControlFlow::Break(())).unwrap();
        assert_eq!(since(synced()), Some(finished - OVERLAP));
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
    fn asks_lichess_for_the_wanted_speeds() {
        assert!(lichess_speeds(&[]).ends_with("blitz,rapid,classical,correspondence"));
        assert_eq!(lichess_speeds(&["rapid".into(), "bullet".into()]), "ultraBullet,bullet,rapid");
    }

    #[test]
    fn finds_the_games_that_were_not_rated() {
        let json = r#"{"games": [
            {"url": "x/29", "rated": false, "pgn": "[Event \"\"]\n[Link \"https://x/a-b\"]\n\n1. e4"},
            {"url": "x/30", "rated": true, "pgn": "[Link \"https://x/c\"]"}, {"url": "x/31"}]}"#;
        let Month { games } = serde_json::from_str(json).unwrap();
        let rated: Vec<_> = games.iter().map(|game| (game.rated, link_in(&game.pgn))).collect();
        assert_eq!(
            rated,
            [(false, Some("https://x/a-b")), (true, Some("https://x/c")), (true, None)]
        );
    }

    #[test]
    #[ignore = "needs the internet"]
    fn reads_games_from_lichess() {
        reads_games(Kind::Lichess, "Thibault");
    }

    #[test]
    #[ignore = "needs the internet"]
    fn reads_games_from_chess_com() {
        reads_games(Kind::ChessCom, "Erik");
        assert!(matches!(Site::ChessCom.find("a-b-c-d-e-f-0"), Err(Error::NoSuchPlayer(_))));
    }

    fn reads_games(kind: Kind, name: &str) {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let person = games.add_person(name).unwrap();
        let site = Site::of(kind).unwrap();
        let id = games.add_source(kind, &site.find(name).unwrap(), Some(person)).unwrap();
        let source = || games.sources().unwrap().into_iter().find(|s| s.id == id).unwrap();
        let mut last = None;
        let mut sync = || {
            site.sync(&games, &source(), 20, |reading| {
                last = reading.done;
                Ok(())
            })
        };
        assert!(sync().unwrap() > 5);
        // The second time there is little or nothing new.
        assert!(sync().unwrap() < 5);
        assert_eq!(last, Some(1.0));

        // Only what the rules ask for.
        let speeds = vec!["blitz".into(), "correspondence".into()];
        let keep = Some(Keep::Newest(15));
        let rules = Rules { keep, speeds, rated_only: true, ..Rules::default() };
        games.set_rules(id, &rules).unwrap();
        site.sync(&games, &source(), 20, |_| Ok(())).unwrap();
        let found = games.search(&Query { source: Some(id), ..Query::default() }).unwrap().games;
        assert_eq!(found.len(), 15);
        assert!(found.iter().all(|g| ["blitz", "correspondence"].contains(&g.speed.as_str())));
        assert!(games.profile(crate::Period::All, "").unwrap().total.won > 0);
    }
}
