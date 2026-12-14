//! EMP on the server (since 2026-12-13; Hajun's sheet: "on tap, a faint
//! purpleish 12m radius circle around you forms that everyone can see for
//! 8 seconds, and every enemy sentry, anchor lasers, traps, blindtraps that
//! ever get inside the emp radius are disabled until the 8 second timer is
//! up + 5 more second"). Its rules are
//! `roundtown_net::bridge_wars::black::emp`'s, which a device playing
//! offline goes by too.
//!
//! A person's device asks it as `Use::Emp`, and a bot's brain as
//! `Order::black`; [`Game::use_black`] hands either to [`Game::use_emp`],
//! which puts a ring round its presser (`Emps::press`), switches off at
//! once whatever of another team it reaches, and spends one off their
//! buttons. Each frame of the fight [`Game::emp_step`] sweeps every ring
//! round where its presser is now, switching off what it reaches until 13
//! s after its press (`Game::jams`, which the sentries, the lasers, the
//! traps and the blindness traps all ask), and takes it away at its time
//! or at its presser's death. Who has a ring round them is sent to the
//! whole room on the game's own entity ([`EmpRings`], by [`flush`]) as it
//! changes; what is off goes as `Jammed` with the rest of the game.

use roundtown_net::bridge_wars::black::emp::{EmpRings, Emps, Things};

use super::super::*;

/// What a game keeps of its EMPs: the rings round anyone now; and, for a
/// debug server's run with `RT_EMP_TRY` alone, whether what it puts
/// round each person to be switched off has been put ([`Game::emp_try`]).
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    emps: Emps,
    tried: bool,
}

/// What of an EMP its room is told, out of `Game::events`: who has a ring
/// round them now, every time that changes (a ring pressed, gone at its
/// time or with its presser).
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    Rings(EmpRings),
}

impl Game {
    /// The one in `seat`, standing at `at`, has pressed their EMP: a ring
    /// round them from now, what of another team it reaches off at once,
    /// one spent off their buttons, and the room told. Called only while
    /// the fight is on, for someone alive and not lying down who holds one,
    /// every number in it a number ([`Game::use_black`]); a person's device
    /// and a seat of the computer's alike. Never refused after that: it is
    /// the ring itself, whatever it reaches, even nothing (mine: as a
    /// Bedwars item is used up on use).
    pub(in crate::arena) fn use_emp(&mut self, seat: usize, at: Vec3) -> bool {
        let now = self.now();
        self.black.emp.emps.press(seat, now);
        // Where the server has them now, which is where they asked from.
        let _ = at;
        self.sweep_emps();
        self.outfits.spend(seat, Utility::Emp);
        debug!("Bridge Wars game {}: seat {seat} pressed an EMP at {at:.1}", self.id);
        self.tell_emp_rings();
        true
    }

    /// A frame of the fight, `dt` seconds, for its EMPs: each ring swept
    /// round where its presser is now, and gone at its time or with them.
    pub(in crate::arena) fn emp_step(&mut self, dt: f32) {
        let _ = dt;
        #[cfg(debug_assertions)]
        self.emp_try();
        if self.black.emp.emps.pulses().is_empty() {
            return;
        }
        if self.sweep_emps() {
            self.tell_emp_rings();
        }
    }

    /// Sweeps every ring ([`Emps::sweep`]) at the host's clock, its presser
    /// where the server has their feet while they are alive: whether one
    /// was taken away.
    fn sweep_emps(&mut self) -> bool {
        let now = self.now();
        let seats = self.seats.len().min(ARENA_SEATS);
        let at: Vec<Option<Vec3>> = (0..seats).map(|seat| self.alive(seat).then_some(self.at[seat])).collect();
        let things = Things {
            layout: self.layout(),
            sentries: &self.sentries,
            snares: &self.snares,
            anchors: &self.anchors,
        };
        self.black.emp.emps.sweep(now, &|seat| at.get(seat).copied().flatten(), &things, &mut self.jams)
    }

    /// The rings round anyone now, as the computer's players see them
    /// (`bots::View::pulses`, the `bots` lane's, 2026-12-14): whose each
    /// is, by seat, and how many seconds it still lasts. Everyone sees
    /// every ring.
    pub(in crate::arena) fn pulses_seen(&self) -> Vec<roundtown_net::bots::Pulse> {
        let now = self.now();
        self.black
            .emp
            .emps
            .pulses()
            .iter()
            .filter(|pulse| pulse.lasts(now))
            .map(|pulse| roundtown_net::bots::Pulse {
                seat: pulse.seat,
                left: (pulse.since + f64::from(roundtown_net::bridge_wars::black::emp::EMP_SECS) - now) as f32,
            })
            .collect()
    }

    /// For trying the EMP out in a hidden run (a debug server, with
    /// `RT_EMP_TRY=<seconds>` in its env; **never on the VM**, which runs a
    /// release build, where this is not even compiled): that many seconds
    /// into the fight (at least 2), round each person where they stand, a
    /// sentry of the next team's 5 m south-east of them, a trap of its 5 m
    /// south-west (clear of the shops' stands east and west of an island's
    /// middle) and a sentry of their teammate's 5 m north, and them two EMPs
    /// should they hold fewer; and
    /// every team a laser and a blindness trap waiting, to be switched off.
    #[cfg(debug_assertions)]
    fn emp_try(&mut self) {
        if self.black.emp.tried {
            return;
        }
        let Some(from) = std::env::var("RT_EMP_TRY").ok().and_then(|secs| secs.parse::<f32>().ok()) else {
            return;
        };
        if self.elapsed < from.max(2.0) {
            return;
        }
        self.black.emp.tried = true;
        let seats = self.seats.len().min(ARENA_SEATS);
        let people: Vec<usize> = (0..seats).filter(|&seat| !self.bot[seat] && !self.vacant[seat] && self.alive(seat)).collect();
        for seat in people {
            let at = self.at[seat];
            let foe = (seat + 1) % ARENA_TEAMS;
            let mate = (seat + ARENA_TEAMS) % ARENA_SEATS;
            let give = |kit: &mut Kit, utility: Utility| *kit = kit.holding(utility, kit.held(utility).saturating_add(1));
            give(&mut self.outfits.kits[foe], Utility::Sentry);
            give(&mut self.outfits.kits[foe], Utility::Snare);
            give(&mut self.outfits.kits[mate], Utility::Sentry);
            // And two EMPs to the person, should they hold fewer (on Mars the
            // stall is behind the dome's walls, not to be flown out of).
            let kit = &mut self.outfits.kits[seat];
            *kit = kit.holding(Utility::Emp, kit.held(Utility::Emp).max(2));
            // South-east, south-west and north (the way a heading of 0
            // points, up the screen).
            let (south_east, south_west) = (-0.75 * std::f32::consts::PI, 0.75 * std::f32::consts::PI);
            let placed = (self.place(foe, at, south_east, 5.0), self.lay(foe, at, south_west, 5.0), self.place(mate, at, 0.0, 5.0));
            info!("Bridge Wars game {}: RT_EMP_TRY round seat {seat} at {at:.1}: {placed:?}", self.id);
        }
        for team in &mut self.outfits.teams {
            team.laser = team.laser.max(1);
            team.traps = team.traps.max(1);
        }
    }

    /// The room is to be told who has a ring round them now.
    fn tell_emp_rings(&mut self) {
        let rings = self.black.emp.emps.shown();
        self.events.push(Event::Black(black::Happened::Emp(Happened::Rings(rings))));
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: the rings put on the game's own entity, which the whole room is
/// shown, for every device to draw round each presser.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (tells, bodies, now);
    match happened {
        Happened::Rings(rings) => {
            commands.entity(game.shown).insert(rings);
        }
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::black::emp::{EMP_AFTER, EMP_RADIUS, EMP_SECS, Pulse};
    use roundtown_net::bridge_wars::jams::Jam;
    use roundtown_net::{ArenaMap, Jammed, Kit, Utility, Venue, arrival};

    use super::super::super::tests::{full_game, play, until_armed};
    use super::super::super::{Event, ISLAND_TOP};
    use super::super::Happened as Black;
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;

    /// A game in the fight with nobody moving but by the test, everyone a
    /// person where they arrive on their island, seat 0 holding two EMPs.
    fn quiet(map: ArenaMap) -> Game {
        let mut game = full_game();
        if map != ArenaMap::Town {
            // As `full_game`, on the other map, its own ground and all.
            let mut on = Game::new(0, Entity::PLACEHOLDER, 7, map);
            on.stage = game.stage;
            on.left = game.left;
            on.mint = Mint::new(map, 0.0, &mut || 0.5);
            for seat in 0..ARENA_SEATS {
                let member = game.members[seat].clone();
                on.put(seat, Entity::from_bits(seat as u64 + 1), member, seat > 0);
            }
            game = on;
        }
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = false;
            game.at[seat] = arrival(Venue::Arena(map), seat).0.with_y(ISLAND_TOP);
        }
        game.outfits.kits[0] = Kit::default().holding(Utility::Emp, 2);
        game
    }

    /// The rings the room was last told of, of `game`'s events, which are
    /// cleared.
    fn told(game: &mut Game) -> Option<Vec<Pulse>> {
        let told = game.events.iter().rev().find_map(|event| match event {
            Event::Black(Black::Emp(Happened::Rings(rings))) => Some(rings.0.clone()),
            _ => None,
        });
        game.events.clear();
        told
    }

    /// Plays `game` on for `secs`, a frame at a time: the rings the room
    /// was told of meanwhile, each time, in order.
    fn run(game: &mut Game, secs: f32) -> Vec<Vec<Pulse>> {
        let mut said = Vec::new();
        let until = game.elapsed + secs;
        while game.playing() && game.elapsed < until {
            game.step(FRAME);
            said.extend(told(game));
        }
        said
    }

    /// Seat 0 stands `off` across the ground from team 1's anchor, on its
    /// island.
    fn by_their_anchor(game: &mut Game, off: Vec2) {
        let anchor = game.layout().anchors[1];
        game.at[0] = Vec3::new(anchor.x + off.x, ISLAND_TOP, anchor.y + off.y);
    }

    #[test]
    fn an_emp_pressed_switches_off_another_team_s_sentry_trap_and_blindness_trap_and_spends_one() {
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let mut game = quiet(map);
            game.outfits.teams[1].traps = 1;
            // Team 1's sentry and trap by where it arrives on its island.
            // Each thrown toward the island's middle, onto its ground.
            let home = game.at[1];
            let inward = game.layout().islands[1] - home.xz();
            let heading = (-inward.x).atan2(-inward.y);
            game.outfits.kits[1] = Kit::default().holding(Utility::Sentry, 1).holding(Utility::Snare, 1);
            assert!(game.place(1, home, heading, 2.5), "{map:?}");
            assert!(game.lay(1, home, heading, 5.0), "{map:?}");
            let snare = game.snares.laid()[0].id;
            until_armed(&mut game, snare);
            let sentry = game.sentries.placed()[0].id;
            // And one of seat 0's own team's beside them, never switched off.
            game.outfits.kits[4] = Kit::default().holding(Utility::Sentry, 1);
            assert!(game.place(4, home, heading, 3.5), "{map:?}");
            let own = game.sentries.placed()[1].id;
            // Seat 0 a metre off it.
            game.at[0] = home + Vec3::X;
            game.events.clear();
            let at = game.at[0];
            assert!(game.use_black(0, at, Use::Emp), "{map:?}");
            assert_eq!(game.outfits.kit(0).held(Utility::Emp), 1, "{map:?}: one spent");
            let until = game.now() + f64::from(EMP_SECS + EMP_AFTER);
            for jam in [Jam::Sentry(sentry), Jam::Snare(snare), Jam::Blind(1)] {
                assert_eq!(game.jams.until(jam), Some(until), "{map:?}: {jam:?}");
            }
            assert!(!game.jams.sentry_off(own), "{map:?}: its own team's");
            // Team 1's anchor's laser, not yet bought, is off if its anchor
            // is in reach, to be off if it is bought meanwhile.
            let anchor = game.layout().anchors[1];
            let reaches = at.xz().distance(anchor) <= EMP_RADIUS + roundtown_net::ANCHOR_RADIUS;
            assert_eq!(game.jams.laser_off(1), reaches, "{map:?}");
            assert!(!game.jams.blind_off(0), "{map:?}");
            assert_eq!(told(&mut game), Some(vec![Pulse { seat: 0, since: game.now() }]), "{map:?}");
            let shown = game.jams.shown();
            assert_eq!(shown.sentries.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![sentry], "{map:?}");
            assert_eq!(shown.snares.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![snare], "{map:?}");
            assert_eq!(shown.lasers.len(), usize::from(reaches), "{map:?}");
            // The off trap holds nobody: team 1's enemy seat 0 walks onto it.
            game.at[0] = game.snares.get(snare).unwrap().at();
            run(&mut game, 1.0);
            assert!(game.snares.hold(0).is_none() && game.snares.get(snare).is_some(), "{map:?}: held while off");
        }
    }

    #[test]
    fn what_was_off_does_nothing_until_thirteen_seconds_after_the_press_and_then_acts_again() {
        let mut game = quiet(ArenaMap::Town);
        game.outfits.teams[1].laser = 1;
        game.outfits.teams[1].traps = 1;
        // Seat 0 on team 1's island, 2 m off its anchor, in its laser's reach.
        by_their_anchor(&mut game, Vec2::new(2.0, 0.0));
        let at = game.at[0];
        // Pressed before the island's trap springs on them: it waits, and
        // the laser zaps nobody, while they are off.
        assert!(game.use_black(0, at, Use::Emp));
        let health = game.health[0];
        game.events.clear();
        let said = run(&mut game, EMP_SECS - 0.1);
        assert!(said.is_empty(), "nothing new to say while the ring lasts: {said:?}");
        assert_eq!(run(&mut game, 0.2), vec![Vec::new()], "the ring gone at {EMP_SECS} s");
        run(&mut game, EMP_AFTER - 0.4);
        assert_eq!(game.health[0], health, "zapped while off");
        assert!(!game.outfits.kits[0].blind, "blinded while off");
        assert_eq!(game.outfits.teams[1].traps, 1, "and the trap not used up");
        play(&mut game, 1.5);
        assert!(game.outfits.kits[0].blind, "blinded once on again");
        assert!(game.health[0] < health, "zapped once on again");
        assert_eq!(game.jams.shown(), Jammed::default());
    }

    /// A laser its team buys after the ring has been over its anchor is off
    /// as well, until 13 s after the press (the checker's, 2026-12-14:
    /// Hajun's "every enemy sentry, anchor lasers ... that ever get inside
    /// the emp radius are disabled until the 8 second timer is up + 5 more
    /// second", and `ITEMS.md`'s "anchors' lasers (the anchor within the
    /// ring)"; as the island's blindness trap is, bought meanwhile). Until
    /// then a laser bought 9 s in zapped the raider at once.
    #[test]
    fn a_laser_bought_after_the_ring_reached_its_anchor_is_off_until_thirteen_seconds_after_the_press() {
        let mut game = quiet(ArenaMap::Town);
        // Seat 0 on team 1's island, 2 m off its anchor, team 1 with no
        // laser yet.
        by_their_anchor(&mut game, Vec2::new(2.0, 0.0));
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Emp));
        let health = game.health[0];
        // The ring gone, team 1 buys the laser.
        run(&mut game, EMP_SECS + 1.0);
        game.outfits.teams[1].laser = 1;
        run(&mut game, EMP_AFTER - 1.4);
        assert_eq!(game.health[0], health, "zapped by a laser bought while its anchor was off");
        play(&mut game, 1.5);
        assert!(game.health[0] < health, "zapped once on again");
    }

    #[test]
    fn the_ring_rides_with_its_presser_and_what_it_ever_reached_stays_off_after_it_has_moved_away() {
        let mut game = quiet(ArenaMap::Town);
        // Team 2's sentry on seat 0's island, seat 0 20 m off it, out of the
        // ring as it is pressed.
        let home = game.at[0];
        game.outfits.kits[2] = Kit::default().holding(Utility::Sentry, 2);
        assert!(game.place(2, home, 0.0, 2.5));
        play(&mut game, 1.0);
        let sentry = game.sentries.placed()[0].id;
        let spot = game.sentries.placed()[0].at();
        let from = spot + Vec3::new(20.0, 0.0, 0.0);
        game.at[0] = from;
        assert!(game.use_black(0, from, Use::Emp));
        assert!(!game.jams.sentry_off(sentry), "out of reach");
        let pressed = game.now();
        // Seat 0 walks over to it and back out again within the ring's time.
        play(&mut game, 1.0);
        game.at[0] = spot + Vec3::new(EMP_RADIUS - 1.0, 0.0, 0.0);
        game.step(FRAME);
        assert!(game.jams.sentry_off(sentry), "reached as the ring came over it");
        game.at[0] = from + Vec3::new(30.0, 0.0, 0.0);
        play(&mut game, 2.0);
        assert_eq!(game.jams.until(Jam::Sentry(sentry)), Some(pressed + f64::from(EMP_SECS + EMP_AFTER)));
        // The ring gone, a sentry it comes over after is not reached.
        play(&mut game, EMP_SECS);
        assert!(game.place(2, home, std::f32::consts::PI, 2.5));
        play(&mut game, 1.0);
        let late = game.sentries.placed().last().unwrap();
        game.at[0] = late.at() + Vec3::X;
        let late = late.id;
        play(&mut game, 0.5);
        assert!(!game.jams.sentry_off(late), "the ring is gone");
    }

    #[test]
    fn the_ring_ends_with_its_presser_s_death_and_what_it_switched_off_stays_off() {
        let mut game = quiet(ArenaMap::Town);
        game.outfits.teams[1].laser = 1;
        by_their_anchor(&mut game, Vec2::new(5.0, 0.0));
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Emp));
        game.events.clear();
        play(&mut game, 2.0);
        assert_eq!(told(&mut game), None, "nothing new to tell");
        game.health[0] = 0.0;
        game.step(FRAME);
        assert_eq!(told(&mut game), Some(Vec::new()), "the ring gone with them");
        assert!(game.jams.laser_off(1), "what it switched off stays off");
        assert!(game.black.emp.emps.pulses().is_empty());
        // Dead, they cannot press another.
        assert!(!game.use_black(0, at, Use::Emp));
        assert_eq!(game.outfits.kit(0).held(Utility::Emp), 1);
    }

    #[test]
    fn a_computer_s_seat_presses_one_as_a_person_does_and_a_refusal_spends_nothing() {
        let mut game = quiet(ArenaMap::Mars);
        game.bot[3] = true;
        game.outfits.kits[3] = Kit::default().holding(Utility::Emp, 1);
        game.outfits.teams[0].laser = 2;
        // Seat 3 (team 3) by team 0's anchor.
        let anchor = game.layout().anchors[0];
        game.at[3] = Vec3::new(anchor.x + 3.0, ISLAND_TOP, anchor.y);
        let at = game.at[3];
        assert!(game.use_black(3, at, Use::Emp), "the computer's seat, through the same function");
        assert!(game.jams.laser_off(0));
        assert_eq!(game.outfits.kit(3).held(Utility::Emp), 0);
        // None left; lying flat; dead; a point that is no point: nothing,
        // nothing spent.
        assert!(!game.use_black(3, at, Use::Emp), "none held");
        game.outfits.kits[3] = Kit::default().holding(Utility::Emp, 1);
        game.flat[3] = 2.0;
        assert!(!game.use_black(3, at, Use::Emp), "lying flat");
        game.flat[3] = 0.0;
        let health = game.health[3];
        game.health[3] = 0.0;
        assert!(!game.use_black(3, at, Use::Emp), "dead");
        game.health[3] = health;
        assert!(!game.use_black(3, Vec3::NAN, Use::Emp), "nowhere");
        assert_eq!(game.outfits.kit(3).held(Utility::Emp), 1);
        assert_eq!(game.black.emp.emps.pulses().len(), 1, "only the first ring");
        // Both seats with a ring each at once.
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Emp));
        assert_eq!(game.black.emp.emps.pulses().iter().map(|pulse| pulse.seat).collect::<Vec<_>>(), vec![3, 0]);
    }

    #[test]
    fn an_emp_reaches_nothing_but_sentries_traps_lasers_and_blindness_traps() {
        // Not cars, units, potions or people (Hajun's list, the
        // integrator's "Nothing else minds it").
        let mut game = quiet(ArenaMap::Town);
        let from = game.at[0];
        let unit = game.make_unit(roundtown_net::bridge_wars::units::UnitKind::Knight, 1, from + Vec3::X * 2.0, 0.0, 80.0);
        game.at[1] = from + Vec3::Z * 2.0;
        game.outfits.kits[1] = Kit::default().holding(Utility::Speed, 1);
        assert!(game.outfits.drink(1, Utility::Speed, game.elapsed).is_some());
        let health = (game.health[1], game.units.get(unit).unwrap().health);
        assert!(game.use_black(0, from, Use::Emp));
        game.step(FRAME);
        assert_eq!((game.health[1], game.units.get(unit).unwrap().health), health);
        assert!(game.outfits.kit(1).fast(game.elapsed), "the potion lasts");
        assert_eq!(game.jams.shown(), Jammed::default(), "nothing of another team's there to switch off");
    }

    #[test]
    fn a_closed_game_leaves_no_ring() {
        let mut world = World::new();
        let shown = world.spawn_empty().id();
        let mut game = quiet(ArenaMap::Town);
        game.shown = shown;
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Emp));
        let rings = told(&mut game).expect("the room told");
        world.entity_mut(shown).insert(EmpRings(rings));
        let mut queue = bevy::ecs::world::CommandQueue::default();
        {
            let mut commands = Commands::new(&mut queue, &world);
            super::super::super::close(&mut commands, &mut game);
        }
        queue.apply(&mut world);
        assert!(world.get_entity(shown).is_err(), "the game's own entity, and its rings with it, gone");
    }
}
