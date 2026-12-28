//! Needs a real engine: `STOCKFISH=/path/to/stockfish cargo test -- --ignored`

use std::{sync::mpsc, time::Duration};

use engine::{Bot, Engine, EngineConfig, Error, Limit, Score, Search, Strength, Update};
use link::{Code, Computer, Listener, Request};

const MATE_IN_ONE: &str = "6k1/5ppp/8/8/8/8/8/R6K w - - 0 1";
const START: &str = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1";

#[test]
#[ignore = "needs Stockfish"]
fn switches_position_and_finds_mate() {
    let config = EngineConfig {
        program: std::env::var_os("STOCKFISH").expect("set STOCKFISH").into(),
        options: vec![("MultiPV".into(), "2".into())],
        ..EngineConfig::default()
    };
    let (tx, rx) = mpsc::channel();
    let engine = Engine::start(&config, move |update| {
        let _ = tx.send(update);
    })
    .unwrap();

    assert!(engine.identity().name.contains("Stockfish"));
    engine.search(Search { fen: START.into(), limit: Limit::Never });
    engine.search(Search { fen: MATE_IN_ONE.into(), limit: Limit::Depth(4) });

    let mut score = None;
    loop {
        match rx.recv_timeout(Duration::from_secs(10)).unwrap() {
            Update::Analysis { fen, lines } if fen == MATE_IN_ONE => score = Some(lines[0].score),
            Update::BestMove { fen, best } => {
                assert_eq!((fen.as_str(), best.as_deref()), (MATE_IN_ONE, Some("a1a8")));
                break;
            }
            Update::Analysis { .. } => {}
            Update::Exited => panic!("engine exited"),
        }
    }
    assert_eq!(score, Some(Score::Mate(1)));
}

#[test]
#[ignore = "needs Stockfish"]
fn bots_of_every_strength_play_a_move() {
    let program = std::env::var_os("STOCKFISH").expect("set STOCKFISH");
    for strength in [Strength::Beginner(0), Strength::Elo(1320), Strength::Full] {
        let config = EngineConfig { program: program.clone().into(), ..EngineConfig::default() };
        let mut bot = Bot::start(config, strength).unwrap();
        assert!(bot.choose(START.into(), 50).unwrap().is_some(), "{strength:?}");
        let mated = "7k/6Q1/6K1/8/8/8/8/8 b - - 0 1";
        assert_eq!(bot.choose(mated.into(), 50).unwrap(), None);
    }
}

#[test]
#[ignore = "needs Stockfish"]
fn a_phone_borrows_the_engine() {
    let config = EngineConfig {
        program: std::env::var_os("STOCKFISH").expect("set STOCKFISH").into(),
        options: vec![("Hash".into(), "32".into()), ("MultiPV".into(), "3".into())],
        ..EngineConfig::default()
    };
    let available = Engine::start(&config, |_| {}).unwrap().identity().options.clone();
    let code = Code::random().unwrap();
    let port = 17_879;
    let _listener = Listener::start(code.clone(), port, move |mut line| {
        assert_eq!(line.request().unwrap(), Request::Engine);
        engine::lend(line, &config, &available).unwrap();
    })
    .unwrap();

    let computer = Computer { code, address: format!("127.0.0.1:{port}") };
    assert_eq!(engine::borrow(&computer).unwrap().0, [("Hash".into(), "32".into())]);
    let phone = EngineConfig { computer: Some(computer), ..EngineConfig::default() };
    let mut bot = Bot::start(phone, Strength::Full).unwrap();
    assert_eq!(bot.choose(MATE_IN_ONE.into(), 100).unwrap().as_deref(), Some("a1a8"));
}

#[test]
fn rejects_programs_that_are_not_engines() {
    let config = EngineConfig { program: "true".into(), ..EngineConfig::default() };
    assert!(matches!(Engine::start(&config, |_| {}), Err(Error::NotUci | Error::Io(_))));
}
