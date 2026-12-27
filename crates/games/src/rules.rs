//! What to take from an account. Games that are left out are only hidden, so nothing is lost
//! when you change your mind.

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Error, Games};

const SPEEDS: [&str; 5] = ["bullet", "blitz", "rapid", "classical", "correspondence"];

/// The wishes for one account. Whatever is empty follows the general settings.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Rules {
    pub keep: Option<Keep>,
    /// Empty for all of them.
    pub speeds: Vec<String>,
    pub rated_only: bool,
    pub every: Option<Every>,
    /// Its games are not reviewed by themselves.
    pub skip_reviews: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Keep {
    All,
    Newest(usize),
    /// From this day on, such as `2026-01-31`.
    Since(String),
}

/// How often to look for new games. The interface keeps the time.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Every {
    #[serde(rename = "never")]
    Never,
    #[serde(rename = "start")]
    Start,
    #[serde(rename = "10")]
    TenMinutes,
    #[serde(rename = "60")]
    Hour,
}

impl Rules {
    fn check(&self) -> Result<(), Error> {
        let is_known = |speed: &String| SPEEDS.contains(&speed.as_str());
        let is_kept = match &self.keep {
            Some(Keep::Newest(count)) => (1..=1_000_000).contains(count),
            Some(Keep::Since(day)) => is_day(day),
            Some(Keep::All) | None => true,
        };
        if is_kept && self.speeds.iter().all(is_known) { Ok(()) } else { Err(Error::Rules) }
    }

    /// Whether other games have to be read than before.
    fn reads_like(&self, other: &Self) -> bool {
        self.keep == other.keep
            && self.speeds == other.speeds
            && self.rated_only == other.rated_only
    }

    pub(crate) fn since(&self) -> Option<&str> {
        if let Some(Keep::Since(day)) = &self.keep { Some(day) } else { None }
    }

    /// An SQL condition for the games of the account ?1. Everything in it was checked.
    fn condition(&self) -> String {
        let mut condition = "source = ?1".to_owned();
        if let Some(day) = self.since().filter(|day| is_day(day)) {
            condition += &format!(" AND played >= '{day}'");
        }
        if !self.speeds.is_empty() {
            let known = SPEEDS.iter().filter(|known| self.speeds.iter().any(|s| s == *known));
            let list: Vec<_> = known.map(|speed| format!("'{speed}'")).collect();
            condition += &format!(" AND speed IN ({})", list.join(", "));
        }
        if self.rated_only {
            // Unknown counts as rated, because nearly all games are.
            condition += " AND rated IS NOT 0";
        }
        condition
    }
}

fn is_day(day: &str) -> bool {
    day.len() == 10
        && day.bytes().enumerate().all(|(at, byte)| match at {
            4 | 7 => byte == b'-',
            _ => byte.is_ascii_digit(),
        })
}

impl Games {
    pub fn set_rules(&self, source: i64, rules: &Rules) -> Result<(), Error> {
        rules.check()?;
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        let old = rules_of(&change, source)?;
        change.execute(
            "UPDATE sources SET rules = ?2, synced = iif(?3, synced, NULL) WHERE id = ?1",
            params![source, serde_json::to_string(rules)?, rules.reads_like(&old)],
        )?;
        hide(&change, source, rules)?;
        Ok(change.commit()?)
    }

    /// Hides what the rules leave out, and shows the rest again.
    pub(crate) fn apply_rules(&self, source: i64) -> Result<(), Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        hide(&change, source, &rules_of(&change, source)?)?;
        Ok(change.commit()?)
    }

    /// When a day began in UTC, in seconds since 1970.
    pub(crate) fn start_of(&self, day: &str) -> Result<i64, Error> {
        let sql = "SELECT unixepoch(?)";
        let start: Option<i64> = self.connect()?.query_row(sql, [day], |row| row.get(0))?;
        start.ok_or(Error::Rules)
    }

    /// How many games since a day fit the rules, however many are wanted.
    pub(crate) fn fitting(&self, source: i64, rules: &Rules, day: &str) -> Result<usize, Error> {
        let sql =
            format!("SELECT count(*) FROM games WHERE {} AND played >= ?2", rules.condition());
        Ok(self.connect()?.query_row(&sql, params![source, day], |row| row.get(0))?)
    }

    /// Chess.com does not say in the game itself that nothing was at stake.
    pub(crate) fn mark_casual(&self, source: i64, links: &[String]) -> Result<(), Error> {
        let mut connection = self.connect()?;
        let change = connection.transaction()?;
        for link in links {
            let sql = "UPDATE games SET rated = 0 WHERE source = ? AND link = ?";
            change.execute(sql, params![source, link])?;
        }
        Ok(change.commit()?)
    }

    /// Games of the active person that the rules leave out.
    pub fn hidden_games(&self) -> Result<Vec<i64>, Error> {
        let connection = self.connect()?;
        let mut games = connection.prepare(
            "SELECT id FROM games WHERE hidden AND source IN (
                 SELECT sources.id FROM sources JOIN people ON people.id = person WHERE active)",
        )?;
        let games = games.query_map([], |row| row.get(0))?;
        Ok(games.collect::<Result<_, _>>()?)
    }
}

pub(crate) fn read(text: Option<String>) -> Rules {
    text.and_then(|text| serde_json::from_str(&text).ok()).unwrap_or_default()
}

fn rules_of(connection: &Connection, source: i64) -> Result<Rules, Error> {
    let sql = "SELECT rules FROM sources WHERE id = ?";
    Ok(read(connection.query_row(sql, [source], |row| row.get(0)).optional()?.flatten()))
}

fn hide(connection: &Connection, source: i64, rules: &Rules) -> Result<(), Error> {
    // SQLite reads a negative limit as none.
    let limit = match rules.keep {
        Some(Keep::Newest(count)) => i64::try_from(count).unwrap_or(i64::MAX),
        _ => -1,
    };
    let sql = format!(
        "WITH kept AS (SELECT id FROM games WHERE {} ORDER BY played DESC, id DESC LIMIT ?2)
         UPDATE games SET hidden = NOT hidden
         WHERE source = ?1 AND hidden = (id IN (SELECT id FROM kept))",
        rules.condition()
    );
    connection.execute(&sql, params![source, limit])?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::ops::ControlFlow;

    use super::*;
    use crate::{Kind, Period, Query, Scope};

    /// Ann's account with five games on five days: three blitz, one of them casual, and two rapid.
    fn account() -> (tempfile::TempDir, Games, i64) {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        let person = games.add_person("Ann").unwrap();
        let ann = games.add_source(Kind::Lichess, "ann", Some(person)).unwrap();
        let list =
            [("rated", 180), ("rated", 600), ("Casual", 180), ("Rated", 600), ("rated", 180)];
        let pgn: String = (1..)
            .zip(list)
            .map(|(day, (rated, time))| {
                format!(
                    "[Event \"{rated} game\"]\n[Site \"https://lichess.org/{day}\"]\n\
                     [White \"Ann\"]\n[Black \"Bob\"]\n[UTCDate \"2026.12.0{day}\"]\n\
                     [TimeControl \"{time}\"]\n[Result \"1-0\"]\n\n1. e4 e5 1-0\n\n"
                )
            })
            .collect();
        games.import(ann, pgn.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        games.mark_synced(ann).unwrap();
        (folder, games, ann)
    }

    /// The days of the games that are left, the newest first.
    fn days(games: &Games) -> Vec<String> {
        let found = games.search(&Query::default()).unwrap().games;
        found.iter().map(|game| game.played[9..10].to_owned()).collect()
    }

    #[test]
    fn each_rule_leaves_games_out() {
        let (_folder, games, ann) = account();
        let speeds = |list: &[&str]| list.iter().map(|speed| (*speed).to_owned()).collect();
        for (rules, left) in [
            (Rules::default(), "54321"),
            (Rules { keep: Some(Keep::Newest(2)), ..Rules::default() }, "54"),
            (Rules { keep: Some(Keep::Since("2026-12-03".into())), ..Rules::default() }, "543"),
            (Rules { speeds: speeds(&["blitz"]), ..Rules::default() }, "531"),
            (Rules { rated_only: true, ..Rules::default() }, "5421"),
            // The newest two of those that fit, not those among the newest two.
            (
                Rules {
                    keep: Some(Keep::Newest(2)),
                    speeds: speeds(&["blitz"]),
                    rated_only: true,
                    ..Rules::default()
                },
                "51",
            ),
            (Rules { keep: Some(Keep::All), ..Rules::default() }, "54321"),
        ] {
            games.set_rules(ann, &rules).unwrap();
            assert_eq!(days(&games).concat(), left, "{rules:?}");
        }
    }

    #[test]
    fn games_left_out_count_nowhere() {
        let (_folder, games, ann) = account();
        games.set_rules(ann, &Rules { keep: Some(Keep::Newest(2)), ..Rules::default() }).unwrap();
        let start = chess::Position::default().fen();
        let played = |scope| games.explore(&start, scope).unwrap()[0].white;
        assert_eq!((played(Scope::All), played(Scope::Accounts)), (2, 2));
        assert_eq!(games.profile(Period::All, "").unwrap().total.won, 2);
        assert_eq!(games.own_games("white").unwrap().len(), 2);
        assert_eq!(games.patterns().unwrap().waiting, 2);
        assert_eq!(games.hidden_games().unwrap().len(), 3);
        let source = games.sources().unwrap().remove(0);
        assert_eq!((source.games, source.hidden), (2, 3));
    }

    #[test]
    fn reads_the_account_again_only_if_other_games_are_wanted() {
        let (_folder, games, ann) = account();
        let is_synced = || games.sources().unwrap()[0].synced.is_some();
        let mut rules = Rules { every: Some(Every::Hour), skip_reviews: true, ..Rules::default() };
        games.set_rules(ann, &rules).unwrap();
        assert!(is_synced());
        rules.rated_only = true;
        games.set_rules(ann, &rules).unwrap();
        assert!(!is_synced());
        assert_eq!(games.sources().unwrap()[0].rules, rules);
    }

    #[test]
    fn games_of_an_account_can_be_left_out_of_automatic_reviews() {
        let (_folder, games, ann) = account();
        // Long enough to be reviewed.
        let moves = "Nf3 Nf6 Ng1 Ng8 ".repeat(6);
        let pgn = format!("[White \"Ann\"]\n[Date \"2026.12.09\"]\n\n{moves} *\n\n");
        games.import(ann, pgn.as_bytes(), |_| ControlFlow::Continue(())).unwrap();
        games.set_rules(ann, &Rules { skip_reviews: true, ..Rules::default() }).unwrap();
        assert!(games.next_review(None, true).unwrap().is_none());
        assert!(games.next_review(None, false).unwrap().is_some());
    }

    #[test]
    fn refuses_rules_that_make_no_sense() {
        let (_folder, games, ann) = account();
        let keep = |keep| Rules { keep: Some(keep), ..Rules::default() };
        for rules in [
            keep(Keep::Newest(0)),
            keep(Keep::Since("' OR 1".into())),
            Rules { speeds: vec!["fast".into()], ..Rules::default() },
        ] {
            assert!(matches!(games.set_rules(ann, &rules), Err(Error::Rules)), "{rules:?}");
        }
    }

    #[test]
    fn counts_what_fits_since_a_day() {
        let (_folder, games, ann) = account();
        let rapid = Rules { speeds: vec!["rapid".into()], ..Rules::default() };
        assert_eq!(games.fitting(ann, &rapid, "2026-12").unwrap(), 2);
        assert_eq!(games.fitting(ann, &rapid, "2026-12-03").unwrap(), 1);
        games.mark_casual(ann, &["https://lichess.org/4".into()]).unwrap();
        let rated = Rules { rated_only: true, ..rapid };
        assert_eq!(games.fitting(ann, &rated, "2026-12").unwrap(), 1);
    }
}
