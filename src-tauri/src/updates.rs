//! Asks GitHub whether there is a newer version. Installing it is up to the person.

use serde::Deserialize;
use tauri::AppHandle;
use tauri_plugin_opener::OpenerExt;

use crate::error::Error;

const LATEST: &str = "https://api.github.com/repos/beshralghalil/bishoplease/releases/latest";
const DOWNLOADS: &str = "https://github.com/beshralghalil/bishoplease/releases/latest";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
}

/// The number of the newest version, if this one is older.
#[tauri::command(async)]
pub fn newer_version(app: AppHandle) -> Result<Option<String>, Error> {
    let release: Release = net::json(LATEST)?;
    let latest = release.tag_name.trim_start_matches('v');
    let is_newer = is_newer(latest, &app.package_info().version.to_string());
    Ok(is_newer.then(|| latest.to_owned()))
}

#[tauri::command]
pub fn open_downloads(app: AppHandle) -> Result<(), Error> {
    Ok(app.opener().open_url(DOWNLOADS, None::<&str>)?)
}

fn is_newer(latest: &str, current: &str) -> bool {
    let read = |version: &str| -> Option<Vec<u32>> {
        version.split('.').map(|part| part.parse().ok()).collect()
    };
    matches!((read(latest), read(current)), (Some(latest), Some(current)) if latest > current)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(is_newer("0.10.0", "0.9.3"));
        assert!(is_newer("1.0.0", "0.10.0"));
        assert!(!is_newer("0.1.0", "0.1.0"));
        assert!(!is_newer("0.1.0", "0.2.0"));
    }

    #[test]
    fn ignores_what_is_no_version() {
        assert!(!is_newer("nightly", "0.1.0"));
        assert!(!is_newer("", "0.1.0"));
    }
}
