//! Positions that Lichess already analysed. Only the position is sent.

use chess::{Eval, Position, Score};
use serde::Deserialize;

use crate::{Error, endgame::encode};

const CLOUD: &str = "https://lichess.org/api/cloud-eval";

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

/// The best lines, the best first. Empty if nobody analysed this position there.
pub fn cloud(fen: &str) -> Result<Vec<Eval>, Error> {
    let position = Position::from_fen(fen)?;
    match net::json(&format!("{CLOUD}?fen={}&multiPv=3", encode(fen)?)) {
        Ok(known) => Ok(read(&position, known)),
        Err(net::Error::NotFound) => Ok(vec![]),
        Err(error) => Err(error.into()),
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

    #[test]
    #[ignore = "needs the internet"]
    fn asks_lichess() {
        // Black is a queen down, so a score for the side to move would have the other sign.
        assert!(cloud(&Position::default().fen()).unwrap()[0].depth > 30);
        let odd = "4k3/8/8/8/1n6/8/PPPPPPPP/RNBQKBNR w KQ - 0 1";
        assert!(cloud(odd).unwrap().is_empty());
    }
}
