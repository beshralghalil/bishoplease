use std::sync::Arc;

use tract_onnx::prelude::*;

use crate::{Error, broken};

/// `@scoriiu/fenshot` 0.1.6 (MIT, licence next to it). It knows drawn boards: apps, sites, books.
const MODEL: &[u8] = include_bytes!("../assets/chess-tiles-v2.onnx");
const SQUARES: usize = 64;
/// Each square is 32 by 32 pixels.
const PIXELS: usize = 32 * 32;

pub struct Screen(Arc<TypedRunnableModel>);

impl Screen {
    pub fn load() -> Result<Self, Error> {
        let load = || {
            // The input keeps its unknown number of squares: the model does not allow a fixed one.
            tract_onnx::onnx().model_for_read(&mut &*MODEL)?.into_optimized()?.into_runnable()
        };
        Ok(Self(load().map_err(broken)?))
    }

    /// Takes 64 grey squares from a1 to h8. Gives 13 chances for each: empty, then `KQRBNPkqrbnp`.
    pub fn read(&self, squares: &[u8]) -> Result<Vec<f32>, Error> {
        if squares.len() != SQUARES * PIXELS {
            return Err(Error::Size);
        }
        let light: Vec<_> = squares.iter().map(|&grey| f32::from(grey) / 255.0).collect();
        let ask = || {
            let input = Tensor::from_shape(&[SQUARES, PIXELS], &light)?;
            let answers = self.0.run(tvec!(input.into()))?;
            let chances = answers[0].to_plain_array_view::<f32>()?.iter().copied().collect();
            TractResult::Ok(chances)
        };
        ask().map_err(broken)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_even_grey_board_is_empty() {
        let chances = Screen::load().unwrap().read(&[128; SQUARES * PIXELS]).unwrap();
        assert_eq!(chances.len(), SQUARES * 13);
        assert!(chances.chunks(13).all(|square| square[0] > 0.5));
    }

    #[test]
    fn needs_a_whole_board() {
        let screen = Screen::load().unwrap();
        assert!(matches!(screen.read(&[0; PIXELS]), Err(Error::Size)));
    }
}
