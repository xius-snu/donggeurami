//! What came of combos in whole games of the computer's players, one thing
//! used for another after it (Hajun's ask of 2026-12-16: "there should be
//! some combo plays as well sometimes, black market + blackmarket, or even
//! regular item + black market combos. sometimes.";
//! `roundtown_net::bots::black::combos`), for `many_games_of_bots`: of
//! each, how many lives meant to hold its other half with one, how many
//! first uses were meant as one, how many were played, and of those on
//! someone, how many of them were dead within a few seconds of it.

use roundtown_net::bots::{Squad, Tally};

/// The lines, each beginning "combos: ", over `games`.
pub(super) fn tell(games: &[&Tally]) {
    if games.is_empty() {
        return;
    }
    let count = games.len() as f32;
    let per = |sum: u32| sum as f32 / count;
    let sum = |pick: &dyn Fn(&Tally) -> u32| games.iter().map(|tally| pick(tally)).sum::<u32>();
    for (combo, name) in Squad::combo_names().iter().enumerate() {
        println!(
            "combos: {name}: the other half meant to be held {:.2} a game, both held {:.0} s a game, meant {:.2}, played {:.2}, of which dead of it {:.2}",
            per(sum(&|tally| tally.combos.paired[combo])),
            per(sum(&|tally| tally.combos.held[combo])) / 1000.0,
            per(sum(&|tally| tally.combos.meant[combo])),
            per(sum(&|tally| tally.combos.done[combo])),
            per(sum(&|tally| tally.combos.dead[combo])),
        );
    }
    let played = |tally: &Tally| tally.combos.done.iter().sum::<u32>();
    let with = games.iter().filter(|tally| played(tally) > 0).count();
    println!(
        "combos: played {:.2} a game in all, in {} games of {} ({:.0}%), the most in one {}; {:.2} darts a game thrown for a fireball; {:.2} lives a game meaning first to buy a pair saved for from a life before",
        per(sum(&played)),
        with,
        games.len(),
        100.0 * with as f32 / count,
        games.iter().map(|tally| played(tally)).max().unwrap_or(0),
        per(sum(&|tally| tally.combos.darts_for_fire)),
        per(sum(&|tally| tally.combos.saved)),
    );
    println!("combos: a pair saved for got {:.2} times a game", per(sum(&|tally| tally.combos.got)));
}
