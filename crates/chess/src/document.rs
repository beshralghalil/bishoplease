use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{Annotation, Error, Eval, Game, Node, NodeId, Position, ROOT, game::position_key};

const UNDO_STEPS: usize = 500;

/// Every change a person can make to a game.
#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Edit {
    /// UCI moves, one after the other.
    Play {
        node: NodeId,
        moves: Vec<String>,
    },
    /// A move as a person types it.
    Type {
        node: NodeId,
        text: String,
    },
    Delete {
        node: NodeId,
    },
    Promote {
        node: NodeId,
    },
    Rename {
        node: NodeId,
        name: String,
    },
    Annotate {
        node: NodeId,
        annotation: Annotation,
    },
    Header {
        name: String,
        value: String,
    },
}

/// An open game with its history and what engines said about it.
#[derive(Debug, Default)]
pub struct Document {
    game: Game,
    undo: Vec<(Game, NodeId)>,
    redo: Vec<(Game, NodeId)>,
    /// By position, so branches that meet share them and undo does not lose them.
    evals: HashMap<String, Eval>,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView<'a> {
    pub headers: HashMap<&'a str, &'a str>,
    pub nodes: Vec<NodeView<'a>>,
    /// Why the game is over at the end of its main line, if the rules say so.
    pub ending: Option<&'static str>,
    pub can_undo: bool,
    pub can_redo: bool,
}

#[derive(Debug, Serialize)]
pub struct NodeView<'a> {
    #[serde(flatten)]
    pub node: &'a Node,
    pub eval: Option<&'a Eval>,
    pub twin: Option<NodeId>,
}

impl Document {
    pub fn new(game: Game) -> Self {
        Self { game, ..Self::default() }
    }

    pub fn game(&self) -> &Game {
        &self.game
    }

    pub fn view(&self) -> GameView<'_> {
        let twins = self.game.twins();
        let nodes = self.game.nodes().map(|node| NodeView {
            node,
            eval: self.eval(&node.played.fen),
            twin: twins.get(&node.id).copied(),
        });
        GameView {
            headers: self.game.headers.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect(),
            nodes: nodes.collect(),
            ending: self.game.ending(self.game.last()).unwrap_or_default(),
            can_undo: !self.undo.is_empty(),
            can_redo: !self.redo.is_empty(),
        }
    }

    /// Takes over what the same game says elsewhere and this copy does not. Nothing to undo.
    pub fn add_missing_headers(&mut self, from: &Game) {
        for (name, value) in &from.headers {
            if self.game.header(name).is_none() {
                self.game.set_header(name, value);
            }
        }
    }

    pub fn eval(&self, fen: &str) -> Option<&Eval> {
        self.evals.get(position_key(fen))
    }

    /// Keeps the deepest result for each position.
    pub fn set_eval(&mut self, fen: &str, eval: Eval) {
        let key = position_key(fen);
        if self.evals.get(key).is_none_or(|known| eval.depth >= known.depth) {
            self.evals.insert(key.to_owned(), eval);
        }
    }

    /// Applies a change and returns the move to show. A failed edit changes nothing.
    pub fn edit(&mut self, at: NodeId, edit: Edit) -> Result<NodeId, Error> {
        self.edit_all(at, vec![edit])
    }

    /// Several changes that are undone together. If one fails, none is made.
    pub fn edit_all(&mut self, at: NodeId, edits: Vec<Edit>) -> Result<NodeId, Error> {
        let mut game = self.game.clone();
        let show = edits.into_iter().try_fold(at, |at, edit| apply(&mut game, at, edit))?;
        if game != self.game {
            let before = std::mem::replace(&mut self.game, game);
            self.undo.push((before, at));
            if self.undo.len() > UNDO_STEPS {
                self.undo.remove(0);
            }
            self.redo.clear();
        }
        Ok(show)
    }

    pub fn undo(&mut self, at: NodeId) -> NodeId {
        let Self { game, undo, redo, .. } = self;
        step(game, undo, redo, at)
    }

    pub fn redo(&mut self, at: NodeId) -> NodeId {
        let Self { game, undo, redo, .. } = self;
        step(game, redo, undo, at)
    }
}

fn step(
    game: &mut Game,
    from: &mut Vec<(Game, NodeId)>,
    to: &mut Vec<(Game, NodeId)>,
    at: NodeId,
) -> NodeId {
    let Some((other, show)) = from.pop() else { return at };
    to.push((std::mem::replace(game, other), at));
    if game.node(show).is_ok() { show } else { ROOT }
}

fn apply(game: &mut Game, at: NodeId, edit: Edit) -> Result<NodeId, Error> {
    match edit {
        Edit::Play { node, moves } => moves.iter().try_fold(node, |node, text| {
            let played = Position::from_fen(&game.node(node)?.played.fen)?.play_uci(text)?;
            game.add(node, played)
        }),
        Edit::Type { node, text } => {
            let played = Position::from_fen(&game.node(node)?.played.fen)?.play_text(&text)?;
            game.add(node, played)
        }
        Edit::Delete { node } => {
            let parent = game.delete(node)?;
            Ok(if game.node(at).is_ok() { at } else { parent })
        }
        Edit::Promote { node } => game.promote(node).map(|()| at),
        Edit::Rename { node, name } => {
            name.trim().clone_into(&mut game.node_mut(node)?.name);
            Ok(at)
        }
        Edit::Annotate { node, annotation } => {
            game.node_mut(node)?.annotation = annotation;
            Ok(at)
        }
        Edit::Header { name, value } => {
            game.set_header(&name, &value);
            Ok(at)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Score;

    fn play(moves: &[&str]) -> Edit {
        Edit::Play { node: ROOT, moves: moves.iter().map(ToString::to_string).collect() }
    }

    #[test]
    fn says_why_the_main_line_is_over() {
        let mut document = Document::default();
        document.edit(ROOT, play(&["e2e4", "e7e5"])).unwrap();
        assert_eq!(document.view().ending, None);
        // Not from a side line.
        document.edit(ROOT, play(&["f2f3", "e7e5", "g2g4", "d8h4"])).unwrap();
        assert_eq!(document.view().ending, None);
        document.edit(ROOT, Edit::Delete { node: 1 }).unwrap();
        assert_eq!(document.view().ending, Some("blackMates"));
    }

    #[test]
    fn missing_headers_are_added_and_others_stay() {
        let game = |headers: &[(&str, &str)]| {
            let mut game = Game::default();
            headers.iter().for_each(|(name, value)| game.set_header(name, value));
            game
        };
        let mut document = Document::new(game(&[("White", "Mine")]));
        document.add_missing_headers(&game(&[("White", "Ann"), ("Termination", "Normal")]));
        assert_eq!(document.game().header("White"), Some("Mine"));
        assert_eq!(document.game().header("Termination"), Some("Normal"));
        assert!(!document.view().can_undo);
    }

    #[test]
    fn undo_and_redo_restore_the_game_and_the_place() {
        let mut document = Document::default();
        let e5 = document.edit(ROOT, play(&["e2e4", "e7e5"])).unwrap();
        document.edit(e5, Edit::Delete { node: e5 }).unwrap();
        assert_eq!(document.game().nodes().count(), 2);

        assert_eq!(document.undo(ROOT), e5);
        assert_eq!(document.game().nodes().count(), 3);
        document.redo(e5);
        assert_eq!(document.game().nodes().count(), 2);
    }

    #[test]
    fn a_failed_or_empty_edit_leaves_no_undo_step() {
        let mut document = Document::default();
        assert!(document.edit(ROOT, play(&["e2e4", "e2e4"])).is_err());
        assert_eq!(document.game().nodes().count(), 1);
        document.edit(ROOT, Edit::Rename { node: ROOT, name: " ".into() }).unwrap();
        assert!(!document.view().can_undo);
    }

    #[test]
    fn edits_made_together_are_undone_together() {
        let mut document = Document::default();
        document.edit_all(ROOT, vec![play(&["e2e4"]), play(&["d2d4"])]).unwrap();
        assert_eq!(document.game().nodes().count(), 3);
        document.undo(ROOT);
        assert_eq!(document.game().nodes().count(), 1);

        assert!(document.edit_all(ROOT, vec![play(&["e2e4"]), play(&["e2e5"])]).is_err());
        assert_eq!(document.game().nodes().count(), 1);
    }

    #[test]
    fn deleting_elsewhere_keeps_your_place() {
        let mut document = Document::default();
        let e4 = document.edit(ROOT, play(&["e2e4"])).unwrap();
        let d4 = document.edit(ROOT, play(&["d2d4"])).unwrap();
        assert_eq!(document.edit(e4, Edit::Delete { node: d4 }), Ok(e4));
    }

    #[test]
    fn a_shallow_result_does_not_replace_a_deep_one() {
        let mut document = Document::default();
        let fen = Position::default().fen();
        let eval =
            |score, depth| Eval::new(&Position::default(), Score::Centipawns(score), depth, vec![]);
        document.set_eval(&fen, eval(30, 30));
        document.set_eval(&fen, eval(-90, 4));
        assert_eq!(document.eval(&fen), Some(&eval(30, 30)));
    }
}
