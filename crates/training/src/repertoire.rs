//! A repertoire is a saved game that says which side it is for. Your answers are the moves of
//! that side, so it is built and changed on the board like any other game.

use std::collections::{HashMap, HashSet, VecDeque};

use chess::{Document, Game, Node, NodeId, Played, Position, ROOT};
use games::OwnGame;
use serde::Serialize;

use crate::{Error, Exercise, Kind, Side, Step};

/// Replies that come up less often than this are not worth an answer.
const RARE: f32 = 0.01;
const GAPS: usize = 12;
const DEPARTURES: usize = 30;
/// Half moves of your games to look at.
const OPENING: usize = 40;
/// A move you played less often is not a habit.
const HABIT: usize = 3;
const HABIT_DEPTH: usize = 16;

pub struct Repertoire {
    pub name: String,
    pub side: Side,
    pub document: Document,
}

/// A move the other side could play here, and how often it does, from 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Reply {
    pub san: String,
    pub share: f32,
}

/// A move you have no answer to.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Gap {
    /// Before the move. Numbers of moves change when a game is saved, positions do not.
    pub fen: String,
    /// The moves that lead there.
    pub line: Vec<String>,
    pub san: String,
    /// How often it comes up when you play this repertoire, from 0 to 1.
    pub share: f32,
}

/// Where games left your repertoire.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Departure {
    pub repertoire: String,
    pub side: Side,
    pub fen: String,
    /// The moves that lead there.
    pub line: Vec<String>,
    pub san: String,
    /// Whether it was you who left.
    pub yours: bool,
    /// Your repertoire's moves.
    pub expected: Vec<String>,
    pub games: usize,
    /// A win counts 1 and a draw half.
    pub points: f32,
    /// The newest of the games.
    pub game: i64,
}

/// A position where you have to know the move.
pub(crate) struct Spot<'a> {
    pub key: String,
    pub repertoire: &'a Repertoire,
    pub node: &'a Node,
}

/// What repertoires say about each position, however it was reached.
#[derive(Default)]
pub(crate) struct Book<'a> {
    /// Each position once, the early ones first.
    pub spots: Vec<Spot<'a>>,
    answers: HashMap<String, Vec<&'a Played>>,
}

impl<'a> Book<'a> {
    pub fn new(repertoires: &'a [Repertoire]) -> Result<Self, Error> {
        let mut book = Self::default();
        for repertoire in repertoires {
            let game = repertoire.document.game();
            for node in by_depth(game)? {
                let position = Position::from_fen(&node.played.fen)?;
                if Side::to_move(&position) != repertoire.side || node.children.is_empty() {
                    continue;
                }
                let key = card_key(repertoire.side, &position);
                let answers = book.answers.entry(key.clone()).or_default();
                if answers.is_empty() {
                    book.spots.push(Spot { key, repertoire, node });
                }
                for &child in &node.children {
                    let played = &game.node(child)?.played;
                    if !answers.iter().any(|known| known.uci == played.uci) {
                        answers.push(played);
                    }
                }
            }
        }
        book.spots.sort_by_key(|spot| ply(spot.repertoire.document.game(), spot.node));
        Ok(book)
    }

    /// Asks for one move, after showing the one before it.
    pub fn single(&self, spot: &Spot<'_>) -> Result<Exercise, Error> {
        let game = spot.repertoire.document.game();
        let mut path = path(game, spot.node.id)?;
        path.push(game.node(spot.node.children[0])?);
        let from = path.len().saturating_sub(3);
        self.exercise(spot.repertoire, &path, from)
    }

    /// Asks for every move of a line.
    fn whole(&self, repertoire: &Repertoire, leaf: NodeId) -> Result<Exercise, Error> {
        self.exercise(repertoire, &path(repertoire.document.game(), leaf)?, 0)
    }

    /// `path` starts with the start position. The exercise starts at `start`.
    fn exercise(
        &self,
        repertoire: &Repertoire,
        path: &[&Node],
        start: usize,
    ) -> Result<Exercise, Error> {
        let mut steps = Vec::new();
        for pair in path[start..].windows(2) {
            let position = Position::from_fen(&pair[0].played.fen)?;
            let mut step = Step::from(pair[1].played.clone());
            if Side::to_move(&position) == repertoire.side {
                step.key = card_key(repertoire.side, &position);
                let answers = self.answers.get(&step.key).into_iter().flatten();
                let others = answers.filter(|played| played.uci != step.played.uci);
                step.others = others.map(|played| played.uci.clone()).collect();
            }
            steps.push(step);
        }
        let is_usual = path[0].played.fen == Position::default().fen();
        let moves = path[1..].iter().map(|node| node.played.uci.clone());
        Ok(Exercise {
            kind: Kind::Opening,
            key: String::new(),
            side: repertoire.side,
            fen: path[start].played.fen.clone(),
            from: steps.iter().position(|step| !step.key.is_empty()).unwrap_or_default(),
            steps,
            path: if is_usual { moves.collect() } else { Vec::new() },
            title: repertoire.name.clone(),
            rating: None,
            themes: Vec::new(),
            mistake: None,
        })
    }

    /// Lines through all of these positions, as few as it takes.
    pub fn lines_through(&self, wanted: &[&Spot<'_>]) -> Result<Vec<Exercise>, Error> {
        let mut asked = HashSet::new();
        let mut lines = Vec::new();
        for spot in wanted {
            if asked.contains(&spot.key) {
                continue;
            }
            let game = spot.repertoire.document.game();
            let mut leaf = spot.node;
            while let Some(&child) = leaf.children.first() {
                leaf = game.node(child)?;
            }
            // Ends with a move of yours.
            if Side::to_move(&Position::from_fen(&leaf.played.fen)?) == spot.repertoire.side {
                leaf = game.node(leaf.parent.unwrap_or(ROOT))?;
            }
            let line = self.whole(spot.repertoire, leaf.id)?;
            asked.extend(line.steps.iter().map(|step| step.key.clone()));
            lines.push(line);
        }
        Ok(lines)
    }
}

/// Every line of a repertoire from the start, for practice.
pub fn lines(repertoire: &Repertoire) -> Result<Vec<Exercise>, Error> {
    let book = Book::new(std::slice::from_ref(repertoire))?;
    let game = repertoire.document.game();
    let mut lines = Vec::new();
    for node in game.nodes().filter(|node| node.children.is_empty()) {
        let is_yours = Side::to_move(&Position::from_fen(&node.played.fen)?) != repertoire.side;
        let end = if is_yours { node } else { game.node(node.parent.unwrap_or(ROOT))? };
        // An unanswered move ends a line only if no other line goes on from there.
        let goes_on = |&child: &NodeId| game.node(child).is_ok_and(|n| !n.children.is_empty());
        if end.children.iter().any(goes_on) {
            continue;
        }
        let line = book.whole(repertoire, end.id)?;
        if line.steps.iter().any(|step| !step.key.is_empty()) && !lines.contains(&line) {
            lines.push(line);
        }
    }
    Ok(lines)
}

/// The likeliest moves you have no answer to. `replies` says what people play in a position.
pub fn gaps<E: From<Error>>(
    repertoire: &Repertoire,
    mut replies: impl FnMut(&Position) -> Result<Vec<Reply>, E>,
) -> Result<Vec<Gap>, E> {
    let game = repertoire.document.game();
    let book = Book::new(std::slice::from_ref(repertoire))?;
    let has_answer = |fen: &str| -> Result<bool, Error> {
        let position = Position::from_fen(fen)?;
        Ok(book.answers.contains_key(&card_key(repertoire.side, &position)))
    };
    let mut gaps = Vec::new();
    let mut asked = HashSet::new();
    let mut next = VecDeque::from([(ROOT, 1.0)]);
    while let Some((id, share)) = next.pop_front() {
        let node = game.node(id).map_err(Error::from)?;
        let position = Position::from_fen(&node.played.fen).map_err(Error::from)?;
        if Side::to_move(&position) == repertoire.side {
            next.extend(node.children.iter().map(|&child| (child, share)));
            continue;
        }
        // Another order of moves leads to the same replies.
        if !asked.insert(position.key()) {
            continue;
        }
        for reply in replies(&position)? {
            let share = share * reply.share;
            if share < RARE {
                continue;
            }
            let Ok(played) = position.play_text(&reply.san) else { continue };
            if !has_answer(&played.fen)? {
                let line = path(game, id)?[1..].iter().map(|n| n.played.san.clone()).collect();
                gaps.push(Gap { fen: position.fen(), line, san: played.san, share });
                continue;
            }
            for &child in &node.children {
                if game.node(child).map_err(Error::from)?.played.uci == played.uci {
                    next.push_back((child, share));
                }
            }
        }
    }
    gaps.sort_by(|a, b| b.share.total_cmp(&a.share));
    gaps.truncate(GAPS);
    Ok(gaps)
}

/// Finds the first move in each game that is not in your repertoires, the most common first.
/// The newest games come first in `games`.
pub fn departures(
    repertoires: &[Repertoire],
    side: Side,
    games: &[OwnGame],
) -> Result<Vec<Departure>, Error> {
    let mut known: HashMap<i64, (&str, Vec<&str>)> = HashMap::new();
    for repertoire in repertoires.iter().filter(|repertoire| repertoire.side == side) {
        let game = repertoire.document.game();
        for node in game.nodes() {
            let key = Position::from_fen(&node.played.fen)?.key();
            let (_, moves) = known.entry(key).or_insert((&repertoire.name, Vec::new()));
            for &child in &node.children {
                let san = game.node(child)?.played.san.as_str();
                if !moves.contains(&san) {
                    moves.push(san);
                }
            }
        }
    }
    let mut found: HashMap<(i64, &str), Departure> = HashMap::new();
    for own in games {
        let mut position = Position::default();
        for (ply, san) in own.moves.iter().take(OPENING).enumerate() {
            let Some((repertoire, expected)) = known.get(&position.key()) else { break };
            let Ok(played) = position.play_text(san) else { break };
            let next = Position::from_fen(&played.fen)?;
            if !expected.contains(&san.as_str()) && !known.contains_key(&next.key()) {
                // Where the repertoire ends, nobody leaves it.
                if expected.is_empty() {
                    break;
                }
                let departure = found.entry((position.key(), san)).or_insert_with(|| Departure {
                    repertoire: (*repertoire).to_owned(),
                    side,
                    fen: position.fen(),
                    line: own.moves[..ply].to_vec(),
                    san: san.clone(),
                    yours: Side::to_move(&position) == side,
                    expected: expected.iter().map(ToString::to_string).collect(),
                    games: 0,
                    points: 0.0,
                    game: own.id,
                });
                departure.games += 1;
                departure.points += own.points;
                break;
            }
            position = next;
        }
    }
    let mut departures: Vec<_> = found.into_values().collect();
    departures.sort_by(|a, b| b.games.cmp(&a.games).then(b.game.cmp(&a.game)));
    departures.truncate(DEPARTURES);
    Ok(departures)
}

/// A first repertoire from the moves you already play.
pub fn from_habits(side: Side, games: &[OwnGame]) -> Result<Game, Error> {
    let mut game = Game::default();
    let lines: Vec<_> = games.iter().map(|own| own.moves.as_slice()).collect();
    grow(&mut game, ROOT, side, &lines, 0)?;
    Ok(game)
}

fn grow(
    game: &mut Game,
    node: NodeId,
    side: Side,
    lines: &[&[String]],
    depth: usize,
) -> Result<(), Error> {
    if depth == HABIT_DEPTH {
        return Ok(());
    }
    let mut groups: HashMap<&str, Vec<&[String]>> = HashMap::new();
    for line in lines {
        if let Some((san, rest)) = line.split_first() {
            groups.entry(san).or_default().push(rest);
        }
    }
    let mut groups: Vec<_> = groups.into_iter().filter(|(_, g)| g.len() >= HABIT).collect();
    groups.sort_by(|(a, x), (b, y)| y.len().cmp(&x.len()).then(a.cmp(b)));
    let position = Position::from_fen(&game.node(node)?.played.fen)?;
    let is_yours = Side::to_move(&position) == side;
    if is_yours {
        groups.truncate(1);
    }
    for (san, rest) in groups {
        let child = game.add(node, position.play_text(san)?)?;
        grow(game, child, side, &rest, depth + 1)?;
        // A move without an answer teaches nothing.
        if !is_yours && game.node(child)?.children.is_empty() {
            game.delete(child)?;
        }
    }
    Ok(())
}

fn card_key(side: Side, position: &Position) -> String {
    format!("{}:{}", side.name(), position.key())
}

fn by_depth(game: &Game) -> Result<Vec<&Node>, Error> {
    let mut nodes = vec![game.node(ROOT)?];
    let mut at = 0;
    while let Some(node) = nodes.get(at) {
        let children = node.children.iter().map(|&child| game.node(child));
        nodes.extend(children.collect::<Result<Vec<_>, _>>()?);
        at += 1;
    }
    Ok(nodes)
}

/// From the start to a move.
fn path(game: &Game, id: NodeId) -> Result<Vec<&Node>, Error> {
    let mut path = vec![game.node(id)?];
    while let Some(parent) = path.last().and_then(|node| node.parent) {
        path.push(game.node(parent)?);
    }
    path.reverse();
    Ok(path)
}

fn ply(game: &Game, node: &Node) -> usize {
    path(game, node.id).map_or(0, |path| path.len())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    pub fn repertoire(side: Side, pgn: &str) -> Repertoire {
        let document = chess::read_games(pgn, 1).unwrap().remove(0);
        Repertoire { name: "Mine".into(), side, document }
    }

    fn own(id: i64, moves: &str, points: f32) -> OwnGame {
        OwnGame { id, points, moves: moves.split(' ').map(str::to_owned).collect() }
    }

    fn sans(exercise: &Exercise) -> Vec<&str> {
        exercise.steps.iter().map(|step| step.played.san.as_str()).collect()
    }

    #[test]
    fn asks_for_your_moves_after_showing_the_one_before() {
        let mine = [repertoire(Side::White, "1. e4 e5 (1... c5 2. Nf3 (2. c3)) 2. Nf3 *")];
        let book = Book::new(&mine).unwrap();
        assert_eq!(book.spots.len(), 3);
        let first = book.single(&book.spots[0]).unwrap();
        assert_eq!((sans(&first), first.from), (vec!["e4"], 0));
        let sicilian = book.spots.iter().find(|spot| spot.node.played.san == "c5").unwrap();
        let sicilian = book.single(sicilian).unwrap();
        assert_eq!((sans(&sicilian), sicilian.from), (vec!["c5", "Nf3"], 1));
        assert_eq!(sicilian.steps[1].others, ["c2c3"]);
        assert_eq!(sicilian.path, ["e2e4", "c7c5", "g1f3"]);
    }

    #[test]
    fn whole_lines_end_with_your_move() {
        let mine = repertoire(Side::Black, "1. e4 (1. d4 Nf6 2. c4) 1... e5 2. Nf3 Nc6 *");
        let found = lines(&mine).unwrap();
        let mut found: Vec<_> = found.iter().map(|line| (sans(line), line.from)).collect();
        found.sort();
        assert_eq!(found, [(vec!["d4", "Nf6"], 1), (vec!["e4", "e5", "Nf3", "Nc6"], 1)]);

        let unanswered = repertoire(Side::White, "1. e4 e5 (1... c5) (1... d5) 2. Nf3 *");
        assert_eq!(lines(&unanswered).unwrap().len(), 1);

        let mine = [mine];
        let book = Book::new(&mine).unwrap();
        let all: Vec<_> = book.spots.iter().collect();
        // e5 and Nc6 are on the same line.
        assert_eq!((all.len(), book.lines_through(&all).unwrap().len()), (3, 2));
    }

    #[test]
    fn an_empty_repertoire_asks_nothing() {
        assert_eq!(lines(&repertoire(Side::White, "[White \"A\"]\n\n*")).unwrap(), []);
    }

    #[test]
    fn finds_the_likeliest_moves_without_an_answer() {
        let mine = repertoire(Side::White, "1. e4 e5 (1... c5) 2. Nf3 Nc6 3. Bb5 *");
        let found = gaps(&mine, |position| {
            let share = |san: &str, share| Reply { san: san.to_owned(), share };
            Ok::<_, Error>(match position.fen().split(' ').next().unwrap() {
                "rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR" => {
                    vec![share("e5", 0.5), share("c5", 0.3), share("a6", 0.009)]
                }
                "rnbqkbnr/pppp1ppp/8/4p3/4P3/5N2/PPPP1PPP/RNBQKB1R" => {
                    vec![share("Nc6", 0.8), share("d6", 0.1)]
                }
                _ => vec![],
            })
        });
        let found: Vec<_> = found.unwrap().into_iter().map(|gap| (gap.san, gap.share)).collect();
        // c5 is in the repertoire, but nothing answers it.
        assert_eq!(found, [("c5".to_owned(), 0.3), ("d6".to_owned(), 0.05)]);
    }

    #[test]
    fn says_who_left_the_repertoire() {
        let mine = [repertoire(Side::White, "1. e4 e5 2. Nf3 Nc6 3. Bb5 *")];
        let games = [
            own(9, "e4 e5 Nc3 Nf6", 0.0),
            own(8, "e4 e5 Nc3 Nc6", 1.0),
            own(7, "e4 c5 Nf3", 0.5),
            // The end of the repertoire, and the same moves in another order.
            own(6, "e4 e5 Nf3 Nc6 Bb5 a6", 1.0),
            own(5, "e4 Nc6 Nf3 e5 Bb5 a6", 1.0),
        ];
        let found = departures(&mine, Side::White, &games).unwrap();
        let first = &found[0];
        assert_eq!((first.san.as_str(), first.yours, first.games), ("Nc3", true, 2));
        assert_eq!((first.points, first.game), (1.0, 9));
        assert_eq!(first.expected, ["Nf3"]);
        assert_eq!(first.line, ["e4", "e5"]);
        let others: Vec<_> = found[1..].iter().map(|d| (d.san.as_str(), d.yours)).collect();
        assert_eq!(others, [("c5", false), ("Nc6", false)]);
        assert_eq!(departures(&mine, Side::Black, &games).unwrap(), []);
    }

    #[test]
    fn learns_your_habits() {
        let mut games = vec![own(1, "e4 e5 Nf3 Nc6", 1.0); 4];
        games.extend(vec![own(1, "e4 c5 Nf3", 1.0); 3]);
        games.extend(vec![own(1, "e4 c5 d4", 1.0); 2]);
        games.extend(vec![own(1, "d4 d5 c4", 1.0); 3]);
        games.push(own(1, "e4 d5", 1.0));
        let game = from_habits(Side::White, &games).unwrap();
        let mut played: Vec<_> = game.nodes().map(|node| node.played.san.as_str()).collect();
        played.sort_unstable();
        assert_eq!(played, ["", "Nf3", "Nf3", "c5", "e4", "e5"]);
        assert_eq!(from_habits(Side::White, &[]).unwrap().nodes().count(), 1);
    }
}
