//! The line between your phone and your computer: the same games and training on both, and the
//! engine of the computer for the phone.

use std::{
    path::PathBuf,
    sync::{Mutex, PoisonError},
};

use library::{Changes, Copies, Seen};
use link::{Code, Computer, Line, Listener, Request};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State};

use crate::{
    coach, collection,
    config::{self, Configuration},
    engines,
    error::Error,
    review,
    workspace::Workspace,
};

#[derive(Default)]
pub struct Phones {
    listener: Mutex<Option<Listener>>,
    /// Two rounds at once would work on the same files.
    round: Mutex<()>,
}

/// Everything but the saved games. Each side only adds what it does not know.
#[derive(Serialize, Deserialize)]
struct Knowledge {
    games: games::Shared,
    training: training::Shared,
    evals: String,
}

/// From the computer.
#[derive(Serialize, Deserialize)]
struct Offer {
    knowledge: Knowledge,
    folder: PathBuf,
    copies: Copies,
}

/// From the phone, which compared both sides.
#[derive(Serialize, Deserialize)]
struct Answer {
    knowledge: Knowledge,
    changes: Changes,
}

/// What a phone remembers of the last round.
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Last {
    /// Seconds since 1970.
    at: u64,
    /// Here and there. Other folders have other games.
    folders: (PathBuf, PathBuf),
    seen: Seen,
}

/// What a round changed on this device.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Round {
    /// Accounts that are new here. Their games have to be read.
    accounts: usize,
    /// The open game was changed on the other device.
    is_reloaded: bool,
}

#[derive(Serialize)]
pub struct Linked {
    /// To type on the phone. `None` while phones are not let in.
    code: Option<Code>,
    /// Of this computer.
    address: Option<String>,
    /// Whether this phone has a computer.
    computer: bool,
    /// When they were last the same, in seconds since 1970.
    synced: Option<u64>,
}

impl Knowledge {
    fn read(app: &AppHandle) -> Result<Self, Error> {
        let games = collection::games(app)?;
        let evals = review::cache(app)?.map(|cache| cache.share()).transpose()?;
        Ok(Self {
            games: games.share()?,
            training: coach::store(app)?.share(&games)?,
            evals: evals.unwrap_or_else(|| "[]".into()),
        })
    }

    /// Returns how many accounts are new.
    fn keep(&self, app: &AppHandle) -> Result<usize, Error> {
        let games = collection::games(app)?;
        let accounts = games.take(&self.games)?;
        coach::store(app)?.take(&games, &self.training)?;
        if let Some(cache) = review::cache(app)? {
            cache.take(&self.evals)?;
        }
        Ok(accounts)
    }
}

/// Lets phones in if the person allowed it.
pub fn listen(app: &AppHandle) -> Result<(), Error> {
    let phones = app.state::<Phones>();
    let mut listener = phones.listener.lock().unwrap_or_else(PoisonError::into_inner);
    // The old one goes first, because it holds the port.
    *listener = None;
    if let Some(code) = app.state::<Configuration>().get().secrets.phone_code {
        let app = app.clone();
        *listener = Some(Listener::start(code, link::PORT, move |line| {
            if let Err(error) = serve(&app, line) {
                eprintln!("a phone was cut off: {error}");
            }
        })?);
    }
    Ok(())
}

fn serve(app: &AppHandle, mut line: Line) -> Result<(), Error> {
    match line.request()? {
        Request::Engine => match engines::find(app, None) {
            Ok(entry) => Ok(engine::lend(line, &engines::launch(&entry), &entry.available)?),
            Err(error) => Ok(line.refuse(&error)?),
        },
        Request::Sync => {
            let result = serve_round(app, &mut line);
            if let Err(error) = &result {
                line.refuse(error)?;
            }
            result
        }
    }
}

fn serve_round(app: &AppHandle, line: &mut Line) -> Result<(), Error> {
    let phones = app.state::<Phones>();
    let _round = phones.round.lock().unwrap_or_else(PoisonError::into_inner);
    let workspace = app.state::<Workspace>();
    workspace.save(app)?;
    let library = app.state::<Configuration>().library(app)?;
    let offer = Offer {
        knowledge: Knowledge::read(app)?,
        folder: library.folder().to_owned(),
        copies: library.copies()?,
    };
    line.send(&Ok::<_, String>(&offer))?;
    let answer: Answer = line.receive()?;
    let (waiting, is_reloaded) = workspace.receive(app, &answer.changes, &offer.copies)?;
    let accounts = answer.knowledge.keep(app)?;
    line.send(&Ok::<_, String>(waiting))?;
    // Fails only when the window is gone.
    let _ = app.emit("synced", Round { accounts, is_reloaded });
    Ok(())
}

fn sync(app: &AppHandle, computer: &Computer) -> Result<Round, Error> {
    let phones = app.state::<Phones>();
    let _round = phones.round.lock().unwrap_or_else(PoisonError::into_inner);
    let workspace = app.state::<Workspace>();
    workspace.save(app)?;
    let library = app.state::<Configuration>().library(app)?;
    let mut line = computer.connect()?;
    let offer: Offer = line.ask(Request::Sync)?;

    let file = last_file(app)?;
    let last: Last = config::read(&file);
    let folders = (library.folder().to_owned(), offer.folder);
    let seen = if last.folders == folders { last.seen } else { Seen::new() };
    let (here, mut there) = (library.copies()?, offer.copies);
    let plan = library::plan(&here, &there, &seen);

    let knowledge = Knowledge::read(app)?;
    let accounts = offer.knowledge.keep(app)?;
    let (_, is_reloaded) = workspace.receive(app, &plan.here, &here)?;
    line.send(&Answer { knowledge, changes: plan.there.clone() })?;
    let waiting: Vec<String> = line.hear()?;

    for (name, copy) in plan.there {
        match copy {
            _ if waiting.contains(&name) => {}
            Some(copy) => drop(there.insert(name, Some(copy))),
            None => drop(there.remove(&name)),
        }
    }
    let seen = library::remember(&library.copies()?, &there, &seen);
    let at = std::time::UNIX_EPOCH.elapsed().unwrap_or_default().as_secs();
    config::write(&file, &Last { at, folders, seen })?;
    Ok(Round { accounts, is_reloaded })
}

fn last_file(app: &AppHandle) -> Result<PathBuf, Error> {
    Ok(app.path().app_data_dir()?.join("sync.json"))
}

#[tauri::command(async)]
pub fn linked(app: AppHandle, config: State<'_, Configuration>) -> Result<Linked, Error> {
    let config = config.get();
    let last: Last = config::read(&last_file(&app)?);
    Ok(Linked {
        address: link::own_address().map(|address| address.to_string()),
        code: config.secrets.phone_code,
        computer: config.secrets.computer.is_some(),
        synced: Some(last.at).filter(|at| *at > 0),
    })
}

/// A new code each time, so phones from before are out.
#[tauri::command(async)]
pub fn allow_phones(
    app: AppHandle,
    config: State<'_, Configuration>,
    is_on: bool,
) -> Result<(), Error> {
    let code = is_on.then(Code::random).transpose()?;
    config.update(&app, |config| {
        config.secrets.phone_code = code;
        Ok(())
    })?;
    let result = listen(&app);
    if result.is_err() {
        config.update(&app, |config| {
            config.secrets.phone_code = None;
            Ok(())
        })?;
    }
    result
}

/// Remembers the computer only if a first round with it worked.
#[tauri::command(async)]
pub fn connect_computer(
    app: AppHandle,
    config: State<'_, Configuration>,
    code: &str,
    address: String,
) -> Result<Round, Error> {
    let computer = Computer { code: Code::read(code)?, address };
    // It may be another computer, which must not lose games that the last one lost.
    config::write(&last_file(&app)?, &Last::default())?;
    let round = sync(&app, &computer)?;
    config.update(&app, |config| {
        if let Some(entry) = config.engines.iter_mut().find(|entry| entry.id == engines::COMPUTER) {
            entry.computer = Some(computer.clone());
        }
        config.secrets.computer = Some(computer);
        Ok(())
    })?;
    Ok(round)
}

#[tauri::command(async)]
pub fn forget_computer(app: AppHandle, config: State<'_, Configuration>) -> Result<(), Error> {
    if engines::find(&app, Some(engines::COMPUTER)).is_ok() {
        engines::remove_engine(
            app.clone(),
            app.state(),
            app.state(),
            app.state(),
            engines::COMPUTER,
        )?;
    }
    config.update(&app, |config| {
        config.secrets.computer = None;
        Ok(())
    })
}

/// Makes the saved games, the training and the accounts the same on both.
#[tauri::command(async)]
pub fn sync_computer(app: AppHandle, config: State<'_, Configuration>) -> Result<Round, Error> {
    let computer = config.get().secrets.computer.ok_or(Error::NoComputer)?;
    sync(&app, &computer)
}
