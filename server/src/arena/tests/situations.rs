//! What the game as it stands had the computer's players buy at the Black
//! Market's stall (task 5 of its rework, later on 2026-12-15; Hajun: "the
//! ai should work with that 8 item version rather than 4 random";
//! `roundtown_net::bots::black::situations`), for `many_games_of_bots`:
//! of each of the eight, how many were wished and how many bought, by the
//! case that weighed them up most then, or none, their kind's leanings
//! alone; what was weighed down and ruled out; what they changed their
//! minds to at the stall; and how often they were keener to go there.

use roundtown_net::Utility;
use roundtown_net::bots::{Squad, Tally};

/// The eight, in the order of the nine (the Lucky Box, not sold, left
/// out), with the names the lines go by.
const EIGHT: [(usize, &str); 8] =
    [(0, "slam"), (1, "rc bomb"), (2, "dart"), (3, "emp"), (4, "graveyard"), (5, "knight"), (6, "giant"), (8, "lifeline")];

/// The lines, each beginning "situations: ", over `games`.
pub(super) fn tell(games: &[&Tally]) {
    if games.is_empty() {
        return;
    }
    let count = games.len() as f32;
    let per = |sum: u32| sum as f32 / count;
    let cases = Squad::situation_cases();
    let rows = cases.len() + 1;
    let sum = |pick: &dyn Fn(&Tally) -> u32| games.iter().map(|tally| pick(tally)).sum::<u32>();
    for (name, of) in [("wished", 0usize), ("bought", 1)] {
        let at = |tally: &Tally, row: usize, place: usize| if of == 0 { tally.situations.wished[row][place] } else { tally.situations.bought[row][place] };
        for &(place, thing) in &EIGHT {
            let all = sum(&|tally| (0..rows).map(|row| at(tally, row, place)).sum());
            let by: Vec<String> = (0..rows)
                .filter_map(|row| {
                    let n = sum(&|tally| at(tally, row, place));
                    let case = cases.get(row).copied().unwrap_or("its leanings alone");
                    (n > 0).then(|| format!("{case} {:.2}", per(n)))
                })
                .collect();
            println!("situations: {name} a game, {thing} {:.2}: {}", per(all), by.join(", "));
        }
    }
    let down: Vec<String> = EIGHT.iter().map(|&(place, thing)| format!("{thing} {:.2}", per(sum(&|tally| tally.situations.weighed_down[place])))).collect();
    let out: Vec<String> = EIGHT.iter().map(|&(place, thing)| format!("{thing} {:.2}", per(sum(&|tally| tally.situations.ruled_out[place])))).collect();
    println!("situations: wishes a game that weighed down {}; ruled out {}", down.join(", "), out.join(", "));
    let visits = sum(&|tally| tally.situations.at_the_stall);
    let changed = sum(&|tally| tally.situations.changed);
    let to: Vec<String> = EIGHT
        .iter()
        .filter_map(|&(place, thing)| {
            let n = sum(&|tally| tally.situations.changed_to[place]);
            (n > 0).then(|| format!("{thing} {:.2}", per(n)))
        })
        .collect();
    println!(
        "situations: at the stall {:.2} visits a game made up its mind again, {:.2} changed it ({:.0}%), to {}",
        per(visits),
        per(changed),
        100.0 * changed as f32 / visits.max(1) as f32,
        to.join(", ")
    );
    println!(
        "situations: thoughts of going to the stall a game keener for a case {:.1}, as the end comes {:.1}",
        per(sum(&|tally| tally.situations.keener)),
        per(sum(&|tally| tally.situations.late))
    );
    // (Whatever of the nine is not of the eight is never bought: the
    // Lucky Box, not sold since 2026-12-14.)
    let lucky = roundtown_net::bridge_wars::black::place_of(Utility::LuckyBox);
    assert_eq!(sum(&|tally| (0..rows).map(|row| tally.situations.bought[row][lucky]).sum()), 0, "a Lucky Box bought");
}
