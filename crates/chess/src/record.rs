use std::{
    io::{self, Read},
    ops::ControlFlow,
};

use pgn_reader::{RawComment, RawTag, Reader, SanPlus, Skip, Visitor};

use crate::{Position, pgn::read_clock};

/// A game as a database keeps it: who played, the moves and the clock. No comments or side lines.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Record {
    pub tags: Vec<(String, String)>,
    /// Moves as people write them.
    pub moves: Vec<String>,
    /// `Position::key` before each move, and after the last one.
    pub keys: Vec<i64>,
    /// Milliseconds left after each move. Shorter than `moves` if the game does not say.
    pub clocks: Vec<u32>,
}

impl Record {
    pub fn tag(&self, name: &str) -> Option<&str> {
        let found = self.tags.iter().find(|(key, _)| key == name);
        found.map(|(_, value)| value.as_str()).filter(|value| !matches!(*value, "" | "?" | "-"))
    }
}

/// Reads any number of games without holding them all. Variants and broken games are skipped.
pub fn read_records(
    pgn: impl Read,
    mut each: impl FnMut(Record) -> ControlFlow<()>,
) -> io::Result<()> {
    let mut reader = Reader::new(pgn);
    for record in reader.read_games(&mut Recorder) {
        if let Some(record) = record?
            && each(record).is_break()
        {
            break;
        }
    }
    Ok(())
}

struct Recorder;

impl Visitor for Recorder {
    type Tags = Vec<(String, String)>;
    type Movetext = (Record, Position);
    type Output = Option<Record>;

    fn begin_tags(&mut self) -> ControlFlow<Self::Output, Self::Tags> {
        ControlFlow::Continue(Vec::new())
    }

    fn tag(
        &mut self,
        tags: &mut Self::Tags,
        name: &[u8],
        value: RawTag<'_>,
    ) -> ControlFlow<Self::Output> {
        let name = String::from_utf8_lossy(name).into_owned();
        tags.push((name, value.decode_utf8_lossy().into_owned()));
        ControlFlow::Continue(())
    }

    fn begin_movetext(&mut self, tags: Self::Tags) -> ControlFlow<Self::Output, Self::Movetext> {
        let record = Record { tags, ..Record::default() };
        let is_standard = record.tag("Variant").is_none_or(|variant| {
            ["standard", "chess", "from position"].contains(&variant.to_lowercase().as_str())
        });
        let start = record.tag("FEN").map_or(Ok(Position::default()), Position::from_fen);
        match start {
            Ok(position) if is_standard => ControlFlow::Continue((record, position)),
            _ => ControlFlow::Break(None),
        }
    }

    fn san(
        &mut self,
        (record, position): &mut Self::Movetext,
        san: SanPlus,
    ) -> ControlFlow<Self::Output> {
        record.keys.push(position.key());
        let Ok(legal) = san.san.to_move(&position.0) else { return ControlFlow::Break(None) };
        let san = SanPlus::from_move_and_play_unchecked(&mut position.0, legal);
        record.moves.push(san.to_string());
        ControlFlow::Continue(())
    }

    fn comment(
        &mut self,
        (record, _): &mut Self::Movetext,
        comment: RawComment<'_>,
    ) -> ControlFlow<Self::Output> {
        let text = String::from_utf8_lossy(comment.as_bytes());
        let clock = text.split_once("[%clk ").and_then(|(_, rest)| rest.split_once(']'));
        // After a move without a time, the rest would belong to the wrong moves.
        if let Some(clock) = clock.and_then(|(clock, _)| read_clock(clock))
            && record.clocks.len() + 1 == record.moves.len()
        {
            record.clocks.push(clock);
        }
        ControlFlow::Continue(())
    }

    fn begin_variation(&mut self, _: &mut Self::Movetext) -> ControlFlow<Self::Output, Skip> {
        ControlFlow::Continue(Skip(true))
    }

    fn end_game(&mut self, (mut record, position): Self::Movetext) -> Self::Output {
        record.keys.push(position.key());
        Some(record)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(pgn: &str) -> Vec<Record> {
        let mut records = Vec::new();
        read_records(pgn.as_bytes(), |record| {
            records.push(record);
            ControlFlow::Continue(())
        })
        .unwrap();
        records
    }

    #[test]
    fn keeps_only_the_moves_played() {
        let records = read("[White \"Ann\"]\n\n1. e4 {Best} e5 (1... c5 2. Nf3) 2. Nf3 1-0");
        assert_eq!(records[0].moves, ["e4", "e5", "Nf3"]);
        assert_eq!(records[0].tag("White"), Some("Ann"));
        assert_eq!(records[0].keys.len(), 4);
        assert_eq!(records[0].keys[0], Position::default().key());
    }

    #[test]
    fn reads_the_clock() {
        let records =
            read("1. e4 {[%clk 0:09:58.3]} e5 {Hm [%clk 1:00:00]} 2. Nf3 d6 {[%clk 0:01:00]}");
        assert_eq!(records[0].clocks, [598_300, 3_600_000]);
    }

    #[test]
    fn skips_variants_and_broken_games() {
        let good = "[White \"Good\"]\n\n1. d4 *\n\n";
        let pgn = format!("[Variant \"Atomic\"]\n\n1. e4 *\n\n{good}1. e4 e4 *\n\n{good}");
        assert_eq!(read(&pgn).len(), 2);
    }

    #[test]
    fn other_move_orders_have_the_same_key() {
        let records = read("1. d4 d5 2. c4 *\n\n1. c4 d5 2. d4 *");
        assert_eq!(records[0].keys.last(), records[1].keys.last());
        assert_ne!(records[0].keys[1], records[1].keys[1]);
    }
}
