use std::collections::HashSet;

use rusqlite::params;
use serde::{Deserialize, Serialize};

use crate::{
    Error, Exercise, Kind, Repertoire, Training,
    repertoire::{Book, Spot},
    store::DAY,
};

/// What a day should hold.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Plan {
    /// When the day began where you are, in seconds since 1970.
    pub day: i64,
    pub openings: bool,
    pub mistakes: bool,
    /// New puzzles. Failed ones come back in any case.
    pub puzzles: usize,
    /// Reviews of things you have seen before.
    pub reviews: usize,
    /// Openings and mistakes you have not seen before.
    pub fresh: usize,
    pub rating: u16,
    pub whole_lines: bool,
}

#[derive(Debug, Serialize)]
pub struct Session {
    pub exercises: Vec<Exercise>,
    /// Answered today.
    pub done: usize,
}

impl Training {
    /// What is left to do today. Openings come first, then mistakes, then puzzles.
    pub fn session(&self, plan: &Plan, repertoires: &[Repertoire]) -> Result<Session, Error> {
        let connection = self.connect()?;
        let answered = |kinds: &str, fresh: bool| -> Result<usize, Error> {
            let sql = format!(
                "SELECT count(DISTINCT kind || key) FROM answers
                 WHERE at >= ? AND fresh = ? AND kind IN ({kinds})"
            );
            Ok(connection.query_row(&sql, params![plan.day, fresh], |row| row.get(0))?)
        };
        let new_puzzles = answered("'puzzle'", true)?;
        let new_others = answered("'opening', 'mistake'", true)?;
        let reviewed = answered("'opening', 'mistake', 'puzzle'", false)?;
        let mut reviews = plan.reviews.saturating_sub(reviewed);
        let fresh = plan.fresh.saturating_sub(new_others);
        let is_due = format!("due < {} ORDER BY due", plan.day + DAY);

        let mut exercises = Vec::new();
        let mut new_openings = 0;
        let new_mistakes = if plan.mistakes {
            self.cards(Kind::Mistake, "due IS NULL ORDER BY id DESC", fresh)?
        } else {
            Vec::new()
        };
        if plan.openings {
            let book = Book::new(repertoires)?;
            let mut keys = connection
                .prepare("SELECT key, due < ? FROM cards WHERE kind = 'opening' ORDER BY due")?;
            let keys = keys.query_map([plan.day + DAY], |row| Ok((row.get(0)?, row.get(1)?)))?;
            let keys: Vec<(String, bool)> = keys.collect::<Result<_, _>>()?;
            let seen: HashSet<_> = keys.iter().map(|(key, _)| key.as_str()).collect();
            let due: HashSet<_> =
                keys.iter().filter(|(_, due)| *due).map(|(key, _)| key.as_str()).collect();

            let known = book.spots.iter().filter(|spot| due.contains(spot.key.as_str()));
            let mut asked: Vec<&Spot<'_>> = known.take(reviews).collect();
            reviews -= asked.len();
            // Mistakes get half of the new ones, if there are that many.
            new_openings = fresh - new_mistakes.len().min(fresh / 2);
            let unseen = book.spots.iter().filter(|spot| !seen.contains(spot.key.as_str()));
            let unseen: Vec<_> = unseen.take(new_openings).collect();
            new_openings = unseen.len();
            asked.extend(unseen);
            if plan.whole_lines {
                exercises.extend(book.lines_through(&asked)?);
            } else {
                for spot in asked {
                    exercises.push(book.single(spot)?);
                }
            }
        }
        if plan.mistakes {
            let due = self.cards(Kind::Mistake, &is_due, reviews)?;
            reviews -= due.len();
            exercises.extend(due);
            exercises.extend(new_mistakes.into_iter().take(fresh - new_openings));
        }
        exercises.extend(self.cards(Kind::Puzzle, &is_due, reviews)?);
        let puzzles = plan.puzzles.saturating_sub(new_puzzles);
        exercises.extend(self.new_puzzles(&[], plan.rating, puzzles)?);
        Ok(Session { exercises, done: new_puzzles + new_others + reviewed })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Side,
        puzzles::tests::with_puzzles,
        repertoire::tests::repertoire,
        store::tests::{NOW, answer, mistake, training},
    };

    fn plan(day: i64) -> Plan {
        Plan {
            day,
            openings: true,
            mistakes: true,
            puzzles: 1,
            reviews: 10,
            fresh: 4,
            rating: 1000,
            whole_lines: false,
        }
    }

    fn kinds(session: &Session) -> Vec<Kind> {
        session.exercises.iter().map(|exercise| exercise.kind).collect()
    }

    #[test]
    fn a_day_mixes_openings_mistakes_and_puzzles() {
        let (_folder, training) = with_puzzles();
        let mine = [repertoire(Side::White, "1. e4 e5 2. Nf3 Nc6 3. Bb5 a6 4. Ba4 *")];
        let after = |moves: &[&str]| {
            let moves: Vec<_> = moves.iter().map(ToString::to_string).collect();
            chess::Position::default().line(&moves).pop().unwrap().fen
        };
        let mistakes = [mistake(&after(&["e2e4"]), "e7e5"), mistake(&after(&["d2d4"]), "d7d5")];
        training.add_mistakes(1, &mistakes).unwrap();
        let today = training.session(&plan(NOW), &mine).unwrap();
        use Kind::{Mistake, Opening, Puzzle};
        assert_eq!(kinds(&today), [Opening, Opening, Mistake, Mistake, Puzzle]);

        for exercise in &today.exercises {
            let step = &exercise.steps[exercise.from];
            let key = if step.key.is_empty() { &exercise.key } else { &step.key };
            answer(&training, exercise.kind, key, exercise.kind != Puzzle, NOW + 60);
        }
        let later = training.session(&plan(NOW), &mine).unwrap();
        assert_eq!((later.exercises.len(), later.done), (0, 5));
        // Tomorrow brings the failed puzzle back, and what is left of the opening.
        let tomorrow = training.session(&plan(NOW + DAY), &mine).unwrap();
        let count = |kind| kinds(&tomorrow).iter().filter(|&&k| k == kind).count();
        assert!(count(Opening) >= 2, "{:?}", kinds(&tomorrow));
        assert_eq!(count(Puzzle), 2);
        assert_eq!(tomorrow.done, 0);
    }

    #[test]
    fn whole_lines_ask_everything_on_the_way() {
        let (_folder, training) = training();
        let mine = [repertoire(Side::White, "1. e4 e5 2. Nf3 Nc6 3. Bb5 *")];
        let day = Plan { whole_lines: true, ..plan(NOW) };
        let session = training.session(&day, &mine).unwrap();
        assert_eq!(session.exercises.len(), 1);
        assert_eq!(session.exercises[0].steps.len(), 5);
    }

    #[test]
    fn leaves_out_what_is_turned_off_or_no_longer_there() {
        let (_folder, training) = training();
        let mine = [repertoire(Side::White, "1. e4 e5 2. Nf3 *")];
        let day = Plan { openings: false, ..plan(NOW) };
        assert_eq!(training.session(&day, &mine).unwrap().exercises, []);
        answer(&training, Kind::Opening, "white:123", false, NOW - DAY);
        let session = training.session(&plan(NOW), &mine).unwrap();
        assert_eq!(session.exercises.len(), 2);
    }
}
