//! Stand-in analysis for phase 0. Remove once real games can be imported.

use serde::Serialize;

use crate::{Played, Position};

#[derive(Debug, Clone, Serialize)]
pub struct Node {
    pub id: usize,
    pub parent: Option<usize>,
    #[serde(flatten)]
    pub played: Played,
}

const MAIN_LINE: usize = 80;
const LONGEST_SIDE_LINE: usize = 24;

/// A main line with nested side lines, the same on every run.
pub fn sample_tree(size: usize) -> Vec<Node> {
    let start = Position::default();
    let root = Played { san: String::new(), uci: String::new(), fen: start.fen() };
    let mut nodes = vec![Node { id: 0, parent: None, played: root }];
    let mut positions = vec![start];
    let mut random = Random(7);
    let mut length = MAIN_LINE;

    while nodes.len() < size {
        let mut parent = if nodes.len() == 1 { 0 } else { random.below(nodes.len()) };
        for _ in 0..length.min(size - nodes.len()) {
            let mut replies = positions[parent].replies();
            replies.retain(|(played, _)| {
                !nodes.iter().any(|n| n.parent == Some(parent) && n.played.uci == played.uci)
            });
            if replies.is_empty() {
                break;
            }
            let (played, position) = replies.swap_remove(random.below(replies.len()));
            let id = nodes.len();
            nodes.push(Node { id, parent: Some(parent), played });
            positions.push(position);
            parent = id;
        }
        length = 1 + random.below(LONGEST_SIDE_LINE);
    }
    nodes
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_a_legal_tree_of_the_requested_size() {
        let nodes = sample_tree(300);
        assert_eq!(nodes.len(), 300);
        for node in &nodes[1..] {
            let parent = &nodes[node.parent.unwrap()];
            assert!(parent.id < node.id);
            let replies = Position::from_fen(&parent.played.fen).unwrap().replies();
            assert!(replies.iter().any(|(played, _)| *played == node.played));
        }
    }
}
