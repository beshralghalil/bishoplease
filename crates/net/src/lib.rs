//! Downloads. Every request the app makes starts here, and none says who you are.

use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::Path,
    time::Duration,
};

use serde::de::DeserializeOwned;
use sha2::{Digest, Sha256};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("The download failed. Check your connection and try again. ({0})")]
    Download(Box<ureq::Error>),
    #[error("Nothing was found at this address.")]
    NotFound,
    #[error("The website does not show this to the app. It may be private.")]
    Refused,
    #[error("The website asks for a short break. Try again in a minute.")]
    TooMany,
    #[error("The download is damaged or was changed, so it was not used. Try again.")]
    Checksum,
    /// What a progress callback returns to end the work.
    #[error("Stopped.")]
    Stopped,
    #[error("The download could not be saved: {0}.")]
    Io(#[from] io::Error),
}

impl From<ureq::Error> for Error {
    fn from(error: ureq::Error) -> Self {
        match error {
            ureq::Error::StatusCode(404 | 410) => Self::NotFound,
            ureq::Error::StatusCode(401 | 403) => Self::Refused,
            ureq::Error::StatusCode(429) => Self::TooMany,
            error => Self::Download(Box::new(error)),
        }
    }
}

fn agent() -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        // Or a lost connection would wait for ever, and nobody could cancel it.
        .timeout_per_read(Some(Duration::from_secs(30)))
        .user_agent("bishoplease")
        .build()
        .into()
}

/// `accept` is a media type. Some sites pick the format by it.
fn get(url: &str, accept: &str) -> Result<ureq::Body, Error> {
    Ok(agent().get(url).header("Accept", accept).call()?.into_body())
}

pub fn text(url: &str, accept: &str) -> Result<String, Error> {
    Ok(get(url, accept)?.read_to_string()?)
}

pub fn json<T: DeserializeOwned>(url: &str) -> Result<T, Error> {
    Ok(get(url, "application/json")?.read_json()?)
}

/// For addresses that only answer when something is sent. Sends nothing.
pub fn post_json<T: DeserializeOwned>(url: &str) -> Result<T, Error> {
    let answer = agent().post(url).header("Accept", "application/json").send_empty()?;
    Ok(answer.into_body().read_json()?)
}

/// For answers too long to keep in memory.
pub fn stream(url: &str, accept: &str) -> Result<impl Read + 'static, Error> {
    Ok(get(url, accept)?.into_reader())
}

/// Saves a file and checks it, if there is a checksum. `on_progress` gets the share that is done,
/// from 0 to 1, and can stop it with an error.
pub fn download(
    url: &str,
    sha256: Option<&str>,
    target: &Path,
    on_progress: impl FnMut(f64) -> Result<(), Error>,
) -> Result<(), Error> {
    let body = get(url, "*/*")?;
    let size = body.content_length().unwrap_or(0);
    save_checked(body.into_reader(), size, sha256, target, on_progress)
}

/// Downloads a file that is there completely or not at all.
pub fn install(
    url: &str,
    sha256: &str,
    target: &Path,
    on_progress: impl FnMut(f64) -> Result<(), Error>,
) -> Result<(), Error> {
    if let Some(folder) = target.parent() {
        fs::create_dir_all(folder)?;
    }
    let new = target.with_added_extension("new");
    let done = download(url, Some(sha256), &new, on_progress);
    if done.is_err() {
        let _ = fs::remove_file(&new);
    }
    done?;
    Ok(fs::rename(new, target)?)
}

fn save_checked(
    mut body: impl Read,
    size: u64,
    sha256: Option<&str>,
    target: &Path,
    mut on_progress: impl FnMut(f64) -> Result<(), Error>,
) -> Result<(), Error> {
    let mut file = File::create(target)?;
    let mut hash = Sha256::new();
    let mut buffer = vec![0; 256 * 1024];
    let mut done = 0;
    loop {
        let read = body.read(&mut buffer)?;
        if read == 0 {
            break;
        }
        file.write_all(&buffer[..read])?;
        hash.update(&buffer[..read]);
        done += read as u64;
        on_progress(done as f64 / size.max(done) as f64)?;
    }
    let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if sha256.is_none_or(|sha256| found == sha256) { Ok(()) } else { Err(Error::Checksum) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn refuses_a_changed_download() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("file");
        let right = "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824";
        let mut last = 0.0;
        save_checked(&b"hello"[..], 5, Some(right), &target, |done| {
            last = done;
            Ok(())
        })
        .unwrap();
        assert_eq!(last, 1.0);
        let changed = save_checked(&b"hellO"[..], 5, Some(right), &target, |_| Ok(()));
        assert!(matches!(changed, Err(Error::Checksum)));
        let stopped = save_checked(&b"hello"[..], 5, Some(right), &target, |_| Err(Error::Stopped));
        assert!(matches!(stopped, Err(Error::Stopped)));
    }
}
