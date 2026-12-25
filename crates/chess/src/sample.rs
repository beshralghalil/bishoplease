//! A large game for measuring speed.

use crate::{Game, NodeId, Position, ROOT};

const MAIN_LINE: usize = 80;
const LONGEST_SIDE_LINE: usize = 24;

/// A main line with nested side lines, the same on every run.
pub fn sample_game(size: usize) -> Game {
    let mut game = Game::default();
    let mut ids = vec![ROOT];
    let mut random = Random(7);
    let mut length = MAIN_LINE;

    while ids.len() < size {
        let mut at: NodeId = ids[if ids.len() == 1 { 0 } else { random.below(ids.len()) }];
        for _ in 0..length.min(size - ids.len()) {
            let next = game.node(at).and_then(|node| Position::from_fen(&node.played.fen));
            let Ok(mut replies) = next.map(|position| position.replies()) else { break };
            if replies.is_empty() {
                break;
            }
            let reply = replies.swap_remove(random.below(replies.len()));
            let Ok(id) = game.add(at, reply) else { break };
            if !ids.contains(&id) {
                ids.push(id);
            }
            at = id;
        }
        length = 1 + random.below(LONGEST_SIDE_LINE);
    }
    game
}

struct Random(u64);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % limit as u64) as usize
    }
}
