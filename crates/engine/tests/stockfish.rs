//! Needs a real engine: `STOCKFISH=/path/to/stockfish cargo test -- --ignored`

use std::{sync::mpsc, time::Duration};

use engine::{Engine, EngineConfig, Error, Score, Update};

const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R6K w - - 0 1";
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[test]
#[ignore = "needs Stockfish"]
fn switches_position_and_finds_mate() {
    let config = EngineConfig {
        program: std::env::var_os("STOCKFISH").expect("set STOCKFISH").into(),
        options: vec![("MultiPV".into(), "2".into())],
    };
    let (tx, rx) = mpsc::channel();
    let engine = Engine::start(&config, move |update| {
        let _ = tx.send(update);
    })
    .unwrap();

    engine.analyse(START.into());
    engine.analyse(MATE_IN_ONE.into());

    loop {
        let update = rx.recv_timeout(Duration::from_secs(10)).unwrap();
        let Update::Analysis { fen, lines } = update else { panic!("engine exited") };
        if fen == MATE_IN_ONE && lines[0].score == Score::Mate(1) {
            assert_eq!(lines[0].moves, ["a1a8"]);
            break;
        }
    }
}

#[test]
fn rejects_programs_that_are_not_engines() {
    let config = EngineConfig { program: "true".into(), options: vec![] };
    assert!(matches!(Engine::start(&config, |_| {}), Err(Error::NotUci | Error::Io(_))));
}
