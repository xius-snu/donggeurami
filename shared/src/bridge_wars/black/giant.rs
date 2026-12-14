//! Giant Potion (since 2026-12-13; Hajun's sheet: "Giant Potion: (cost: 2
//! amethyst, max stack 1), similar tap/drink ui as potion, when u drink it,
//! for 10 second, ur two times as big, your punches knock 2x as far, you
//! take half the knockback, and u have 50 extra hp, but ur speed is
//! 0.8x.").
//!
//! Its frame is `bmcore`'s: it is [`crate::Utility::Giant`], sold at the
//! black stall for 2 amethyst, one to a button, drunk as a potion is
//! (`Use::Potion`), which sets [`crate::Kit::giant_until`] [`GIANT_SECS`]
//! on ([`crate::bridge_wars::Outfits::drink`]); its seconds stand on its
//! button, and [`crate::Kit::giant`] says whether someone is one.
//!
//! **What being a giant is** (the `giant` lane's), each a plain question
//! both hosts ask, and the `minions` lane's Knight too (a knight whose
//! owner is a giant is one):
//!
//! - twice as big to look at ([`size_toward`]), growing and shrinking over
//!   [`GIANT_GROW_SECS`]; what bumps into the world and the reach of a
//!   punch stay a person's (the integrator's), so nothing here changes
//!   either;
//! - its blows knock twice as far ([`knock_given`], a hand's, a sword's or
//!   its Knight's, nothing thrown) and it is knocked half as far, by
//!   anything ([`knock_taken`]): across the ground, the throw upward as it
//!   was (mine: a knock "as far" is the push along the ground; doubling the
//!   throw up too would have had it four times as far);
//! - 50 more health as it is drunk ([`grown`]), and room for it, 150 at the
//!   most ([`most`]); the healing potion, the heal pool and health coming
//!   back by itself stop at 100 still and never take any away
//!   ([`mended`]); and at its end whatever is over 100 is gone
//!   ([`shrunk`]);
//! - 0.8 of its pace ([`pace`]), on top of whatever else makes it faster or
//!   slower.

use crate::bridge_wars::HEALTH;
use crate::chat::Weapon;

/// How long it lasts, in seconds (Hajun: "for 10 second").
pub const GIANT_SECS: f32 = 10.0;
/// How much bigger you are drawn (Hajun: "two times as big"); what bumps
/// into things stays a person's size, and so does a punch's reach (the
/// integrator's).
pub const GIANT_SCALE: f32 = 2.0;
/// How long growing to it, and shrinking back, takes, in seconds (the
/// integrator's: "growing and shrinking over a quarter of a second, not at
/// once").
pub const GIANT_GROW_SECS: f32 = 0.25;
/// How much further your punches knock, and how much of a knock you take
/// (Hajun: "your punches knock 2x as far, you take half the knockback").
pub const GIANT_KNOCKS: f32 = 2.0;
pub const GIANT_KNOCKED: f32 = 0.5;
/// How much health more you have at once, and the most you can have while
/// it lasts (Hajun: "50 extra hp"; 150 at the most, the integrator's).
pub const GIANT_HEALTH: f32 = 50.0;
pub const GIANT_MOST: f32 = 150.0;
/// Your pace, as a share of it (Hajun: "ur speed is 0.8x").
pub const GIANT_PACE: f32 = 0.8;

/// How many times a plain knock's push along the ground a blow `with` that
/// knocks, by someone who is a `giant` or not: twice for a giant's hand,
/// sword or Knight (Hajun: "your punches knock 2x as far"; its Knight's
/// blows the integrator's, a knight whose owner is a giant being one), and
/// once for anything else, a fireball's blast among it.
pub fn knock_given(giant: bool, with: Weapon) -> f32 {
    if giant && matches!(with, Weapon::Fists | Weapon::Sword(_) | Weapon::Knight) {
        GIANT_KNOCKS
    } else {
        1.0
    }
}

/// How much of a knock's push along the ground someone takes: half, as a
/// giant (Hajun: "you take half the knockback"), whatever knocked them.
pub fn knock_taken(giant: bool) -> f32 {
    if giant { GIANT_KNOCKED } else { 1.0 }
}

/// How much of their pace someone has: 0.8 as a giant (Hajun: "ur speed
/// is 0.8x"), the rest as it was.
pub fn pace(giant: bool) -> f32 {
    if giant { GIANT_PACE } else { 1.0 }
}

/// The most health someone may have: 150 as a giant, else 100 (what a bar
/// is drawn out of).
pub fn most(giant: bool) -> f32 {
    if giant { GIANT_MOST } else { HEALTH }
}

/// Health as the potion is drunk: 50 more, to 150 at the most (Hajun: "u
/// have 50 extra hp"). Each drink gives it, one drunk while the last
/// still lasts too (mine; a Lucky Box can give a second).
pub fn grown(health: f32) -> f32 {
    if health <= 0.0 { health } else { (health + GIANT_HEALTH).min(GIANT_MOST) }
}

/// Health as it ends: whatever is over 100 gone, the rest kept (the
/// integrator's: "at its end whatever is over 100 is gone").
pub fn shrunk(health: f32) -> f32 {
    health.min(HEALTH)
}

/// Whether health going from `before` to `left` is a giant's end and no
/// blow, `giant` being whether it is one still: no red number for it (mine:
/// a giant shrinking is not hurt, and online a device sees only the health
/// fall by up to 50).
pub fn ended(before: f32, left: f32, giant: bool) -> bool {
    !giant && before > HEALTH && left == shrunk(before)
}

/// Health after `amount` is given back by a healing potion, a heal pool or
/// by itself: up to 100 and no further, and never less than it was (a
/// giant over 100 keeps what it has, and is given nothing).
pub fn mended(health: f32, amount: f32) -> f32 {
    if health >= HEALTH { health } else { (health + amount).min(HEALTH) }
}

/// How big a body is drawn after `dt` seconds more, being `now` times a
/// person's size and a `giant` or not: toward [`GIANT_SCALE`] or back to
/// 1, the whole of the way in [`GIANT_GROW_SECS`], and no further.
pub fn size_toward(now: f32, giant: bool, dt: f32) -> f32 {
    let to = if giant { GIANT_SCALE } else { 1.0 };
    let step = (GIANT_SCALE - 1.0) / GIANT_GROW_SECS * dt.max(0.0);
    if now < to { (now + step).min(to) } else { (now - step).max(to) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn its_end_is_no_blow() {
        assert!(ended(150.0, 100.0, false));
        assert!(ended(130.0, 100.0, false));
        // Still a giant: a blow that leaves it at 100 is a blow.
        assert!(!ended(120.0, 100.0, true));
        // Under 100 at its end, nothing to cut; and a blow is a blow.
        assert!(!ended(100.0, 80.0, false));
        assert!(!ended(150.0, 90.0, false));
    }

    #[test]
    fn a_giant_knocks_twice_as_far_with_its_blows_and_is_knocked_half_as_far_by_anything() {
        for blow in [Weapon::Fists, Weapon::Sword(1), Weapon::Sword(3), Weapon::Knight] {
            assert_eq!(knock_given(true, blow), 2.0, "{blow:?}");
            assert_eq!(knock_given(false, blow), 1.0, "{blow:?}");
        }
        // Nothing thrown: a fireball's blast knocks as anyone's.
        for thrown in [Weapon::Fireball, Weapon::Dynamite, Weapon::Sentry, Weapon::Ghoul, Weapon::RcBomb] {
            assert_eq!(knock_given(true, thrown), 1.0, "{thrown:?}");
        }
        assert_eq!((knock_taken(true), knock_taken(false)), (0.5, 1.0));
        // A giant's punch on a giant: as a person's on a person.
        assert_eq!(knock_given(true, Weapon::Fists) * knock_taken(true), 1.0);
    }

    #[test]
    fn a_giant_goes_at_four_fifths_of_its_pace() {
        assert_eq!((pace(true), pace(false)), (0.8, 1.0));
    }

    #[test]
    fn fifty_more_health_as_it_is_drunk_to_150_and_over_100_gone_at_its_end() {
        assert_eq!(grown(100.0), 150.0);
        assert_eq!(grown(30.0), 80.0);
        assert_eq!(grown(120.0), 150.0, "a second drunk while the first lasts: to 150 and no more");
        assert_eq!(grown(0.0), 0.0, "nothing for the dead");
        assert_eq!((most(true), most(false)), (150.0, 100.0));
        assert_eq!(shrunk(140.0), 100.0);
        assert_eq!(shrunk(64.0), 64.0, "what is under 100 is kept");
    }

    #[test]
    fn heals_stop_at_100_and_never_take_from_a_giant() {
        assert_eq!(mended(60.0, 50.0), 100.0);
        assert_eq!(mended(30.0, 50.0), 80.0);
        assert_eq!(mended(140.0, 50.0), 140.0, "over 100 kept, nothing given");
        assert_eq!(mended(100.0, 5.0), 100.0);
    }

    #[test]
    fn it_grows_and_shrinks_over_a_quarter_of_a_second_not_at_once() {
        let mut size = 1.0;
        let mut frames = 0;
        while size < GIANT_SCALE {
            size = size_toward(size, true, 1.0 / 60.0);
            frames += 1;
            assert!(size <= GIANT_SCALE);
        }
        assert!((14..=16).contains(&frames), "{frames} frames to grow");
        assert_eq!(size_toward(size, true, 1.0), GIANT_SCALE, "and stays");
        let half = size_toward(GIANT_SCALE, false, GIANT_GROW_SECS / 2.0);
        assert!((half - 1.5).abs() < 1e-5, "{half}");
        assert_eq!(size_toward(half, false, 1.0), 1.0);
        assert_eq!(size_toward(1.0, false, 0.1), 1.0, "a person stays a person");
    }
}
