//! Daily training: repertoires, puzzles and mistakes from your games.

use std::{
    cmp::Reverse,
    time::{SystemTime, UNIX_EPOCH},
};

use chess::Game;
use games::{MissedWin, Patterns, Pending, Review, Scope};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Channel};
use training::{
    Answer, Best, Day, Departure, Exercise, Gap, Kind, Mistake, Mode, Plan, Repertoire, Reply,
    Session, Side, Totals, Training,
};

use crate::{
    collection, config::Configuration, error::Error, people::People, review, tasks::progress,
};

/// The PGN tag that makes a saved game a repertoire. Its value is the side.
const TAG: &str = "Repertoire";
/// Fewer games than this say little about what people play.
const ENOUGH_GAMES: u64 = 20;
const MISSED_WINS: usize = 12;

pub fn store(app: &AppHandle) -> Result<Training, Error> {
    let games = collection::games(app)?;
    let folder = app.path().app_data_dir()?;
    Ok(Training::new(folder, games.own_accounts()?, games.hidden_games()?))
}

/// Makes a game a repertoire.
pub fn mark(game: &mut Game, title: &str, side: Side) {
    game.set_header("Event", title);
    game.set_header(TAG, side.name());
}

pub fn empty(title: &str, side: Side) -> Game {
    let mut game = Game::default();
    mark(&mut game, title, side);
    game
}

/// A random game of a strong player to guess, if a database has one.
#[tauri::command(async)]
pub fn master_game(app: AppHandle) -> Result<Vec<Exercise>, Error> {
    let Some(stored) = collection::games(&app)?.master_game()? else { return Ok(Vec::new()) };
    let found = chess::read_games(&stored.pgn, 1)?;
    let game = found.first().ok_or(chess::Error::NoGame)?.game();
    let tag = |name| game.header(name).unwrap_or("?");
    let title = format!("{} vs {}, {}", tag("White"), tag("Black"), tag("Date").replace('.', "-"));
    let side = if tag("Result") == "1-0" { Side::White } else { Side::Black };
    Ok(vec![Exercise::master(game, title, side)?])
}

/// Files that cannot be read are left out.
pub fn repertoires(app: &AppHandle) -> Result<Vec<Repertoire>, Error> {
    let library = app.state::<Configuration>().library(app)?;
    let entries = library.list()?.into_iter().filter_map(|entry| {
        let side = Side::read(&entry.repertoire)?;
        let document = library.open(&entry.name).ok()?;
        Some(Repertoire { name: entry.name, side, document })
    });
    Ok(entries.collect())
}

fn repertoire(app: &AppHandle, name: &str) -> Result<Repertoire, Error> {
    let found = repertoires(app)?.into_iter().find(|repertoire| repertoire.name == name);
    found.ok_or(Error::NoRepertoire)
}

#[derive(Serialize)]
pub struct RepertoireEntry {
    name: String,
    side: Side,
    moves: usize,
}

#[tauri::command(async)]
pub fn training_totals(app: AppHandle) -> Result<Totals, Error> {
    Ok(store(&app)?.totals()?)
}

/// Answers on each of the last days, the oldest first. `day` is when today began.
#[tauri::command(async)]
pub fn training_progress(app: AppHandle, day: i64, days: usize) -> Result<Vec<Day>, Error> {
    Ok(store(&app)?.progress(day, days.min(366))?)
}

#[tauri::command(async)]
pub fn training_session(app: AppHandle, plan: Plan) -> Result<Session, Error> {
    Ok(store(&app)?.session(&plan, &repertoires(&app)?)?)
}

/// Failed puzzles or mistakes, before they are due.
#[tauri::command(async)]
pub fn practise(app: AppHandle, kind: Kind, count: usize) -> Result<Vec<Exercise>, Error> {
    Ok(store(&app)?.practise(kind, count)?)
}

#[tauri::command(async)]
pub fn theme_puzzles(
    app: AppHandle,
    themes: Vec<String>,
    rating: u16,
    count: usize,
) -> Result<Vec<Exercise>, Error> {
    Ok(store(&app)?.new_puzzles(&themes, rating, count)?)
}

/// Returns the number of puzzles.
#[tauri::command(async)]
pub fn install_puzzles(app: AppHandle, on_progress: Channel<f64>) -> Result<usize, Error> {
    Ok(store(&app)?.install_puzzles(progress(&app, "puzzles", on_progress))?)
}

#[tauri::command(async)]
pub fn record_answer(app: AppHandle, answer: Answer) -> Result<(), Error> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default();
    Ok(store(&app)?.answer(&answer, now.as_secs().cast_signed())?)
}

#[tauri::command(async)]
pub fn solved_endgames(app: AppHandle) -> Result<Vec<String>, Error> {
    Ok(store(&app)?.solved_endgames()?)
}

/// The best score in each kind of puzzle sprint.
#[tauri::command(async)]
pub fn sprint_bests(app: AppHandle) -> Result<Vec<Best>, Error> {
    Ok(store(&app)?.sprint_bests()?)
}

#[tauri::command(async)]
pub fn keep_sprint(app: AppHandle, mode: Mode, score: u32) -> Result<(), Error> {
    Ok(store(&app)?.keep_sprint(mode, score)?)
}

#[tauri::command(async)]
pub fn list_repertoires(app: AppHandle) -> Result<Vec<RepertoireEntry>, Error> {
    let entry = |Repertoire { name, side, document }| {
        let moves = document.game().nodes().count() - 1;
        RepertoireEntry { name, side, moves }
    };
    Ok(repertoires(&app)?.into_iter().map(entry).collect())
}

#[tauri::command(async)]
pub fn repertoire_lines(app: AppHandle, name: &str) -> Result<Vec<Exercise>, Error> {
    Ok(training::lines(&repertoire(&app, name)?)?)
}

/// Uses the model of people if it is installed, and your games and databases if not.
#[tauri::command(async)]
pub fn repertoire_gaps(
    app: AppHandle,
    people: State<'_, People>,
    name: &str,
    rating: u16,
) -> Result<Vec<Gap>, Error> {
    let repertoire = repertoire(&app, name)?;
    match people.model(&app) {
        Ok(model) => training::gaps(&repertoire, |position| {
            let guesses = model.guess(position, rating)?;
            Ok(guesses.into_iter().map(|g| Reply { san: g.san, share: g.share }).collect())
        }),
        Err(Error::Human(human::Error::Missing)) => {
            let games = collection::games(&app)?;
            training::gaps(&repertoire, |position| {
                let moves = games.explore(&position.fen(), Scope::All)?;
                let count = |next: &games::Next| next.white + next.draws + next.black;
                let total: u64 = moves.iter().map(count).sum();
                let is_enough = total >= ENOUGH_GAMES;
                let moves = moves
                    .into_iter()
                    .filter(|_| is_enough)
                    .map(|next| Reply { share: count(&next) as f32 / total as f32, san: next.san });
                Ok(moves.collect())
            })
        }
        Err(error) => Err(error),
    }
}

/// Where your games left your repertoires.
#[tauri::command(async)]
pub fn check_openings(app: AppHandle) -> Result<Vec<Departure>, Error> {
    let (games, repertoires) = (collection::games(&app)?, repertoires(&app)?);
    let mut found = Vec::new();
    for side in [Side::White, Side::Black] {
        if repertoires.iter().any(|repertoire| repertoire.side == side) {
            found.extend(training::departures(&repertoires, side, &games.own_games(side.name())?)?);
        }
    }
    found.sort_by_key(|departure| Reverse(departure.games));
    Ok(found)
}

#[tauri::command(async)]
pub fn next_review(
    app: AppHandle,
    among: Option<usize>,
    is_automatic: bool,
) -> Result<Option<Pending>, Error> {
    Ok(collection::games(&app)?.next_review(among, is_automatic)?)
}

/// Keeps what the engine found in a game, and the mistakes to practise.
#[tauri::command(async)]
pub fn keep_review(
    app: AppHandle,
    game: i64,
    source: i64,
    review: Review,
    mistakes: Vec<Mistake>,
) -> Result<(), Error> {
    if collection::games(&app)?.keep_review(game, &review)? {
        store(&app)?.add_mistakes(source, &mistakes)?;
    }
    Ok(())
}

#[tauri::command(async)]
pub fn mistake_patterns(app: AppHandle) -> Result<Patterns, Error> {
    Ok(collection::games(&app)?.patterns()?)
}

/// Without those you have won since.
#[tauri::command(async)]
pub fn missed_wins(app: AppHandle) -> Result<Vec<MissedWin>, Error> {
    let Some(cache) = review::cache(&app)? else { return Ok(Vec::new()) };
    let solved = store(&app)?.solved_endgames()?;
    Ok(collection::games(&app)?.missed_wins(&cache, &solved, MISSED_WINS)?)
}
