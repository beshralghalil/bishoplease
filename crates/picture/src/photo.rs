use std::{path::Path, sync::Arc};

use serde::Serialize;
use tract_onnx::prelude::*;

use crate::{Error, broken};

/// ChessLens by zeljko1611 (MIT). It learned from chesscog (CC BY 4.0) and other photos.
const URL: &str = "https://raw.githubusercontent.com/zeljko1611/ChessLens/c4e27c1c8842a407500b074e1442a9d050ad9e6c/models/square_cnn.onnx";
const SHA256: &str = "a7fb6e04cb840f1c309203593ab652fbb9e1ba410d968b61f3936baba5f1ca07";
const FILE: &str = "chesslens.onnx";

const SQUARES: usize = 64;
const WIDTH: usize = 32;
const HEIGHT: usize = 64;
const COLOURS: usize = 3;
/// What it can see on a square. A dot is nothing.
const PIECES: [char; 13] = ['.', 'P', 'N', 'B', 'R', 'Q', 'K', 'p', 'n', 'b', 'r', 'q', 'k'];
/// Below this, a square should be checked.
const SURE: f32 = 0.7;

/// The chances of each of the `PIECES`.
type Chances = [f32; PIECES.len()];
/// From the top left of the board, row by row.
type Squares<T> = [T; SQUARES];

pub struct Photo(Arc<TypedRunnableModel>);

/// Where the pieces stand, and the squares to check, counted from a8.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Board {
    pub placement: String,
    pub unsure: Vec<usize>,
}

impl Photo {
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
                .with_input_fact(0, f32::fact([SQUARES, COLOURS, HEIGHT, WIDTH]).into())?
                .into_optimized()?
                .into_runnable()
        };
        Ok(Self(load().map_err(broken)?))
    }

    /// Takes a picture of each square with what stands on it, in red, green and blue, and how
    /// light each square is.
    pub fn read(&self, pieces: &[u8], light: &[u8]) -> Result<Board, Error> {
        let light: &Squares<u8> = light.try_into().map_err(|_| Error::Size)?;
        if pieces.len() != SQUARES * HEIGHT * WIDTH * COLOURS {
            return Err(Error::Size);
        }
        let seen = self.ask(pieces).map_err(broken)?;
        let turns = std::iter::successors(Some((seen, *light)), |(seen, light)| {
            Some((turn(seen), turn(light)))
        });
        let best = turns
            .take(4)
            .max_by(|(a, a_light), (b, b_light)| fits(a, a_light).total_cmp(&fits(b, b_light)));
        best.map(|(seen, _)| settle(seen)).ok_or(Error::Size)
    }

    fn ask(&self, pieces: &[u8]) -> TractResult<Squares<Chances>> {
        let square = HEIGHT * WIDTH * COLOURS;
        let shape = (SQUARES, COLOURS, HEIGHT, WIDTH);
        let input = tract_ndarray::Array4::from_shape_fn(shape, |(n, colour, y, x)| {
            let level = pieces[n * square + (y * WIDTH + x) * COLOURS + colour];
            (f32::from(level) / 255.0 - 0.5) / 0.25
        });
        let answers = self.0.run(tvec!(Tensor::from(input).into()))?;
        let scores = answers[0].to_plain_array_view::<f32>()?;
        let mut seen = [[0.0; PIECES.len()]; SQUARES];
        for (chances, scores) in seen.iter_mut().zip(scores.rows()) {
            let best = scores.iter().copied().fold(f32::MIN, f32::max);
            let total: f32 = scores.iter().map(|score| (score - best).exp()).sum();
            for (chance, score) in chances.iter_mut().zip(scores) {
                *chance = (score - best).exp() / total;
            }
        }
        Ok(seen)
    }
}

/// A quarter turn to the left.
fn turn<T: Copy>(squares: &Squares<T>) -> Squares<T> {
    std::array::from_fn(|at| squares[(at % 8) * 8 + 7 - at / 8])
}

/// How much a board looks as if White sits at the bottom. The weights are those of ChessLens.
fn fits(seen: &Squares<Chances>, light: &Squares<u8>) -> f32 {
    let mut shades = [(0.0, 0.0); 2];
    let mut sides = [(0.0, 0.0); 2];
    let mut misplaced = 0.0;
    for (at, chances) in seen.iter().enumerate() {
        let row = at / 8;
        // Pieces hide the colour of their square.
        let weight = 0.2 + chances[0];
        // a8 and h1 are light.
        let shade = &mut shades[(row + at) % 2];
        shade.0 += f32::from(light[at]) * weight;
        shade.1 += weight;
        for (side, chances) in sides.iter_mut().zip([&chances[1..7], &chances[7..]]) {
            let chance: f32 = chances.iter().sum();
            side.0 += row as f32 * chance;
            side.1 += chance;
        }
        if row == 0 || row == 7 {
            misplaced += chances[1] + chances[7];
        }
    }
    let [light, dark] = shades.map(|(sum, weight)| sum / weight);
    let [white, black] = sides.map(|(sum, weight)| sum / weight.max(1e-6));
    3.0 * ((light - dark) / 10.0).tanh() + 2.0 * ((white - black) / 2.0).tanh() - 2.0 * misplaced
}

/// The likeliest board that a game can have: one king each, and no pawns on the last rows.
fn settle(mut seen: Squares<Chances>) -> Board {
    let is_king = |piece: usize| matches!(PIECES[piece], 'K' | 'k');
    let is_pawn = |piece: usize| matches!(PIECES[piece], 'P' | 'p');
    for (at, chances) in seen.iter_mut().enumerate() {
        if at / 8 == 0 || at / 8 == 7 {
            (0..PIECES.len()).filter(|&piece| is_pawn(piece)).for_each(|pawn| chances[pawn] = 0.0);
        }
    }
    let best = |chances: &Chances| {
        let others = (0..PIECES.len()).filter(|&piece| !is_king(piece));
        others.max_by(|&a, &b| chances[a].total_cmp(&chances[b])).unwrap_or(0)
    };
    let mut board: Squares<usize> = std::array::from_fn(|at| best(&seen[at]));
    for king in (0..PIECES.len()).filter(|&piece| is_king(piece)) {
        // Where a king is likelier than what would stand there without it.
        let gain = |at: usize| seen[at][king].max(1e-9).ln() - seen[at][board[at]].max(1e-9).ln();
        let free = (0..SQUARES).filter(|&at| !is_king(board[at]));
        if let Some(at) = free.max_by(|&a, &b| gain(a).total_cmp(&gain(b))) {
            board[at] = king;
        }
    }
    let rows: Vec<String> = board
        .chunks(8)
        .map(|row| {
            let mut text = String::new();
            let mut empty = 0;
            for &piece in row {
                if piece == 0 {
                    empty += 1;
                    continue;
                }
                if empty > 0 {
                    text += &std::mem::take(&mut empty).to_string();
                }
                text.push(PIECES[piece]);
            }
            if empty > 0 {
                text += &empty.to_string();
            }
            text
        })
        .collect();
    let unsure = (0..SQUARES).filter(|&at| seen[at][board[at]] < SURE).collect();
    Board { placement: rows.join("/"), unsure }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a model that is always sure would say.
    fn sees(board: &str) -> Squares<Chances> {
        let pieces: Vec<char> = board.chars().filter(|piece| !piece.is_whitespace()).collect();
        std::array::from_fn(|at| {
            std::array::from_fn(|piece| f32::from(u8::from(PIECES[piece] == pieces[at])))
        })
    }

    const START: &str = "rnbqkbnr pppppppp ........ ........ ........ ........ PPPPPPPP RNBQKBNR";

    fn light() -> Squares<u8> {
        std::array::from_fn(|at| if (at / 8 + at) % 2 == 0 { 200 } else { 60 })
    }

    #[test]
    fn writes_down_the_board() {
        let board = settle(sees(START));
        assert_eq!(board.placement, "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR");
        assert!(board.unsure.is_empty());
    }

    #[test]
    fn finds_the_side_of_white() {
        let (mut seen, mut light) = (sees(START), light());
        let right = fits(&seen, &light);
        for _ in 0..3 {
            (seen, light) = (turn(&seen), turn(&light));
            assert!(fits(&seen, &light) < right);
        }
        assert_eq!(turn(&seen), sees(START));
    }

    #[test]
    fn each_side_gets_one_king() {
        // Two white kings, no black one, and a pawn where none can be.
        let mut seen =
            sees("P....... ........ ........ ...q.... ........ ........ ........ K......K");
        seen[0][0] = 0.1;
        (seen[56][6], seen[56][0]) = (0.6, 0.4);
        seen[27][12] = 0.4;
        let board = settle(seen);
        assert_eq!(board.placement, "8/8/8/3k4/8/8/8/7K");
        assert_eq!(board.unsure, [0, 27, 56]);
    }

    #[test]
    fn a_missing_model_says_so() {
        let folder = tempfile::tempdir().unwrap();
        assert!(matches!(Photo::load(folder.path()), Err(Error::Missing)));
    }
}
