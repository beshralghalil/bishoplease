//! Reads a page of the Wikibooks opening book: its text, its links to other positions and its
//! main lines.

use chess::Position;
use serde::{Deserialize, Serialize};

use crate::{Line, play, play_on};

pub(crate) const ROOT: &str = "Chess Opening Theory";
/// Sections that are not about playing the opening.
const SKIPPED: [&str; 8] = [
    "references",
    "theory table",
    "see also",
    "external links",
    "statistics",
    "further reading",
    "bibliography",
    "sources",
];
/// Takes the place of a board while the text around it is read.
const BOARD: char = '\u{1}';

/// A piece of text.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Run {
    pub text: String,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub bold: bool,
    /// The moves from the start to the position it names.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<Vec<String>>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Block {
    Heading { text: String },
    Text { runs: Vec<Run> },
    Item { runs: Vec<Run> },
    Board { fen: String, runs: Vec<Run> },
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Page {
    pub name: String,
    pub blocks: Vec<Block>,
}

/// The moves a title stands for. `None` if it is not about a position.
pub(crate) fn moves(title: &str) -> Option<Vec<String>> {
    let steps: Vec<_> = title.strip_prefix(ROOT)?.strip_prefix('/')?.split('/').collect();
    let sans: Vec<_> = steps.iter().map(|step| san(step)).collect();
    let line = play(&sans);
    (line.len() == steps.len()).then(|| line.into_iter().map(|played| played.san).collect())
}

/// `Nf3` in `2. Nf3!?` or `2...Nf3`.
fn san(step: &str) -> &str {
    let step = step.trim().trim_start_matches(|c: char| c.is_ascii_digit());
    step.trim_start_matches(['.', '…', ' ']).trim_end_matches(['!', '?'])
}

/// `title` is where links start from, and `at` the position of the page.
pub(crate) fn read(title: &str, text: &str, at: &Position) -> (Page, Vec<Line>) {
    let text = without(text, "<!--", "-->");
    let text = without_refs(&text);
    let mut page = Page::default();
    let mut lines = Vec::new();
    let mut boards = Vec::new();
    let mut plain = String::new();
    let mut rest = text.as_str();
    while let Some(start) = rest.find("{{") {
        plain.push_str(&rest[..start]);
        let end = closing(&rest[start..]);
        let parts =
            fields(rest[start..start + end].trim_start_matches("{{").trim_end_matches("}}"));
        let kind = parts[0].1.replace('_', " ").to_lowercase();
        let field =
            |name: &str| parts.iter().find(|(key, _)| key == name).map(|(_, value)| value.trim());
        match kind.trim() {
            "chess opening theory/position"
            | "chess opening  theory/position"
            | "chess position" => {
                let name = field("name").or(parts
                    .get(1)
                    .filter(|(key, _)| key.is_empty())
                    .map(|(_, value)| value.trim()));
                page.name = name.map(|name| show(&runs(name, title))).unwrap_or_default();
            }
            "chess/theory table" => lines.extend(table(&parts, at)),
            "chess/board" => {
                let caption = runs(field("caption").unwrap_or_default(), title);
                let moves = field("moves").map(|moves| play(&tokens(moves)));
                let fen = match (&moves, field("fen")) {
                    (Some(moves), _) => moves.last().map(|played| played.fen.clone()),
                    (None, fen) => fen.filter(|fen| is_board(fen)).map(str::to_owned),
                };
                if let (Some(moves), Some(name)) = (moves, caption.iter().find(|run| run.bold)) {
                    let moves = moves.into_iter().map(|played| played.san).collect();
                    lines.push(Line { name: name.text.trim_matches(['.', ' ']).to_owned(), moves });
                }
                if let Some(fen) = fen {
                    plain.push_str(&format!("\n{BOARD}{}\n", boards.len()));
                    boards.push(Block::Board { fen, runs: caption });
                }
            }
            _ => {}
        }
        rest = &rest[start + end..];
    }
    plain.push_str(rest);
    let plain = without(&plain, "<table", "</table>");
    let plain = without(&plain, "{|", "|}");
    page.blocks = blocks(&plain, title, &boards);
    (page, lines)
}

/// Named lines, which go on from the position of the page.
fn table(parts: &[(String, String)], at: &Position) -> Vec<Line> {
    let field =
        |name: String| parts.iter().find(|(key, _)| *key == name).map(|(_, value)| value.trim());
    let mut lines = Vec::new();
    for number in 1..=parts.len() {
        let Some(moves) = field(format!("line{number}")) else { continue };
        let name = field(format!("name{number}")).unwrap_or_default();
        let moves: Vec<_> =
            play_on(at, &tokens(moves)).into_iter().map(|played| played.san).collect();
        if !moves.is_empty() {
            lines.push(Line { name: show(&runs(name, "")), moves });
        }
    }
    lines
}

/// The moves in `3. Nc3 d5 4.e4`.
fn tokens(text: &str) -> Vec<&str> {
    text.split_whitespace().map(san).filter(|word| !word.is_empty()).collect()
}

fn is_board(fen: &str) -> bool {
    fen.split(' ').next().is_some_and(|rows| {
        rows.split('/').count() == 8 && rows.chars().all(|c| "12345678/pnbrqkPNBRQK".contains(c))
    })
}

/// The length of the template or link at the start, with the ones inside it.
fn closing(text: &str) -> usize {
    let bytes = text.as_bytes();
    let (open, close) = (bytes[0], if bytes[0] == b'{' { b'}' } else { b']' });
    let (mut depth, mut at) = (0, 0);
    while at + 1 < bytes.len() {
        match (bytes[at], bytes[at + 1]) {
            pair if pair == (open, open) => (depth, at) = (depth + 1, at + 2),
            pair if pair == (close, close) => {
                (depth, at) = (depth - 1, at + 2);
                if depth == 0 {
                    return at;
                }
            }
            _ => at += 1,
        }
    }
    text.len()
}

/// Splits a template at the bars that are not in something else. Unnamed ones have no key.
fn fields(text: &str) -> Vec<(String, String)> {
    let mut parts = vec![String::new()];
    let mut rest = text;
    while let Some(next) = rest.chars().next() {
        let length = match next {
            _ if rest.starts_with("{{") || rest.starts_with("[[") => closing(rest),
            '|' => {
                parts.push(String::new());
                rest = &rest[1..];
                continue;
            }
            next => next.len_utf8(),
        };
        if let Some(part) = parts.last_mut() {
            part.push_str(&rest[..length]);
        }
        rest = &rest[length..];
    }
    let pair = |part: String| match part.split_once('=') {
        Some((key, value)) if !key.contains(['[', '{', '<']) => {
            (key.trim().to_owned(), value.to_owned())
        }
        _ => (String::new(), part),
    };
    parts.into_iter().map(pair).collect()
}

/// Removes everything between two marks.
fn without(text: &str, start: &str, end: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find(start) {
        kept.push_str(&rest[..at]);
        rest = rest[at..].find(end).map_or("", |length| &rest[at + length + end.len()..]);
    }
    kept + rest
}

fn without_refs(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(at) = rest.find("<ref") {
        kept.push_str(&rest[..at]);
        rest = &rest[at..];
        let tag = rest.find('>').map_or(rest.len(), |end| end + 1);
        let is_empty = rest[..tag].ends_with("/>") || rest.starts_with("<references");
        let length = if is_empty { tag } else { rest.find("</ref>").map_or(tag, |end| end + 6) };
        rest = &rest[length..];
    }
    kept + rest
}

fn blocks(text: &str, title: &str, boards: &[Block]) -> Vec<Block> {
    let mut found = Vec::new();
    let mut paragraph = String::new();
    let mut skipped = None;
    let mut is_first = true;
    for line in text.lines().map(str::trim).chain([""]) {
        let level = line.chars().take_while(|c| *c == '=').count();
        let board = line.strip_prefix(BOARD).and_then(|at| boards.get(at.parse::<usize>().ok()?));
        let item = line.strip_prefix(['*', '#', ':', ';']);
        if (line.is_empty() || level > 0 || board.is_some() || item.is_some())
            && !paragraph.is_empty()
        {
            let runs = runs(&std::mem::take(&mut paragraph), title);
            push(&mut found, runs, |runs| Block::Text { runs });
        }
        if level > 0 {
            let text = show(&runs(line.trim_matches('='), title));
            let is_over = skipped.is_none_or(|skipped| level <= skipped);
            if is_over {
                let is_skipped = SKIPPED.iter().any(|name| text.to_lowercase().starts_with(name));
                skipped = is_skipped.then_some(level);
                // The first one only repeats the name of the page.
                if !is_skipped && !is_first {
                    found.push(Block::Heading { text });
                }
            }
            is_first = false;
        } else if skipped.is_some() {
            continue;
        } else if let Some(board) = board {
            found.push(board.clone());
        } else if let Some(item) = item {
            let runs = runs(item.trim_start_matches(['*', '#', ':', ';']), title);
            push(&mut found, runs, |runs| Block::Item { runs });
        } else if !line.starts_with("__") {
            paragraph.push_str(line);
            paragraph.push(' ');
        }
    }
    // A heading with nothing under it.
    let is_heading = |block: Option<&Block>| matches!(block, None | Some(Block::Heading { .. }));
    let empty: Vec<_> = (0..found.len())
        .map(|at| is_heading(found.get(at)) && is_heading(found.get(at + 1)))
        .collect();
    let mut empty = empty.into_iter();
    found.retain(|_| !empty.next().unwrap_or_default());
    found
}

fn push(blocks: &mut Vec<Block>, runs: Vec<Run>, block: impl Fn(Vec<Run>) -> Block) {
    if show(&runs).chars().any(char::is_alphanumeric) {
        blocks.push(block(runs));
    }
}

fn show(runs: &[Run]) -> String {
    runs.iter().map(|run| run.text.as_str()).collect::<String>().trim().to_owned()
}

/// Reads bold text and links, and drops all other marks.
fn runs(text: &str, title: &str) -> Vec<Run> {
    let mut found: Vec<Run> = Vec::new();
    let (mut bold, mut rest) = (false, text);
    let mut add = |text: &str, bold: bool, to: Option<Vec<String>>| {
        let text = text.replace("'''", "").replace("''", "");
        match found.last_mut() {
            Some(last) if last.bold == bold && last.to == to => last.text.push_str(&text),
            _ if text.is_empty() => {}
            _ => found.push(Run { text, bold, to }),
        }
    };
    while let Some(next) = rest.chars().next() {
        let length;
        if rest.starts_with("'''") {
            (bold, length) = (!bold, 3);
        } else if rest.starts_with("''") {
            length = 2;
        } else if rest.starts_with("[[") {
            length = closing(rest);
            let inside = rest[2..length].trim_end_matches("]]");
            let (target, label) = inside.split_once('|').unwrap_or((inside, inside));
            let is_picture = ["file:", "image:", "category:"]
                .iter()
                .any(|kind| target.trim().to_lowercase().starts_with(kind));
            if !is_picture {
                add(label, bold || label.contains("'''"), link(target, title));
            }
        } else if rest.starts_with("[http") {
            length = rest.find(']').map_or(rest.len(), |end| end + 1);
            add(
                rest[..length].trim_end_matches(']').split_once(' ').map_or("", |(_, label)| label),
                bold,
                None,
            );
        } else if let Some((sign, size)) = entity(rest) {
            length = size;
            add(sign, bold, None);
        } else if next == '<'
            && rest[1..].starts_with(|c: char| c.is_ascii_alphabetic() || c == '/')
        {
            length = rest.find('>').map_or(rest.len(), |end| end + 1);
            if rest.starts_with("<br") {
                add(" ", bold, None);
            }
        } else {
            length = rest[next.len_utf8()..]
                .find(['\'', '[', '&', '<'])
                .map_or(rest.len(), |end| end + next.len_utf8());
            add(&rest[..length], bold, None);
        }
        rest = &rest[length..];
    }
    found
}

fn entity(text: &str) -> Option<(&'static str, usize)> {
    const SIGNS: [(&str, &str); 10] = [
        ("&nbsp;", " "),
        ("&ndash;", "–"),
        ("&mdash;", "—"),
        ("&amp;", "&"),
        ("&lt;", "<"),
        ("&gt;", ">"),
        ("&quot;", "\""),
        ("&frac12;", "½"),
        ("&hellip;", "…"),
        ("&thinsp;", " "),
    ];
    SIGNS.iter().find(|(name, _)| text.starts_with(name)).map(|(name, sign)| (*sign, name.len()))
}

/// Where a link to another position leads. `None` for all other links.
fn link(target: &str, title: &str) -> Option<Vec<String>> {
    let target = target.split('#').next()?.trim().trim_end_matches('/').replace('_', " ");
    if target.starts_with(ROOT) {
        return moves(&target);
    }
    if !target.starts_with(['/', '.']) {
        return None;
    }
    let mut steps: Vec<_> = title.split('/').collect();
    for step in target.trim_start_matches('/').split('/') {
        match step {
            ".." => drop(steps.pop()),
            step => steps.push(step),
        }
    }
    moves(&steps.join("/"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const TITLE: &str = "Chess Opening Theory/1. d4/1...d5/2. Bf4";

    fn page(text: &str) -> (Page, Vec<Line>) {
        let line = play(&moves(TITLE).unwrap());
        read(TITLE, text, &Position::from_fen(&line.last().unwrap().fen).unwrap())
    }

    fn sans(line: &str) -> Vec<String> {
        line.split(' ').map(str::to_owned).collect()
    }

    #[test]
    fn a_title_is_a_line() {
        assert_eq!(moves(TITLE), Some(sans("d4 d5 Bf4")));
        assert_eq!(moves("Chess Opening Theory/1. e4/1...e5/2. Ke3"), None);
        assert_eq!(moves("Chess Opening Theory/ECO volume A"), None);
    }

    #[test]
    fn reads_text_links_and_sections() {
        let (page, _) = page(
            "{{Chess Opening Theory/Position\n|name=Accelerated London\n|parent=[[../|Closed]]}}\n\
             == 2. Bf4 · London ==\nWhite is ''solid''.<ref name=\"a\">A {{cite}} book</ref>\nBlack\
             \u{20}plays [[/2...c5|'''2...c5''']] or [[../2. Nc3|Nc3]].\n\n=== Empty ===\n\
             === Ideas ===\n* Take &amp; run [[File:a.jpg|thumb|A [[b]]]]\n==References==\n* No\n",
        );
        assert_eq!(page.name, "Accelerated London");
        let run = |text: &str| Run { text: text.into(), ..Run::default() };
        assert_eq!(
            page.blocks,
            [
                Block::Text {
                    runs: vec![
                        run("White is solid. Black plays "),
                        Run { text: "2...c5".into(), bold: true, to: Some(sans("d4 d5 Bf4 c5")) },
                        run(" or "),
                        Run { text: "Nc3".into(), bold: false, to: Some(sans("d4 d5 Nc3")) },
                        run(". "),
                    ]
                },
                Block::Heading { text: "Ideas".into() },
                Block::Item { runs: vec![run(" Take & run ")] },
            ]
        );
    }

    #[test]
    fn reads_main_lines_up_to_a_bad_move() {
        let (_, lines) = page(
            "{{Chess/theory table\n|name1=[[/2...c5|Countergambit]]\n|line1=2. ... c5 3. e3!? Ke4\n\
             |eval1={{Chess/not|=}}\n|line2=2...Zz\n}}\n\
             {{Chess/board|moves=1. d4 d5 2.Bf4 Nf6|caption=The '''...Nf6''' way}}",
        );
        let line = |name: &str, moves| Line { name: name.into(), moves: sans(moves) };
        assert_eq!(lines, [line("Countergambit", "c5 e3"), line("Nf6", "d4 d5 Bf4 Nf6")]);
    }

    #[test]
    fn survives_broken_marks() {
        for text in ["{{", "[[", "<ref", "'''", "{{a|b=[[c}}", "== ", "&", "<", "é{{é|é", "[http"]
        {
            page(text);
        }
    }
}
