//! What the app remembers between runs, as JSON files.

use std::{
    collections::BTreeMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use engine::{EngineOption, Limit};
use library::Library;
use link::{Code, Computer};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tauri::{AppHandle, Manager, State};

use crate::{engines::COMPUTER, error::Error};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Config {
    pub engines: Vec<EngineEntry>,
    pub active_engine: Option<String>,
    /// Analyses next to the active one.
    pub second_engine: Option<String>,
    pub games_folder: Option<PathBuf>,
    pub last_game: Option<String>,
    /// The first start is over.
    pub welcomed: bool,
    /// Where phones connect, if not at the usual port.
    pub phone_port: Option<u16>,
    /// In a file of its own with the data, because people share their configuration.
    #[serde(skip)]
    pub secrets: Secrets,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Secrets {
    /// Phones that know it may connect. `None` lets nobody in.
    pub phone_code: Option<Code>,
    /// On a phone: the computer to sync with.
    pub computer: Option<Computer>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EngineEntry {
    pub id: String,
    pub name: String,
    pub program: PathBuf,
    /// Empty for engines on this computer.
    #[serde(default)]
    pub args: Vec<String>,
    /// Lends its engine. Then there is no program here. Comes from the secrets.
    #[serde(skip)]
    pub computer: Option<Computer>,
    /// What the engine offers, as it said when it was added.
    pub available: Vec<EngineOption>,
    /// Only what the person changed. Everything else stays automatic.
    pub options: BTreeMap<String, String>,
    pub limit: Limit,
}

struct Files {
    config: PathBuf,
    secrets: PathBuf,
}

impl Files {
    fn of(app: &AppHandle) -> Result<Self, Error> {
        let paths = app.path();
        Ok(Self {
            config: paths.app_config_dir()?.join("config.json"),
            secrets: paths.app_data_dir()?.join("secrets.json"),
        })
    }
}

fn load(files: &Files) -> Config {
    let mut config: Config = read(&files.config);
    config.secrets = read(&files.secrets);
    for engine in config.engines.iter_mut().filter(|engine| engine.id == COMPUTER) {
        engine.computer = config.secrets.computer.clone();
    }
    config
}

#[derive(Default)]
pub struct Configuration(Mutex<Config>);

impl Configuration {
    pub fn load(&self, app: &AppHandle) -> Result<(), Error> {
        let config = load(&Files::of(app)?);
        *self.0.lock().unwrap_or_else(PoisonError::into_inner) = config;
        Ok(())
    }

    pub fn get(&self) -> Config {
        self.0.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// Keeps the change only if it could be saved.
    pub fn update<T>(
        &self,
        app: &AppHandle,
        change: impl FnOnce(&mut Config) -> Result<T, Error>,
    ) -> Result<T, Error> {
        let mut config = self.0.lock().unwrap_or_else(PoisonError::into_inner);
        let mut new = config.clone();
        let result = change(&mut new)?;
        let files = Files::of(app)?;
        if new.secrets != config.secrets {
            write(&files.secrets, &new.secrets)?;
        }
        write(&files.config, &new)?;
        *config = new;
        Ok(result)
    }

    pub fn library(&self, app: &AppHandle) -> Result<Library, Error> {
        let folder = match self.get().games_folder {
            Some(folder) => folder,
            None => app.path().document_dir().or(app.path().app_data_dir())?.join("Bishop, Please"),
        };
        Ok(Library::new(folder))
    }
}

/// The interface owns these settings. Rust only stores them.
#[tauri::command]
pub fn load_settings(app: AppHandle) -> Result<serde_json::Value, Error> {
    Ok(read(&app.path().app_config_dir()?.join("settings.json")))
}

#[tauri::command]
pub fn save_settings(app: AppHandle, settings: serde_json::Value) -> Result<(), Error> {
    write(&app.path().app_config_dir()?.join("settings.json"), &settings)
}

#[tauri::command]
pub fn games_folder(app: AppHandle, config: State<'_, Configuration>) -> Result<PathBuf, Error> {
    Ok(config.library(&app)?.folder().to_owned())
}

/// A missing file means defaults. A damaged one is kept aside, not overwritten.
pub fn read<T: Default + DeserializeOwned>(path: &Path) -> T {
    let Ok(text) = fs::read(path) else { return T::default() };
    serde_json::from_slice(&text).unwrap_or_else(|error| {
        eprintln!("{} is damaged: {error}", path.display());
        let _ = fs::rename(path, path.with_extension("damaged.json"));
        T::default()
    })
}

/// Other people on this computer cannot read the file.
pub fn write(path: &Path, value: &impl Serialize) -> Result<(), Error> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new.json");
    let mut options = fs::OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    options.open(&new)?.write_all(&serde_json::to_vec_pretty(value)?)?;
    Ok(fs::rename(new, path)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_damaged_file_aside() {
        let folder =
            std::env::temp_dir().join(format!("bishoplease-config-{}", std::process::id()));
        let path = folder.join("config.json");
        let config = Config { last_game: Some("Game".into()), ..Config::default() };
        write(&path, &config).unwrap();
        assert_eq!(read::<Config>(&path).last_game.as_deref(), Some("Game"));

        fs::write(&path, "{ broken").unwrap();
        assert!(read::<Config>(&path).last_game.is_none());
        assert_eq!(fs::read_to_string(folder.join("config.damaged.json")).unwrap(), "{ broken");
        fs::remove_dir_all(folder).unwrap();
    }

    #[test]
    fn keeps_secrets_out_of_the_configuration() {
        let folder =
            std::env::temp_dir().join(format!("bishoplease-secrets-{}", std::process::id()));
        let files =
            Files { config: folder.join("config.json"), secrets: folder.join("secrets.json") };
        let computer = Computer { code: Code::random().unwrap(), address: "10.0.0.7".into() };
        let engine = EngineEntry {
            id: COMPUTER.into(),
            name: "Stockfish".into(),
            program: PathBuf::new(),
            args: Vec::new(),
            computer: Some(computer.clone()),
            available: Vec::new(),
            options: BTreeMap::new(),
            limit: Limit::default(),
        };
        let secrets = Secrets { computer: Some(computer.clone()), ..Secrets::default() };
        let config = Config { engines: vec![engine], secrets, ..Config::default() };
        write(&files.config, &config).unwrap();
        write(&files.secrets, &config.secrets).unwrap();

        assert!(!fs::read_to_string(&files.config).unwrap().contains("10.0.0.7"));
        let loaded = load(&files);
        assert_eq!(loaded.engines[0].computer, Some(computer));
        assert_eq!(loaded.secrets, config.secrets);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = fs::metadata(&files.secrets).unwrap().permissions().mode();
            assert_eq!(mode & 0o777, 0o600);
        }
        fs::remove_dir_all(folder).unwrap();
    }
}
