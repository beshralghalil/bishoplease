use chess::{Candidate, Played, Position, Score};
use rusqlite::{
    ToSql,
    types::{Assign, FromSql, FromSqlError, FromSqlResult, ValueRef},
};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Side {
    White,
    Black,
}

impl Side {
    pub fn to_move(position: &Position) -> Self {
        if position.is_white_to_move() { Self::White } else { Self::Black }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::White => "white",
            Self::Black => "black",
        }
    }

    /// Reads a name, such as the `Repertoire` tag of a saved game.
    pub fn read(name: &str) -> Option<Self> {
        [Self::White, Self::Black].into_iter().find(|side| side.name() == name)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Kind {
    Opening,
    Puzzle,
    Mistake,
}

impl Kind {
    const ALL: [(Self, &str); 3] =
        [(Self::Opening, "opening"), (Self::Puzzle, "puzzle"), (Self::Mistake, "mistake")];
}

impl ToSql for Kind {
    fn to_sql(&self, target: Assign) -> rusqlite::Result<()> {
        let name = Self::ALL.iter().find(|(kind, _)| kind == self).map_or("", |(_, name)| name);
        name.to_sql(target)
    }
}

impl FromSql for Kind {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        let text = value.as_str()?;
        let found = Self::ALL.iter().find(|(_, name)| *name == text);
        found.map(|(kind, _)| *kind).ok_or(FromSqlError::InvalidType)
    }
}

/// Something to solve on the board. All three kinds look the same to the person.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Exercise {
    pub kind: Kind,
    /// Names the card to grade. Empty for openings, where each move has its own.
    pub key: String,
    pub side: Side,
    pub fen: String,
    pub steps: Vec<Step>,
    /// The first step to find. The ones before it are shown.
    pub from: usize,
    /// How the game got to the end of the steps. Empty if that is not known.
    pub path: Vec<String>,
    /// The repertoire, or the game a mistake is from.
    pub title: String,
    pub rating: Option<u16>,
    pub themes: Vec<&'static str>,
    pub mistake: Option<Mistake>,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Step {
    #[serde(flatten)]
    pub played: Played,
    /// Names the card to grade, if there is one.
    pub key: String,
    /// Other moves that are right too, as UCI.
    pub others: Vec<String>,
}

impl From<Played> for Step {
    fn from(played: Played) -> Self {
        Self { played, key: String::new(), others: Vec::new() }
    }
}

/// A bad move from one of your games.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Mistake {
    /// Before the move.
    pub fen: String,
    /// What you played, as people write it.
    pub san: String,
    /// What the engine wanted, as UCI.
    pub best: String,
    /// Before the move.
    pub score: Score,
    pub depth: u32,
    /// The next best moves. Empty in mistakes from before they were kept.
    #[serde(default)]
    pub others: Vec<Candidate>,
    pub game: i64,
    pub title: String,
}

impl Mistake {
    /// `None` if the best move is not legal.
    pub(crate) fn exercise(self) -> Option<Exercise> {
        let position = Position::from_fen(&self.fen).ok()?;
        let steps: Vec<_> =
            position.line(std::slice::from_ref(&self.best)).into_iter().map(Step::from).collect();
        (!steps.is_empty()).then(|| Exercise {
            kind: Kind::Mistake,
            key: position.key().to_string(),
            side: Side::to_move(&position),
            fen: self.fen.clone(),
            steps,
            from: 0,
            path: Vec::new(),
            title: self.title.clone(),
            rating: None,
            themes: Vec::new(),
            mistake: Some(self),
        })
    }
}
