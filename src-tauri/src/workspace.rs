//! The open game. Rust owns it; the interface sends edits and shows the result.

use std::{
    io::Write,
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use chess::{Document, Edit, Eval, Game, GameView, NodeId, Position, PositionView, ROOT};
use games::{Itself, Scope};
use library::{Changes, Copies, Entry, Library, fingerprint};
use serde::Serialize;
use tauri::{AppHandle, Manager, State, ipc::Response};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};
use training::Side;

use crate::{coach, collection, config::Configuration, error::Error, review};

/// Games to put into one map. More would only be a wall.
const MERGED: usize = 100;

#[derive(Default)]
struct Open {
    document: Document,
    /// The saved game it belongs to. `None` until the first change.
    name: Option<String>,
    /// The game in the database it is a copy of.
    origin: Option<i64>,
    unsaved: bool,
    /// Benchmarks must not leave files behind.
    never_save: bool,
    /// An endgame drill. Only saved when you ask for it.
    is_drill: bool,
}

#[derive(Default)]
pub struct Workspace(Mutex<Open>);

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct View<'a> {
    name: Option<&'a str>,
    /// The move to show.
    show: NodeId,
    game: GameView<'a>,
    /// The change was made but not saved.
    save_error: Option<String>,
}

#[derive(Serialize)]
pub struct NodeState {
    #[serde(flatten)]
    position: PositionView,
    ending: Option<&'static str>,
}

impl Workspace {
    fn open(&self) -> MutexGuard<'_, Open> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn record(&self, fen: &str, eval: Eval) {
        let mut open = self.open();
        open.document.set_eval(fen, eval);
        open.unsaved = true;
    }

    pub fn save(&self, app: &AppHandle) -> Result<(), Error> {
        self.open().save(app)
    }

    /// Changes saved games as the other device wishes. Returns those that changed here in the
    /// meantime and have to wait, and whether the open game is another one now.
    pub fn receive(
        &self,
        app: &AppHandle,
        changes: &Changes,
        before: &Copies,
    ) -> Result<(Vec<String>, bool), Error> {
        let library = app.state::<Configuration>().library(app)?;
        let (mut waiting, mut is_reloaded) = (Vec::new(), false);
        let mut open = self.open();
        for (name, after) in changes {
            let old = before.get(name).and_then(Option::as_ref);
            let is_open = open.name.as_ref() == Some(name);
            // Deleting the open game would only last until its next change.
            let is_free = !is_open
                || after.is_some()
                    && old.is_some_and(|old| {
                        fingerprint(&old.text) == fingerprint(&open.document.to_pgn())
                    });
            if !is_free || !library.change(name, old, after.as_ref())? {
                waiting.push(name.clone());
            } else if is_open {
                let document = library.open(name)?;
                *open = Open { document, name: Some(name.clone()), ..Open::default() };
                is_reloaded = true;
            }
        }
        Ok((waiting, is_reloaded))
    }
}

impl Open {
    /// Evaluations alone do not create a file.
    fn save(&mut self, app: &AppHandle) -> Result<(), Error> {
        if let (true, Some(name)) = (self.unsaved && !self.never_save, &self.name) {
            app.state::<Configuration>().library(app)?.save(name, &self.document)?;
            self.unsaved = false;
        }
        Ok(())
    }

    /// Saves the old game, then shows another one.
    fn replace(&mut self, app: &AppHandle, new: Self) -> Result<Response, Error> {
        self.save(app)?;
        *self = new;
        let name = self.name.clone();
        app.state::<Configuration>().update(app, |config| {
            config.last_game = name;
            Ok(())
        })?;
        self.view(ROOT, None)
    }

    fn changed(&mut self, app: &AppHandle, show: NodeId) -> Result<Response, Error> {
        self.unsaved = true;
        let saved = if self.name.is_none() && !self.never_save && !self.is_drill {
            self.create(app)
        } else {
            self.save(app)
        };
        self.view(show, saved.err().map(|error| error.to_string()))
    }

    fn create(&mut self, app: &AppHandle) -> Result<(), Error> {
        let config = app.state::<Configuration>();
        let title = library::title(self.document.game());
        let name = config.library(app)?.create(&title, &self.document)?;
        if let Some(origin) = self.origin {
            collection::games(app)?.set_saved(origin, &name)?;
        }
        self.name = Some(name.clone());
        self.unsaved = false;
        config.update(app, |config| {
            config.last_game = Some(name);
            Ok(())
        })
    }

    fn view(&self, show: NodeId, save_error: Option<String>) -> Result<Response, Error> {
        let (name, game) = (self.name.as_deref(), self.document.view());
        Ok(Response::new(serde_json::to_string(&View { name, show, game, save_error })?))
    }
}

/// The game that was open last time, or an empty one.
#[tauri::command(async)]
pub fn resume_game(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    if open.name.is_none() {
        let library = config.library(&app)?;
        // It may have been moved or deleted since.
        let last = config.get().last_game;
        if let Some((name, document)) =
            last.and_then(|name| library.open(&name).ok().map(|game| (name, game)))
        {
            *open = Open { document, name: Some(name), ..Open::default() };
        }
    }
    open.view(ROOT, None)
}

/// Starts from any position, with moves already played. Nothing is saved until you change it.
#[tauri::command(async)]
pub fn new_game(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    fen: Option<&str>,
    line: Option<Vec<String>>,
    is_drill: bool,
) -> Result<Response, Error> {
    let start = fen.map(Position::from_fen).transpose()?.unwrap_or_default();
    let mut game = Game::new(&start);
    let mut last = ROOT;
    for played in start.line(&line.unwrap_or_default()) {
        last = game.add(last, played)?;
    }
    let mut open = workspace.open();
    open.replace(&app, Open { document: Document::new(game), is_drill, ..Open::default() })?;
    open.view(last, None)
}

#[tauri::command(async)]
pub fn open_game(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
    name: String,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    // Saved first, in case it is the one being opened.
    open.save(&app)?;
    let document = config.library(&app)?.open(&name)?;
    open.replace(&app, Open { document, name: Some(name), ..Open::default() })
}

/// Opens a game from the database, or your copy of it if there is one.
#[tauri::command(async)]
pub fn open_collected(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
    id: i64,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    open.save(&app)?;
    let new = find_collected(&app, &config.library(&app)?, id)?;
    open.replace(&app, new)
}

/// Shows where games split, in one map. Nothing is saved until you change it.
#[tauri::command(async)]
pub fn merge_collected(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    ids: Vec<i64>,
) -> Result<Response, Error> {
    let collected = collection::games(&app)?;
    let mut games = Vec::with_capacity(ids.len());
    for id in ids.into_iter().take(MERGED) {
        let found = chess::read_games(&collected.game(id)?.pgn, 1)?;
        games.extend(found.first().map(|document| document.game().clone()));
    }
    let document = Document::new(chess::merge(&games)?);
    workspace.open().replace(&app, Open { document, ..Open::default() })
}

fn find_collected(app: &AppHandle, library: &Library, id: i64) -> Result<Open, Error> {
    let stored = collection::games(app)?.game(id)?;
    let game = chess::read_games(&stored.pgn, 1)?.into_iter().next();
    let game = game.ok_or(chess::Error::NoGame)?;
    let copy = stored.saved.and_then(|name| Some((library.open(&name).ok()?, name)));
    let (mut document, name) = match copy {
        Some((mut document, name)) => {
            // The copy may be older than what is known about the game now.
            document.add_missing_headers(game.game());
            (document, Some(name))
        }
        None => (game, None),
    };
    // Reviewed before, so the report is ready.
    let fens: Vec<_> = document.game().nodes().map(|node| node.played.fen.clone()).collect();
    let positions =
        fens.iter().map(|fen| Position::from_fen(fen)).collect::<Result<Vec<_>, _>>()?;
    for (fen, eval) in fens.iter().zip(review::known(app, &positions)?) {
        if let Some(eval) = eval {
            document.set_eval(fen, eval);
        }
    }
    Ok(Open { document, name, origin: Some(id), ..Open::default() })
}

/// Saves the open game now, even if nothing but its evaluations changed. A game from the database
/// needs no copy for that, because the cache has them.
#[tauri::command(async)]
pub fn keep_game(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    at: NodeId,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    if open.name.is_none() && open.origin.is_some() {
        return open.view(at, None);
    }
    open.is_drill = false;
    open.changed(&app, at)
}

#[tauri::command(async)]
pub fn edit_game(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    at: NodeId,
    edits: Vec<Edit>,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    let show = open.document.edit_all(at, edits)?;
    open.changed(&app, show)
}

#[tauri::command(async)]
pub fn undo_edit(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    at: NodeId,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    let show = open.document.undo(at);
    open.changed(&app, show)
}

#[tauri::command(async)]
pub fn redo_edit(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    at: NodeId,
) -> Result<Response, Error> {
    let mut open = workspace.open();
    let show = open.document.redo(at);
    open.changed(&app, show)
}

#[tauri::command]
pub fn view_node(workspace: State<'_, Workspace>, node: NodeId) -> Result<NodeState, Error> {
    let open = workspace.open();
    let game = open.document.game();
    let position = Position::from_fen(&game.node(node)?.played.fen)?;
    Ok(NodeState { position: position.view(), ending: game.ending(node)? })
}

/// Where the open game leaves the games of others.
#[derive(Serialize)]
pub struct NewMove {
    node: NodeId,
    /// The games that got as far as the move before.
    games: u64,
}

#[tauri::command(async)]
pub fn first_new_move(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    scope: Scope,
) -> Result<Option<NewMove>, Error> {
    // Counting can take a while, so the game is not held meanwhile.
    let (game, name, origin) = {
        let open = workspace.open();
        (open.document.game().clone(), open.name.clone(), open.origin)
    };
    let line: Vec<_> = game.main_line().collect();
    let positions = line.iter().map(|node| Position::from_fen(&node.played.fen));
    let player = |side| game.header(side).unwrap_or_default();
    let itself = Itself {
        id: origin,
        saved: name.as_deref(),
        white: player("White"),
        black: player("Black"),
    };
    let positions = positions.collect::<Result<Vec<_>, _>>()?;
    let found = collection::games(&app)?.novelty(&positions, scope, itself)?;
    Ok(found.and_then(|found| {
        // The line begins with the start, so the move after `known` others is one further.
        let node = line.get(found.known + 1)?.id;
        Some(NewMove { node, games: found.games })
    }))
}

/// Any position, also when it is not in the open game.
#[tauri::command]
pub fn look_at(fen: &str) -> Result<NodeState, Error> {
    let position = Position::from_fen(fen)?;
    Ok(NodeState { position: position.view(), ending: position.ending() })
}

/// Starts a repertoire, empty or from the moves you play most.
#[tauri::command(async)]
pub fn new_repertoire(
    app: AppHandle,
    workspace: State<'_, Workspace>,
    side: Side,
    from_games: bool,
) -> Result<Response, Error> {
    let title = if side == Side::White { "White repertoire" } else { "Black repertoire" };
    let mut game = coach::empty(title, side);
    if from_games {
        let games = collection::games(&app)?.own_games(side.name())?;
        game = training::from_habits(side, &games)?;
        coach::mark(&mut game, title, side);
    }
    let mut open = workspace.open();
    open.replace(&app, Open { document: Document::new(game), ..Open::default() })?;
    open.changed(&app, ROOT)
}

/// Adds lines to the repertoire with this title, or starts one. Returns its name.
pub fn add_lines(
    app: &AppHandle,
    title: &str,
    side: Side,
    lines: &[Vec<String>],
) -> Result<String, Error> {
    let workspace = app.state::<Workspace>();
    let mut open = workspace.open();
    // It may be the one that is open.
    open.save(app)?;
    let is_same = |repertoire: &training::Repertoire| {
        repertoire.side == side && repertoire.document.game().header("Event") == Some(title)
    };
    let known = coach::repertoires(app)?.into_iter().find(is_same);
    let is_open = known.as_ref().is_some_and(|known| open.name.as_ref() == Some(&known.name));
    let mut new = Document::new(coach::empty(title, side));
    let (name, mut old) = known.map(|known| (known.name, known.document)).unzip();
    let document = if is_open { &mut open.document } else { old.as_mut().unwrap_or(&mut new) };
    for line in lines {
        let moves = book::play(line).into_iter().map(|played| played.uci).collect();
        document.edit(ROOT, Edit::Play { node: ROOT, moves })?;
    }
    let library = app.state::<Configuration>().library(app)?;
    let Some(name) = name else { return Ok(library.create(title, document)?) };
    library.save(&name, document)?;
    Ok(name)
}

#[tauri::command(async)]
pub fn list_games(app: AppHandle, config: State<'_, Configuration>) -> Result<Vec<Entry>, Error> {
    Ok(config.library(&app)?.list()?)
}

/// Returns the name it got, which has a number if another game had it.
#[tauri::command(async)]
pub fn rename_game(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
    name: String,
    title: String,
) -> Result<String, Error> {
    let mut open = workspace.open();
    let new = config.library(&app)?.rename(&name, &title)?;
    renamed(&app, &config, &mut open, &name, new)
}

/// Returns the new name of the game. An empty folder means outside any folder.
#[tauri::command(async)]
pub fn move_game(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
    name: String,
    folder: &str,
) -> Result<String, Error> {
    let mut open = workspace.open();
    let new = config.library(&app)?.move_to(&name, folder)?;
    renamed(&app, &config, &mut open, &name, new)
}

/// Tells everything that knows a game by its name.
fn renamed(
    app: &AppHandle,
    config: &Configuration,
    open: &mut Open,
    old: &str,
    new: String,
) -> Result<String, Error> {
    collection::games(app)?.rename_saved(old, &new)?;
    if open.name.as_deref() == Some(old) {
        open.name = Some(new.clone());
        let last = Some(new.clone());
        config.update(app, |config| {
            config.last_game = last;
            Ok(())
        })?;
    }
    Ok(new)
}

#[tauri::command(async)]
pub fn list_folders(
    app: AppHandle,
    config: State<'_, Configuration>,
) -> Result<Vec<String>, Error> {
    Ok(config.library(&app)?.folders()?)
}

#[tauri::command(async)]
pub fn add_folder(
    app: AppHandle,
    config: State<'_, Configuration>,
    title: &str,
) -> Result<String, Error> {
    Ok(config.library(&app)?.add_folder(title)?)
}

#[tauri::command(async)]
pub fn delete_folder(
    app: AppHandle,
    config: State<'_, Configuration>,
    name: &str,
) -> Result<(), Error> {
    Ok(config.library(&app)?.delete_folder(name)?)
}

#[tauri::command(async)]
pub fn delete_game(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
    name: String,
) -> Result<(), Error> {
    let mut open = workspace.open();
    config.library(&app)?.delete(&name)?;
    if open.name.as_ref() == Some(&name) {
        *open = Open::default();
    }
    Ok(())
}

/// Reads a link, a FEN or PGN and saves copies. Returns their names.
#[tauri::command(async)]
pub fn import_text(
    app: AppHandle,
    config: State<'_, Configuration>,
    text: &str,
) -> Result<Vec<String>, Error> {
    let library = config.library(&app)?;
    let games = library::read_text(text)?;
    let save = |game: &Document| library.create(&library::title(game.game()), game);
    Ok(games.iter().map(save).collect::<Result<_, _>>()?)
}

/// Lets the person pick a PGN file. The file itself is never changed.
#[tauri::command(async)]
pub fn import_file(app: AppHandle, config: State<'_, Configuration>) -> Result<Vec<String>, Error> {
    let picked = app.dialog().file().add_filter("Chess games", &["pgn"]).blocking_pick_file();
    let Some(picked) = picked else { return Ok(Vec::new()) };
    let bytes = app.fs().read(picked)?;
    import_text(app.clone(), config, &String::from_utf8_lossy(&bytes))
}

#[tauri::command(async)]
pub fn copy_pgn(app: AppHandle, workspace: State<'_, Workspace>) -> Result<(), Error> {
    let pgn = workspace.open().document.to_pgn();
    Ok(app.clipboard().write_text(pgn)?)
}

#[tauri::command(async)]
pub fn copy_text(app: AppHandle, text: String) -> Result<(), Error> {
    Ok(app.clipboard().write_text(text)?)
}

/// Returns whether a file was saved. The interface draws the picture.
#[tauri::command(async)]
pub fn save_picture(app: AppHandle, name: &str, bytes: Vec<u8>) -> Result<bool, Error> {
    save_as(&app, name, "Pictures", &bytes)
}

fn save_as(app: &AppHandle, name: &str, kind: &str, bytes: &[u8]) -> Result<bool, Error> {
    let ending = name.rsplit('.').next().unwrap_or_default();
    // Names of players can hold characters that files cannot.
    let name = name.replace(['/', '\\', ':', '*', '?', '"', '<', '>', '|'], "-");
    let dialog = app.dialog().file().add_filter(kind, &[ending]).set_file_name(&name);
    let Some(target) = dialog.blocking_save_file() else { return Ok(false) };
    // On phones the target is not a path.
    let options = OpenOptions::new().write(true).create(true).truncate(true).clone();
    app.fs().open(target, options)?.write_all(bytes)?;
    Ok(true)
}

/// Returns whether a file was saved.
#[tauri::command(async)]
pub fn export_pgn(app: AppHandle, workspace: State<'_, Workspace>) -> Result<bool, Error> {
    let (name, pgn) = {
        let open = workspace.open();
        (open.name.clone().unwrap_or("Game".into()), open.document.to_pgn())
    };
    save_as(&app, &format!("{name}.pgn"), "Chess games", pgn.as_bytes())
}

/// Lets the person pick where games are saved. Returns the folder in use.
#[tauri::command(async)]
pub fn choose_games_folder(
    app: AppHandle,
    config: State<'_, Configuration>,
    workspace: State<'_, Workspace>,
) -> Result<PathBuf, Error> {
    if let Some(folder) = pick_folder(&app)? {
        let mut open = workspace.open();
        open.save(&app)?;
        config.update(&app, |config| {
            config.games_folder = Some(folder);
            Ok(())
        })?;
        // The open game continues as a copy in the new folder.
        if open.name.is_some() {
            open.create(&app)?;
        }
    }
    Ok(config.library(&app)?.folder().to_owned())
}

#[cfg(desktop)]
fn pick_folder(app: &AppHandle) -> Result<Option<PathBuf>, Error> {
    let picked = app.dialog().file().blocking_pick_folder();
    picked.map(|folder| folder.into_path().map_err(|_| Error::File)).transpose()
}

#[cfg(mobile)]
fn pick_folder(_app: &AppHandle) -> Result<Option<PathBuf>, Error> {
    Ok(None)
}

/// A large made-up game for benchmarks.
#[tauri::command(async)]
pub fn open_sample(workspace: State<'_, Workspace>, size: usize) -> Result<Response, Error> {
    let game: Game = chess::sample_game(size);
    let mut open = workspace.open();
    *open = Open { document: Document::new(game), never_save: true, ..Open::default() };
    open.view(ROOT, None)
}
