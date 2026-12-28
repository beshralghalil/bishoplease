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

/// A folder with one PGN file per game, so other apps can open them too. Games can be in
/// folders one level deep. Their names then look like `Openings/My game`.
#[derive(Debug, Clone)]
pub struct Library {
    folder: PathBuf,
}

/// A saved game, by the name of its file.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct Entry {
    pub name: String,
    /// Empty for games outside any folder.
    pub folder: String,
    pub white: String,
    pub black: String,
    pub result: String,
    pub date: String,
    /// The side it is a repertoire for, or empty.
    pub repertoire: String,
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
        let games = self.games()?.into_iter();
        let mut entries: Vec<_> =
            games.filter_map(|(name, path)| read_entry(&path, name)).collect();
        entries.sort_by(|a, b| b.modified.cmp(&a.modified).then_with(|| a.name.cmp(&b.name)));
        Ok(entries)
    }

    /// The name and the file of every game, also of those that cannot be read.
    pub(crate) fn games(&self) -> Result<Vec<(String, PathBuf)>, Error> {
        let mut games = Vec::new();
        for folder in [String::new()].into_iter().chain(self.folders()?) {
            for path in files(&self.folder.join(&folder))? {
                games.extend(name_of(&path, &folder).map(|name| (name, path)));
            }
        }
        Ok(games)
    }

    pub fn folders(&self) -> Result<Vec<String>, Error> {
        let folders = files(&self.folder)?.into_iter().filter(|path| path.is_dir());
        let names = folders.filter_map(|path| Some(path.file_name()?.to_str()?.to_owned()));
        let mut names: Vec<_> = names.filter(|name| !name.starts_with('.')).collect();
        names.sort_by_key(|name| name.to_lowercase());
        Ok(names)
    }

    /// Returns the name it got, which may differ in signs that files cannot have.
    pub fn add_folder(&self, title: &str) -> Result<String, Error> {
        let name = clean(title);
        if name.is_empty() {
            return Err(Error::Name(title.to_owned()));
        }
        fs::create_dir_all(self.folder.join(&name))?;
        Ok(name)
    }

    /// Only an empty one, so no game is lost.
    pub fn delete_folder(&self, name: &str) -> Result<(), Error> {
        let folder = self.folder.join(part(name)?);
        if !files(&folder)?.is_empty() {
            return Err(Error::FolderInUse);
        }
        Ok(fs::remove_dir(folder)?)
    }

    /// Returns the new name. An empty folder means outside any folder.
    pub fn move_to(&self, name: &str, folder: &str) -> Result<String, Error> {
        let (old, title) = split(name);
        if old == folder {
            return Ok(name.to_owned());
        }
        let new = self.free_name(folder, title)?;
        fs::rename(self.path(name)?, self.path(&new)?)?;
        Ok(new)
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
        self.write(name, &document.to_pgn())
    }

    pub(crate) fn write(&self, name: &str, text: &str) -> Result<(), Error> {
        let path = self.path(name)?;
        let (folder, title) = split(name);
        fs::create_dir_all(self.folder.join(folder))?;
        let new = self.folder.join(folder).join(format!(".{title}.new"));
        fs::write(&new, text)?;
        Ok(fs::rename(new, path)?)
    }

    /// Saves under a name no other game has, and returns it.
    pub fn create(&self, title: &str, document: &Document) -> Result<String, Error> {
        let name = self.free_name("", title)?;
        self.save(&name, document)?;
        Ok(name)
    }

    /// Returns the new name, which gets a number if another game has it.
    pub fn rename(&self, name: &str, title: &str) -> Result<String, Error> {
        let (folder, old) = split(name);
        if clean(title) == old {
            return Ok(name.to_owned());
        }
        let new = self.free_name(folder, title)?;
        fs::rename(self.path(name)?, self.path(&new)?)?;
        Ok(new)
    }

    pub fn delete(&self, name: &str) -> Result<(), Error> {
        Ok(fs::remove_file(self.path(name)?)?)
    }

    /// Deletes every game, and the folders that are empty then. Other files stay.
    pub fn clear(&self) -> Result<(), Error> {
        for (_, path) in self.games()? {
            fs::remove_file(path)?;
        }
        for folder in self.folders()? {
            match self.delete_folder(&folder) {
                Err(Error::FolderInUse) | Ok(()) => {}
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    fn free_name(&self, folder: &str, title: &str) -> Result<String, Error> {
        let mut title = clean(title);
        if title.is_empty() {
            return Err(Error::Name(title));
        }
        if !folder.is_empty() {
            title = format!("{folder}/{title}");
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
    pub(crate) fn path(&self, name: &str) -> Result<PathBuf, Error> {
        let (folder, title) = split(name);
        if name.starts_with('/') {
            return Err(Error::Name(name.to_owned()));
        }
        let folder = if folder.is_empty() { folder } else { part(folder)? };
        Ok(self.folder.join(folder).join(format!("{}.pgn", part(title)?)))
    }
}

/// The folder and the title in a name.
pub(crate) fn split(name: &str) -> (&str, &str) {
    name.split_once('/').unwrap_or(("", name))
}

/// Refuses everything but a plain name for one file or folder.
fn part(name: &str) -> Result<&str, Error> {
    let mut parts = Path::new(name).components();
    match (parts.next(), parts.next()) {
        (Some(Component::Normal(only)), None) if only == name && !name.starts_with('.') => Ok(name),
        _ => Err(Error::Name(name.to_owned())),
    }
}

/// What a folder holds. A missing folder is empty.
pub(crate) fn files(folder: &Path) -> Result<Vec<PathBuf>, Error> {
    let files = match fs::read_dir(folder) {
        Ok(files) => files,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    Ok(files.filter_map(|file| Some(file.ok()?.path())).collect())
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

fn name_of(path: &Path, folder: &str) -> Option<String> {
    if path.extension()? != "pgn" {
        return None;
    }
    let title = path.file_stem()?.to_str().filter(|title| !title.starts_with('.'))?;
    Some(if folder.is_empty() { title.to_owned() } else { format!("{folder}/{title}") })
}

fn read_entry(path: &Path, name: String) -> Option<Entry> {
    let modified = fs::metadata(path).ok()?.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    let text = String::from_utf8_lossy(&fs::read(path).ok()?).into_owned();
    let tags = text.lines().take_while(|line| line.starts_with('[') || line.trim().is_empty());
    let tags: Vec<_> = tags.filter_map(read_tag).collect();
    let tag = |name| {
        let value = tags.iter().find(|(key, _)| *key == name).map(|(_, value)| value.as_str());
        value.filter(|value| !value.starts_with('?')).unwrap_or_default().to_owned()
    };
    Some(Entry {
        folder: split(&name).0.to_owned(),
        name,
        white: tag("White"),
        black: tag("Black"),
        result: tag("Result"),
        date: tag("Date"),
        repertoire: tag("Repertoire"),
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
    fn sorts_games_into_folders() {
        let (_folder, library) = library();
        let game = Document::default();
        library.create("Game", &game).unwrap();
        assert_eq!(library.add_folder("Open: ings").unwrap(), "Open ings");
        assert_eq!(library.move_to("Game", "Open ings").unwrap(), "Open ings/Game");
        library.create("Game", &game).unwrap();
        assert_eq!(library.move_to("Game", "Open ings").unwrap(), "Open ings/Game 2");
        assert_eq!(library.rename("Open ings/Game 2", "Best").unwrap(), "Open ings/Best");
        assert_eq!(library.list().unwrap()[0].folder, "Open ings");
        assert!(matches!(library.delete_folder("Open ings"), Err(Error::FolderInUse)));

        assert_eq!(library.move_to("Open ings/Best", "").unwrap(), "Best");
        library.delete("Open ings/Game").unwrap();
        library.delete_folder("Open ings").unwrap();
        assert_eq!(library.folders().unwrap(), Vec::<String>::new());
        assert!(library.delete_folder("..").is_err());
        assert!(library.move_to("Best", "../out").is_err());
    }

    #[test]
    fn clears_games_and_leaves_other_files() {
        let (_folder, library) = library();
        library.save("One", &Document::default()).unwrap();
        library.save("Club/Two", &Document::default()).unwrap();
        library.save("Mixed/Three", &Document::default()).unwrap();
        fs::write(library.folder().join("Mixed/notes.txt"), "mine").unwrap();
        library.clear().unwrap();
        assert!(library.games().unwrap().is_empty());
        assert_eq!(library.folders().unwrap(), ["Mixed"]);
        assert!(library.folder().join("Mixed/notes.txt").exists());
    }

    #[test]
    fn refuses_names_outside_the_folder() {
        let (_folder, library) = library();
        for name in ["../secret", "/etc/passwd", "a/b/c", "a/..", "a/", "/a", "..", ".a/b", ""] {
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
