use std::collections::HashMap;

use crate::{Error, Game, NodeId, ROOT};

#[derive(Default)]
struct Tally {
    games: u32,
    /// Half points for White.
    points: u32,
    /// Games with a result.
    known: u32,
}

/// Puts the main lines of many games into one, the most played moves first. Says at each split how
/// the games went, and at the end of each line whose game it was. Games that do not start like the
/// first one are left out.
pub fn merge(games: &[Game]) -> Result<Game, Error> {
    let Some(first) = games.first() else { return Err(Error::NoGame) };
    let start = first.node(ROOT)?.clone();
    let mut merged = Game::default();
    merged.node_mut(ROOT)?.played = start.played.clone();
    let mut tallies = HashMap::<NodeId, Tally>::new();
    for game in games {
        if game.node(ROOT)?.played.fen != start.played.fen {
            continue;
        }
        let points = match game.header("Result") {
            Some("1-0") => Some(2),
            Some("1/2-1/2") => Some(1),
            Some("0-1") => Some(0),
            _ => None,
        };
        let (mut from, mut at) = (ROOT, ROOT);
        while let Some(&next) = game.node(from)?.children.first() {
            at = merged.add(at, game.node(next)?.played.clone())?;
            from = next;
            let tally = tallies.entry(at).or_default();
            tally.games += 1;
            tally.points += points.unwrap_or_default();
            tally.known += u32::from(points.is_some());
        }
        let name = &mut merged.node_mut(at)?.name;
        if !name.is_empty() {
            name.push_str("; ");
        }
        name.push_str(&title(game));
    }

    let splits: Vec<_> = merged.nodes().filter(|node| node.children.len() > 1).cloned().collect();
    for split in splits {
        let mut children = split.children;
        let count = |id: &NodeId| tallies.get(id).map_or(0, |tally| tally.games);
        children.sort_by_key(|id| std::cmp::Reverse(count(id)));
        for id in &children {
            if let Some(tally) = tallies.get(id) {
                merged.node_mut(*id)?.annotation.comment = describe(tally);
            }
        }
        merged.node_mut(split.id)?.children = children;
    }
    Ok(merged)
}

fn describe(&Tally { games, points, known }: &Tally) -> String {
    let games = if games == 1 { "1 game".to_owned() } else { format!("{games} games") };
    if known == 0 {
        return games;
    }
    format!("{games}, White scored {}%", (points * 50).div_ceil(known))
}

/// `Ann – Bob, 1-0`
fn title(game: &Game) -> String {
    let tag = |name| game.header(name).unwrap_or("?");
    format!("{} – {}, {}", tag("White"), tag("Black"), tag("Result"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::tests::play;

    fn game(white: &str, result: &str, moves: &str) -> Game {
        let mut game = Game::default();
        for (name, value) in [("White", white), ("Black", "Bob"), ("Result", result)] {
            game.set_header(name, value);
        }
        play(&mut game, ROOT, moves);
        game
    }

    #[test]
    fn shows_where_games_split() {
        let games = [
            game("Ann", "0-1", "e4 c5"),
            game("Cleo", "1-0", "e4 e5 Nf3"),
            game("Dan", "1/2-1/2", "e4 e5 Bc4"),
        ];
        let merged = merge(&games).unwrap();
        let find = |san: &str| merged.nodes().find(|node| node.played.san == san).unwrap();
        let answers: Vec<_> = find("e4").children.clone();
        // Played twice, so it goes first.
        assert_eq!(answers, [find("e5").id, find("c5").id]);
        assert_eq!(find("e5").annotation.comment, "2 games, White scored 75%");
        assert_eq!(find("c5").annotation.comment, "1 game, White scored 0%");
        assert_eq!(find("e4").annotation.comment, "");
        assert_eq!(find("Nf3").name, "Cleo – Bob, 1-0");
    }

    #[test]
    fn games_from_another_start_are_left_out() {
        let other =
            Game::new(&crate::Position::from_fen("4k3/8/8/8/8/8/8/4KR2 w - - 0 1").unwrap());
        let merged = merge(&[game("Ann", "*", "e4"), other]).unwrap();
        assert_eq!(merged.nodes().count(), 2);
        assert!(merge(&[]).is_err());
    }
}
