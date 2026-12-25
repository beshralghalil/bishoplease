use serde::{Deserialize, Serialize};

use crate::{
    Error, Games,
    search::{LOST, WON},
};

const OPENINGS: usize = 12;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Period {
    #[default]
    All,
    Year,
    Quarter,
}

/// How the active person does, over all their accounts together.
#[derive(Debug, Default, Serialize)]
pub struct Profile {
    pub total: Tally,
    pub white: Tally,
    pub black: Tally,
    pub speeds: Vec<Named>,
    /// The ones you play most.
    pub openings: Vec<Named>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
pub struct Tally {
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Named {
    pub name: String,
    pub you: Option<String>,
    #[serde(flatten)]
    pub tally: Tally,
}

impl Games {
    /// `speed` is empty for all of them.
    pub fn profile(&self, period: Period, speed: &str) -> Result<Profile, Error> {
        let since = match period {
            Period::All => "",
            Period::Year => "AND played >= datetime('now', '-1 year')",
            Period::Quarter => "AND played >= datetime('now', '-3 months')",
        };
        let connection = self.connect()?;
        // Groups by any text, and counts from your side.
        let tally = |name: &str, you: &str, limit: usize| -> Result<Vec<Named>, Error> {
            let mut query = connection.prepare(&format!(
                "SELECT {name}, {you}, sum({WON}), sum(result = '1/2-1/2'), sum({LOST}) FROM own
                 WHERE result <> '*' AND ?1 IN ('', speed) {since}
                 GROUP BY 1, 2 ORDER BY count(*) DESC LIMIT {limit}"
            ))?;
            let rows = query.query_map([speed], |row| {
                let tally = Tally { won: row.get(2)?, drawn: row.get(3)?, lost: row.get(4)? };
                Ok(Named { name: row.get(0)?, you: row.get(1)?, tally })
            })?;
            Ok(rows.collect::<Result<_, _>>()?)
        };

        let mut profile = Profile {
            speeds: tally("speed", "NULL", 5)?,
            openings: tally("family", "you", OPENINGS + 2)?,
            ..Profile::default()
        };
        profile.speeds.retain(|speed| !speed.name.is_empty());
        profile.openings.retain(|opening| !opening.name.is_empty());
        profile.openings.truncate(OPENINGS);
        for Named { name, tally, .. } in tally("you", "NULL", 2)? {
            if name == "white" {
                profile.white = tally;
            } else {
                profile.black = tally;
            }
            profile.total.won += tally.won;
            profile.total.drawn += tally.drawn;
            profile.total.lost += tally.lost;
        }

        Ok(profile)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Rating, store::tests::games};

    #[test]
    fn counts_from_your_side() {
        let (_folder, games, _) = games();
        let profile = games.profile(Period::All, "").unwrap();
        assert_eq!(profile.total, Tally { won: 0, drawn: 1, lost: 1 });
        assert_eq!(profile.white, Tally { won: 0, drawn: 1, lost: 0 });
        assert_eq!(profile.black, Tally { won: 0, drawn: 0, lost: 1 });
        assert_eq!(profile.openings.len(), 2);
        assert_eq!(profile.openings[0].name, "Sicilian Defense");
        let rating = |speed: &str, rating| Rating { speed: speed.into(), rating };
        let ratings = games.sources().unwrap().remove(0).ratings;
        assert_eq!(ratings, [rating("rapid", 1610), rating("blitz", 1600)]);

        let blitz = games.profile(Period::All, "blitz").unwrap();
        assert_eq!(blitz.total, Tally { won: 0, drawn: 0, lost: 1 });
    }

    #[test]
    fn an_empty_database_has_an_empty_profile() {
        let folder = tempfile::tempdir().unwrap();
        let games = Games::new(folder.path().join("games.db"));
        assert_eq!(games.profile(Period::Year, "").unwrap().total, Tally::default());
    }
}
