use chess::{Game, Played, Position, ROOT, Score};
use rusqlite::{
    ToSql,
    types::{Assign, FromSql, FromSqlError, FromSqlResult, ValueRef},
};
use serde::{Deserialize, Serialize};

use crate::Error;

/// Half moves of a master game that are shown first. They say more about memory than skill.
const OPENING: usize = 16;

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
    /// A game to follow, guessing the moves of the winner. Never graded.
    Master,
    /// An endgame, or a game you should have won, played out against an engine. It does not come
    /// back by itself.
    Endgame,
}

impl Kind {
    const ALL: [(Self, &str); 5] = [
        (Self::Opening, "opening"),
        (Self::Puzzle, "puzzle"),
        (Self::Mistake, "mistake"),
        (Self::Master, "master"),
        (Self::Endgame, "endgame"),
    ];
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

/// Something to solve on the board. All kinds look the same to the person.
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

impl Exercise {
    /// The main line of a game, guessed from one side. The opening is shown.
    pub fn master(game: &Game, title: String, side: Side) -> Result<Self, Error> {
        let mut node = game.node(ROOT)?;
        let fen = node.played.fen.clone();
        let mut steps = Vec::new();
        while let Some(&next) = node.children.first() {
            node = game.node(next)?;
            steps.push(Step::from(node.played.clone()));
        }
        Ok(Self {
            kind: Kind::Master,
            key: String::new(),
            side,
            fen,
            from: OPENING,
            steps,
            path: Vec::new(),
            title,
            rating: None,
            themes: Vec::new(),
            mistake: None,
        })
    }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_master_game_is_followed_without_side_lines() {
        let pgn = "1. e4 e5 (1... c5) 2. Nf3 Nc6 1-0";
        let game = chess::read_games(pgn, 1).unwrap().remove(0);
        let exercise = Exercise::master(game.game(), String::new(), Side::White).unwrap();
        let moves: Vec<_> = exercise.steps.iter().map(|step| step.played.san.as_str()).collect();
        assert_eq!(moves, ["e4", "e5", "Nf3", "Nc6"]);
    }
}
