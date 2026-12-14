//! EMP (since 2026-12-13; Hajun's sheet: "EMP: (cost: 2 amethyst, max stack
//! 3) on tap, a faint purpleish 12m radius circle around you forms that
//! everyone can see for 8 seconds, and every enemy sentry, anchor lasers,
//! traps, blindtraps that ever get inside the emp radius are disabled until
//! the 8 second timer is up + 5 more second. the traps become visible too
//! for the duration, and just can put a red "X" text above each trap and
//! sentry and anchor laser location to indicate its disabledness, and
//! become enabled again after the 8second timer + 5 more second is up. so
//! if the player activate emp, and then walk toward the sentry and trap,
//! and then walk away, the sentry and trap still remain disabled until the
//! emp timer is up + 5 more second after it.").
//!
//! It is [`crate::Utility::Emp`], sold at the black stall for 2 amethyst,
//! three to a button, pressed, and used as `Use::Emp` (`bmcore`'s frame).
//!
//! **What it does**, the same on the server and on a device playing
//! offline: pressed, a ring [`EMP_RADIUS`] round its presser rides with
//! them for [`EMP_SECS`] ([`Emps::press`]); every frame of those, whatever
//! of another team the ring reaches ([`reached`]) is switched off
//! (`bridge_wars::jams`) until [`EMP_SECS`] and [`EMP_AFTER`] after the
//! press ([`off_until`]), in or out of the ring after: a sentry, a team's
//! anchor's laser, a trap, and an island's blindness trap. It ends early
//! as its presser dies ([`Emps::sweep`]), and what it has switched off
//! stays off its time. Nothing else minds it: not cars, units, potions or
//! people. Who has a ring round them, and since when, is sent to the whole
//! room ([`EmpRings`]); what is off is the room's already (`Jammed`).

use bevy::math::{Vec2, Vec3};
use bevy::prelude::Component;
use serde::{Deserialize, Serialize};

use crate::bridge_wars::jams::{Jam, Jams};
use crate::bridge_wars::{SNARE_REACH, Sentries, Snares};
use crate::{ANCHOR_RADIUS, ARENA_TEAMS, Layout, arena_team};

/// How far round you its ring reaches, in metres (Hajun: "12m radius").
pub const EMP_RADIUS: f32 = 12.0;
/// How long its ring stays round you, in seconds (Hajun: "for 8 seconds").
pub const EMP_SECS: f32 = 8.0;
/// How much longer than its ring what it reached stays off, in seconds
/// (Hajun: "the 8 second timer is up + 5 more second").
pub const EMP_AFTER: f32 = 5.0;

/// Until when, by the host's clock, whatever a ring pressed at `since`
/// reaches is off: [`EMP_SECS`] and [`EMP_AFTER`] after the press, however
/// late in the ring's time it was reached (Hajun: "if the player activate
/// emp, and then walk toward the sentry and trap, and then walk away, the
/// sentry and trap still remain disabled until the emp timer is up + 5
/// more second after it").
pub fn off_until(since: f64) -> f64 {
    since + f64::from(EMP_SECS + EMP_AFTER)
}

/// A ring round whoever is in `seat`, pressed at `since` by the host's
/// clock (seconds; the server's, which online is the town's).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub struct Pulse {
    pub seat: u8,
    pub since: f64,
}

impl Pulse {
    /// Its presser's team, whose things it never switches off.
    pub fn team(&self) -> u8 {
        arena_team(usize::from(self.seat))
    }

    /// Whether it is still round its presser at `now`: for [`EMP_SECS`]
    /// from the press.
    pub fn lasts(&self, now: f64) -> bool {
        now < self.since + f64::from(EMP_SECS)
    }
}

/// Who has a ring round them in a game of Bridge Wars, and since when, by
/// the server's clock (since 2026-12-13, the EMP's): on the game's own
/// entity beside its `Jammed`, sent to the whole room as it changes, for
/// every device to draw each ring round its presser (Hajun: "everyone can
/// see"). A ring taken off before its time is its presser's death.
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct EmpRings(pub Vec<Pulse>);

/// The rings of a game, each round its presser: the server's online and
/// a device's own offline, as `Jams` are.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Emps {
    pulses: Vec<Pulse>,
}

impl Emps {
    /// Whoever is in `seat` has pressed an EMP at `now`: a ring round them
    /// from then. One pressed while their last still rides takes its place,
    /// from now (mine: one ring round anyone, never two drawn over each
    /// other; what the first switched off stays off its own time).
    pub fn press(&mut self, seat: usize, now: f64) {
        let seat = seat as u8;
        self.pulses.retain(|pulse| pulse.seat != seat);
        self.pulses.push(Pulse { seat, since: now });
    }

    /// The rings round anyone now, in the order they were pressed.
    pub fn pulses(&self) -> &[Pulse] {
        &self.pulses
    }

    /// What the room is sent of them ([`EmpRings`]).
    pub fn shown(&self) -> EmpRings {
        EmpRings(self.pulses.clone())
    }

    /// A frame at `now`, by the host's clock: each ring whose time is up,
    /// or whose presser `at` has nowhere (dead, out or gone), is taken
    /// away (Hajun's ring "for 8 seconds"; the integrator's "It ends early
    /// if you die"); and whatever of another team each of the rest
    /// reaches, round where its presser is, is switched off in `jams`
    /// until [`off_until`] its press ([`reached`]). Whether a ring was
    /// taken away.
    pub fn sweep(&mut self, now: f64, at: &dyn Fn(usize) -> Option<Vec3>, things: &Things, jams: &mut Jams) -> bool {
        let before = self.pulses.len();
        self.pulses.retain(|pulse| pulse.lasts(now) && at(usize::from(pulse.seat)).is_some());
        for pulse in &self.pulses {
            let Some(centre) = at(usize::from(pulse.seat)) else {
                continue;
            };
            for jam in reached(centre, pulse.team(), things) {
                jams.off(jam, off_until(pulse.since));
            }
        }
        self.pulses.len() != before
    }
}

/// What of a game a ring may switch off, as the host has it: its map, its
/// sentries and traps, and what is left of each team's anchor.
#[derive(Clone, Copy)]
pub struct Things<'a> {
    pub layout: &'a Layout,
    pub sentries: &'a Sentries,
    pub snares: &'a Snares,
    pub anchors: &'a [f32; ARENA_TEAMS],
}

/// Whatever of a team other than `team` a ring round `centre` reaches:
/// across the ground, any part of it within [`EMP_RADIUS`] (mine: a thing
/// the ring's edge touches is in it):
///
/// - each sentry standing or on its way ([`crate::bridge_wars::Placed`],
///   its own width counted);
/// - each trap lying, armed or not yet, its jaws' reach counted (one
///   still in the air is reached as it comes down, if the ring is still
///   over it);
/// - each team's anchor's laser, while the anchor stands, whether or not
///   its team has bought the laser yet (`ITEMS.md`: "anchors' lasers (the
///   anchor within the ring)"; the checker's, 2026-12-14: a laser bought
///   in the 13 s is off too, as a blindness trap bought then is; a device
///   draws its "X" only once there is a laser);
/// - each island's blindness trap, where the ring reaches into the
///   island's disc (`Layout::islands`, `island_radius`), whether or not
///   any wait there.
pub fn reached(centre: Vec3, team: u8, things: &Things) -> Vec<Jam> {
    let centre = Vec2::new(centre.x, centre.z);
    let near = |at: Vec3, width: f32| centre.distance(Vec2::new(at.x, at.z)) <= EMP_RADIUS + width;
    let mut jams = Vec::new();
    for placed in things.sentries.placed() {
        if placed.team() != team && placed.in_reach(centre, EMP_RADIUS) {
            jams.push(Jam::Sentry(placed.id));
        }
    }
    for laid in things.snares.laid() {
        if laid.team() != team && laid.lying() && near(laid.at(), SNARE_REACH) {
            jams.push(Jam::Snare(laid.id));
        }
    }
    for other in 0..ARENA_TEAMS {
        if other == usize::from(team) {
            continue;
        }
        let anchor = things.layout.anchors[other];
        if things.anchors[other] > 0.0 && centre.distance(anchor) <= EMP_RADIUS + ANCHOR_RADIUS {
            jams.push(Jam::Laser(other as u8));
        }
        if centre.distance(things.layout.islands[other]) <= EMP_RADIUS + things.layout.island_radius {
            jams.push(Jam::Blind(other as u8));
        }
    }
    jams
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ArenaMap;
    use crate::bridge_wars::{ANCHOR_HEALTH, Lob, SENTRY_RADIUS};

    const TOWN: &Layout = &Layout::TOWN;

    /// A sentry's way, already come down at `at`.
    fn landed(at: Vec3) -> Lob {
        Lob { from: at, to: at, age: 10.0 }
    }

    fn whole() -> [f32; ARENA_TEAMS] {
        [ANCHOR_HEALTH; ARENA_TEAMS]
    }

    #[test]
    fn a_ring_reaches_sentries_and_traps_of_other_teams_within_twelve_metres_counting_their_width() {
        let centre = Vec3::new(0.0, 0.0, 0.0);
        let mut sentries = Sentries::default();
        // Seat 1 is team 1, seat 0 team 0 (the presser's).
        let near = sentries.throw(1, landed(Vec3::new(EMP_RADIUS + SENTRY_RADIUS - 0.05, 0.0, 0.0)));
        let far = sentries.throw(1, landed(Vec3::new(EMP_RADIUS + SENTRY_RADIUS + 0.05, 0.0, 0.0)));
        let own = sentries.throw(4, landed(Vec3::new(1.0, 0.0, 0.0)));
        let mut snares = Snares::default();
        let trap = snares.throw(2, Lob { from: Vec3::ZERO, to: Vec3::new(0.0, 0.0, EMP_RADIUS + SNARE_REACH - 0.05), age: 0.0 });
        let away = snares.throw(2, Lob { from: Vec3::ZERO, to: Vec3::new(0.0, 0.0, -(EMP_RADIUS + SNARE_REACH + 0.05)), age: 0.0 });
        let flying = snares.throw(3, Lob { from: Vec3::ZERO, to: Vec3::new(2.0, 0.0, 0.0), age: 0.0 });
        let none = [0.0; ARENA_TEAMS];
        // Every trap is in the air until the rules step it down.
        let jams = reached(centre, 0, &Things { layout: TOWN, sentries: &sentries, snares: &snares, anchors: &none });
        assert!(jams.contains(&Jam::Sentry(near)) && !jams.contains(&Jam::Sentry(far)) && !jams.contains(&Jam::Sentry(own)), "{jams:?}");
        assert!(!jams.iter().any(|jam| matches!(jam, Jam::Snare(_))), "none lies yet: {jams:?}");
        let ground = |_: Vec2| Some(0.0);
        for _ in 0..120 {
            snares.step(1.0 / 30.0, &[], &ground);
        }
        let things = Things { layout: TOWN, sentries: &sentries, snares: &snares, anchors: &none };
        let jams = reached(centre, 0, &things);
        assert!(jams.contains(&Jam::Snare(trap)) && jams.contains(&Jam::Snare(flying)) && !jams.contains(&Jam::Snare(away)), "{jams:?}");
        // Seen from team 1, its own sentries are not reached, team 0's are.
        let jams = reached(centre, 1, &things);
        assert!(!jams.contains(&Jam::Sentry(near)) && jams.contains(&Jam::Sentry(own)), "{jams:?}");
    }

    #[test]
    fn a_ring_reaches_a_standing_anchor_s_laser_and_an_island_s_blindness_trap_but_not_its_own_team_s() {
        let sentries = Sentries::default();
        let snares = Snares::default();
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let layout = map.layout();
            let things = Things { layout, sentries: &sentries, snares: &snares, anchors: &whole() };
            let anchor = layout.anchors[2];
            let at = Vec3::new(anchor.x + EMP_RADIUS, 0.0, anchor.y);
            let jams = reached(at, 0, &things);
            assert!(jams.contains(&Jam::Laser(2)) && jams.contains(&Jam::Blind(2)), "{map:?}: {jams:?}");
            assert!(!jams.contains(&Jam::Laser(0)) && !jams.contains(&Jam::Blind(0)), "{map:?}: never the presser's own");
            // Pressed by team 2 itself, nothing of its own.
            assert!(!reached(at, 2, &things).iter().any(|jam| matches!(jam, Jam::Laser(2) | Jam::Blind(2))), "{map:?}");
            // An anchor broken has no laser to switch off; its island's
            // blindness trap is off all the same. (One standing is reached
            // whether or not its team has bought the laser yet: one bought
            // in the 13 s is off too; the checker's, 2026-12-14.)
            let mut broken = whole();
            broken[2] = 0.0;
            let jams = reached(at, 0, &Things { anchors: &broken, ..things });
            assert!(!jams.contains(&Jam::Laser(2)) && jams.contains(&Jam::Blind(2)), "{map:?}");
            // The ring reaching just into the island's disc, from outside
            // it, its anchor out of reach.
            let island = layout.islands[2];
            let out = (island - layout.anchors[2]).normalize_or(Vec2::X);
            let edge = island + out * (layout.island_radius + EMP_RADIUS - 0.1);
            let jams = reached(Vec3::new(edge.x, 0.0, edge.y), 0, &things);
            assert!(jams.contains(&Jam::Blind(2)), "{map:?}: {jams:?}");
            let edge = island + out * (layout.island_radius + EMP_RADIUS + 0.1);
            assert!(!reached(Vec3::new(edge.x, 0.0, edge.y), 0, &things).contains(&Jam::Blind(2)), "{map:?}");
            // The middle of the map reaches no island.
            assert!(!reached(Vec3::ZERO, 0, &things).iter().any(|jam| matches!(jam, Jam::Blind(_) | Jam::Laser(_))), "{map:?}");
        }
    }

    #[test]
    fn what_a_ring_reached_stays_off_thirteen_seconds_from_the_press_after_the_ring_has_moved_on_or_gone() {
        let mut sentries = Sentries::default();
        let id = sentries.throw(1, landed(Vec3::new(20.0, 0.0, 0.0)));
        let snares = Snares::default();
        let none = [0.0; ARENA_TEAMS];
        let things = Things { layout: TOWN, sentries: &sentries, snares: &snares, anchors: &none };
        let mut emps = Emps::default();
        let mut jams = Jams::default();
        jams.tick(100.0);
        emps.press(0, 100.0);
        // Seat 0 walks from the middle out past the sentry and back.
        let mut walked = 0.0_f32;
        let mut now = 100.0;
        while now < 100.0 + f64::from(EMP_SECS) + 1.0 {
            now += 0.1;
            walked += 0.1;
            jams.tick(now);
            let x = if walked < 3.0 { walked * 5.0 } else { (15.0 - (walked - 3.0) * 5.0).max(-20.0) };
            emps.sweep(now, &|seat| (seat == 0).then_some(Vec3::new(x, 0.0, 0.0)), &things, &mut jams);
            if now > 102.0 {
                assert!(jams.sentry_off(id), "off from when it was reached, at {now}");
            }
        }
        assert!(emps.pulses().is_empty(), "the ring is gone after {EMP_SECS} s");
        assert_eq!(jams.until(Jam::Sentry(id)), Some(off_until(100.0)));
        jams.tick(off_until(100.0) - 0.01);
        assert!(jams.sentry_off(id));
        jams.tick(off_until(100.0));
        assert!(!jams.sentry_off(id), "on again {} s after the press", EMP_SECS + EMP_AFTER);
    }

    #[test]
    fn a_ring_ends_with_its_presser_and_what_it_switched_off_stays_off_its_time() {
        let mut sentries = Sentries::default();
        let near = sentries.throw(1, landed(Vec3::new(5.0, 0.0, 0.0)));
        let later = sentries.throw(1, landed(Vec3::new(-5.0, 0.0, 0.0)));
        let snares = Snares::default();
        let none = [0.0; ARENA_TEAMS];
        let mut emps = Emps::default();
        let mut jams = Jams::default();
        jams.tick(10.0);
        emps.press(0, 10.0);
        emps.press(2, 10.0);
        let things = Things { layout: TOWN, sentries: &sentries, snares: &snares, anchors: &none };
        assert!(!emps.sweep(10.0, &|_| Some(Vec3::ZERO), &things, &mut jams));
        assert!(jams.sentry_off(near) && jams.sentry_off(later));
        // Seat 0 dies a second in: its ring goes, seat 2's stays.
        jams.tick(11.0);
        assert!(emps.sweep(11.0, &|seat| (seat != 0).then_some(Vec3::new(100.0, 0.0, 0.0)), &things, &mut jams));
        assert_eq!(emps.pulses().iter().map(|pulse| pulse.seat).collect::<Vec<_>>(), vec![2]);
        assert_eq!(emps.shown(), EmpRings(vec![Pulse { seat: 2, since: 10.0 }]));
        jams.tick(22.9);
        assert!(jams.sentry_off(near), "off its time all the same");
        // Pressed again while it rides, a ring takes the place of the last,
        // from then.
        emps.press(2, 12.0);
        assert_eq!(emps.pulses(), &[Pulse { seat: 2, since: 12.0 }]);
        assert!(emps.pulses()[0].lasts(19.9) && !emps.pulses()[0].lasts(20.0));
    }

    #[test]
    fn the_rings_go_over_the_wire_as_they_are() {
        let rings = EmpRings(vec![Pulse { seat: 3, since: 1_794_000_013.5 }, Pulse { seat: 6, since: 1_794_000_020.25 }]);
        assert_eq!(postcard::from_bytes::<EmpRings>(&postcard::to_allocvec(&rings).unwrap()).unwrap(), rings);
    }
}
