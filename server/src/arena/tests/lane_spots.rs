//! Where the computer's players stand, second by second, in whole games
//! of theirs (`many_games_of_bots`): kept for the first ten minutes of each
//! game and, with `RT_SPOTS_OUT=<file>` set, written out for a picture of
//! where they spend their time (Hajun, 2026-12-14, of the town's map: "the
//! bots are soo rarely seen around the center"). With `RT_LAND_OUT=<file>`
//! the map's own land is written too, a letter a metre, to draw under it.
//! Beside each place, what the bot was about there (its goal, as a number:
//! [`about`]) and whether it was in a fight, to say what they do on the
//! road. Nothing is counted or said here: the picture is drawn from the
//! files.

use roundtown_net::bots::Goal;
use roundtown_net::nav::{Grid, Region};

use super::*;

/// How long of each game is kept, in seconds.
const KEPT: f32 = 600.0;

/// Where everyone stood in one game: (second, seat, x, z, what it was
/// about, whether in a fight), a seat's while it lives, to the nearest
/// metre.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    spots: Vec<(u16, u8, i16, i16, u8, bool)>,
}

/// A goal as a number, for the file: 0 idle, 1 on its pad, 2 to a shop, 3
/// laying a bridge, 4 fetching from a pad, 5 defending, 6 on guard, 7
/// getting away, 8 on a raid, 9 hunting, 10 out to look about.
fn about(goal: Goal) -> u8 {
    match goal {
        Goal::Idle => 0,
        Goal::Collect => 1,
        Goal::Shop(_) => 2,
        Goal::Lay(..) => 3,
        Goal::Fetch(..) => 4,
        Goal::Defend => 5,
        Goal::Guard => 6,
        Goal::Retreat => 7,
        Goal::Raid(_) => 8,
        Goal::Hunt => 9,
        Goal::Scout(_) => 10,
    }
}

/// What is kept from frame to frame of one game: when the next look is.
pub(super) struct Watch {
    next: f32,
    on: bool,
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(_game: &Game, _told: &mut Told) -> Self {
        Self { next: 0.0, on: std::env::var_os("RT_SPOTS_OUT").is_some() }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        if !self.on || game.elapsed < self.next || game.elapsed > KEPT {
            return;
        }
        self.next += 1.0;
        for seat in 0..ARENA_SEATS {
            if !game.alive(seat) {
                continue;
            }
            if let Some(bot) = game.squad.bot(seat) {
                let at = game.at[seat];
                told.spots.push((
                    game.elapsed as u16,
                    seat as u8,
                    at.x.round() as i16,
                    at.z.round() as i16,
                    about(bot.goal()),
                    bot.stance().is_some(),
                ));
            }
        }
    }

    /// As the game ends.
    pub(super) fn over(&mut self, _game: &Game, _told: &mut Told) {}
}

/// Writes out where they stood over `games` (`RT_SPOTS_OUT`), and the land
/// of `map` (`RT_LAND_OUT`): `.` nothing, `T` a team's island, `S` a
/// smaller one, `M` the middle, `C` the island in the void, `o` any other
/// land (a pocket, a landing, a stone, a step).
pub(super) fn tell(games: &[&Told], map: ArenaMap) {
    use std::fmt::Write as _;
    if let Some(path) = std::env::var_os("RT_SPOTS_OUT") {
        let mut out = String::from("game,second,seat,x,z,goal,fight\n");
        for (game, told) in games.iter().enumerate() {
            for (second, seat, x, z, goal, fight) in &told.spots {
                let _ = writeln!(out, "{game},{second},{seat},{x},{z},{goal},{}", u8::from(*fight));
            }
        }
        std::fs::write(&path, out).expect("RT_SPOTS_OUT");
    }
    if let Some(path) = std::env::var_os("RT_LAND_OUT") {
        let grid = Grid::arena(map);
        let mut out = String::new();
        for z in -175..=175 {
            for x in -175..=175 {
                out.push(match grid.region(Vec2::new(x as f32, z as f32)) {
                    None => '.',
                    Some(Region::Team(_)) => 'T',
                    Some(Region::Sapphire(_)) => 'S',
                    Some(Region::Middle) => 'M',
                    Some(Region::Core) => 'C',
                    Some(_) => 'o',
                });
            }
            out.push('\n');
        }
        std::fs::write(&path, out).expect("RT_LAND_OUT");
    }
}
