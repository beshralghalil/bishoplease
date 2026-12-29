use std::{
    collections::{BTreeMap, HashMap},
    path::Path,
    sync::Arc,
    thread,
};

use chess::{Played, Position};
use serde::Serialize;
use tract_onnx::prelude::*;

use crate::{Error, broken};

/// chess-ocr-bilstm by Gerhard Trippen (MIT). It learned from the Handwritten Chess Scoresheets
/// of Owen Eicher and others (CC BY 3.0).
const URL: &str = "https://huggingface.co/GerhardTrippen/chess-ocr-bilstm/resolve/2c23154190474f37f794f3873c68d2d0241ed2d3/chess_ocr.onnx";
const SHA256: &str = "79b59131dc92eebba8d609ff950cd8af78de2214b037acc20432e904bbe96953";
const FILE: &str = "chess-ocr-bilstm.onnx";

const WIDTH: usize = 256;
const HEIGHT: usize = 64;
/// From left to right, how often it says what it sees.
const LOOKS: usize = 63;
/// What it can see. The first means nothing new.
const SIGNS: [char; 28] = [
    '_', 'K', 'Q', 'R', 'B', 'N', 'a', 'b', 'c', 'd', 'e', 'f', 'g', 'h', '1', '2', '3', '4', '5',
    '6', '7', '8', 'x', '+', '#', '=', 'O', '-',
];
/// More than any sheet has, so a mistake cannot keep the computer busy.
const MOST: usize = 600;
/// How many games are followed at once. More find little more.
const GAMES: usize = 100;
/// A logarithm. No cell can rule a game out, because people write moves down wrong.
const WORST: f32 = -15.0;
/// Below this chance, a move should be checked.
const SURE: f32 = 0.7;

pub struct Sheet(Arc<TypedRunnableModel>);

/// The logarithm of the chance of each sign at each look at a cell.
pub struct Cell(Vec<[f32; SIGNS.len()]>);

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Choice {
    pub san: String,
    pub uci: String,
}

/// What a cell most likely says.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ReadMove {
    pub uci: String,
    pub sure: bool,
    /// Every legal move, the likeliest first.
    pub choices: Vec<Choice>,
}

impl Sheet {
    pub fn is_installed(folder: &Path) -> bool {
        folder.join(FILE).is_file()
    }

    /// Downloads the model. `on_progress` gets the share that is done.
    pub fn install(
        folder: &Path,
        on_progress: impl FnMut(f64) -> Result<(), net::Error>,
    ) -> Result<(), Error> {
        Ok(net::install(URL, SHA256, &folder.join(FILE), on_progress)?)
    }

    pub fn load(folder: &Path) -> Result<Self, Error> {
        if !Self::is_installed(folder) {
            return Err(Error::Missing);
        }
        let load = || {
            tract_onnx::onnx()
                .model_for_path(folder.join(FILE))?
                .with_input_fact(0, f32::fact([1, 1, HEIGHT, WIDTH]).into())?
                .into_optimized()?
                .into_runnable()
        };
        Ok(Self(load().map_err(broken)?))
    }

    /// Takes a grey picture of each cell, with dark writing on white.
    pub fn read(&self, cells: &[u8]) -> Result<Vec<Cell>, Error> {
        let cells: Vec<&[u8]> = cells.chunks(WIDTH * HEIGHT).collect();
        let is_cut_right = cells.iter().all(|cell| cell.len() == WIDTH * HEIGHT);
        if cells.is_empty() || cells.len() > MOST || !is_cut_right {
            return Err(Error::Size);
        }
        // A cell takes a while, but they do not depend on each other.
        let threads = thread::available_parallelism().map_or(1, usize::from);
        thread::scope(|scope| {
            let parts: Vec<_> = cells
                .chunks(cells.len().div_ceil(threads))
                .map(|part| {
                    scope.spawn(|| {
                        part.iter().map(|cell| self.ask(cell)).collect::<TractResult<Vec<_>>>()
                    })
                })
                .collect();
            let mut read = Vec::with_capacity(cells.len());
            for part in parts {
                let part = part.join().map_err(|_| broken("it stopped"))?;
                read.extend(part.map_err(broken)?);
            }
            Ok(read)
        })
    }

    fn ask(&self, cell: &[u8]) -> TractResult<Cell> {
        let shape = (1, 1, HEIGHT, WIDTH);
        let input = tract_ndarray::Array4::from_shape_fn(shape, |(_, _, y, x)| {
            f32::from(cell[y * WIDTH + x]) / 127.5 - 1.0
        });
        let answers = self.0.run(tvec!(Tensor::from(input).into()))?;
        let scores = answers[0].to_plain_array_view::<f32>()?;
        let scores = scores.to_shape((LOOKS, SIGNS.len()))?;
        let looks = scores.rows().into_iter().map(|scores| {
            let total = scores.iter().copied().fold(f32::NEG_INFINITY, add);
            std::array::from_fn(|sign| scores[sign] - total)
        });
        Ok(Cell(looks.collect()))
    }
}

/// The likeliest game that these cells tell, up to the end of a game. `fixed` has the moves that
/// are known, in UCI.
pub fn find_game(cells: &[Cell], fixed: &BTreeMap<usize, String>) -> Vec<ReadMove> {
    struct Game {
        score: f32,
        position: Position,
    }
    /// A move, and which game of the step before it belongs to.
    struct Step {
        score: f32,
        from: usize,
        played: Played,
    }

    let mut games = vec![Game { score: 0.0, position: Position::default() }];
    let mut steps: Vec<Vec<Step>> = Vec::with_capacity(cells.len());
    for (at, cell) in cells.iter().enumerate() {
        let mut known = HashMap::new();
        let mut found = HashMap::<String, Step>::new();
        for (from, game) in games.iter().enumerate() {
            for played in game.position.replies() {
                let score = game.score + cell.score(&played.san, &mut known).max(WORST);
                // The same position is only worth following once.
                if found.get(&played.fen).is_none_or(|other| other.score < score) {
                    found.insert(played.fen.clone(), Step { score, from, played });
                }
            }
        }
        let mut found: Vec<Step> = found.into_values().collect();
        // A known move may be impossible after another one was corrected.
        if let Some(uci) = fixed.get(&at)
            && found.iter().any(|step| step.played.uci == *uci)
        {
            found.retain(|step| step.played.uci == *uci);
        }
        // The position decides between equals, or the same sheet could give two games.
        found.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.played.fen.cmp(&b.played.fen)));
        found.truncate(GAMES);
        if found.is_empty() {
            break;
        }
        games = found
            .iter()
            .map(|step| {
                // `replies` only gives legal positions, and `from` counts them all.
                let position = Position::from_fen(&step.played.fen).unwrap_or_default();
                Game { score: step.score, position }
            })
            .collect();
        steps.push(found);
    }

    // Back from the likeliest end.
    let mut line = Vec::with_capacity(steps.len());
    let mut at = 0;
    for found in steps.iter().rev() {
        let step = &found[at];
        line.push(&step.played);
        at = step.from;
    }
    line.reverse();

    let mut position = Position::default();
    let mut moves = Vec::with_capacity(line.len());
    for (at, played) in line.into_iter().enumerate() {
        let mut known = HashMap::new();
        let mut choices: Vec<(f32, Played)> = position
            .replies()
            .into_iter()
            .map(|reply| (cells[at].score(&reply.san, &mut known), reply))
            .collect();
        choices.sort_by(|(a, _), (b, _)| b.total_cmp(a));
        let score = choices.iter().find(|(_, reply)| reply.uci == played.uci);
        moves.push(ReadMove {
            uci: played.uci.clone(),
            sure: fixed.get(&at) == Some(&played.uci)
                || score.is_some_and(|(score, _)| *score >= SURE.ln()),
            choices: choices
                .into_iter()
                .map(|(_, reply)| Choice { san: reply.san, uci: reply.uci })
                .collect(),
        });
        let Ok(next) = Position::from_fen(&played.fen) else { break };
        position = next;
    }
    moves
}

impl Cell {
    /// How well a move fits, however it is written. `known` keeps what was worked out.
    fn score(&self, san: &str, known: &mut HashMap<String, f32>) -> f32 {
        let scores = spellings(san).into_iter().map(|text| match known.get(&text) {
            Some(score) => *score,
            None => {
                let score = self.chance(&text);
                known.insert(text, score);
                score
            }
        });
        scores.fold(f32::NEG_INFINITY, f32::max)
    }

    /// The logarithm of the chance that a cell says exactly this. Each sign can be seen several
    /// times in a row, with nothing new in between (CTC).
    fn chance(&self, text: &str) -> f32 {
        let mut signs = vec![0];
        for sign in text.chars() {
            let Some(sign) = SIGNS.iter().position(|known| *known == sign) else {
                return f32::NEG_INFINITY;
            };
            signs.extend([sign, 0]);
        }
        let mut chances = vec![f32::NEG_INFINITY; signs.len()];
        for (look, scores) in self.0.iter().enumerate() {
            // Backwards, because each one builds on those before it.
            for at in (0..signs.len()).rev() {
                let mut chance = if look == 0 && at < 2 { 0.0 } else { chances[at] };
                if at > 0 {
                    chance = add(chance, chances[at - 1]);
                }
                if at > 1 && signs[at] != 0 && signs[at] != signs[at - 2] {
                    chance = add(chance, chances[at - 2]);
                }
                chances[at] = chance + scores[signs[at]];
            }
        }
        chances.iter().rev().take(2).copied().fold(f32::NEG_INFINITY, add)
    }
}

/// The logarithm of the sum of two chances that are logarithms.
fn add(a: f32, b: f32) -> f32 {
    let (small, big) = if a < b { (a, b) } else { (b, a) };
    if small == f32::NEG_INFINITY { big } else { big + (small - big).exp().ln_1p() }
}

/// The ways people write a move. Many leave out checks, captures and which of two pieces it was.
fn spellings(san: &str) -> Vec<String> {
    let bare = san.trim_end_matches(['+', '#']);
    let mut texts = vec![bare.to_owned(), bare.replace(['x', '='], "")];
    if bare.starts_with(['N', 'B', 'R', 'Q']) {
        let (piece, target) = (&bare[..1], &bare[bare.len() - 2..]);
        texts.push(format!("{piece}{target}"));
        if bare.contains('x') {
            texts.push(format!("{piece}x{target}"));
        }
    }
    if bare != san {
        let with_check: Vec<String> = texts.iter().map(|text| format!("{text}+")).collect();
        texts.extend(with_check);
        if san.ends_with('#') {
            texts.push(san.to_owned());
        }
    }
    texts.sort();
    texts.dedup();
    texts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cell that says this, but could also say the other.
    fn says(text: &str, other: &str) -> Cell {
        let sign = |text: &str, look: usize| {
            let sign = (look % 2 == 1).then(|| text.chars().nth(look / 2)).flatten();
            sign.and_then(|sign| SIGNS.iter().position(|known| *known == sign)).unwrap_or(0)
        };
        let looks = (0..LOOKS).map(|look| {
            let mut chances = [1e-6_f32; SIGNS.len()];
            chances[sign(other, look)] += 0.1;
            chances[sign(text, look)] += 0.9;
            chances.map(f32::ln)
        });
        Cell(looks.collect())
    }

    fn sans(moves: &[ReadMove]) -> Vec<&str> {
        let san =
            |read: &'_ ReadMove| read.choices.iter().position(|choice| choice.uci == read.uci);
        moves.iter().map(|read| read.choices[san(read).unwrap()].san.as_str()).collect()
    }

    #[test]
    fn a_text_fits_its_cell_best() {
        let cell = says("Nbd7", "Nbd7");
        assert!(cell.chance("Nbd7") > 0.99_f32.ln());
        assert!(cell.chance("Nd7") < -5.0);
        // Two of the same need something between them.
        assert!(says("d88", "d88").chance("d8") < -5.0);
    }

    #[test]
    fn the_rules_correct_what_was_read() {
        // Bb6 cannot be played, and Bb5 is a check nobody wrote down.
        let cells = [says("e4", "e4"), says("d6", "d6"), says("Bb6", "Bb5"), says("Nd7", "Nd7")];
        let moves = find_game(&cells, &BTreeMap::new());
        assert_eq!(sans(&moves), ["e4", "d6", "Bb5+", "Nd7"]);
        assert_eq!(
            moves.iter().map(|read| read.sure).collect::<Vec<_>>(),
            [true, true, false, true]
        );
    }

    #[test]
    fn a_corrected_move_changes_the_rest() {
        let cells = [says("e4", "c4"), says("e5", "e5"), says("g3", "g3")];
        assert_eq!(sans(&find_game(&cells, &BTreeMap::new())), ["e4", "e5", "g3"]);
        let fixed = BTreeMap::from([(0, "c2c4".to_owned())]);
        let moves = find_game(&cells, &fixed);
        assert_eq!(sans(&moves), ["c4", "e5", "g3"]);
        assert!(moves[0].sure);
        // What cannot be played is not used.
        let wrong = BTreeMap::from([(0, "e2e5".to_owned())]);
        assert_eq!(sans(&find_game(&cells, &wrong)), ["e4", "e5", "g3"]);
    }

    #[test]
    fn reads_a_game_to_its_end() {
        let cells = ["f3", "e5", "g4", "Qh4"].map(|text| says(text, text));
        let moves = find_game(&cells, &BTreeMap::new());
        assert_eq!(sans(&moves), ["f3", "e5", "g4", "Qh4#"]);
    }

    #[test]
    fn knows_how_people_write() {
        assert_eq!(spellings("Raxc7"), ["Rac7", "Raxc7", "Rc7", "Rxc7"]);
        assert_eq!(spellings("exd8=Q+"), ["ed8Q", "ed8Q+", "exd8=Q", "exd8=Q+"]);
        assert_eq!(spellings("O-O"), ["O-O"]);
    }

    #[test]
    fn a_missing_model_says_so() {
        let folder = tempfile::tempdir().unwrap();
        assert!(matches!(Sheet::load(folder.path()), Err(Error::Missing)));
    }
}
