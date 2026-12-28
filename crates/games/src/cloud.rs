//! Engines on the internet. They know positions that were analysed there before. Only the
//! position is sent.

use chess::{Eval, Position, Score};
use serde::Deserialize;

use crate::{Error, endgame::encode};

const LICHESS: &str = "https://lichess.org/api/cloud-eval";
/// `learn=0`, or the site would keep the positions you look at.
const CHESSDB: &str = "https://www.chessdb.cn/cdb.php?action=queryall&json=1&learn=0";
/// What ChessDB calls a mate on the board. One less for each half move until then.
const CHESSDB_MATE: i32 = 30_000;
/// Below this it is no mate, but a win known from an endgame table.
const CHESSDB_LAST_MATE: i32 = 29_000;
const LINES: usize = 3;

#[derive(Debug, Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Cloud {
    Lichess,
    ChessDb,
}

#[derive(Deserialize)]
struct Known {
    depth: u32,
    pvs: Vec<Line>,
}

/// From White's side, like everywhere in the app.
#[derive(Deserialize)]
struct Line {
    moves: String,
    cp: Option<i32>,
    mate: Option<i32>,
}

/// No moves if it does not know the position.
#[derive(Deserialize)]
struct Book {
    #[serde(default)]
    moves: Vec<BookMove>,
}

#[derive(Deserialize)]
struct BookMove {
    uci: String,
    /// From the side to move, or `??`.
    score: serde_json::Value,
}

/// The best lines, the best first. Empty if nobody analysed this position there.
/// ChessDB does not say how deep it looked, so its depth is 0.
pub fn cloud(source: Cloud, fen: &str) -> Result<Vec<Eval>, Error> {
    let position = Position::from_fen(fen)?;
    let fen = encode(fen)?;
    let found = match source {
        Cloud::Lichess => net::json(&format!("{LICHESS}?fen={fen}&multiPv={LINES}"))
            .map(|known| read(&position, known)),
        Cloud::ChessDb => {
            net::json(&format!("{CHESSDB}&board={fen}")).map(|book| read_book(&position, book))
        }
    };
    match found {
        Err(net::Error::NotFound) => Ok(vec![]),
        found => Ok(found?),
    }
}

fn read(position: &Position, Known { depth, pvs }: Known) -> Vec<Eval> {
    let read = |Line { moves, cp, mate }: Line| {
        let score = mate.map(Score::Mate).or(cp.map(Score::Centipawns))?;
        let moves: Vec<_> = moves.split(' ').map(str::to_owned).collect();
        // Lichess writes castling as the king taking the rook.
        let moves = position.line(&moves).into_iter().map(|played| played.uci).collect();
        Some(Eval::new(position, score, depth, moves))
    };
    pvs.into_iter().filter_map(read).collect()
}

fn read_book(position: &Position, Book { moves }: Book) -> Vec<Eval> {
    let side = if position.is_white_to_move() { 1 } else { -1 };
    let read = |BookMove { uci, score }: BookMove| {
        let score = i32::try_from(score.as_i64()?).ok()?;
        let size = score.abs();
        let score = if (CHESSDB_LAST_MATE..CHESSDB_MATE).contains(&size) {
            Score::Mate(side * score.signum() * (CHESSDB_MATE - size + 1) / 2)
        } else {
            Score::Centipawns(side * score)
        };
        Some(Eval::new(position, score, 0, vec![uci]))
    };
    moves.into_iter().filter_map(read).filter(|line| !line.san.is_empty()).take(LINES).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_scores_and_castling() {
        let fen = "r1bqkb1r/pppp1ppp/2n2n2/4p3/2B1P3/5N2/PPPP1PPP/RNBQK2R w KQkq - 4 4";
        let json = r#"{"depth":60,"knodes":1,"pvs":[
            {"moves":"e1h1 f6e4","cp":12},{"moves":"d2d3","mate":-3},{"moves":"d2d4"}]}"#;
        let lines = read(&Position::from_fen(fen).unwrap(), serde_json::from_str(json).unwrap());
        assert_eq!(lines.len(), 2);
        assert_eq!((lines[0].score, lines[0].depth), (Score::Centipawns(12), 60));
        assert_eq!((lines[0].moves[0].as_str(), lines[0].san[0].as_str()), ("e1g1", "O-O"));
        assert_eq!(lines[1].score, Score::Mate(-3));
    }

    fn scores(fen: &str, json: &str) -> Vec<Score> {
        let lines =
            read_book(&Position::from_fen(fen).unwrap(), serde_json::from_str(json).unwrap());
        lines.into_iter().map(|line| line.score).collect()
    }

    #[test]
    fn turns_chessdb_scores_to_the_side_of_white() {
        let fen = "rnbqkbnr/pppp1ppp/8/4p3/6P1/5P2/PPPPP2P/RNBQKBNR b KQkq - 0 2";
        let json = r#"{"status":"ok","moves":[{"uci":"d8h4","score":29999},
            {"uci":"d7d5","score":120},{"uci":"g8h6","score":24999},{"uci":"a7a6","score":"??"}]}"#;
        let expected = [Score::Mate(-1), Score::Centipawns(-120), Score::Centipawns(-24_999)];
        assert_eq!(scores(fen, json), expected);
    }

    #[test]
    fn counts_moves_until_a_lost_mate() {
        let json = r#"{"moves":[{"uci":"e2e4","score":-29998},{"uci":"e2e9","score":1}]}"#;
        assert_eq!(scores(&Position::default().fen(), json), [Score::Mate(-1)]);
    }

    #[test]
    fn has_no_lines_for_positions_chessdb_does_not_know() {
        assert!(scores(&Position::default().fen(), r#"{"status":"unknown"}"#).is_empty());
    }

    #[test]
    #[ignore = "needs the internet"]
    fn asks_the_sites() {
        // Black is a queen down, so a score for the side to move would have the other sign.
        let odd = "4k3/8/8/8/1n6/8/PPPPPPPP/RNBQKBNR w KQ - 0 1";
        for source in [Cloud::Lichess, Cloud::ChessDb] {
            assert_eq!(cloud(source, &Position::default().fen()).unwrap().len(), LINES);
            assert!(cloud(source, odd).unwrap().is_empty());
        }
    }
}
