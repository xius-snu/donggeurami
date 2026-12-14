//! Graveyard (since 2026-12-13; Hajun's sheet: "Graveyard: (cost: 3
//! amethyst, max stack 2), similar drag ui as dynamite, with the arch +
//! circular radius, and on release, it will spawn 1 zombie at a time in
//! that area randomly location in that spawn region every 0.5s, until 4
//! total spawn, and the circular radius should be purplish design like
//! clash of clans graveyard spell effect that everyone can see, that fades
//! a bit after all 4 zombie spawn, and the zombies each have 60 hp, and
//! 8attack, and are same speed as a regular player, and autopathfind toward
//! nearest enemy only if there is a nearest enemy within view, otherwise
//! they just stand there.").
//!
//! **The `minions` lane's to fill**: what it does. Its frame (`bmcore`): it
//! is [`crate::Utility::Graveyard`], sold at the black stall for 3
//! amethyst, two to a button, aimed as a stick of dynamite is (its ring
//! [`GRAVEYARD_RADIUS`]), and used as `Use::Graveyard { heading, far }`.
//! Its zombies are *ghouls* in code, to keep them apart from sudden
//! death's.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use bevy::prelude::Component;
use serde::{Deserialize, Serialize};

use crate::bridge_wars::Lob;
use crate::nav::Nav;

/// How far its ring reaches round where it lands, in metres (the
/// integrator's).
pub const GRAVEYARD_RADIUS: f32 = 3.0;
/// How many rise, and how long apart, in seconds (Hajun: "every 0.5s,
/// until 4 total spawn").
pub const GHOULS: usize = 4;
pub const GHOUL_EVERY: f32 = 0.5;
/// A ghoul's health, what its blow takes and how often it hits (Hajun: "60
/// hp, and 8attack"; every 0.8 s, the integrator's).
pub const GHOUL_HEALTH: f32 = 60.0;
pub const GHOUL_DAMAGE: f32 = 8.0;
pub const GHOUL_HITS_EVERY: f32 = 0.8;
/// How fast one runs, in metres a second (Hajun: "same speed as a regular
/// player", the integrator's: a run), and how far off it finds whoever it
/// goes for.
pub const GHOUL_SPEED: f32 = 10.0;
pub const GHOUL_SIGHT: f32 = 14.0;
/// The most of one thrower's at once, a ninth taking the oldest's place
/// (the integrator's).
pub const GHOULS_EACH: usize = 8;

/// How long after the release the ring fades to half, as the fourth is
/// up, and how long after the release it is gone, 2 s after that, in
/// seconds (the integrator's, after Clash of Clans' graveyard spell:
/// Hajun, "the circular radius should be purplish design like clash of
/// clans graveyard spell effect that everyone can see, that fades a bit
/// after all 4 zombie spawn").
pub const RING_HALF_AT: f32 = GHOUL_EVERY * GHOULS as f32;
pub const RING_LASTS: f32 = RING_HALF_AT + 2.0;
/// How long the ring takes to spread to its whole size as it is put down,
/// to fade to half, and to fade out at its end, in seconds (mine).
const RING_SPREADS: f32 = 0.2;
const RING_FADES: f32 = 0.3;
/// How far in from the ring's edge a zombie rises at the most, in metres,
/// so that its body stands inside it (mine), and how many places are thrown
/// for each before it is given up for want of ground (mine).
const RISE_INSIDE: f32 = 0.4;
const RISE_TRIES: usize = 24;
/// How much higher or lower than the ring's middle the ground a zombie
/// rises on may be, in metres (mine: not on the land under a bridge).
const RISE_OVER: f32 = 2.0;

/// How long after the release the zombie numbered `index` (0 to
/// [`GHOULS`] - 1) rises, in seconds: 0.5, 1.0, 1.5 and 2.0 (Hajun: "it
/// will spawn 1 zombie at a time ... every 0.5s, until 4 total spawn").
pub fn rises_at(index: usize) -> f32 {
    GHOUL_EVERY * (index + 1) as f32
}

/// How strongly the ring is drawn `age` seconds after the release, 1 whole
/// and 0 gone: spreading out to its size at once, whole until the fourth
/// zombie is up, half for 2 s after, and gone.
pub fn ring_strength(age: f32) -> f32 {
    if !(0.0..RING_LASTS).contains(&age) {
        return 0.0;
    }
    let spread = (age / RING_SPREADS).min(1.0);
    let half = 1.0 - 0.5 * ((age - RING_HALF_AT) / RING_FADES).clamp(0.0, 1.0);
    let out = ((RING_LASTS - age) / RING_FADES).clamp(0.0, 1.0);
    spread.max(0.35) * half * out
}

/// How far across the ring is drawn `age` seconds after the release, as a
/// share of [`GRAVEYARD_RADIUS`]: spreading out to it as it is put down.
pub fn ring_spread(age: f32) -> f32 {
    (age / RING_SPREADS).clamp(0.0, 1.0)
}

/// Where the ring of a Graveyard lies, thrown by someone whose feet are at
/// `feet`, `heading` (radians, as a plank heads) and `far` metres off, as a
/// stick of dynamite comes down ([`Lob::thrown`], which keeps `far` within
/// what one can be thrown): on the ground there, or at the thrower's
/// height over the void.
pub fn ring_at(nav: &Nav, feet: Vec3, heading: f32, far: f32) -> Vec3 {
    let aimed = Lob::thrown(feet, heading, far, feet.y).to;
    let floor = nav.ground(aimed.xz()).unwrap_or(feet.y);
    Vec3::new(aimed.x, floor, aimed.z)
}

/// Whether a zombie could rise at `at`, in a ring whose middle is `ring`:
/// ground a body walks on, or a bridge (Hajun's "on a ground"; the
/// integrator's "on ground or a bridge only"), about as high as the ring.
fn rises_on(nav: &Nav, ring: Vec3, at: Vec2) -> Option<Vec3> {
    let ground = nav.ground(at)?;
    (nav.walkable_at(at) && (ground - ring.y).abs() <= RISE_OVER).then(|| Vec3::new(at.x, ground, at.y))
}

/// Every place a zombie could rise on in a ring lying at `ring`, on a grid
/// about half a metre apart: what [`has_ground`] asks, and where
/// [`rising_spot`] falls back to.
fn grounds(nav: &Nav, ring: Vec3) -> impl Iterator<Item = Vec3> + '_ {
    let reach = GRAVEYARD_RADIUS - RISE_INSIDE;
    let steps = (reach / 0.5).ceil() as i32;
    (-steps..=steps)
        .flat_map(move |x| (-steps..=steps).map(move |z| Vec2::new(x as f32, z as f32) * (reach / steps as f32)))
        .filter(move |off| off.length() <= reach)
        .filter_map(move |off| rises_on(nav, ring, ring.xz() + off))
}

/// Whether a ring lying at `ring` has any ground under it for a zombie to
/// rise on: a Graveyard over the void is never thrown ("Where the ring has
/// no ground under it, nothing rises": refused, and nothing spent).
pub fn has_ground(nav: &Nav, ring: Vec3) -> bool {
    grounds(nav, ring).next().is_some()
}

/// Where in a ring lying at `ring` the next zombie rises: a place thrown
/// in it by `roll` (0 to 1), again and again until one is on ground or a
/// bridge ("on release, it will spawn 1 zombie at a time in that area
/// randomly location in that spawn region"); and should none of those
/// throws find any, one of the places [`has_ground`] found, thrown among
/// them, so that a ring with any ground in it, which is spent, has its four
/// (the checker's, 2026-12-13: a ring with a sliver of ground in it had
/// most of its risings find nothing). None only with no ground in it.
pub fn rising_spot(nav: &Nav, ring: Vec3, roll: &mut dyn FnMut() -> f32) -> Option<Vec3> {
    let reach = GRAVEYARD_RADIUS - RISE_INSIDE;
    (0..RISE_TRIES)
        .find_map(|_| {
            let off = Vec2::from_angle(roll() * std::f32::consts::TAU) * reach * roll().sqrt();
            rises_on(nav, ring, ring.xz() + off)
        })
        .or_else(|| {
            let places: Vec<Vec3> = grounds(nav, ring).collect();
            let pick = (roll() * places.len() as f32) as usize;
            places.get(pick.min(places.len().saturating_sub(1))).copied()
        })
}

/// Every Graveyard's ring lying in a game of Bridge Wars (since
/// 2026-12-13): each by its thrower's seat, where its middle is, and when
/// it was put down by the server's clock, in seconds since 1970, which
/// every device has (the game's `clock`), so that one sent it late draws it
/// as far on as it is. On the game's own entity beside its `Jammed`, and
/// sent to the room whenever a ring comes or goes ([`RING_LASTS`] after);
/// every device draws each in the same purple (`black.graveyard.ring_*`,
/// Hajun's "purplish").
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug, Default)]
pub struct Graveyards(pub Vec<(u8, [f32; 3], f64)>);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bots::Dice;
    use crate::ArenaMap;
    use crate::nav::Region;

    #[test]
    fn the_four_rise_half_a_second_apart_and_the_ring_fades_to_half_and_is_gone_two_seconds_after() {
        assert_eq!((0..GHOULS).map(rises_at).collect::<Vec<_>>(), vec![0.5, 1.0, 1.5, 2.0]);
        assert_eq!(ring_strength(-0.1), 0.0);
        assert!(ring_strength(0.0) > 0.0, "it lies there at the release");
        assert_eq!(ring_strength(1.0), 1.0);
        assert_eq!(ring_strength(RING_HALF_AT + 1.0), 0.5);
        assert_eq!(ring_strength(RING_LASTS), 0.0);
        assert_eq!(RING_LASTS, 4.0);
        assert_eq!((ring_spread(0.0), ring_spread(1.0)), (0.0, 1.0));
    }

    #[test]
    fn zombies_rise_on_ground_in_the_ring_and_over_the_void_nothing_does() {
        let nav = Nav::arena(ArenaMap::Town);
        let anchor = nav.heart(Region::Team(0));
        let at = nav.nearest_walkable(anchor).unwrap();
        let feet = Vec3::new(at.x, nav.ground(at).unwrap(), at.y);
        // Thrown 5 m up the screen: there, on the ground.
        let ring = ring_at(&nav, feet, 0.0, 5.0);
        assert!((ring.xz() - (feet.xz() + Vec2::new(0.0, -5.0))).length() < 1e-3);
        if nav.ground(ring.xz()).is_some() {
            assert!(has_ground(&nav, ring));
            let mut dice = Dice::new(4);
            for _ in 0..40 {
                let spot = rising_spot(&nav, ring, &mut || dice.roll()).expect("ground in the ring");
                assert!(spot.xz().distance(ring.xz()) <= GRAVEYARD_RADIUS - RISE_INSIDE + 1e-3);
                assert!(nav.walkable_at(spot.xz()));
            }
        }
        // Over the void.
        let void = Vec3::new(400.0, 0.25, 400.0);
        assert!(!has_ground(&nav, void));
        let mut dice = Dice::new(4);
        assert_eq!(rising_spot(&nav, void, &mut || dice.roll()), None);
        // As far as dynamite goes, no further.
        let ring = ring_at(&nav, feet, 0.0, 40.0);
        assert!((ring.xz().distance(feet.xz()) - crate::bridge_wars::DYNAMITE_FURTHEST).abs() < 1e-3);
    }

    #[test]
    fn whenever_a_ring_has_ground_in_it_each_zombie_finds_a_place_to_rise() {
        // (The checker's, 2026-12-13: a ring with a sliver of ground in it
        // was spent, and most of its risings found nothing.) Rings further
        // and further out over the edge of team 0's island, each with less
        // of it in, for as long as any.
        let nav = Nav::arena(ArenaMap::Town);
        let island = nav.heart(Region::Team(0));
        let out = island.normalize();
        let mut edge = island;
        while nav.walkable_at(edge + out * 0.1) {
            edge += out * 0.1;
        }
        let floor = nav.ground(edge).unwrap();
        let mut dice = Dice::new(11);
        let mut rings = 0;
        for step in 0..80 {
            let middle = edge + out * (step as f32 * 0.05);
            let ring = Vec3::new(middle.x, floor, middle.y);
            if !has_ground(&nav, ring) {
                continue;
            }
            rings += 1;
            for _ in 0..GHOULS * 5 {
                assert!(rising_spot(&nav, ring, &mut || dice.roll()).is_some(), "nothing rose in a ring {} m out", step as f32 * 0.05);
            }
        }
        assert!(rings > 10, "{rings} rings with ground");
    }

    #[test]
    fn what_the_room_is_sent_of_the_rings_goes_over_the_network_as_it_is() {
        let rings = Graveyards(vec![(3, [1.0, 0.25, -4.5], 1_794_000_013.5)]);
        assert_eq!(postcard::from_bytes::<Graveyards>(&postcard::to_allocvec(&rings).unwrap()).unwrap(), rings);
    }
}
