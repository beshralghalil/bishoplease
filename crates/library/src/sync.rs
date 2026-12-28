//! Keeps the saved games on your phone and on your computer the same. The phone compares both
//! with what they had last time, so it knows on which side something changed.

use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    hash::{DefaultHasher, Hash, Hasher},
    path::Path,
    time::{Duration, UNIX_EPOCH},
};

use chess::Document;
use serde::{Deserialize, Serialize};

use crate::{Error, Library, files};

/// Larger files are collections, not games. They stay where they are.
const LARGEST: u64 = 1 << 20;
/// Where deleted games go, so a mistake can be undone by hand. The app does not show it.
const DELETED: &str = ".deleted";

/// A saved game on its way to the other device.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Copy {
    pub text: String,
    /// Seconds since 1970.
    pub modified: u64,
}

/// By name. `None` is a file that is too large or cannot be read now. It stays as it is.
pub type Copies = BTreeMap<String, Option<Copy>>;
/// By name. `None` deletes it.
pub type Changes = BTreeMap<String, Option<Copy>>;
/// A fingerprint of each game that was the same on both devices last time.
pub type Seen = BTreeMap<String, u64>;

/// What to change on each side.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub here: Changes,
    pub there: Changes,
}

/// What the person made of the game. Engine scores do not count, because looking at a game is
/// enough to get them.
pub fn fingerprint(text: &str) -> u64 {
    let plain = match chess::read_games(text, 2).as_deref() {
        Ok([game]) => Document::new(game.game().clone()).to_pgn(),
        _ => text.to_owned(),
    };
    // Another version of Rust may hash in another way. Then everything looks new once, which
    // changes nothing where both sides are the same.
    let mut hasher = DefaultHasher::new();
    plain.hash(&mut hasher);
    hasher.finish()
}

/// `here` is the phone. If both sides changed a game, it keeps both versions.
pub fn plan(here: &Copies, there: &Copies, seen: &Seen) -> Plan {
    let mut plan = Plan::default();
    // An empty folder is a new one, or one that cannot be reached. It never deletes the rest.
    let is_known = !here.is_empty() && !there.is_empty();
    for name in here.keys().chain(there.keys()).collect::<BTreeSet<_>>() {
        let (mine, theirs) = match (here.get(name), there.get(name)) {
            (Some(None), _) | (_, Some(None)) => continue,
            (mine, theirs) => (mine.and_then(Option::as_ref), theirs.and_then(Option::as_ref)),
        };
        let print = |copy: Option<&Copy>| copy.map(|copy| fingerprint(&copy.text));
        let (my_print, their_print) = (print(mine), print(theirs));
        let old = seen.get(name).copied().filter(|_| is_known);
        if my_print == their_print {
            continue;
        }
        if their_print == old || theirs.is_none() && my_print != old {
            plan.there.insert(name.clone(), mine.cloned());
        } else if my_print == old || mine.is_none() {
            plan.here.insert(name.clone(), theirs.cloned());
        } else {
            let is_taken = |name: &String| here.contains_key(name) || there.contains_key(name);
            let names = (1..).map(|number| match number {
                1 => format!("{name} (phone)"),
                _ => format!("{name} (phone {number})"),
            });
            let free = names.into_iter().find(|name| !is_taken(name)).unwrap_or_default();
            plan.here.insert(name.clone(), theirs.cloned());
            plan.here.insert(free.clone(), mine.cloned());
            plan.there.insert(free, mine.cloned());
        }
    }
    plan
}

/// What to remember for the next time. A game that is still not the same keeps what is known
/// about it, so its change is tried again.
pub fn remember(here: &Copies, there: &Copies, seen: &Seen) -> Seen {
    let print = |copies: &Copies, name| Some(fingerprint(&copies.get(name)?.as_ref()?.text));
    let names = here.keys().chain(there.keys()).collect::<BTreeSet<_>>();
    let known = names.into_iter().filter_map(|name| {
        let mine = print(here, name);
        let same = mine.filter(|_| mine == print(there, name));
        Some((name.clone(), same.or_else(|| seen.get(name).copied())?))
    });
    known.collect()
}

impl Library {
    pub fn copies(&self) -> Result<Copies, Error> {
        let read = |path: &Path| {
            let about = fs::metadata(path).ok().filter(|about| about.len() <= LARGEST)?;
            let modified = about.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs();
            let text = String::from_utf8_lossy(&fs::read(path).ok()?).into_owned();
            Some(Copy { text, modified })
        };
        // A game that is missing here counts as deleted, so every file has to be in it.
        Ok(self.games()?.into_iter().map(|(name, path)| (name, read(&path))).collect())
    }

    /// Changes one game, unless it is no longer what the plan was made for.
    pub fn change(
        &self,
        name: &str,
        before: Option<&Copy>,
        after: Option<&Copy>,
    ) -> Result<bool, Error> {
        let path = self.path(name)?;
        let now = fs::read(&path).ok();
        let is_expected = match (&now, before) {
            (Some(now), Some(before)) => String::from_utf8_lossy(now) == before.text,
            (now, before) => now.is_none() && before.is_none(),
        };
        if !is_expected {
            return Ok(false);
        }
        if let Some(copy) = after {
            self.write(name, &copy.text)?;
            let modified = UNIX_EPOCH + Duration::from_secs(copy.modified);
            fs::File::options().write(true).open(path)?.set_modified(modified)?;
        } else if now.is_some() {
            let bin = self.folder().join(DELETED);
            fs::create_dir_all(&bin)?;
            let title = files::split(name).1;
            let names = (1..).map(|number| match number {
                1 => bin.join(format!("{title}.pgn")),
                _ => bin.join(format!("{title} {number}.pgn")),
            });
            // Another game with this title may be there already.
            let free = names.into_iter().find(|name| !name.exists()).unwrap_or_default();
            fs::rename(path, free)?;
        }
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn game(moves: &str) -> String {
        format!("[Event \"Test\"]\n\n{moves} *\n")
    }

    fn copies(games: &[(&str, &str)]) -> Copies {
        let copy = |moves| Some(Copy { text: game(moves), modified: 1_700_000_000 });
        games.iter().map(|(name, moves)| ((*name).to_owned(), copy(moves))).collect()
    }

    /// The names with their moves after a plan, on both sides.
    fn after(here: &Copies, there: &Copies, seen: &Seen) -> [Vec<(String, String)>; 2] {
        let Plan { here: to_here, there: to_there } = plan(here, there, seen);
        [(here, to_here), (there, to_there)].map(|(copies, changes)| {
            let mut copies = copies.clone();
            for (name, change) in changes {
                match change {
                    Some(copy) => copies.insert(name, Some(copy)),
                    None => copies.remove(&name),
                };
            }
            let moves = |copy: Option<Copy>| copy.unwrap().text.lines().last().unwrap().to_owned();
            copies.into_iter().map(|(name, copy)| (name, moves(copy))).collect()
        })
    }

    fn check(
        here: &[(&str, &str)],
        there: &[(&str, &str)],
        old: &[(&str, &str)],
        want: &[(&str, &str)],
    ) {
        let old = copies(old);
        let result = after(&copies(here), &copies(there), &remember(&old, &old, &Seen::new()));
        let want: Vec<_> =
            want.iter().map(|(name, moves)| ((*name).to_owned(), format!("{moves} *"))).collect();
        assert_eq!(result, [want.clone(), want]);
    }

    #[test]
    fn follows_the_side_that_changed() {
        let (e4, d4, c4) = ("1. e4", "1. d4", "1. c4");
        // New on one side.
        check(&[("A", e4)], &[("B", d4)], &[], &[("A", e4), ("B", d4)]);
        // Changed on one side.
        check(&[("A", d4)], &[("A", e4)], &[("A", e4)], &[("A", d4)]);
        check(&[("A", e4)], &[("A", d4)], &[("A", e4)], &[("A", d4)]);
        // Deleted on one side.
        let both = [("A", e4), ("B", e4)];
        check(&[("B", e4)], &both, &both, &[("B", e4)]);
        check(&both, &[("B", e4)], &both, &[("B", e4)]);
        // Deleted on one side and changed on the other: kept.
        check(&[("B", e4)], &[("A", d4), ("B", e4)], &both, &[("A", d4), ("B", e4)]);
        check(&[("A", d4), ("B", e4)], &[("B", e4)], &both, &[("A", d4), ("B", e4)]);
        // Changed on both sides.
        check(&[("A", d4)], &[("A", c4)], &[("A", e4)], &[("A", c4), ("A (phone)", d4)]);
    }

    #[test]
    fn a_change_that_had_to_wait_is_tried_again() {
        let (old, new) = (copies(&[("A", "1. e4")]), copies(&[("A", "1. d4")]));
        let seen = remember(&old, &old, &Seen::new());
        assert_eq!(remember(&new, &old, &seen), seen);
        assert_eq!(remember(&Copies::new(), &old, &seen), seen);
        assert_eq!(remember(&Copies::new(), &Copies::new(), &seen), Seen::new());
    }

    #[test]
    fn an_empty_folder_deletes_nothing() {
        let both = [("A", "1. e4"), ("B", "1. d4")];
        check(&[], &both, &both, &both);
        check(&both, &[], &both, &both);
    }

    #[test]
    fn engine_scores_are_no_change() {
        let scored = game("1. e4 { [%eval 0.30,20] [%line e7e5] } 1... e5");
        assert_eq!(fingerprint(&scored), fingerprint(&game("1. e4 e5")));
        assert_ne!(fingerprint(&game("1. e4 { Best } 1... e5")), fingerprint(&game("1. e4 e5")));
    }

    #[test]
    fn large_files_stay_out_of_it() {
        let large = Copies::from([("A".to_owned(), None)]);
        assert_eq!(plan(&large, &copies(&[("A", "1. e4")]), &Seen::new()), Plan::default());
    }

    #[test]
    fn changes_only_what_is_still_the_same() {
        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().to_owned());
        let copies = copies(&[("Openings/A", "1. e4"), ("Openings/B", "1. d4")]);
        let (a, b) = (copies["Openings/A"].as_ref(), copies["Openings/B"].as_ref());
        assert!(library.change("Openings/A", None, a).unwrap());
        assert_eq!(library.copies().unwrap()["Openings/A"].as_ref(), a);
        assert!(!library.change("Openings/A", None, b).unwrap());
        assert!(!library.change("Openings/A", b, None).unwrap());
        assert!(library.change("Openings/A", a, None).unwrap());
        assert!(library.copies().unwrap().is_empty());
        assert!(folder.path().join(".deleted/A.pgn").exists());
        assert!(library.change("../A", None, a).is_err());
        // The next one with this title does not replace it.
        assert!(library.change("A", None, b).unwrap());
        assert!(library.change("A", b, None).unwrap());
        assert!(folder.path().join(".deleted/A 2.pgn").exists());
    }

    #[cfg(unix)]
    #[test]
    fn a_file_that_cannot_be_read_is_not_deleted() {
        use std::os::unix::fs::symlink;

        let folder = tempfile::tempdir().unwrap();
        let library = Library::new(folder.path().to_owned());
        let both = copies(&[("A", "1. e4"), ("B", "1. d4")]);
        library.change("B", None, both["B"].as_ref()).unwrap();
        // Nothing can be read through a link to nowhere, whoever runs this.
        symlink("nowhere", folder.path().join("A.pgn")).unwrap();
        let here = library.copies().unwrap();
        assert_eq!(here["A"], None);
        let seen = remember(&both, &both, &Seen::new());
        assert_eq!(plan(&here, &both, &seen), Plan::default());
    }
}
