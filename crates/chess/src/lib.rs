//! Chess rules, positions, move trees and PGN.

mod document;
mod explain;
mod game;
mod merge;
mod openings;
mod pattern;
mod pgn;
mod position;
mod record;
mod sacrifice;
mod sample;

pub use document::{Document, Edit, GameView, NodeView};
pub use explain::{Gain, Loot, Target, Trick, explain};
pub use game::{Annotation, Game, Node, NodeId, ROOT, Shape};
pub use merge::merge;
pub use openings::{named_lines, opening};
pub use pattern::{By, Pattern};
pub use pgn::{read_games, show_clock};
pub use position::{Error, Eval, Played, Position, PositionView, Score};
pub use record::{Record, read_records};
pub use sample::sample_game;
