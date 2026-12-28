//! What the app remembers between runs, as JSON files.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    sync::{Mutex, PoisonError},
};

use engine::{EngineOption, Limit};
use library::Library;
use link::{Code, Computer};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use tauri::{AppHandle, Manager, State};

use crate::error::Error;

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
    /// Lends its engine. Then there is no program here.
    #[serde(default)]
    pub computer: Option<Computer>,
    /// What the engine offers, as it said when it was added.
    pub available: Vec<EngineOption>,
    /// Only what the person changed. Everything else stays automatic.
    pub options: BTreeMap<String, String>,
    pub limit: Limit,
}

#[derive(Default)]
pub struct Configuration(Mutex<Config>);

impl Configuration {
    pub fn load(&self, app: &AppHandle) -> Result<(), Error> {
        let config = read(&app.path().app_config_dir()?.join("config.json"));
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
        write(&app.path().app_config_dir()?.join("config.json"), &new)?;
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

pub fn write(path: &Path, value: &impl Serialize) -> Result<(), Error> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = path.with_extension("new.json");
    fs::write(&new, serde_json::to_vec_pretty(value)?)?;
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
}
