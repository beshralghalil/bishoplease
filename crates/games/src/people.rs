use rusqlite::{OptionalExtension, params};
use serde::Serialize;

use crate::{Error, Games};

/// Somebody whose accounts are linked. Statistics and training are about the active one.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Person {
    pub id: i64,
    pub name: String,
    pub active: bool,
}

impl Games {
    pub fn people(&self) -> Result<Vec<Person>, Error> {
        let connection = self.connect()?;
        let mut people = connection.prepare("SELECT id, name, active FROM people ORDER BY id")?;
        let people = people.query_map([], |row| {
            Ok(Person { id: row.get(0)?, name: row.get(1)?, active: row.get(2)? })
        })?;
        Ok(people.collect::<Result<_, _>>()?)
    }

    /// The first one becomes the active one.
    pub fn add_person(&self, name: &str) -> Result<i64, Error> {
        let name = checked(name)?;
        let connection = self.connect()?;
        let added = connection.execute(
            "INSERT OR IGNORE INTO people (name, active)
             VALUES (?, NOT EXISTS (SELECT 1 FROM people WHERE active))",
            [name],
        )?;
        if added == 0 { Err(Error::Known) } else { Ok(connection.last_insert_rowid()) }
    }

    pub fn rename_person(&self, id: i64, name: &str) -> Result<(), Error> {
        let name = checked(name)?;
        let connection = self.connect()?;
        let sql = "SELECT id FROM people WHERE name = ? AND id <> ?";
        if connection.query_row(sql, params![name, id], |_| Ok(())).optional()?.is_some() {
            return Err(Error::Known);
        }
        connection.execute("UPDATE people SET name = ? WHERE id = ?", params![name, id])?;
        Ok(())
    }

    pub fn use_person(&self, id: i64) -> Result<(), Error> {
        self.connect()?.execute("UPDATE people SET active = (id = ?)", [id])?;
        Ok(())
    }

    /// Also removes the accounts and their games.
    pub fn remove_person(&self, id: i64) -> Result<(), Error> {
        for source in self.sources()?.iter().filter(|source| source.person == Some(id)) {
            self.remove_source(source.id)?;
        }
        self.connect()?.execute_batch(&format!(
            "DELETE FROM people WHERE id = {id};
             UPDATE people SET active = 1 WHERE id = (SELECT min(id) FROM people)
                 AND NOT EXISTS (SELECT 1 FROM people WHERE active);"
        ))?;
        Ok(())
    }

    /// The accounts of the active person.
    pub fn own_accounts(&self) -> Result<Vec<i64>, Error> {
        let connection = self.connect()?;
        let mut accounts = connection.prepare(
            "SELECT sources.id FROM sources JOIN people ON people.id = person WHERE active",
        )?;
        let accounts = accounts.query_map([], |row| row.get(0))?;
        Ok(accounts.collect::<Result<_, _>>()?)
    }
}

fn checked(name: &str) -> Result<&str, Error> {
    let name = name.trim();
    if name.is_empty() || name.chars().count() > 60 { Err(Error::Name) } else { Ok(name) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Kind, Period, store::tests::games};

    #[test]
    fn statistics_are_about_the_active_person() {
        let (_folder, games, bob) = games();
        let total = || games.profile(Period::All, "").unwrap().total;
        assert_eq!(total().lost, 1);
        let ann = games.add_person(" Ann ").unwrap();
        assert!(matches!(games.add_person("ANN"), Err(Error::Known)));
        assert!(matches!(games.add_person(" "), Err(Error::Name)));
        games.add_source(Kind::ChessCom, "ann", Some(ann)).unwrap();
        assert_eq!(games.own_accounts().unwrap(), [bob]);
        games.use_person(ann).unwrap();
        assert_eq!(total().lost, 0);
        assert_eq!(games.patterns().unwrap().waiting, 0);
        games.rename_person(ann, "ann").unwrap();
        assert!(matches!(games.rename_person(ann, "bob"), Err(Error::Known)));
        games.remove_person(ann).unwrap();
        assert_eq!(games.own_accounts().unwrap(), [bob]);
        games.remove_person(games.people().unwrap()[0].id).unwrap();
        assert_eq!((games.people().unwrap(), games.sources().unwrap()), (vec![], vec![]));
    }
}
