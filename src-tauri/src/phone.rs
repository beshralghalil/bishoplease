//! The line between your phone and your computer: the same games and training on both, and the
//! engine of the computer for the phone.

use std::{
    path::PathBuf,
    sync::{Mutex, MutexGuard, PoisonError},
};

use library::{Changes, Copies, Seen};
use link::{Code, Computer, Line, Listener, Request, Sign};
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
    /// The sign is there if the network lets it.
    listener: Mutex<Option<(Listener, Option<Sign>)>>,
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
#[serde(rename_all = "camelCase")]
pub struct Linked {
    /// To type on the phone. `None` before the first start.
    code: Option<Code>,
    /// Of this computer, with the port. The likely one is first.
    addresses: Vec<String>,
    port: u16,
    /// Whether phones can connect now.
    is_listening: bool,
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

impl Phones {
    fn listener(&self) -> MutexGuard<'_, Option<(Listener, Option<Sign>)>> {
        self.listener.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

fn serve(app: &AppHandle, mut line: Line) -> Result<(), Error> {
    match line.request()? {
        Request::Engine => match engines::find(app, None) {
            Ok(entry) => Ok(engine::lend(line, &engines::launch(&entry), &entry.available)?),
            Err(error) => Ok(line.refuse(&error)?),
        },
        // Games have a port and a code of their own.
        Request::Game => Ok(line.refuse(&Error::NoGame)?),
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
pub fn linked(
    app: AppHandle,
    config: State<'_, Configuration>,
    phones: State<'_, Phones>,
) -> Result<Linked, Error> {
    let port = port(&config);
    let config = config.get();
    let last: Last = config::read(&last_file(&app)?);
    Ok(Linked {
        addresses: link::own_addresses().iter().map(|ip| format!("{ip}:{port}")).collect(),
        port,
        is_listening: phones.listener().is_some(),
        code: config.secrets.phone_code,
        computer: config.secrets.computer.is_some(),
        synced: Some(last.at).filter(|at| *at > 0),
    })
}

/// Lets phones in until `stop_phones` or the end of the app. The code stays the same, so nobody has
/// to connect again.
#[tauri::command(async)]
pub fn start_phones(app: AppHandle, config: State<'_, Configuration>) -> Result<(), Error> {
    let code = match config.get().secrets.phone_code {
        Some(code) => code,
        None => {
            let code = Code::random()?;
            config.update(&app, |config| {
                config.secrets.phone_code = Some(code.clone());
                Ok(())
            })?;
            code
        }
    };
    let phones = app.state::<Phones>();
    let mut listener = phones.listener();
    // The old one goes first, because it holds the port.
    *listener = None;
    let served = app.clone();
    let port = port(&config);
    let phones = Listener::start(code, port, move |line| {
        if let Err(error) = serve(&served, line) {
            eprintln!("a phone was cut off: {error}");
        }
    })?;
    // Without it, the QR code and the address still work.
    let sign =
        Sign::for_computer(port).inspect_err(|error| eprintln!("no phone sees this: {error}"));
    *listener = Some((phones, sign.ok()));
    Ok(())
}

#[tauri::command(async)]
pub fn stop_phones(phones: State<'_, Phones>) {
    *phones.listener() = None;
}

#[tauri::command(async)]
pub fn set_phone_port(
    app: AppHandle,
    config: State<'_, Configuration>,
    port: u16,
) -> Result<(), Error> {
    if port < 1024 {
        return Err(Error::Port);
    }
    config.update(&app, |config| {
        config.phone_port = Some(port).filter(|port| *port != link::PORT);
        Ok(())
    })?;
    let is_on = app.state::<Phones>().listener().take().is_some();
    if is_on { start_phones(app.clone(), config) } else { Ok(()) }
}

/// The next start has a new code, so phones from before are out.
#[tauri::command(async)]
pub fn forget_phones(app: AppHandle, config: State<'_, Configuration>) -> Result<(), Error> {
    *app.state::<Phones>().listener() = None;
    config.update(&app, |config| {
        config.secrets.phone_code = None;
        Ok(())
    })
}

fn port(config: &Configuration) -> u16 {
    config.get().phone_port.unwrap_or(link::PORT)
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
