use std::{fmt::Display, fs, ops::RangeInclusive, path::Path, sync::Arc};

use chess::{Played, Position};
use serde::Serialize;
use tract_onnx::prelude::*;

use crate::{Error, encoding};

/// `UofTCSSLab/Maia3-5M` (AGPL-3.0) as ONNX. The weights are the same, byte for byte.
const URL: &str = "https://huggingface.co/bqrio/maia3-onnx/resolve/main/maia3-5m.fp32.onnx";
const SHA256: &str = "02944645ab2454f628aa814887e5d4bdcd1b4f58b1aed6cfdbd1bbfbc55b7e4a";
const FILE: &str = "maia3-5m.onnx";

/// The ratings it learned from.
pub const RATINGS: RangeInclusive<u16> = 600..=2600;

/// What the network answers with.
const MOVES: usize = 0;
const RESULT: usize = 1;

pub struct Human(Arc<TypedRunnableModel>);

/// A legal move and the share of people who would play it, from 0 to 1.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Guess {
    pub uci: String,
    pub san: String,
    pub share: f32,
}

pub fn is_installed(folder: &Path) -> bool {
    folder.join(FILE).is_file()
}

/// Downloads the model. `on_progress` gets the share that is done.
pub fn install(
    folder: &Path,
    on_progress: impl FnMut(f64) -> Result<(), net::Error>,
) -> Result<(), Error> {
    fs::create_dir_all(folder)?;
    let new = folder.join(format!("{FILE}.new"));
    let done = net::download(URL, Some(SHA256), &new, on_progress);
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done?;
    Ok(fs::rename(new, folder.join(FILE))?)
}

impl Human {
    /// Takes about a second.
    pub fn load(folder: &Path) -> Result<Self, Error> {
        if !is_installed(folder) {
            return Err(Error::Missing);
        }
        let load = || {
            let rating = || f32::fact([1]).into();
            tract_onnx::onnx()
                .model_for_path(folder.join(FILE))?
                .with_input_fact(0, f32::fact([1, encoding::SQUARES, encoding::PIECES]).into())?
                .with_input_fact(1, rating())?
                .with_input_fact(2, rating())?
                .into_optimized()?
                .into_runnable()
        };
        Ok(Self(load().map_err(broken)?))
    }

    /// Every legal move, the likeliest first. Both players have this rating.
    pub fn guess(&self, position: &Position, rating: u16) -> Result<Vec<Guess>, Error> {
        let replies = position.replies();
        if replies.is_empty() {
            return Ok(Vec::new());
        }
        let scores = self.ask(position, rating, MOVES).map_err(broken)?;
        let is_white = position.is_white_to_move();
        let score = |played: &Played| {
            let index = encoding::index(&played.uci, is_white);
            index.and_then(|index| scores.get(index)).copied().unwrap_or(f32::MIN)
        };
        let best = replies.iter().map(score).fold(f32::MIN, f32::max);
        let weights: Vec<_> = replies.iter().map(|played| (score(played) - best).exp()).collect();
        let total: f32 = weights.iter().sum();
        let mut guesses: Vec<_> = replies
            .into_iter()
            .zip(weights)
            .map(|(Played { uci, san, .. }, weight)| Guess { uci, san, share: weight / total })
            .collect();
        guesses.sort_by(|a, b| b.share.total_cmp(&a.share));
        Ok(guesses)
    }

    /// How games between two people of this rating end from here: White wins, draw, Black wins.
    pub fn chances(&self, position: &Position, rating: u16) -> Result<[f32; 3], Error> {
        let scores = self.ask(position, rating, RESULT).map_err(broken)?;
        // For the side to move: it loses, draws or wins.
        let &[loss, draw, win] = scores.as_slice() else {
            return Err(broken("an unknown answer"));
        };
        let total = loss.exp() + draw.exp() + win.exp();
        let [loss, draw, win] = [loss, draw, win].map(|score| score.exp() / total);
        Ok(if position.is_white_to_move() { [win, draw, loss] } else { [loss, draw, win] })
    }

    fn ask(&self, position: &Position, rating: u16, answer: usize) -> TractResult<Vec<f32>> {
        let rating = rating.clamp(*RATINGS.start(), *RATINGS.end());
        let rating = tensor1(&[f32::from(rating)]);
        let shape = [1, encoding::SQUARES, encoding::PIECES];
        let board = Tensor::from_shape(&shape, &encoding::board(position))?;
        let answers = self.0.run(tvec!(board.into(), rating.clone().into(), rating.into()))?;
        Ok(answers[answer].to_plain_array_view::<f32>()?.iter().copied().collect())
    }
}

/// Picks a move the way a crowd would. `chance` is from 0 to 1.
pub fn pick(guesses: &[Guess], chance: f64) -> Option<&Guess> {
    let mut left = chance as f32;
    let chosen = guesses.iter().find(|guess| {
        left -= guess.share;
        left <= 0.0
    });
    chosen.or(guesses.first())
}

fn broken(error: impl Display) -> Error {
    Error::Model(error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn picks_by_share() {
        let guess = |uci: &str, share| Guess { uci: uci.to_owned(), san: String::new(), share };
        let guesses = [guess("a", 0.7), guess("b", 0.3)];
        let at = |chance| pick(&guesses, chance).unwrap().uci.as_str();
        assert_eq!((at(0.0), at(0.69), at(0.71), at(1.0)), ("a", "a", "b", "b"));
        assert_eq!(pick(&[], 0.5), None);
    }

    #[test]
    fn a_missing_model_says_so() {
        let folder = tempfile::tempdir().unwrap();
        assert!(matches!(Human::load(folder.path()), Err(Error::Missing)));
    }

    #[test]
    #[ignore = "downloads 21 MB"]
    fn plays_like_people() {
        let folder = tempfile::tempdir().unwrap();
        install(folder.path(), |_| Ok(())).unwrap();
        let human = Human::load(folder.path()).unwrap();
        let start = human.guess(&Position::default(), 1500).unwrap();
        assert_eq!((start.len(), start[0].uci.as_str()), (20, "e2e4"));
        assert!((start.iter().map(|guess| guess.share).sum::<f32>() - 1.0).abs() < 0.001);

        let mate = "r1bqkbnr/pppp1ppp/2n5/4p2Q/2B1P3/8/PPPP1PPP/RNB1K1NR w KQkq - 4 4";
        let mate = Position::from_fen(mate).unwrap();
        let share = |rating| human.guess(&mate, rating).unwrap()[0].clone();
        assert_eq!(share(1500).san, "Qxf7#");
        assert!(share(2300).share > share(600).share);
        println!("{:?} {:?}", &start[..4], share(600));

        // The same position with the colours swapped.
        let black = "rnb1k1nr/pppp1ppp/8/2b1p3/4P2q/2N5/PPPP1PPP/R1BQKBNR b KQkq - 5 4";
        let black = human.guess(&Position::from_fen(black).unwrap(), 1500).unwrap();
        assert_eq!(black[0].san, "Qxf2#");

        let chances = |fen: &str| human.chances(&Position::from_fen(fen).unwrap(), 1500).unwrap();
        for turn in ["w", "b"] {
            let up_a_queen =
                format!("rnb1kbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR {turn} KQkq - 0 1");
            let [white, _, black] = chances(&up_a_queen);
            assert!(white > 0.7 && black < 0.25, "{turn} {white} {black}");
        }
        assert!(chances("4k3/4b3/8/8/8/8/4B3/4K3 w - - 0 1")[1] > 0.8);
    }
}
