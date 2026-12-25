use std::{
    fs, io,
    path::{Component, Path, PathBuf},
    time::UNIX_EPOCH,
};

use chess::Document;
use serde::Serialize;

use crate::Error;

/// Leaves room for a number, the ending and long letters in a 255 byte file name.
const NAME_LENGTH: usize = 60;

/// A folder with one PGN file per game, so other apps can open them too.
#[derive(Debug, Clone)]
pub struct Library {
    folder: PathBuf,
}

/// A saved game, by the name of its file.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    pub white: String,
    pub black: String,
    pub result: String,
    pub date: String,
    /// Seconds since 1970.
    pub modified: u64,
}

impl Library {
    pub fn new(folder: PathBuf) -> Self {
        Self { folder }
    }

    pub fn folder(&self) -> &Path {
        &self.folder
    }

    /// Newest first. Files that cannot be read are left out.
    pub fn list(&self) -> Result<Vec<Entry>, Error> {
        let files = match fs::read_dir(&self.folder) {
            Ok(files) => files,
            Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
            Err(error) => return Err(error.into()),
        };
        let mut entries: Vec<_> = files.filter_map(|file| read_entry(&file.ok()?.path())).collect();
        entries.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
        Ok(entries)
    }

    pub fn open(&self, name: &str) -> Result<Document, Error> {
        let bytes = fs::read(self.path(name)?)?;
        let mut games = chess::read_games(&String::from_utf8_lossy(&bytes), 2)?.into_iter();
        match (games.next(), games.next()) {
            (Some(game), None) => Ok(game),
            // Saving would drop the other games.
            _ => Err(Error::SeveralGames),
        }
    }

    /// Replaces the file in one step, so a crash cannot leave half a game.
    pub fn save(&self, name: &str, document: &Document) -> Result<(), Error> {
        let path = self.path(name)?;
        fs::create_dir_all(&self.folder)?;
        let new = self.folder.join(format!(".{name}.new"));
        fs::write(&new, document.to_pgn())?;
        Ok(fs::rename(new, path)?)
    }

    /// Saves under a name no other game has, and returns it.
    pub fn create(&self, title: &str, document: &Document) -> Result<String, Error> {
        let name = self.free_name(title)?;
        self.save(&name, document)?;
        Ok(name)
    }

    /// Returns the new name, which gets a number if another game has it.
    pub fn rename(&self, name: &str, title: &str) -> Result<String, Error> {
        if clean(title) == name {
            return Ok(name.to_owned());
        }
        let new = self.free_name(title)?;
        fs::rename(self.path(name)?, self.path(&new)?)?;
        Ok(new)
    }

    pub fn delete(&self, name: &str) -> Result<(), Error> {
        Ok(fs::remove_file(self.path(name)?)?)
    }

    fn free_name(&self, title: &str) -> Result<String, Error> {
        let title = clean(title);
        if title.is_empty() {
            return Err(Error::Name(title));
        }
        let mut name = title.clone();
        let mut number = 2;
        while self.path(&name)?.exists() {
            name = format!("{title} {number}");
            number += 1;
        }
        Ok(name)
    }

    /// Refuses names that point outside the folder.
    fn path(&self, name: &str) -> Result<PathBuf, Error> {
        let mut parts = Path::new(name).components();
        match (parts.next(), parts.next()) {
            (Some(Component::Normal(only)), None) if only == name => {
                Ok(self.folder.join(format!("{name}.pgn")))
            }
            _ => Err(Error::Name(name.to_owned())),
        }
    }
}

/// Turns a title into a name every system accepts.
fn clean(title: &str) -> String {
    let allowed = |c: char| !c.is_control() && !r#"/\:*?"<>|"#.contains(c);
    let text: String = title.chars().map(|c| if allowed(c) { c } else { ' ' }).collect();
    let words = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let short: String = words.trim_matches('.').chars().take(NAME_LENGTH).collect();
    let name = short.trim().to_owned();
    // Windows keeps these for devices, whatever the ending.
    let device = |base: &str| {
        let lower = name.to_lowercase();
        lower == base || (lower.starts_with(base) && lower.len() == 4 && base.len() == 3)
    };
    if ["con", "prn", "aux", "nul", "com", "lpt"].iter().any(|base| device(base)) {
        return format!("{name} game");
    }
    name
}

fn read_entry(path: &Path) -> Option<Entry> {
    if path.extension()? != "pgn" {
        return None;
    }
    let name = path.file_stem()?.to_str()?.to_owned();
    if name.starts_with('.') {
        return None;
    }
    let modified = fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let text = String::from_utf8_lossy(&fs::read(path).ok()?).into_owned();
    let tags = text.lines().take_while(|line| line.starts_with('[') || line.trim().is_empty());
    let tags: Vec<_> = tags.filter_map(read_tag).collect();
    let tag = |name| {
        let value = tags.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str());
        value.filter(|value| !value.starts_with('?')).unwrap_or_default().to_owned()
    };
    Some(Entry {
        name,
        white: tag("White"),
        black: tag("Black"),
        result: tag("Result"),
        date: tag("Date"),
        modified: modified.as_secs(),
    })
}

fn read_tag(line: &str) -> Option<(&str, String)> {
    let (name, value) = line.trim().strip_prefix('[')?.strip_suffix(']')?.split_once(' ')?;
    let value = value.trim().strip_prefix('"')?.strip_suffix('"')?;
    Some((name, value.replace("\\\"", "\"").replace("\\\\", "\\")))
}

#[cfg(test)]
mod tests {
    use chess::{Edit, ROOT};

    use super::*;

    fn library() -> (tempfile::TempDir, Library) {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().join("games"));
        (folder, library)
    }

    #[test]
    fn saves_and_lists_games() {
        let (_folder, library) = library();
        assert_eq!(library.list().unwrap(), []);
        let mut game = Document::default();
        game.edit(ROOT, Edit::Play { node: ROOT, moves: vec!["e2e4".into()] }).unwrap();
        let header = Edit::Header { name: "White".into(), value: "Ann \"A\" Lee".into() };
        game.edit(ROOT, header).unwrap();

        let name = library.create("My game", &game).unwrap();
        let entries = library.list().unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(
            (entries[0].name.as_str(), entries[0].white.as_str()),
            ("My game", r#"Ann "A" Lee"#)
        );
        assert_eq!(library.open(&name).unwrap().game().nodes().count(), 2);
    }

    #[test]
    fn never_overwrites_another_game() {
        let (_folder, library) = library();
        let game = Document::default();
        assert_eq!(library.create("Game", &game).unwrap(), "Game");
        assert_eq!(library.create("Game", &game).unwrap(), "Game 2");
        assert_eq!(library.rename("Game 2", "Game").unwrap(), "Game 3");
        assert_eq!(library.rename("Game", "Game").unwrap(), "Game");
        library.delete("Game").unwrap();
        assert!(library.open("Game").is_err());
    }

    #[test]
    fn refuses_names_outside_the_folder() {
        let (_folder, library) = library();
        for name in ["../secret", "/etc/passwd", "a/b", "..", ""] {
            assert!(matches!(library.open(name), Err(Error::Name(_))), "{name}");
        }
    }

    #[test]
    fn refuses_to_open_a_file_that_saving_would_shorten() {
        let (_folder, library) = library();
        library.save("Two", &Document::default()).unwrap();
        let two = "[White \"A\"]\n\n1. e4 *\n\n[White \"B\"]\n\n1. d4 *\n";
        fs::write(library.folder().join("Two.pgn"), two).unwrap();
        assert!(matches!(library.open("Two"), Err(Error::SeveralGames)));
    }

    #[test]
    fn cleans_titles() {
        assert_eq!(clean(" A/B: \"C\"  1-0. "), "A B C 1-0");
        assert_eq!(clean("..hidden"), "hidden");
        assert_eq!(clean("CON"), "CON game");
        assert_eq!(clean("com1"), "com1 game");
        assert_eq!(clean("Context"), "Context");
        assert!(clean(&"é".repeat(500)).len() < 200);
    }
}
