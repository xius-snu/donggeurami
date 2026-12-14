//! Ground Slam on the server (since 2026-12-13; Hajun's sheet: "ur player
//! character will jump/lunge toward the center of where u aimed it at and
//! on landing, it will flatten every enemy character in that radius for 2
//! seconds. you cannot escape by jumping, but u can escape if u used leap
//! potion and jumped"; and later that night, "groundslam should deal some
//! damage too like maybe 20dmg"). Its rules are
//! `roundtown_net::bridge_wars::black::slam`'s.
//!
//! A person's device asks it as `Use::Slam { heading, far }`, and a bot's
//! brain as `Order::black`; [`Game::use_black`] hands either to
//! [`Game::use_slam`], which works out the leap from where the server has
//! the slammer's feet ([`Leap::aimed`], over the game's own map of the
//! ground and the bridges, `nav`) and keeps it ([`State`]).
//!
//! **A person's body is their device's to fly**, as it is theirs to walk:
//! their device alone is told the leap is on ([`Tell::Slam`]: where it
//! comes down and when), flies the body there along the same arc and tells
//! the server where it is as it goes, fifteen times a second, as ever. A
//! leap is a rise the move check lets through, as the fountain's throw and
//! a leap potion's jump are (`players::Pace`; a test there flies one). A
//! seat of the computer's is flown here, frame by frame ([`Game::slam_step`]),
//! its brain not stepped meanwhile (`Game::fight`), and put down where it
//! comes down (`Squad::carried`).
//!
//! **The landing is the server's** ([`Game::slam_step`]): it knows when and
//! where from the ask, and lays down whoever is there then
//! ([`slam::lands_on`]), the 20 off each player and walking unit through
//! the function every other damage goes through ([`Game::hurt_by`],
//! `Units::hurt`); everyone else in the game is told it came down
//! ([`Tell::Slammed`]), for its ring. In the air the slammer uses nothing
//! (`hear`'s `Ask::Use`), throws no punch (their device's own), is hurt as
//! anyone and knocked nowhere (their device lets go of what a knock left it
//! as the leap ends; the computer's is put where the leap has it). Killed
//! or laid down in the air, the leap is over where they are, and nobody is
//! laid down for it.

use roundtown_net::bridge_wars::black::slam::{self, Leap, SLAM_DAMAGE, SLAM_FLAT};
use roundtown_net::bridge_wars::units::UnitKind;

use super::super::*;

/// What a game keeps of its Ground Slams: every one in the air, and, for
/// reading a game back by, how many leapt, how many came down, and how
/// many bodies (players, zombies and walking units) they laid down.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    flights: Vec<Flight>,
    pub(in crate::arena) counts: [u32; 3],
}

/// One Ground Slam in the air: whose, its way, and how long it has been
/// going, in seconds.
#[derive(Clone, Copy, Debug)]
struct Flight {
    seat: usize,
    leap: Leap,
    age: f32,
}

/// What of a Ground Slam its room is told, out of `Game::events`.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    /// The one in `seat` has left the ground, to come down at `to` in
    /// `secs`: their device is told to fly them there, a person's.
    Leapt { seat: usize, to: Vec3, secs: f32 },
    /// The one in `seat` has come down at `at`: everyone else is told, for
    /// the ring.
    Landed { seat: usize, at: Vec3 },
}

impl Game {
    /// The one in `seat`, standing at `at`, has aimed a Ground Slam
    /// `heading` (radians, as a plank heads), to come down `far` metres off
    /// (within `SLAM_NEAREST` to `SLAM_FURTHEST`, as the device clamps it,
    /// and clamped again here). Whether it was used: one comes off their
    /// buttons, and they leave the ground. Called only while the fight is
    /// on, for someone alive and not lying flat or asleep who holds one,
    /// every number in it a number ([`Game::use_black`]); and refused here,
    /// nothing spent, to whoever is in the air on one already, held by a
    /// trap, or driving an RC car (the integrator's: "It cannot be begun
    /// while you lie flat, sleep, are held by a trap, drink or drive"; a
    /// person's drink is their device's, which puts the potion down as the
    /// aim is taken up, `utility`); and to whoever it would carry more than
    /// `SLAM_CLIMB` up onto where it comes down, fallen deep past an edge
    /// ([`Leap::climbs_too_far`], the slam checker's, 2026-12-13).
    pub(in crate::arena) fn use_slam(&mut self, seat: usize, at: Vec3, heading: f32, far: f32) -> bool {
        if seat >= ARENA_SEATS
            || self.slamming(seat)
            || self.snares.hold(seat).is_some()
            || !self.units.owned(seat, UnitKind::Car).is_empty()
        {
            return false;
        }
        let nav = &self.nav;
        let leap = Leap::aimed(at, heading, far, |across| nav.ground(across));
        if leap.climbs_too_far() || !self.outfits.spend(seat, Utility::Slam) {
            return false;
        }
        self.black.slam.flights.push(Flight { seat, leap, age: 0.0 });
        self.black.slam.counts[0] += 1;
        if self.bot[seat] {
            self.yaw[seat] = leap.heading();
        }
        info!(
            "Bridge Wars game {}: seat {seat} leapt from {:.1} to {:.1}, {:.2} s",
            self.id, leap.from, leap.to, leap.secs
        );
        self.events.push(Event::Black(super::Happened::Slam(Happened::Leapt {
            seat,
            to: leap.to,
            secs: leap.secs,
        })));
        true
    }

    /// Whether whoever is in `seat` is in the air on a Ground Slam: they
    /// use nothing meanwhile, and the computer's brain for them is not
    /// stepped (`Game::fight`).
    pub(in crate::arena) fn slamming(&self, seat: usize) -> bool {
        self.black.slam.flights.iter().any(|flight| flight.seat == seat)
    }

    /// Whoever is in `seat` is in the air on a Ground Slam no longer, and
    /// it comes down on nobody: something else carries them from here, a
    /// Life Grip's pull ([`Game::use_grip`]). The integrator's, at the
    /// merge of the two (2026-12-14), as the slam's checker left it: the
    /// two flights would have put one body in two places, and the slam
    /// still have come down where its slammer no longer was.
    pub(in crate::arena) fn slam_cut(&mut self, seat: usize) {
        self.black.slam.flights.retain(|flight| flight.seat != seat);
    }

    /// A frame of the fight, `dt` seconds, for its Ground Slams: each in
    /// the air goes on, a seat of the computer's flown along it; one whose
    /// slammer has died or been laid down is over where they are; and one
    /// that has come down lays down whoever is there ([`Game::slam_down`]).
    pub(in crate::arena) fn slam_step(&mut self, dt: f32) {
        for mut flight in std::mem::take(&mut self.black.slam.flights) {
            let seat = flight.seat;
            if !self.playing() || !self.alive(seat) {
                continue;
            }
            if self.flat[seat] > 0.0 {
                // Laid down in the air (by a bus, or another's slam): the
                // computer's comes down to the floor under where it is,
                // as anyone laid down does.
                if self.brained(seat) {
                    self.squad.carried(seat, self.at[seat], self.yaw[seat], self.elapsed);
                }
                debug!("Bridge Wars game {}: seat {seat}'s slam is cut short, laid down in the air", self.id);
                continue;
            }
            flight.age += dt;
            if self.bot[seat] {
                self.at[seat] = flight.leap.at(flight.age);
                self.yaw[seat] = flight.leap.heading();
                if self.brained(seat) {
                    self.squad.carried(seat, self.at[seat], self.yaw[seat], self.elapsed);
                } else {
                    let mind = &mut self.minds[seat];
                    mind.shove = Vec2::ZERO;
                    mind.lift = 0.0;
                }
            }
            if flight.leap.down(flight.age) {
                self.slam_down(seat, flight.leap.to);
            } else {
                self.black.slam.flights.push(flight);
            }
        }
    }

    /// The Ground Slam of whoever is in `seat` has come down at `at`: every
    /// enemy character there ([`slam::lands_on`]) lies flat
    /// [`SLAM_FLAT`], each player and walking unit hurt [`SLAM_DAMAGE`]
    /// first, players through their shields, the slammer's kill if it
    /// kills ([`Game::hurt_by`], `Weapon::Slam`), whoever slept woken by it
    /// and lying flat instead; sudden death's zombies laid down alone, as
    /// nothing hurts one. Knocked, nobody. Whoever was unseen and laid
    /// someone down is seen again, as for any attack. The room is told.
    fn slam_down(&mut self, seat: usize, at: Vec3) {
        let team = arena_team(seat);
        let mut laid = 0;
        for victim in 0..self.seats.len() {
            if victim == seat || !self.alive(victim) || !self.present[victim] {
                continue;
            }
            let zombie = self.zombie(victim).is_some();
            let feet = self.at[victim];
            let leaping = !zombie && self.outfits.kit(victim).leaping(self.elapsed);
            let their = (!zombie).then(|| arena_team(victim));
            if !slam::lands_on(team, at, their, feet, leaping, self.nav.ground(feet.xz())) {
                continue;
            }
            if !zombie {
                let damage = self.outfits.through(victim, SLAM_DAMAGE);
                if !self.hurt_by(victim, seat, damage, Weapon::Slam) {
                    laid += 1;
                    continue;
                }
            }
            if self.lay_down(victim, Down::Slammed, SLAM_FLAT) {
                laid += 1;
            }
        }
        // The walking units of other teams (a Knight, a Graveyard's
        // zombie), as players: a Knight leapt off the ground on its
        // owner's potion out of its way too (its owner's drinks are its
        // own, the integrator's).
        let walkers: Vec<(u32, u8, Vec3, bool)> = self
            .units
            .all()
            .iter()
            .filter(|unit| unit.kind.walks())
            .map(|unit| {
                let leaping = unit.kind == UnitKind::Knight && self.outfits.kit(usize::from(unit.owner)).leaping(self.elapsed);
                (unit.id, unit.team(), unit.at(), leaping)
            })
            .collect();
        for (id, their, feet, leaping) in walkers {
            if !slam::lands_on(team, at, Some(their), feet, leaping, self.nav.ground(feet.xz())) {
                continue;
            }
            laid += 1;
            if self.hurt_unit(id, SLAM_DAMAGE, Some(seat)).is_none_or(|hurt| hurt.ended) {
                continue;
            }
            self.units.lay(id, Down::Slammed, SLAM_FLAT);
            if let Some(unit) = self.units.get_mut(id) {
                unit.body.shove = Vec2::ZERO;
                unit.body.lift = unit.body.lift.min(0.0);
            }
        }
        if laid > 0 {
            self.outfits.reveal(seat);
        }
        self.black.slam.counts[1] += 1;
        self.black.slam.counts[2] += laid;
        info!("Bridge Wars game {}: seat {seat}'s slam came down at {at:.1}, laying down {laid}", self.id);
        self.events.push(Event::Black(super::Happened::Slam(Happened::Landed { seat, at })));
    }
}

/// Tells the room what a Ground Slam has done: the slammer's device, a
/// person's in the room, that its leap is on; and everyone else's in the
/// room, as for a sentry's shot (`arena::flush`), that it has come down.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (commands, now);
    let room = game.room();
    let device = |seat: usize, bodies: &Bodies| -> Option<Entity> {
        if seat >= game.seats.len().min(ARENA_SEATS) || game.bot[seat] || game.vacant[seat] || game.gone[seat] {
            return None;
        }
        let (body, ..) = bodies.get(game.seats[seat]).ok()?;
        (body.room == room).then_some(body.client).flatten()
    };
    match happened {
        Happened::Leapt { seat, to, secs } => {
            if let Some(client) = device(seat, bodies) {
                tell(tells, client, Tell::Slam { to: to.to_array(), secs });
            }
        }
        Happened::Landed { seat, at } => {
            for other in (0..ARENA_SEATS).filter(|&other| other != seat) {
                if let Some(client) = device(other, bodies) {
                    tell(
                        tells,
                        client,
                        Tell::Slammed {
                            seat: seat as u8,
                            at: at.to_array(),
                        },
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::{full_game, risen};
    use super::*;
    use roundtown_net::bridge_wars::black::slam::{SLAM_RADIUS, slam_secs};
    use roundtown_net::bridge_wars::units::UnitEnd;
    use roundtown_net::{Kit, arrival};

    const FRAME: f32 = 1.0 / 30.0;
    /// Where seat 0 stands, on its island clear of its anchor and its
    /// stands, as the traps' tests have it.
    const FROM: Vec3 = Vec3::new(-6.0, ISLAND_TOP, 132.0);

    /// A game in the fight with nobody moving but by the test: everyone a
    /// person, each where they arrive on their island, seat 0 at [`FROM`]
    /// with two Ground Slams.
    fn quiet() -> Game {
        let mut game = full_game();
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = false;
            game.at[seat] = arrival(Venue::Arena(ArenaMap::Town), seat).0.with_y(ISLAND_TOP);
        }
        game.at[0] = FROM;
        game.outfits.kits[0] = Kit::default().holding(Utility::Slam, 2);
        game.events.clear();
        game
    }

    /// [`FROM`] and `off` across the ground from it.
    fn by(off: Vec2) -> Vec3 {
        FROM + Vec3::new(off.x, 0.0, off.y)
    }

    /// Frames of the fight for `secs`.
    fn play(game: &mut Game, secs: f32) {
        let mut gone = 0.0;
        while gone < secs {
            game.step(FRAME);
            gone += FRAME;
        }
    }

    /// What of the Ground Slam's own is waiting to be told, taken out.
    fn told(game: &mut Game) -> Vec<Happened> {
        let (mine, rest): (Vec<Event>, Vec<Event>) =
            std::mem::take(&mut game.events).into_iter().partition(|event| matches!(event, Event::Black(black::Happened::Slam(_))));
        game.events = rest;
        mine.into_iter()
            .filter_map(|event| match event {
                Event::Black(black::Happened::Slam(happened)) => Some(happened),
                _ => None,
            })
            .collect()
    }

    /// The chat's kills, taken out.
    fn kills(game: &mut Game) -> Vec<Feed> {
        let (feeds, rest): (Vec<Event>, Vec<Event>) =
            std::mem::take(&mut game.events).into_iter().partition(|event| matches!(event, Event::Feed(Feed::Killed { .. })));
        game.events = rest;
        feeds
            .into_iter()
            .filter_map(|event| match event {
                Event::Feed(feed) => Some(feed),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn a_person_s_slam_is_spent_and_their_device_told_and_it_lays_down_and_hurts_the_enemies_where_it_comes_down() {
        let mut game = quiet();
        // 6 m up the screen from seat 0: seat 1 (team 1) where it comes
        // down, seat 2 (team 2) 2.5 m off it, seat 4 (seat 0's teammate)
        // on it, seat 3 (team 3) 4 m off it.
        let down = by(Vec2::new(0.0, -6.0));
        game.at[1] = down;
        game.at[2] = down + Vec3::new(2.5, 0.0, 0.0);
        game.at[4] = down + Vec3::new(-1.0, 0.0, 0.0);
        game.at[3] = down + Vec3::new(0.0, 0.0, -4.0);
        // Seat 2 has a shield: it takes less.
        game.outfits.kits[2].shield = 2;
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 6.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Slam), 1, "one spent");
        let leap = match told(&mut game).as_slice() {
            [Happened::Leapt { seat: 0, to, secs }] => (*to, *secs),
            other => panic!("{other:?}"),
        };
        assert!(leap.0.distance(down) < 0.05 && (leap.1 - slam_secs(6.0)).abs() < 1e-4, "{leap:?}");
        assert!(game.slamming(0));
        // In the air, nobody is down yet, and a second is refused while
        // the first is on: nothing spent.
        play(&mut game, leap.1 - 0.1);
        assert!(game.slamming(0) && game.down(1).is_none());
        assert!(!game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 6.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Slam), 1);
        play(&mut game, 0.2);
        assert!(!game.slamming(0));
        assert_eq!(told(&mut game).len(), 1, "come down, once");
        // Down, flat for 2 s, the 20 off; less through a shield; the
        // teammate and whoever is beyond the ring as they were.
        assert_eq!((game.down(1), game.down(2)), (Some(Down::Slammed), Some(Down::Slammed)));
        assert!((game.flat[1] - SLAM_FLAT).abs() < 0.1, "{}", game.flat[1]);
        assert!((game.health[1] - (HEALTH - SLAM_DAMAGE)).abs() < 0.1, "{}", game.health[1]);
        assert!(game.health[2] > game.health[1] + 0.5, "{} through a shield", game.health[2]);
        assert_eq!((game.down(3), game.down(4)), (None, None));
        assert_eq!((game.health[3], game.health[4]), (HEALTH, HEALTH));
        assert_eq!(game.last_hit[1].map(|(by, _, with)| (by, with)), Some((0, Weapon::Slam)));
        assert_eq!(game.black.slam.counts, [1, 1, 2]);
        // Up again after its 2 s.
        play(&mut game, SLAM_FLAT + 0.1);
        assert_eq!(game.down(1), None);
    }

    #[test]
    fn a_computer_s_slam_flies_its_body_there_and_its_brain_not_meanwhile_and_puts_it_down_there() {
        let mut game = full_game();
        // Seat 1, the computer's, with one, and seat 2 where it comes down.
        let from = game.at[1];
        let ground = game.nav.ground(from.xz()).expect("its island");
        let from = from.with_y(ground);
        game.at[1] = from;
        game.squad.carried(1, from, 0.0, game.elapsed);
        game.outfits.kits[1] = Kit::default().holding(Utility::Slam, 1);
        let heading = 0.7;
        let aimed = Leap::aimed(from, heading, 5.0, |across| game.nav.ground(across));
        game.at[2] = aimed.to;
        game.bot[2] = false;
        game.events.clear();
        // As its brain's order would ask it (`play_bot`).
        assert!(game.use_black(1, from, Use::Slam { heading, far: 5.0 }));
        assert_eq!(game.outfits.kit(1).held(Utility::Slam), 0);
        assert!(matches!(told(&mut game).as_slice(), [Happened::Leapt { seat: 1, .. }]));
        // Halfway, it is up the arc, over its way, where the leap has it.
        let half = (aimed.secs / 2.0 / FRAME).round() as usize;
        for _ in 0..half {
            game.step(FRAME);
        }
        let middle = game.at[1];
        let meant = aimed.at(half as f32 * FRAME);
        assert!(middle.y > from.y + 2.0, "{middle}");
        assert!(middle.distance(meant) < 0.01, "{middle} {meant}");
        assert!(game.squad.bot(1).is_some_and(|bot| bot.body.at == middle), "its brain's body with it");
        // Down where it was aimed, the frame it comes down.
        while game.slamming(1) {
            game.step(FRAME);
        }
        assert!(game.at[1].distance(aimed.to) < 0.01, "{} by {}", game.at[1], aimed.to);
        assert!(game.squad.bot(1).is_some_and(|bot| bot.body.at == aimed.to));
        assert_eq!(game.down(2), Some(Down::Slammed));
        assert_eq!(game.last_hit[2].map(|(by, _, with)| (by, with)), Some((1, Weapon::Slam)));
    }

    /// The whole checker's (2026-12-14): a computer's seat that has slammed
    /// walks on from where it came down (`Squad::carried`).
    #[test]
    fn a_computer_s_seat_walks_on_from_where_its_slam_came_down() {
        let mut game = full_game();
        let from = game.at[1];
        let from = from.with_y(game.nav.ground(from.xz()).expect("its island"));
        game.at[1] = from;
        game.squad.carried(1, from, 0.0, game.elapsed);
        game.outfits.kits[1] = Kit::default().holding(Utility::Slam, 1);
        assert!(game.use_black(1, from, Use::Slam { heading: 0.7, far: 5.0 }));
        while game.slamming(1) {
            game.step(FRAME);
        }
        let down = game.at[1];
        let mut furthest = 0.0f32;
        for _ in 0..(8.0 / FRAME) as usize {
            game.step(FRAME);
            if !game.alive(1) {
                break;
            }
            furthest = furthest.max(game.at[1].xz().distance(down.xz()));
        }
        assert!(furthest > 2.0, "{furthest} m from {down} in 8 s, now at {}", game.at[1]);
    }

    #[test]
    fn a_computer_s_slam_into_the_void_comes_down_as_high_as_it_left_and_falls_on_to_its_death() {
        let mut game = full_game();
        let from = game.at[1];
        let from = from.with_y(game.nav.ground(from.xz()).expect("its island"));
        game.at[1] = from;
        game.squad.carried(1, from, 0.0, game.elapsed);
        game.outfits.kits[1] = Kit::default().holding(Utility::Slam, 1);
        // Some way from where it stands with nothing under its landing, nor
        // within two metres of it: a body that comes down a step off an
        // edge is back on it at once, as one of the computer's players that
        // oversteps is (the integrator's, 2026-12-14: on the town's map of
        // that night the island in the void is 7.2 m out, and the first
        // heading with void under it came down 0.96 m off its rim).
        let heading = (0..64)
            .map(|step| step as f32 * std::f32::consts::TAU / 64.0)
            .find(|&heading| {
                let leap = Leap::aimed(from, heading, 10.0, |across| game.nav.ground(across));
                let clear = |at: Vec2| game.nav.ground(at).is_none();
                clear(leap.to.xz())
                    && (0..8).all(|side| {
                        let turn = side as f32 * std::f32::consts::TAU / 8.0;
                        clear(leap.to.xz() + Vec2::new(turn.cos(), turn.sin()) * 2.0)
                    })
            });
        let Some(heading) = heading else {
            // Seat 1 stands too far in from every edge to leap off it: go
            // to its edge first.
            panic!("no void within 10 m of {from}");
        };
        let leap = Leap::aimed(from, heading, 10.0, |across| game.nav.ground(across));
        assert_eq!(leap.to.y, from.y, "as high as it left, over the void");
        assert!(game.use_black(1, from, Use::Slam { heading, far: 10.0 }));
        while game.slamming(1) {
            game.step(FRAME);
        }
        assert!(game.at[1].distance(leap.to) < 0.01);
        play(&mut game, 4.0);
        assert!(!game.alive(1), "fallen into the void");
    }

    #[test]
    fn a_slam_kills_as_the_slammer_s_said_by_the_slam_wakes_a_sleeper_and_lays_down_zombies_unhurt_and_walkers_hurt() {
        let mut game = quiet();
        let down = by(Vec2::new(0.0, -5.0));
        // Seat 1 with 15 left, on the spot: killed, the slammer's.
        game.at[1] = down;
        game.health[1] = 15.0;
        // Seat 3 asleep 1 m off it: woken by the 20, and flat instead.
        game.at[3] = down + Vec3::X;
        assert!(game.lay_down(3, Down::Asleep, 5.0));
        game.events.clear();
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        // Two frames before it comes down (whatever walks, walks): a
        // Knight of seat 2's, a Graveyard's zombie of seat 5's (team 1)
        // with 15 left, and seat 0's own teammate's Knight.
        let frames = (slam_secs(5.0) / FRAME).floor() as usize - 2;
        for _ in 0..frames {
            game.step(FRAME);
        }
        assert!(game.slamming(0));
        let knight = game.make_unit(UnitKind::Knight, 2, down + Vec3::Z, 0.0, 80.0);
        let ghoul = game.make_unit(UnitKind::Ghoul, 5, down - Vec3::Z, 0.0, 15.0);
        let own = game.make_unit(UnitKind::Knight, 4, down + Vec3::new(1.0, 0.0, 1.0), 0.0, 80.0);
        let mut ends = Vec::new();
        for _ in 0..6 {
            game.step(FRAME);
            ends.extend(game.ended.iter().map(|end| (end.id, end.why, end.by)));
        }
        assert!(!game.slamming(0));
        assert!(!game.alive(1));
        assert_eq!(kills(&mut game), vec![Feed::Killed { seat: 1, by: 0, with: Weapon::Slam }]);
        assert_eq!(game.kills[0], 1);
        assert_eq!(game.down(3), Some(Down::Slammed), "woken by it, and flat instead");
        assert!((game.health[3] - (HEALTH - SLAM_DAMAGE)).abs() < 0.1);
        let unit = game.units.get(knight).expect("standing");
        assert_eq!((unit.down(), unit.health), (Some(Down::Slammed), 80.0 - SLAM_DAMAGE));
        assert_eq!(ends, vec![(ghoul, UnitEnd::Killed, Some(0))]);
        let own = game.units.get(own).expect("standing");
        assert_eq!((own.down(), own.health), (None, 80.0));
    }

    #[test]
    fn a_slam_lays_down_sudden_death_s_zombies_and_hurts_none() {
        let mut game = quiet();
        risen(&mut game, 1);
        let zombie = ARENA_SEATS;
        let (at, health) = (game.at[zombie], game.health[zombie]);
        // Come down a metre off where it stands (`slam_down`, as a leap
        // ends): flat, and as whole as it was.
        game.slam_down(0, at + Vec3::X);
        assert_eq!(game.down(zombie), Some(Down::Slammed));
        assert_eq!(game.health[zombie], health, "nothing hurts a zombie");
        assert!(kills(&mut game).is_empty());
    }

    #[test]
    fn a_leap_potion_off_the_ground_is_out_of_its_way_and_a_plain_jump_is_not() {
        let mut game = quiet();
        let down = by(Vec2::new(0.0, -5.0));
        let ground = game.nav.ground(down.xz()).expect("seat 0's island");
        // Seat 1 jumped, 1.2 m up, no potion: down all the same. Seat 2
        // on a leap potion and 3 m up: neither flat nor hurt. Seat 3 on a
        // leap potion, its feet on the ground: down.
        game.at[1] = down.with_y(ground + 1.2);
        game.at[2] = (down + Vec3::X).with_y(ground + 3.0);
        game.at[3] = (down - Vec3::X).with_y(ground);
        for seat in [2, 3] {
            game.outfits.kits[seat].leap_until = 300;
        }
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        play(&mut game, slam_secs(5.0) + 0.1);
        assert_eq!((game.down(1), game.down(2), game.down(3)), (Some(Down::Slammed), None, Some(Down::Slammed)));
        assert_eq!(game.health[2], HEALTH);
    }

    #[test]
    fn a_slam_is_refused_and_nothing_spent_while_held_driving_lying_down_or_dead_and_its_leap_is_over_at_a_death_or_a_fall_flat() {
        // Held by a trap of seat 1's, thrown at where seat 0 stands.
        let mut game = quiet();
        game.outfits.kits[1] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(1, by(Vec2::new(0.0, 6.0)), 0.0, 6.0));
        for _ in 0..240 {
            if game.snares.hold(0).is_some() {
                break;
            }
            game.snare(1.0 / 60.0);
        }
        assert!(game.snares.hold(0).is_some(), "the trap never shut");
        assert!(!game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Slam), 2);
        let mut game = quiet();
        // Driving an RC car of their own.
        let car = game.make_unit(UnitKind::Car, 0, by(Vec2::Y), 0.0, 40.0);
        assert!(!game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Slam), 2);
        game.end_unit(car, UnitEnd::Ended, None);
        // Lying flat, or asleep.
        for kind in [Down::Slammed, Down::RunOver, Down::Asleep] {
            let mut game = quiet();
            assert!(game.lay_down(0, kind, 3.0));
            assert!(!game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }), "{kind:?}");
            assert_eq!(game.outfits.kit(0).held(Utility::Slam), 2);
        }
        // Killed in the air: over, nobody laid down, nothing told of a
        // landing; the one spent spent.
        let mut game = quiet();
        let down = by(Vec2::new(0.0, -5.0));
        game.at[1] = down;
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        play(&mut game, 0.2);
        game.die(0);
        play(&mut game, 1.0);
        assert!(!game.slamming(0));
        assert_eq!(game.down(1), None);
        assert!(told(&mut game).iter().all(|happened| matches!(happened, Happened::Leapt { .. })));
        // Laid down in the air (a bus, another's slam): over where they
        // are.
        let mut game = quiet();
        game.at[1] = down;
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        play(&mut game, 0.2);
        assert!(game.lay_down(0, Down::RunOver, 3.0));
        play(&mut game, 1.0);
        assert!(!game.slamming(0));
        assert_eq!(game.down(1), None);
        // Dead, nothing (`use_black`'s own).
        let mut game = quiet();
        game.die(0);
        assert!(!game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
    }

    #[test]
    fn a_slam_in_the_air_at_the_game_s_end_is_over_and_nothing_is_left() {
        let mut game = quiet();
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 10.0 }));
        play(&mut game, 0.2);
        game.stage = ArenaStage::Over {
            winner: None,
            places: [1; ARENA_TEAMS],
            kills: [0; ARENA_SEATS],
        };
        game.slam_step(FRAME);
        assert!(!game.slamming(0) && game.black.slam.flights.is_empty());
    }

    #[test]
    fn whoever_is_just_beyond_the_ring_is_not_laid_down() {
        let mut game = quiet();
        let down = by(Vec2::new(0.0, -5.0));
        game.at[1] = down + Vec3::X * (SLAM_RADIUS + 0.6);
        assert!(game.use_black(0, FROM, Use::Slam { heading: 0.0, far: 5.0 }));
        play(&mut game, slam_secs(5.0) + 0.1);
        assert_eq!((game.down(1), game.health[1]), (None, HEALTH));
    }

    /// Over the void beside where `from` stands, a metre past its edge:
    /// the way out to it from `from`, and that point across the ground.
    fn past_the_edge(game: &Game, from: Vec3) -> (f32, Vec2) {
        (0..64)
            .map(|step| step as f32 * std::f32::consts::TAU / 64.0)
            .find_map(|heading| {
                let way = Vec2::new(-heading.sin(), -heading.cos());
                (1..60)
                    .map(|step| from.xz() + way * (step as f32 * 0.5))
                    .find(|&at| game.nav.ground(at).is_none())
                    .map(|edge| (heading, edge + way))
            })
            .expect("no void beside its island")
    }

    #[test]
    fn a_slam_begun_far_under_where_it_would_come_down_is_refused_for_a_person_and_a_computer_alike_and_nothing_spent() {
        // Checker's finding 1 (2026-12-13): someone knocked off their
        // island and falling, 12 m under its top over the void, aims a
        // slam back onto it, 4 m off. A person's device could never fly
        // that rise past the move check (`players`), so the server would
        // lay people down where they never got; and a computer's seat,
        // flown by the server, would climb out of the void. Refused for
        // both, nothing spent; from a little under the top, a leap back
        // up onto it as before.
        let mut game = full_game();
        let from = game.at[1].with_y(game.nav.ground(game.at[1].xz()).expect("its island"));
        let (out, over) = past_the_edge(&game, from);
        let back = out + std::f32::consts::PI;
        for seat in [1, 0] {
            game.bot[seat] = seat == 1;
            game.outfits.kits[seat] = Kit::default().holding(Utility::Slam, 2);
            let deep = Vec3::new(over.x, from.y - 12.0, over.y);
            let leap = Leap::aimed(deep, back, 4.0, |across| game.nav.ground(across));
            assert!(game.nav.ground(leap.to.xz()).is_some(), "aimed onto the island: {leap:?}");
            game.at[seat] = deep;
            assert!(!game.use_black(seat, deep, Use::Slam { heading: back, far: 4.0 }), "seat {seat}");
            assert!(!game.slamming(seat));
            assert_eq!(game.outfits.kit(seat).held(Utility::Slam), 2, "seat {seat}: nothing spent");
            // A metre and a half under the top, falling past its edge: back
            // up onto it.
            let near = deep.with_y(from.y - 1.5);
            game.at[seat] = near;
            assert!(game.use_black(seat, near, Use::Slam { heading: back, far: 4.0 }), "seat {seat}");
            assert_eq!(game.outfits.kit(seat).held(Utility::Slam), 1);
        }
    }
}
