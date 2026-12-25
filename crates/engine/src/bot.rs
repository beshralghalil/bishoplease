use std::{
    hash::{BuildHasher, Hasher, RandomState},
    sync::mpsc::{self, Receiver},
};

use serde::{Deserialize, Serialize};

use crate::{Engine, EngineConfig, Error, Limit, Line, OptionKind, Score, Search, Update};

/// Enough choices for a beginner to go wrong.
const BEGINNER_LINES: &str = "40";
const BEGINNER_DEPTH: u32 = 4;
/// Centipawns a beginner level gives away without noticing, from weakest to strongest.
const BEGINNER_SPREAD: [f64; 4] = [350.0, 180.0, 90.0, 45.0];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "camelCase")]
pub enum Strength {
    Full,
    Elo(i64),
    /// 0 is the weakest. Works with every engine.
    Beginner(usize),
}

/// An engine that plays at a chosen strength.
pub struct Bot {
    engine: Engine,
    updates: Receiver<Update>,
    spread: Option<f64>,
}

impl Bot {
    pub fn start(mut config: EngineConfig, strength: Strength) -> Result<Self, Error> {
        let mut set = |name: &str, value: String| {
            config.options.retain(|(known, _)| known != name);
            config.options.push((name.to_owned(), value));
        };
        let spread = match strength {
            Strength::Beginner(level) => {
                set("MultiPV", BEGINNER_LINES.into());
                Some(BEGINNER_SPREAD[level.min(BEGINNER_SPREAD.len() - 1)])
            }
            _ => {
                set("MultiPV", "1".into());
                None
            }
        };
        if let Strength::Elo(elo) = strength {
            set("UCI_LimitStrength", "true".into());
            set("UCI_Elo", elo.to_string());
        }

        let (sender, updates) = mpsc::channel();
        let engine = Engine::start(&config, move |update| {
            let _ = sender.send(update);
        })?;
        if let Strength::Elo(_) = strength
            && !engine.identity().options.iter().any(|option| {
                option.name == "UCI_Elo" && matches!(option.kind, OptionKind::Spin { .. })
            })
        {
            return Err(Error::NoElo);
        }
        Ok(Self { engine, updates, spread })
    }

    /// Blocks until the bot has a move. `None` when the game is over.
    pub fn choose(&self, fen: String, milliseconds: u32) -> Result<Option<String>, Error> {
        let limit = match self.spread {
            Some(_) => Limit::Depth(BEGINNER_DEPTH),
            None => Limit::Milliseconds(milliseconds.max(1)),
        };
        self.engine.search(Search { fen, limit });
        let mut lines = Vec::new();
        loop {
            match self.updates.recv().map_err(|_| Error::Stopped)? {
                Update::Analysis { lines: latest, .. } => lines = latest,
                Update::BestMove { best, .. } => {
                    let picked = self.spread.and_then(|spread| pick(&lines, spread, random()));
                    return Ok(picked.or(best));
                }
                Update::Exited => return Err(Error::Stopped),
            }
        }
    }
}

/// Picks a move by chance. Each `spread` centipawns below the best make it about
/// three times less likely. `chance` is from 0 to 1.
fn pick(lines: &[Line], spread: f64, chance: f64) -> Option<String> {
    let best = lines.iter().map(value).max()?;
    let weight = |line: &Line| (f64::from(value(line) - best) / spread).exp();
    let mut left = chance * lines.iter().map(weight).sum::<f64>();
    let chosen = lines.iter().find(|line| {
        left -= weight(line);
        left <= 0.0
    });
    chosen.or(lines.first())?.moves.first().cloned()
}

fn value(line: &Line) -> i32 {
    match line.score {
        Score::Centipawns(value) => value.clamp(-2000, 2000),
        Score::Mate(moves) if moves > 0 => 3000,
        Score::Mate(_) => -3000,
    }
}

/// The standard library seeds its hasher at random, which is random enough here.
fn random() -> f64 {
    RandomState::new().build_hasher().finish() as f64 / u64::MAX as f64
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(scores: &[i32]) -> Vec<Line> {
        let line = |(rank, &score): (usize, &i32)| Line {
            rank,
            depth: 1,
            score: Score::Centipawns(score),
            chances: None,
            nps: 0,
            moves: vec![format!("move{rank}")],
        };
        scores.iter().enumerate().map(line).collect()
    }

    fn best_moves(spread: f64) -> usize {
        let lines = lines(&[50, 0, -100, -400]);
        let picks = (0..100).map(|step| pick(&lines, spread, f64::from(step) / 100.0));
        picks.filter(|picked| picked.as_deref() == Some("move0")).count()
    }

    #[test]
    fn stronger_levels_find_the_best_move_more_often() {
        let found = BEGINNER_SPREAD.map(best_moves);
        assert!(found.is_sorted(), "{found:?}");
        assert!(found[0] < 50 && found[3] > 60, "{found:?}");
    }

    #[test]
    fn always_picks_a_move_when_there_is_one() {
        assert_eq!(pick(&[], 100.0, 0.5), None);
        for chance in [0.0, 1.0] {
            assert!(pick(&lines(&[0, 0]), 100.0, chance).is_some());
        }
    }
}
