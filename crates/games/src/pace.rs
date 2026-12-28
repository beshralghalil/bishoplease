//! Whether your mistakes come when you rush, think for long or run out of time.

use std::collections::HashSet;

use serde::Serialize;

use crate::{Error, Games, reviews::Rate};

/// These moves are often known by heart, so quick ones say nothing about rushing.
const OPENING_MOVES: usize = 10;
/// Fewer moves say nothing.
const ENOUGH: u32 = 40;
/// Below how many milliseconds.
const SPENT: [(&str, u32); 5] =
    [("2s", 2_000), ("5s", 5_000), ("15s", 15_000), ("1m", 60_000), ("longer", u32::MAX)];
/// Below how many hundredths of the time at the start.
const LEFT: [(&str, u32); 4] = [("more", u32::MAX), ("half", 50), ("quarter", 25), ("tenth", 10)];

/// Your mistakes and your clock, in games of one speed.
#[derive(Debug, Serialize)]
pub struct Pace {
    pub speed: String,
    /// By the time a move took.
    pub spent: Vec<Rate>,
    /// By the time you had before the move.
    pub left: Vec<Rate>,
}

/// One of your moves. Times are in milliseconds.
#[derive(Debug, PartialEq, Eq)]
struct Timed {
    spent: u32,
    /// Hundredths of the time at the start.
    left: u32,
    is_slip: bool,
}

impl Games {
    /// The speed you play most comes first.
    pub(crate) fn paces(&self) -> Result<Vec<Pace>, Error> {
        let connection = self.connect()?;
        let mut games = connection.prepare(
            "SELECT speed, you, control, clocks,
                 (SELECT group_concat(slips.fen, char(10)) FROM slips WHERE game = id)
             FROM own JOIN reviews ON game = id
             WHERE accuracy IS NOT NULL AND fen IS NULL
                 AND control IS NOT NULL AND clocks IS NOT NULL ORDER BY speed",
        )?;
        let mut rows = games.query([])?;
        let mut speeds: Vec<(String, Vec<Timed>)> = Vec::new();
        while let Some(row) = rows.next()? {
            let (speed, you): (String, String) = (row.get(0)?, row.get(1)?);
            let (control, clocks): (String, String) = (row.get(2)?, row.get(3)?);
            let slips: Option<String> = row.get(4)?;
            let moves = timed(&you, &control, &clocks, &slips.unwrap_or_default());
            match speeds.last_mut() {
                Some((last, all)) if *last == speed => all.extend(moves),
                _ => speeds.push((speed, moves)),
            }
        }
        speeds.sort_by_key(|(_, moves)| std::cmp::Reverse(moves.len()));
        let paces = speeds.into_iter().map(|(speed, moves)| Pace {
            speed,
            spent: rates(&SPENT, &moves, |timed| timed.spent),
            left: rates(&LEFT, &moves, |timed| timed.left),
        });
        // One row alone has nothing to compare with.
        Ok(paces.filter(|pace| pace.spent.len() > 1 || pace.left.len() > 1).collect())
    }
}

/// Your moves after the opening. `clocks` starts with the first move of the game, `control` is
/// like `600+5`, and `slips` has the position before each mistake on its own line.
fn timed(you: &str, control: &str, clocks: &str, slips: &str) -> Vec<Timed> {
    let (start, increment) = control.split_once('+').unwrap_or((control, "0"));
    let (Ok(start), Ok(increment)) = (start.parse::<u32>(), increment.parse::<u32>()) else {
        return Vec::new();
    };
    if start == 0 {
        return Vec::new();
    }
    let slips: HashSet<usize> =
        slips.lines().filter_map(|fen| fen.rsplit(' ').next()?.parse().ok()).collect();
    let yours = clocks.split(' ').skip(usize::from(you != "white")).step_by(2);
    let yours: Vec<u32> = yours.map_while(|clock| clock.parse().ok()).collect();
    let pairs = yours.windows(2).enumerate().skip(OPENING_MOVES - 1);
    let moves = pairs.map(|(index, pair)| Timed {
        // Some sites round, so this can come out below zero.
        spent: pair[0].saturating_add(increment.saturating_mul(1000)).saturating_sub(pair[1]),
        left: pair[0] / start.saturating_mul(10).max(1),
        is_slip: slips.contains(&(index + 2)),
    });
    moves.collect()
}

fn rates(groups: &[(&str, u32)], moves: &[Timed], value: fn(&Timed) -> u32) -> Vec<Rate> {
    let mut found: Vec<Rate> = groups
        .iter()
        .map(|(name, _)| Rate { name: (*name).to_owned(), you: None, slips: 0, of: 0 })
        .collect();
    for timed in moves {
        // The narrowest group it fits in, whatever their order.
        let fits = groups.iter().enumerate().filter(|(_, (_, below))| value(timed) < *below);
        let Some((index, _)) = fits.min_by_key(|(_, (_, below))| *below) else { continue };
        found[index].of += 1;
        found[index].slips += u32::from(timed.is_slip);
    }
    found.retain(|rate| rate.of >= ENOUGH);
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ten seconds for each move of White, one for each of Black.
    fn clocks(moves: u32) -> String {
        let pairs = (1..=moves).map(|n| format!("{} {}", 600_000 - n * 10_000, 600_000 - n * 1000));
        pairs.collect::<Vec<_>>().join(" ")
    }

    const SLIP: &str = "4k3/8/8/8/8/8/4P3/4K3 w - - 0 12";

    #[test]
    fn times_your_moves_after_the_opening() {
        let white = timed("white", "600", &clocks(12), SLIP);
        assert_eq!(
            white,
            [
                Timed { spent: 10_000, left: 83, is_slip: false },
                Timed { spent: 10_000, left: 81, is_slip: true },
            ]
        );
        let black = timed("black", "600+2", &clocks(12), "");
        assert_eq!(black[1], Timed { spent: 3_000, left: 98, is_slip: false });
    }

    #[test]
    fn leaves_out_clocks_it_cannot_read() {
        for control in ["1/86400", "40/7200:3600", "0+1", "-", ""] {
            assert_eq!(timed("white", control, &clocks(12), ""), []);
        }
        assert_eq!(timed("white", "600", &clocks(5), ""), []);
        assert_eq!(timed("white", "600", "", ""), []);
    }

    #[test]
    fn puts_each_move_in_the_narrowest_group() {
        let quick = |is_slip| Timed { spent: 1_999, left: 9, is_slip };
        let long = || Timed { spent: 60_000, left: 100, is_slip: false };
        let mut moves: Vec<_> = (0..ENOUGH).map(|index| quick(index < 4)).collect();
        moves.extend((0..ENOUGH).map(|_| long()));
        moves.push(Timed { spent: 4_000, left: 30, is_slip: true });
        let read = |rates: Vec<Rate>| -> Vec<_> {
            rates.into_iter().map(|rate| (rate.name, rate.slips, rate.of)).collect()
        };
        let row = |name: &str, slips| (name.to_owned(), slips, ENOUGH);
        assert_eq!(read(rates(&SPENT, &moves, |m| m.spent)), [row("2s", 4), row("longer", 0)]);
        assert_eq!(read(rates(&LEFT, &moves, |m| m.left)), [row("more", 0), row("tenth", 4)]);
    }
}
