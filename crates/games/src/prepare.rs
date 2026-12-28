use std::collections::BTreeMap;

use serde::Serialize;

use crate::{Error, Games, OwnGame};

/// Older games say little about what somebody plays now.
const NEWEST: usize = 1000;
/// Moves by one side at a time.
const DEPTH: usize = 16;
const USUAL: usize = 8;
const WEAK: usize = 6;
/// A few lost games are bad luck, so every line starts with this many average ones.
const AVERAGE_GAMES: f64 = 5.0;
/// How much worse than usual counts as a weakness.
const DROP: f64 = 0.04;

/// Moves from the start, and how it went for the person.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Habit {
    pub moves: Vec<String>,
    pub won: u32,
    pub drawn: u32,
    pub lost: u32,
}

/// What somebody plays with one colour.
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
pub struct Habits {
    pub games: usize,
    /// The most common lines, as long as enough games follow them.
    pub usual: Vec<Habit>,
    /// Lines that end with a move of the other side, after which they score worst.
    pub weak: Vec<Habit>,
}

impl Games {
    /// `side` is `white` or `black`, the one this person plays.
    pub fn habits(&self, person: i64, side: &str) -> Result<Habits, Error> {
        let connection = self.connect()?;
        let mut games = connection.prepare(&format!(
            "SELECT {} FROM games WHERE source IN (SELECT id FROM sources WHERE person = ?)
                 AND you = ? AND NOT hidden AND fen IS NULL AND result <> '*'
             ORDER BY played DESC, id DESC LIMIT {NEWEST}",
            OwnGame::COLUMNS
        ))?;
        let games = games.query_map((person, side), OwnGame::read)?;
        let games = games.collect::<Result<Vec<_>, _>>()?;
        Ok(find(&games, side == "white"))
    }
}

fn find(games: &[OwnGame], is_white: bool) -> Habits {
    let mut lines = Vec::new();
    let least = (games.len() / 40).max(3);
    follow(&games.iter().collect::<Vec<_>>(), &mut Vec::new(), least, &mut lines);

    let average =
        games.iter().map(|game| f64::from(game.points)).sum::<f64>() / games.len().max(1) as f64;
    let score = |habit: &Habit| {
        let points = f64::from(habit.won) + f64::from(habit.drawn) / 2.0;
        (points + average * AVERAGE_GAMES) / (f64::from(habit.count()) + AVERAGE_GAMES)
    };
    let is_answer = |habit: &Habit| habit.moves.len().is_multiple_of(2) == is_white;
    let mut candidates: Vec<_> = lines
        .iter()
        .map(|(habit, _)| (score(habit), habit))
        .filter(|(score, habit)| is_answer(habit) && *score < average - DROP)
        .collect();
    candidates.sort_by(|(first, _), (second, _)| first.total_cmp(second));
    let mut weak: Vec<Habit> = Vec::new();
    for (_, habit) in candidates {
        let is_new = |known: &Habit| {
            !known.moves.starts_with(&habit.moves) && !habit.moves.starts_with(&known.moves)
        };
        if weak.len() < WEAK && weak.iter().all(is_new) {
            weak.push(habit.clone());
        }
    }

    let ends = lines.into_iter().filter(|(_, is_end)| *is_end);
    let mut usual: Vec<_> = ends.map(|(habit, _)| habit).collect();
    usual.sort_by_key(|habit| std::cmp::Reverse(habit.count()));
    usual.truncate(USUAL);
    Habits { games: games.len(), usual, weak }
}

/// Adds every line that enough games follow, and whether it is the end of one. Returns whether
/// there was any.
fn follow<'a>(
    games: &[&'a OwnGame],
    line: &mut Vec<&'a str>,
    least: usize,
    lines: &mut Vec<(Habit, bool)>,
) -> bool {
    if line.len() == DEPTH {
        return false;
    }
    let mut groups = BTreeMap::<&str, Vec<&OwnGame>>::new();
    for &game in games {
        if let Some(san) = game.moves.get(line.len()).filter(|san| !san.is_empty()) {
            groups.entry(san).or_default().push(game);
        }
    }
    groups.retain(|_, games| games.len() >= least);
    for (&san, games) in &groups {
        line.push(san);
        let at = lines.len();
        lines.push((Habit::new(line, games), false));
        lines[at].1 = !follow(games, line, least, lines);
        line.pop();
    }
    !groups.is_empty()
}

impl Habit {
    fn new(line: &[&str], games: &[&OwnGame]) -> Self {
        let mut habit = Self {
            moves: line.iter().map(ToString::to_string).collect(),
            won: 0,
            drawn: 0,
            lost: 0,
        };
        for game in games {
            match game.points {
                points if points > 0.75 => habit.won += 1,
                points if points > 0.25 => habit.drawn += 1,
                _ => habit.lost += 1,
            }
        }
        habit
    }

    fn count(&self) -> u32 {
        self.won + self.drawn + self.lost
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::tests::games;

    fn played(times: usize, moves: &str, points: f32) -> Vec<OwnGame> {
        let moves: Vec<_> = moves.split(' ').map(str::to_owned).collect();
        (0..times).map(|_| OwnGame { id: 0, points, moves: moves.clone() }).collect()
    }

    fn lines(habits: &[Habit]) -> Vec<String> {
        habits.iter().map(|habit| habit.moves.join(" ")).collect()
    }

    #[test]
    fn finds_what_people_play_and_where_they_lose() {
        // As White: fine against 1... e5, bad against 1... c5.
        let games = [
            played(6, "e4 e5 Nf3 Nc6", 1.0),
            played(5, "e4 c5 Nf3 d6", 0.0),
            played(1, "d4 d5", 0.0),
        ];
        let habits = find(&games.concat(), true);
        assert_eq!(habits.games, 12);
        assert_eq!(lines(&habits.usual), ["e4 e5 Nf3 Nc6", "e4 c5 Nf3 d6"]);
        // The shortest and the longest line are the same weakness.
        assert_eq!(lines(&habits.weak), ["e4 c5"]);
        assert_eq!((habits.weak[0].won, habits.weak[0].lost), (0, 5));
    }

    #[test]
    fn a_weakness_ends_with_a_move_of_the_other_side() {
        let games = [played(6, "d4 d5 c4", 1.0), played(5, "e4 e5 Nf3", 0.0)].concat();
        assert_eq!(lines(&find(&games, false).weak), ["e4"]);
        assert_eq!(lines(&find(&games, true).weak), ["e4 e5"]);
    }

    #[test]
    fn few_games_say_nothing() {
        let (_folder, games, _) = games();
        let bob = games.people().unwrap()[0].id;
        let habits = games.habits(bob, "white").unwrap();
        assert_eq!(habits, Habits { games: 1, ..Habits::default() });
        assert_eq!(games.habits(bob + 1, "white").unwrap().games, 0);
    }
}
