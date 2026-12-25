use std::{
    fs::{self, File},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    time::Duration,
};

use serde::Serialize;
use sha2::{Digest, Sha256};

/// An engine this app can install. To add one, add an entry to `offers`.
#[derive(Debug, Clone, Serialize)]
pub struct Offer {
    pub id: &'static str,
    pub name: &'static str,
    pub about: &'static str,
    pub license: &'static str,
    pub website: &'static str,
    #[serde(skip)]
    build: Build,
}

/// One file to download. A changed file does not match the checksum and is refused.
#[derive(Debug, Clone, Copy)]
struct Build {
    url: &'static str,
    sha256: &'static str,
}

#[derive(Debug, thiserror::Error)]
pub enum InstallError {
    #[error("The download failed. Check your connection and try again. ({0})")]
    Download(#[from] Box<ureq::Error>),
    #[error("The download is damaged or was changed, so it was not installed. Try again.")]
    Checksum,
    #[error("The engine could not be saved: {0}.")]
    Io(#[from] io::Error),
    #[error("This engine is not available for your computer.")]
    Unavailable,
}

/// The engines with a build for this computer.
pub fn offers() -> Vec<Offer> {
    let offer = |id, name, about, license, website, build: Option<Build>| {
        build.map(|build| Offer { id, name, about, license, website, build })
    };
    [
        offer(
            "stockfish-19",
            "Stockfish 19",
            "The strongest engine. Best for analysis, and can play at your level.",
            "GPL-3.0",
            "https://stockfishchess.org",
            stockfish(),
        ),
        offer(
            "plentychess-8",
            "PlentyChess 8.0.0",
            "A strong second opinion with its own way of judging positions.",
            "GPL-3.0",
            "https://github.com/Yoshie2000/PlentyChess",
            plentychess(),
        ),
        offer(
            "reckless-0.9",
            "Reckless 0.9.0",
            "A strong engine written in Rust.",
            "AGPL-3.0",
            "https://github.com/codedeliveryservice/Reckless",
            reckless(),
        ),
    ]
    .into_iter()
    .flatten()
    .collect()
}

macro_rules! build {
    ($base:expr, $file:literal, $sha256:literal) => {
        Some(Build { url: concat!($base, $file), sha256: $sha256 })
    };
}

macro_rules! stockfish {
    ($file:literal, $sha256:literal) => {
        build!(
            "https://github.com/official-stockfish/Stockfish/releases/download/sf_19/stockfish-",
            $file,
            $sha256
        )
    };
}

macro_rules! plentychess {
    ($file:literal, $sha256:literal) => {
        build!(
            "https://github.com/Yoshie2000/PlentyChess/releases/download/b-v8.0.0/PlentyChess-8.0.0-",
            $file,
            $sha256
        )
    };
}

macro_rules! reckless {
    ($file:literal, $sha256:literal) => {
        build!(
            "https://github.com/codedeliveryservice/Reckless/releases/download/v0.9.0/reckless-",
            $file,
            $sha256
        )
    };
}

const OS: &str = std::env::consts::OS;
const ARCH: &str = std::env::consts::ARCH;

fn stockfish() -> Option<Build> {
    match (OS, ARCH) {
        ("linux", "x86_64") => stockfish!(
            "linux-x86-64-universal.tar.gz",
            "9defc0d4e55d49c65a6d042f3e571a39fcea499ade6dbe741b53b8c65e03611f"
        ),
        ("linux", "aarch64") => stockfish!(
            "linux-arm64-universal.tar.gz",
            "fe26cfd1d9db4c8af3d21e24d9ff34cacb31c1f940085a7583da11796f2bac01"
        ),
        ("macos", _) => stockfish!(
            "macos-universal.tar.gz",
            "a1f0e3bcc5a6927a11fe6fc8e54a779754645f3c2bae2cf13420fd1957adaa77"
        ),
        ("windows", "x86_64") => stockfish!(
            "windows-x86-64-universal.zip",
            "3c8bf1f9ea66a09350a40df4f632288285ac206d99f33ab5842c408fc30b48a7"
        ),
        ("windows", "aarch64") => stockfish!(
            "windows-arm64-universal.zip",
            "8372ad3f0d7276deb2c70f801f541ec7db463219fc6d9c7592864e542aa4f401"
        ),
        _ => None,
    }
}

fn plentychess() -> Option<Build> {
    match (OS, ARCH, has_avx2()) {
        ("linux", "x86_64", true) => plentychess!(
            "linux-avx2",
            "bd3e811ee696cb602d716c48601b3298dd1944624d71ed6f1e1db86c0f0980ee"
        ),
        ("linux", "x86_64", false) => plentychess!(
            "linux-generic",
            "60e552dfc6274f5bbf1ada171f721ec5e7c08019a031844c542d4e12c91f6f64"
        ),
        ("linux", "aarch64", _) => plentychess!(
            "linux-neon",
            "8d996c32ea3252c0cb46e336b7a1d9cd0ce5a8888ed6f91a027bda66e271e814"
        ),
        ("macos", "aarch64", _) => plentychess!(
            "macos-neon",
            "50c626206b8cff74c11c830bf583560abb96f9ea6b3f0a3c490f98dc46770b21"
        ),
        ("windows", "x86_64", true) => plentychess!(
            "windows-avx2.exe",
            "64a3b305da9c17eab8d628f699d41149e0013ffd6d4cc10cceb5808d98a292e2"
        ),
        ("windows", "x86_64", false) => plentychess!(
            "windows-generic.exe",
            "a29fb8be1edb4bc961290bda03d06acc38a4ed35c2cf9ab235c7c8db0da38ad6"
        ),
        _ => None,
    }
}

fn reckless() -> Option<Build> {
    match (OS, ARCH, has_avx2()) {
        ("linux", "x86_64", true) => reckless!(
            "linux-avx2",
            "09ba1634faaffec55d237a7efecfb27d5152f6f1400f24dd63af9bde00a054f6"
        ),
        ("linux", "x86_64", false) => reckless!(
            "linux-generic",
            "a165c726227593a0364e4d52d9a5a635f1b6e2481d559f043b4563957fda8685"
        ),
        ("macos", ..) => {
            reckless!("macos", "b50eeea3519e7da0e583a255d9d9f86096c513384818e7f01b983c14026a6a0b")
        }
        ("windows", "x86_64", true) => reckless!(
            "windows-avx2.exe",
            "b74ead5648cfa7a7a9f51d04566cf00f56dcf90dacd1252990906223bf1891b8"
        ),
        ("windows", "x86_64", false) => reckless!(
            "windows-generic.exe",
            "26f4eb1382fb1b3fff5fa599545ec38a9e6375bf48df3f3038b7cb5a7e685c34"
        ),
        _ => None,
    }
}

#[cfg(target_arch = "x86_64")]
fn has_avx2() -> bool {
    is_x86_feature_detected!("avx2")
}

#[cfg(not(target_arch = "x86_64"))]
fn has_avx2() -> bool {
    false
}

/// Downloads an engine into `folder` and returns the program. `on_progress` gets
/// the share that is done, from 0 to 1.
pub fn install(
    id: &str,
    folder: &Path,
    on_progress: impl FnMut(f64),
) -> Result<PathBuf, InstallError> {
    let offer = offers().into_iter().find(|offer| offer.id == id);
    let Offer { id, build, .. } = offer.ok_or(InstallError::Unavailable)?;
    fs::create_dir_all(folder)?;
    let download = folder.join(format!("{id}.download"));
    let unpacked = folder.join(format!("{id}.new"));
    let program = folder.join(format!("{id}{}", std::env::consts::EXE_SUFFIX));

    let result = fetch(build, &download, on_progress).and_then(|()| {
        unpack(build.url, &download, &unpacked)?;
        make_runnable(&unpacked)?;
        // Only now, so a failed install never breaks a working engine.
        Ok(fs::rename(&unpacked, &program)?)
    });
    let _ = fs::remove_file(&download);
    let _ = fs::remove_file(&unpacked);
    result.map(|()| program)
}

fn fetch(build: Build, target: &Path, on_progress: impl FnMut(f64)) -> Result<(), InstallError> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_connect(Some(Duration::from_secs(15)))
        .timeout_recv_response(Some(Duration::from_secs(30)))
        .user_agent("bishoplease")
        .build()
        .into();
    let response = agent.get(build.url).call().map_err(Box::new)?;
    let size = response.body().content_length().unwrap_or(0);
    let body = response.into_body().into_reader();
    save_checked(body, size, build.sha256, target, on_progress)
}

/// Saves a download while computing its checksum.
fn save_checked(
    mut body: impl Read,
    size: u64,
    sha256: &str,
    target: &Path,
    mut on_progress: impl FnMut(f64),
) -> Result<(), InstallError> {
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
        on_progress(done as f64 / size.max(done) as f64);
    }
    let found: String = hash.finalize().iter().map(|byte| format!("{byte:02x}")).collect();
    if found == sha256 { Ok(()) } else { Err(InstallError::Checksum) }
}

/// Archives also hold source code and licences. The program is by far the largest file.
fn unpack(url: &str, download: &Path, target: &Path) -> Result<(), InstallError> {
    if url.ends_with(".tar.gz") {
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(File::open(download)?));
        let mut largest = 0;
        for entry in archive.entries()? {
            let mut entry = entry?;
            if entry.header().entry_type().is_file() && entry.size() > largest {
                largest = entry.size();
                io::copy(&mut entry, &mut File::create(target)?)?;
            }
        }
        if largest == 0 {
            return Err(io::Error::other("the archive is empty").into());
        }
        return Ok(());
    }
    #[cfg(windows)]
    if url.ends_with(".zip") {
        let mut archive = zip::ZipArchive::new(File::open(download)?).map_err(io::Error::other)?;
        let mut largest = (0, 0);
        for index in 0..archive.len() {
            let size = archive.by_index(index).map_err(io::Error::other)?.size();
            largest = largest.max((size, index));
        }
        let mut entry = archive.by_index(largest.1).map_err(io::Error::other)?;
        io::copy(&mut entry, &mut File::create(target)?)?;
        return Ok(());
    }
    Ok(fs::rename(download, target)?)
}

#[cfg(unix)]
fn make_runnable(program: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    fs::set_permissions(program, fs::Permissions::from_mode(0o755))
}

#[cfg(not(unix))]
fn make_runnable(_program: &Path) -> io::Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_offer_is_complete() {
        let offers = offers();
        assert_eq!(offers.first().map(|offer| offer.id), Some("stockfish-19"));
        for Offer { build, .. } in offers {
            assert!(build.url.starts_with("https://github.com/"));
            assert_eq!(build.sha256.len(), 64);
        }
    }

    #[test]
    fn refuses_a_changed_download() {
        let folder = tempfile::tempdir().unwrap();
        let target = folder.path().join("file");
        let save = |sha256| save_checked(&b"abc"[..], 3, sha256, &target, |_| {});
        let right = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
        assert!(save(right).is_ok());
        assert!(matches!(save(&right.replace('b', "c")), Err(InstallError::Checksum)));
    }

    #[test]
    fn takes_the_program_out_of_the_archive() {
        let folder = tempfile::tempdir().unwrap();
        let (download, target) = (folder.path().join("a.tar.gz"), folder.path().join("engine"));
        let gzip =
            flate2::write::GzEncoder::new(File::create(&download).unwrap(), Default::default());
        let mut archive = tar::Builder::new(gzip);
        for (name, data) in [("sf/README", "short"), ("sf/sf", "the program"), ("sf/x", "x")] {
            let mut header = tar::Header::new_gnu();
            header.set_size(data.len() as u64);
            header.set_mode(0o644);
            archive.append_data(&mut header, name, data.as_bytes()).unwrap();
        }
        archive.into_inner().unwrap().finish().unwrap();

        unpack("https://example.com/a.tar.gz", &download, &target).unwrap();
        assert_eq!(fs::read_to_string(target).unwrap(), "the program");
    }
}
