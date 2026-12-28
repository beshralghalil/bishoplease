use std::{
    collections::{BTreeMap, HashMap},
    sync::Arc,
};

use serde::{Deserialize, Serialize};

use crate::{Error, Played, Position};

pub type NodeId = u32;

/// The starting position, before any move.
pub const ROOT: NodeId = 0;

/// An arrow, or a circle when `to` is missing.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shape {
    pub color: String,
    pub from: String,
    pub to: Option<String>,
}

/// What a person adds to a move.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Annotation {
    pub comment: String,
    /// PGN codes: 1 is `!`, 2 is `?`, 3 is `!!` and so on.
    pub symbols: Vec<u8>,
    pub shapes: Vec<Shape>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Node {
    pub id: NodeId,
    pub parent: Option<NodeId>,
    /// The first child continues the line. The others are alternatives to it.
    pub children: Vec<NodeId>,
    #[serde(flatten)]
    pub played: Played,
    #[serde(flatten)]
    pub annotation: Annotation,
    /// Names the branch that starts here.
    pub name: String,
    /// Milliseconds left on the clock after this move.
    pub clock: Option<u32>,
    /// PGN commands we do not use. Kept for export.
    #[serde(skip)]
    pub other: String,
}

/// A tree of moves. Cloning is cheap, which is what makes undo simple.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Game {
    pub headers: Vec<(String, String)>,
    nodes: BTreeMap<NodeId, Arc<Node>>,
    next_id: NodeId,
}

impl Default for Game {
    fn default() -> Self {
        Self::new(&Position::default())
    }
}

impl Game {
    pub fn new(start: &Position) -> Self {
        let played = Played { fen: start.fen(), ..Played::default() };
        let root = Node { id: ROOT, played, ..Node::default() };
        Self { headers: Vec::new(), nodes: BTreeMap::from([(ROOT, Arc::new(root))]), next_id: 1 }
    }

    pub fn node(&self, id: NodeId) -> Result<&Node, Error> {
        self.nodes.get(&id).map(Arc::as_ref).ok_or(Error::NoSuchMove)
    }

    pub(crate) fn node_mut(&mut self, id: NodeId) -> Result<&mut Node, Error> {
        self.nodes.get_mut(&id).map(Arc::make_mut).ok_or(Error::NoSuchMove)
    }

    pub fn nodes(&self) -> impl Iterator<Item = &Node> {
        self.nodes.values().map(Arc::as_ref)
    }

    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str())
    }

    pub fn set_header(&mut self, name: &str, value: &str) {
        match self.headers.iter_mut().find(|(key, _)| key == name) {
            Some((_, old)) => value.clone_into(old),
            None => self.headers.push((name.to_owned(), value.to_owned())),
        }
    }

    /// Adds a move, or finds it if it is already there.
    pub fn add(&mut self, parent: NodeId, played: Played) -> Result<NodeId, Error> {
        for &child in &self.node(parent)?.children {
            if self.node(child)?.played.uci == played.uci {
                return Ok(child);
            }
        }
        let id = self.next_id;
        self.next_id += 1;
        self.node_mut(parent)?.children.push(id);
        let node = Node { id, parent: Some(parent), played, ..Node::default() };
        self.nodes.insert(id, Arc::new(node));
        Ok(id)
    }

    /// Removes a move and everything after it. Returns the move before it.
    pub fn delete(&mut self, id: NodeId) -> Result<NodeId, Error> {
        let parent = self.node(id)?.parent.ok_or(Error::NoSuchMove)?;
        self.node_mut(parent)?.children.retain(|&child| child != id);
        let mut doomed = vec![id];
        while let Some(id) = doomed.pop() {
            if let Some(node) = self.nodes.remove(&id) {
                doomed.extend(&node.children);
            }
        }
        Ok(parent)
    }

    /// Makes the branch holding this move the main one where it splits off.
    pub fn promote(&mut self, id: NodeId) -> Result<(), Error> {
        let mut child = id;
        while let Some(parent) = self.node(child)?.parent {
            let siblings = &mut self.node_mut(parent)?.children;
            if siblings.first() != Some(&child) {
                siblings.retain(|&sibling| sibling != child);
                siblings.insert(0, child);
                break;
            }
            child = parent;
        }
        Ok(())
    }

    /// The main line, from the start on.
    pub fn main_line(&self) -> impl Iterator<Item = &Node> {
        std::iter::successors(self.nodes.get(&ROOT), |node| self.nodes.get(node.children.first()?))
            .map(Arc::as_ref)
    }

    /// The end of the main line.
    pub fn last(&self) -> NodeId {
        self.main_line().last().map_or(ROOT, |node| node.id)
    }

    /// Why the game is over at this move, if it is.
    pub fn ending(&self, id: NodeId) -> Result<Option<&'static str>, Error> {
        let node = self.node(id)?;
        let here = position_key(&node.played.fen);
        let mut seen = 1;
        let mut parent = node.parent;
        while let Some(id) = parent {
            let node = self.node(id)?;
            seen += u32::from(position_key(&node.played.fen) == here);
            parent = node.parent;
        }
        let ending = Position::from_fen(&node.played.fen)?.ending();
        Ok(ending.or((seen >= 3).then_some("repetition")))
    }

    /// Moves reaching a position that another branch also reaches, and where it goes on.
    pub fn twins(&self) -> HashMap<NodeId, NodeId> {
        let mut same = HashMap::<&str, Vec<NodeId>>::new();
        for id in self.in_reading_order() {
            if let Some(node) = self.nodes.get(&id) {
                same.entry(position_key(&node.played.fen)).or_default().push(id);
            }
        }
        let mut twins = HashMap::new();
        for group in same.values().filter(|group| group.len() > 1) {
            let goes_on = |id: &&NodeId| self.nodes.get(id).is_some_and(|n| !n.children.is_empty());
            let Some(&main) = group.iter().find(goes_on).or(group.first()) else { continue };
            for &id in group {
                // A repetition within one line is not a second way to get there.
                if id != main && !self.is_before(main, id) && !self.is_before(id, main) {
                    twins.insert(id, main);
                }
            }
        }
        twins
    }

    fn in_reading_order(&self) -> Vec<NodeId> {
        let mut order = Vec::with_capacity(self.nodes.len());
        let mut next = vec![ROOT];
        while let Some(id) = next.pop() {
            order.push(id);
            next.extend(self.nodes.get(&id).iter().flat_map(|node| node.children.iter().rev()));
        }
        order
    }

    fn is_before(&self, first: NodeId, later: NodeId) -> bool {
        let mut id = Some(later);
        while let Some(current) = id {
            if current == first {
                return true;
            }
            id = self.nodes.get(&current).and_then(|node| node.parent);
        }
        false
    }
}

/// The part of a FEN that makes two positions the same: no move counters.
pub(crate) fn position_key(fen: &str) -> &str {
    fen.match_indices(' ').nth(3).map_or(fen, |(end, _)| &fen[..end])
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// Plays moves from a node and returns the last one.
    pub fn play(game: &mut Game, mut at: NodeId, moves: &str) -> NodeId {
        for text in moves.split_whitespace() {
            let position = Position::from_fen(&game.node(at).unwrap().played.fen).unwrap();
            at = game.add(at, position.play_text(text).unwrap()).unwrap();
        }
        at
    }

    #[test]
    fn playing_a_known_move_does_not_copy_it() {
        let mut game = Game::default();
        let first = play(&mut game, ROOT, "e4 e5");
        assert_eq!(play(&mut game, ROOT, "e4 e5"), first);
        assert_eq!(game.nodes().count(), 3);
    }

    #[test]
    fn delete_removes_the_whole_branch() {
        let mut game = Game::default();
        let e4 = play(&mut game, ROOT, "e4");
        let c5 = play(&mut game, e4, "c5");
        play(&mut game, c5, "Nf3 d6");
        assert_eq!(game.delete(c5), Ok(e4));
        assert_eq!(game.nodes().count(), 2);
        assert_eq!(game.delete(ROOT), Err(Error::NoSuchMove));
    }

    #[test]
    fn promote_works_from_deep_inside_a_branch() {
        let mut game = Game::default();
        let e4 = play(&mut game, ROOT, "e4");
        let e5 = play(&mut game, e4, "e5");
        let c5 = play(&mut game, e4, "c5");
        let d6 = play(&mut game, c5, "Nf3 d6");
        game.promote(d6).unwrap();
        assert_eq!(game.node(e4).unwrap().children, [c5, e5]);
    }

    #[test]
    fn another_move_order_is_a_twin() {
        let mut game = Game::default();
        let main = play(&mut game, ROOT, "d4 Nf6 c4");
        play(&mut game, main, "e6");
        let other = play(&mut game, ROOT, "c4 Nf6 d4");
        assert_eq!(game.twins(), HashMap::from([(other, main)]));
    }

    #[test]
    fn repeating_moves_is_not_a_twin_but_ends_the_game() {
        let mut game = Game::default();
        let twice = play(&mut game, ROOT, "Nf3 Nf6 Ng1 Ng8");
        assert_eq!(game.ending(twice), Ok(None));
        let thrice = play(&mut game, twice, "Nf3 Nf6 Ng1 Ng8");
        assert_eq!(game.ending(thrice), Ok(Some("repetition")));
        assert!(game.twins().is_empty());
    }

    #[test]
    fn mate_ends_the_game() {
        let mut game = Game::default();
        let mate = play(&mut game, ROOT, "f3 e5 g4 Qh4");
        assert_eq!(game.ending(mate), Ok(Some("blackMates")));
    }
}
