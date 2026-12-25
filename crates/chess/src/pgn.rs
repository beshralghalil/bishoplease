use std::{collections::HashMap, fmt::Write as _, io::Cursor, ops::ControlFlow};

use pgn_reader::{Nag, Outcome, RawComment, RawTag, Reader, SanPlus, Skip, Visitor};

use crate::{Document, Error, Eval, Game, NodeId, Position, ROOT, Score, Shape};

/// Letters for shape colours, as Lichess writes them.
const COLORS: [(char, &str); 4] = [('G', "green"), ('R', "red"), ('B', "blue"), ('Y', "yellow")];

/// Reads up to `limit` games.
pub fn read_games(pgn: &str, limit: usize) -> Result<Vec<Document>, Error> {
    let mut reader = Reader::new(Cursor::new(pgn));
    let mut builder = Builder;
    let games = reader.read_games(&mut builder).take(limit);
    let games: Vec<_> =
        games.map(|game| game.unwrap_or(Err(Error::NoGame))).collect::<Result<_, _>>()?;
    let is_empty = |d: &Document| d.game().headers.is_empty() && d.game().nodes().count() == 1;
    if games.iter().all(is_empty) { Err(Error::NoGame) } else { Ok(games) }
}

struct Builder;

struct Movetext {
    game: Game,
    evals: Vec<(String, Score, u32)>,
    /// Lines and second scores come after their score, for the same position.
    lines: Vec<(String, Vec<String>)>,
    seconds: Vec<(String, Score)>,
    at: NodeId,
    position: Position,
    /// Where to return to after each open variation.
    outer: Vec<(NodeId, Position)>,
}

impl Movetext {
    fn go_to(&mut self, id: NodeId) -> Result<(), Error> {
        self.position = Position::from_fen(&self.game.node(id)?.played.fen)?;
        self.at = id;
        Ok(())
    }

    fn play(&mut self, san: &SanPlus) -> Result<(), Error> {
        let legal = san.san.to_move(&self.position.0);
        let legal = legal.map_err(|_| Error::IllegalMove(san.to_string()))?;
        let (played, next) = self.position.apply(legal);
        self.at = self.game.add(self.at, played)?;
        self.position = next;
        Ok(())
    }

    fn enter_variation(&mut self) -> Result<(), Error> {
        self.outer.push((self.at, self.position.clone()));
        // A variation replaces the move before it.
        let before = self.game.node(self.at)?.parent;
        before.map_or(Ok(()), |id| self.go_to(id))
    }

    fn comment(&mut self, comment: &str) -> Result<(), Error> {
        let mut text = String::new();
        let mut rest = comment;
        while let Some((before, command)) = rest.split_once("[%") {
            text.push_str(before);
            let Some((command, after)) = command.split_once(']') else { break };
            self.command(command)?;
            rest = after;
        }
        text.push_str(rest);
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let old = &mut self.game.node_mut(self.at)?.annotation.comment;
        if !old.is_empty() && !text.is_empty() {
            old.push(' ');
        }
        old.push_str(&text);
        Ok(())
    }

    fn command(&mut self, command: &str) -> Result<(), Error> {
        let (name, value) = command.split_once(' ').unwrap_or((command, ""));
        let node = self.game.node_mut(self.at)?;
        match name {
            "cal" | "csl" => {
                node.annotation.shapes.extend(value.split(',').filter_map(read_shape));
            }
            "name" => value.trim().clone_into(&mut node.name),
            "eval" => {
                if let Some((score, depth)) = read_eval(value) {
                    self.evals.push((node.played.fen.clone(), score, depth));
                }
            }
            "line" => {
                let moves = value.split(',').map(|text| text.trim().to_owned()).collect();
                self.lines.push((node.played.fen.clone(), moves));
            }
            "second" => {
                if let Some((score, _)) = read_eval(value) {
                    self.seconds.push((node.played.fen.clone(), score));
                }
            }
            "clk" => node.clock = read_clock(value),
            _ => {
                let _ = write!(node.other, "[%{command}] ");
            }
        }
        Ok(())
    }
}

type Flow<T = ()> = ControlFlow<Result<Document, Error>, T>;

fn flow(result: Result<(), Error>) -> Flow {
    match result {
        Ok(()) => ControlFlow::Continue(()),
        Err(error) => ControlFlow::Break(Err(error)),
    }
}

impl Visitor for Builder {
    type Tags = Vec<(String, String)>;
    type Movetext = Movetext;
    type Output = Result<Document, Error>;

    fn begin_tags(&mut self) -> Flow<Self::Tags> {
        ControlFlow::Continue(Vec::new())
    }

    fn tag(&mut self, tags: &mut Self::Tags, name: &[u8], value: RawTag<'_>) -> Flow {
        let name = String::from_utf8_lossy(name).into_owned();
        tags.push((name, value.decode_utf8_lossy().into_owned()));
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, tags: Self::Tags) -> Flow<Movetext> {
        let find = |name| tags.iter().find(|(key, _)| key == name).map(|(_, value)| value);
        let standard = ["standard", "chess", "from position", ""];
        if let Some(variant) = find("Variant")
            && !standard.contains(&variant.to_lowercase().as_str())
        {
            return ControlFlow::Break(Err(Error::Variant(variant.clone())));
        }
        let position = match find("FEN").map(|fen| Position::from_fen(fen)) {
            Some(Err(error)) => return ControlFlow::Break(Err(error)),
            Some(Ok(position)) => position,
            None => Position::default(),
        };
        let mut game = Game::new(&position);
        game.headers = tags;
        game.headers.retain(|(name, _)| name != "FEN" && name != "SetUp");
        ControlFlow::Continue(Movetext {
            game,
            evals: Vec::new(),
            lines: Vec::new(),
            seconds: Vec::new(),
            at: ROOT,
            position,
            outer: Vec::new(),
        })
    }

    fn san(&mut self, text: &mut Movetext, san: SanPlus) -> Flow {
        flow(text.play(&san))
    }

    fn nag(&mut self, text: &mut Movetext, Nag(symbol): Nag) -> Flow {
        flow(text.game.node_mut(text.at).map(|node| node.annotation.symbols.push(symbol)))
    }

    fn comment(&mut self, text: &mut Movetext, comment: RawComment<'_>) -> Flow {
        flow(text.comment(&String::from_utf8_lossy(comment.as_bytes())))
    }

    fn begin_variation(&mut self, text: &mut Movetext) -> Flow<Skip> {
        flow(text.enter_variation()).map_continue(|()| Skip(false))
    }

    fn end_variation(&mut self, text: &mut Movetext) -> Flow {
        if let Some((at, position)) = text.outer.pop() {
            (text.at, text.position) = (at, position);
        }
        ControlFlow::Continue(())
    }

    fn outcome(&mut self, text: &mut Movetext, outcome: Outcome) -> Flow {
        if text.game.header("Result").is_none() {
            text.game.set_header("Result", &outcome.to_string());
        }
        ControlFlow::Continue(())
    }

    fn end_game(&mut self, text: Movetext) -> Self::Output {
        let mut document = Document::new(text.game);
        let mut lines: HashMap<_, _> = text.lines.into_iter().collect();
        let mut seconds: HashMap<_, _> = text.seconds.into_iter().collect();
        for (fen, score, depth) in text.evals {
            let Ok(position) = Position::from_fen(&fen) else { continue };
            let moves = lines.remove(&fen).unwrap_or_default();
            let second = seconds.remove(&fen);
            document.set_eval(&fen, Eval { second, ..Eval::new(&position, score, depth, moves) });
        }
        Ok(document)
    }
}

fn read_shape(text: &str) -> Option<Shape> {
    let text = text.trim();
    let letter = text.chars().next()?;
    let (_, color) = COLORS.iter().find(|(key, _)| *key == letter)?;
    let is_square = |s: &&str| matches!(s.as_bytes(), [b'a'..=b'h', b'1'..=b'8']);
    let from = text.get(1..3).filter(is_square)?.to_owned();
    let to = match text.get(3..)? {
        "" => None,
        to => Some(Some(to).filter(is_square)?.to_owned()),
    };
    Some(Shape { color: (*color).to_owned(), from, to })
}

/// `0:09:58.3` as milliseconds.
pub(crate) fn read_clock(text: &str) -> Option<u32> {
    let seconds = text.trim().split(':').try_fold(0.0, |sum, part| {
        let part = part.parse::<f64>().ok().filter(|part| (0.0..1e5).contains(part))?;
        Some(sum * 60.0 + part)
    })?;
    Some((seconds * 1000.0).round() as u32)
}

/// The other way round.
pub fn show_clock(clock: u32) -> String {
    let seconds = clock / 1000;
    let text = format!("{}:{:02}:{:02}", seconds / 3600, seconds / 60 % 60, seconds % 60);
    match clock % 1000 {
        0 => text,
        rest => format!("{text}.{}", format!("{rest:03}").trim_end_matches('0')),
    }
}

/// `0.35`, `#-3`, both with an optional `,depth`.
fn read_eval(text: &str) -> Option<(Score, u32)> {
    let (score, depth) = text.trim().split_once(',').unwrap_or((text.trim(), "0"));
    let score = match score.strip_prefix('#') {
        Some(mate) => Score::Mate(mate.parse().ok()?),
        None => {
            let pawns: f64 = score.parse().ok()?;
            Score::Centipawns((pawns * 100.0).round() as i32)
        }
    };
    Some((score, depth.trim().parse().unwrap_or(0)))
}

enum Task {
    Move { id: NodeId, numbered: bool },
    After { id: NodeId, numbered: bool },
    Text(&'static str),
}

impl Document {
    pub fn to_pgn(&self) -> String {
        let game = self.game();
        let start = Position::default().fen();
        let root_fen = game.node(ROOT).map(|root| root.played.fen.as_str()).unwrap_or(&start);
        let result = game.header("Result").unwrap_or("*");

        let mut pgn = String::new();
        let mut tag = |name: &str, value: &str| {
            // A quote or line break would end the tag early.
            let value = value.replace(['\n', '\r'], " ").replace('\\', "\\\\").replace('"', "\\\"");
            let _ = writeln!(pgn, "[{name} \"{value}\"]");
        };
        for name in ["Event", "Site", "Date", "Round", "White", "Black", "Result"] {
            let unknown = if name == "Date" { "????.??.??" } else { "?" };
            tag(name, if name == "Result" { result } else { game.header(name).unwrap_or(unknown) });
        }
        const ROSTER: [&str; 7] = ["Event", "Site", "Date", "Round", "White", "Black", "Result"];
        for (name, value) in game.headers.iter().filter(|(n, _)| !ROSTER.contains(&n.as_str())) {
            tag(name, value);
        }
        if root_fen != start {
            tag("SetUp", "1");
            tag("FEN", root_fen);
        }

        pgn.push('\n');
        self.write_comment(&mut pgn, ROOT);
        self.write_moves(&mut pgn);
        pgn.push_str(result);
        pgn.push('\n');
        pgn
    }

    /// A list of tasks, not recursion, so deeply nested games cannot overflow the stack.
    fn write_moves(&self, pgn: &mut String) {
        let mut tasks = vec![Task::After { id: ROOT, numbered: true }];
        while let Some(task) = tasks.pop() {
            match task {
                Task::Text(text) => pgn.push_str(text),
                Task::Move { id, numbered } => self.write_move(pgn, id, numbered),
                Task::After { id, numbered } => {
                    let Ok(node) = self.game().node(id) else { continue };
                    let Some((&main, others)) = node.children.split_first() else { continue };
                    tasks.push(Task::After { id: main, numbered: !others.is_empty() });
                    for &other in others.iter().rev() {
                        tasks.push(Task::Text(") "));
                        tasks.push(Task::After { id: other, numbered: false });
                        tasks.push(Task::Move { id: other, numbered: true });
                        tasks.push(Task::Text("( "));
                    }
                    tasks.push(Task::Move { id: main, numbered });
                }
            }
        }
    }

    fn write_move(&self, pgn: &mut String, id: NodeId, numbered: bool) {
        let game = self.game();
        let Ok(node) = game.node(id) else { return };
        let before = node.parent.and_then(|parent| game.node(parent).ok());
        if let Some(before) = before {
            let mut fields = before.played.fen.split(' ');
            let is_white = fields.nth(1) == Some("w");
            let number = fields.nth(3).unwrap_or("1");
            if is_white {
                let _ = write!(pgn, "{number}. ");
            } else if numbered || !before.annotation.comment.is_empty() {
                let _ = write!(pgn, "{number}... ");
            }
        }
        let _ = write!(pgn, "{} ", node.played.san);
        for symbol in &node.annotation.symbols {
            let _ = write!(pgn, "${symbol} ");
        }
        self.write_comment(pgn, id);
    }

    fn write_comment(&self, pgn: &mut String, id: NodeId) {
        let Ok(node) = self.game().node(id) else { return };
        let mut parts = Vec::new();
        if let Some(Eval { score, depth, moves, second, .. }) = self.eval(&node.played.fen) {
            parts.push(format!("[%eval {},{depth}]", show_score(*score)));
            if let Some(second) = second {
                parts.push(format!("[%second {}]", show_score(*second)));
            }
            if !moves.is_empty() {
                parts.push(format!("[%line {}]", moves.join(",")));
            }
        }
        for (command, is_arrow) in [("csl", false), ("cal", true)] {
            let shapes = node.annotation.shapes.iter().filter(|s| s.to.is_some() == is_arrow);
            let shapes: Vec<_> = shapes.filter_map(write_shape).collect();
            if !shapes.is_empty() {
                parts.push(format!("[%{command} {}]", shapes.join(",")));
            }
        }
        if !node.name.is_empty() {
            parts.push(format!("[%name {}]", node.name.replace(['[', ']', '{', '}'], "")));
        }
        if let Some(clock) = node.clock {
            parts.push(format!("[%clk {}]", show_clock(clock)));
        }
        parts.push(node.other.trim().to_owned());
        // PGN comments end at the first `}`, and `[%` would be read as a command.
        let comment = node.annotation.comment.replace('{', "(").replace('}', ")");
        parts.push(comment.replace("[%", "[ %"));
        parts.retain(|part| !part.is_empty());
        if !parts.is_empty() {
            let _ = write!(pgn, "{{ {} }} ", parts.join(" "));
        }
    }
}

fn show_score(score: Score) -> String {
    match score {
        Score::Centipawns(value) => format!("{:.2}", f64::from(value) / 100.0),
        Score::Mate(value) => format!("#{value}"),
    }
}

fn write_shape(shape: &Shape) -> Option<String> {
    let (letter, _) = COLORS.iter().find(|(_, color)| *color == shape.color)?;
    Some(format!("{letter}{}{}", shape.from, shape.to.as_deref().unwrap_or("")))
}

#[cfg(test)]
mod tests {
    use super::*;

    const ANNOTATED: &str = r#"[Event "Club \"A\""]
[Site "?"]
[Date "2024.01.02"]
[Round "?"]
[White "Ann"]
[Black "Bob"]
[Result "1-0"]
[TimeControl "180"]

{ Start } 1. e4 $1 { [%eval 0.30,20] [%second -0.10] [%line e7e5,g1f3] [%csl Rd4] [%cal Ge2e4,Yd2d4] [%clk 0:02:59.95] [%emt 0:00:01] Best } 1... e5 ( 1... c5 { [%name Sicilian] } 2. Nf3 ( 2. c3 d5 ) 2... d6 ) ( 1... e6 ) 2. Nf3 1-0
"#;

    fn read(pgn: &str) -> Document {
        read_games(pgn, 1).unwrap().remove(0)
    }

    #[test]
    fn writing_a_game_and_reading_it_back_loses_nothing() {
        assert_eq!(read(ANNOTATED).to_pgn(), ANNOTATED);
    }

    #[test]
    fn reads_what_people_add() {
        let document = read(ANNOTATED);
        let e4 = document.game().node(1).unwrap();
        assert_eq!(e4.annotation.comment, "Best");
        assert_eq!(e4.annotation.symbols, [1]);
        assert_eq!(e4.annotation.shapes.len(), 3);
        let eval = document.eval(&e4.played.fen).unwrap();
        assert_eq!((eval.score, eval.depth), (Score::Centipawns(30), 20));
        assert_eq!(eval.san, ["e5", "Nf3"]);
    }

    #[test]
    fn keeps_a_custom_start() {
        let pgn = "[FEN \"4k3/8/8/8/8/8/4P3/4K3 b - - 0 5\"]\n\n5... Kd7 6. e4 *";
        let written = read(pgn).to_pgn();
        assert!(written.contains("[SetUp \"1\"]\n[FEN \"4k3/8/8/8/8/8/4P3/4K3 b - - 0 5\"]"));
        assert!(written.ends_with("5... Kd7 6. e4 *\n"));
    }

    #[test]
    fn comments_cannot_break_the_file() {
        let mut document = read("1. e4 *");
        let annotation =
            crate::Annotation { comment: "a } b { [%name x] \" ;".into(), ..Default::default() };
        document.edit(1, crate::Edit::Annotate { node: 1, annotation }).unwrap();
        let again = read(&document.to_pgn());
        assert_eq!(again.game().node(1).unwrap().annotation.comment, "a ) b ( [ %name x] \" ;");
    }

    #[test]
    fn says_what_is_wrong() {
        let error = |pgn| read_games(pgn, 1).unwrap_err();
        assert_eq!(error("1. e4 e4"), Error::IllegalMove("e4".into()));
        assert_eq!(error("hello there"), Error::NoGame);
        assert_eq!(error(""), Error::NoGame);
        assert_eq!(error("[Variant \"Atomic\"]\n\n1. e4 *"), Error::Variant("Atomic".into()));
    }

    #[test]
    fn reads_several_games() {
        let two = format!("{ANNOTATED}\n{ANNOTATED}");
        assert_eq!(read_games(&two, 10).unwrap().len(), 2);
        assert_eq!(read_games(&two, 1).unwrap().len(), 1);
    }

    #[test]
    fn survives_deep_nesting() {
        let pgn = format!("1. e4 {} *", "( 1. d4 ".repeat(5000) + &") ".repeat(5000));
        read(&pgn).to_pgn();
    }

    #[test]
    fn a_large_game_survives_a_round_trip() {
        let document = Document::new(crate::sample_game(2000));
        assert_eq!(document.game().nodes().count(), 2000);
        let pgn = document.to_pgn();
        assert_eq!(read(&pgn).to_pgn(), pgn);
    }
}
