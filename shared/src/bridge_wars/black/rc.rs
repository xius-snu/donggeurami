//! RC Bomb (since 2026-12-13; Hajun's sheet: "RC Bomb: cost: 3 amethyst,
//! max stack 1; see rcbombcar.blend - you tap it and it spawns the
//! rcbombcar in front of you on a ground, and the camera is now centered
//! toward that rcbombcar - it only moves when u move it with joystick so if
//! u dont move joystick it stays still, and it can fall off map, but
//! instead of rotating wide like car, it should be very similar to player
//! rotation like almost instant so make it same as player movement rotation
//! style. there is a 20s timer that counts down, and the antenna blinks red
//! light. your ui attack/sword button is now a bomb button, and you control
//! the rcbombcar with a joystick. it is faster than a person, but slower
//! than a person with speed boost - in the middle. the car has a small red
//! radius blast circle around it that everyone can see, this blast circle
//! radius is similar radius as the initial potion drinking radius, and that
//! is the explosion radius. the car explodes like a fireball either when
//! the timer is up or you press the bomb button - during this time, you
//! should only see the joystick, the bomb button, and jump button, nothing
//! else. after u detonate it, it deals 55dmg to players in the radius, big
//! knockback, a 5m hole in the bridge, 55 off an anchor, it has 40hp - so
//! it has healthbar - and it is attackable with normal attack, fireball,
//! sentry, anchor laser, etc, and it still explodes on death. after
//! explosion, u stay for a bit to see the explosion and the effects like
//! 0.6s, and then the camera goes back to where u are and ur ui and
//! movement is restored. for the design, just the carbody material should
//! change according to team color: yellow = #99890DFF, blue: #2B1F99FF,
//! red: #99211FFF, green: #249900FF, and the antennaballlight material
//! should be the illuminating blinking red light like a rc car").
//!
//! It is [`crate::Utility::RcBomb`], sold at the black stall for 3
//! amethyst, one to a button, pressed, and used as `Use::Rc` (the frame,
//! `bmcore`'s). **The car is a unit** of kind
//! [`super::super::units::UnitKind::Car`] (`bmhooks`'): it has health, is
//! hit and shot as a player is, and is ended once. What is here is what
//! both hosts go by, the server online and a device offline:
//!
//! - where it comes out ([`comes_out`]);
//! - **a person's car is their device's**, as their body is: moved there,
//!   told to the server ([`Asked::Drive`]), which takes each move only if
//!   the car could have made it ([`Pace`]);
//! - **a seat of the computer's drives one too**, by a [`Drive`] its mind
//!   names each frame (`bots::Order::rc`), which the host steps it by
//!   ([`steer`]);
//! - **it blows up** at the press of the bomb button ([`Asked::Bomb`]), at
//!   [`RC_SECS`], as its health goes, as its driver dies or is out, and as a
//!   bus runs it over: all of it one blast ([`blows`]), which hurts as
//!   [`RC_DAMAGE`] through every shield, knocks [`knock_of`] as hard, takes
//!   [`RC_DAMAGE`] off an anchor it reaches ([`reaches_anchor`]) and the
//!   planks within [`RC_PLANKS`]. Off the world it is gone without one.

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

use super::super::units::UnitEnd;
use super::super::{BLAST_HEIGHT, FIREBALL_KNOCK, FIREBALL_LIFT};
use crate::chat::Weapon;

/// How fast the car goes, in metres a second: between a run (10) and a run
/// on the speed potion (14) (the integrator's; Hajun: "it is faster than a
/// person, but slower than a person with speed boost - in the middle").
pub const RC_SPEED: f32 = 12.0;
/// How long it goes before it blows up of itself, in seconds (Hajun: "a
/// 20s timer").
pub const RC_SECS: f32 = 20.0;
/// How far in front of you it comes, in metres (the integrator's).
pub const RC_AHEAD: f32 = 1.5;
/// How far its blast reaches, in metres, the red ring round it: the ring
/// round you as a potion's drink begins (the game's
/// `utility::DRINK_RING_FROM`; Hajun: "similar radius as the initial potion
/// drinking radius").
pub const RC_RADIUS: f32 = 2.3;
/// Its health, and what its blast takes off every enemy character and an
/// enemy anchor it reaches (Hajun: "55dmg", "55 off an anchor", "40hp").
pub const RC_HEALTH: f32 = 40.0;
pub const RC_DAMAGE: f32 = 55.0;
/// How much harder its blast knocks than a fireball's (the integrator's;
/// Hajun: "big knockback").
pub const RC_KNOCK: f32 = 1.5;
/// How far round its blast the planks of a bridge go, in metres (Hajun:
/// "a 5m hole in the bridge", as a fireball's), and the traps lying there,
/// as a fireball's blast takes them as far as it takes planks.
pub const RC_PLANKS: f32 = 5.0;
/// How long after it is gone the camera goes back to you, in seconds
/// (Hajun: "like 0.6s").
pub const RC_BACK: f32 = 0.6;

/// How far under where you stand the ground in front of you may be for the
/// car to come out on it, in metres, and how far over (mine: a drop a body
/// would walk off and come down from unhurt, and a step it walks up); out
/// of that, or over the void, it comes out at your feet (the integrator's:
/// "no ground there: at your feet").
pub const OUT_DROP: f32 = 2.0;
pub const OUT_RISE: f32 = 0.5;

/// How fast a car can be told to have gone, across the ground, in metres a
/// second: its speed with the slack a body's moves have (the server's
/// `players::MOST_SPEED` is the boosted car's with 30% over; mine, the same
/// 30%).
pub const MOST_SPEED: f32 = RC_SPEED * 1.3;
/// How fast it can rise, in metres a second: a jump's, as a body's
/// (`players::MOST_RISE`, 8.5 with 30% over). Falling is not limited.
pub const MOST_RISE: f32 = 8.5 * 1.3;
/// How far a car can seem to go between two moves that come together, in
/// metres, as a body's (`players::BURST`).
pub const BURST: f32 = 4.0;

/// How close to the point its mind names a computer's car comes to a stop,
/// in metres (mine: a little under a body's width).
pub const ARRIVED: f32 = 0.3;

/// Where the car of someone standing at `at`, facing `yaw` (radians, -Z
/// turned by it is ahead), comes out: [`RC_AHEAD`] in front of them, on the
/// ground there if `ground` (the land's or a bridge's height at a point
/// across, none over the void) has any within [`OUT_DROP`] under their feet
/// and [`OUT_RISE`] over them; and otherwise at their own feet.
pub fn comes_out(at: Vec3, yaw: f32, ground: impl Fn(Vec2) -> Option<f32>) -> Vec3 {
    let ahead = Vec2::new(-yaw.sin(), -yaw.cos());
    let there = at.xz() + ahead * RC_AHEAD;
    match ground(there) {
        Some(height) if height >= at.y - OUT_DROP && height <= at.y + OUT_RISE => Vec3::new(there.x, height, there.y),
        _ => at,
    }
}

/// How hard a blast `with` that knocks whoever it reaches, away and up, as
/// a share of a punch's: an RC Bomb's [`RC_KNOCK`] times a fireball's, a
/// fireball's its own (`FIREBALL_KNOCK`, `FIREBALL_LIFT`), anything else's
/// a punch's.
pub fn knock_of(with: Weapon) -> (f32, f32) {
    match with {
        Weapon::Fireball => (FIREBALL_KNOCK, FIREBALL_LIFT),
        Weapon::RcBomb => (FIREBALL_KNOCK * RC_KNOCK, FIREBALL_LIFT * RC_KNOCK),
        _ => (1.0, 1.0),
    }
}

/// Whether a car's blast at `at` reaches an anchor standing at `anchor`
/// across the ground with its foot at `foot`: within [`RC_RADIUS`] of its
/// edge (`ANCHOR_RADIUS` round its middle, as a punch's reach is counted,
/// `anchor_in_reach`) and a blast's height of it ([`BLAST_HEIGHT`]).
pub fn reaches_anchor(at: Vec3, anchor: Vec2, foot: f32) -> bool {
    super::super::anchor_in_reach(at.xz(), anchor, RC_RADIUS) && (at.y - foot).abs() <= BLAST_HEIGHT
}

/// Whether a car that has ended `why` blows up as it goes: every way but
/// out of the world (the integrator's: "Off the world it is gone without a
/// blast"): its bomb pressed or its clock run out ([`UnitEnd::Ended`], by
/// its own lane), its health gone ([`UnitEnd::Killed`]), a bus
/// ([`UnitEnd::RunOver`]; "a bus ends it (it blows up)").
pub fn blows(why: UnitEnd) -> bool {
    why != UnitEnd::Fell
}

/// How a car's own driving is checked, as a body's moves are (the
/// server's `players::Pace`): what it has in hand to move with is earned as
/// time passes, at the fastest it could go ([`MOST_SPEED`] across,
/// [`MOST_RISE`] up), kept up to [`BURST`], and spent as it goes. A move
/// that costs more than there is in hand could not have been made.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pace {
    /// When the last move was taken, by the host's clock in seconds.
    at: f64,
    across: f32,
    up: f32,
}

impl Pace {
    /// A car come out at `now`, with a burst in hand.
    pub fn new(now: f64) -> Self {
        Self {
            at: now,
            across: BURST,
            up: BURST,
        }
    }

    /// Takes the move from `from` to `to` at `now`, if the car could have
    /// made it. Whether it was taken: refused, nothing is spent.
    pub fn take(&mut self, from: Vec3, to: Vec3, now: f64) -> bool {
        if !to.is_finite() {
            return false;
        }
        let since = (now - self.at).max(0.0) as f32;
        let across = (self.across + since * MOST_SPEED).min(BURST);
        let up = (self.up + since * MOST_RISE).min(BURST);
        let went = from.xz().distance(to.xz());
        let rose = (to.y - from.y).max(0.0);
        if went > across || rose > up {
            return false;
        }
        self.at = now;
        self.across = across - went;
        self.up = up - rose;
        true
    }
}

/// How a seat of the computer's drives its car this frame
/// (`bots::Order::rc`, the `bots` lane's to fill): toward the point `to`
/// across the ground, if any, at [`RC_SPEED`] ([`steer`]); a jump, as a
/// body's; on off an edge, as a body that means to leave the ground it is
/// on does (`bots::Body::leap`); or its bomb, now. The host steps the car
/// by the last it was told until it is told another.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Drive {
    pub to: Option<Vec2>,
    pub jump: bool,
    pub leap: bool,
    pub blow: bool,
}

/// The walk of a car at `at` toward `to`, in metres a second across the
/// ground: [`RC_SPEED`] that way, slowed to come to rest on it, and
/// nothing within [`ARRIVED`] of it.
pub fn steer(at: Vec3, to: Vec2) -> Vec2 {
    let way = to - at.xz();
    let far = way.length();
    if far <= ARRIVED {
        return Vec2::ZERO;
    }
    // At its speed until it is within a frame or so of a hundredth of a
    // second of it, then no faster than takes it there in a tenth.
    way / far * RC_SPEED.min(far * 10.0)
}

/// What a person's device asks of the server about its RC Bomb's car
/// (`Ask::Rc`, since 2026-12-13): it is at `at` facing `yaw`, sent while
/// it moves, as often as a body's moves (15 times a second); or its bomb
/// is pressed. Each names the car ([`crate::UnitSeen::id`]), which is
/// refused if it is not the asker's.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Asked {
    Drive { id: u32, at: [f32; 3], yaw: f32 },
    Bomb { id: u32 },
}

/// What the server says of an RC Bomb's car (`Tell::Rc`, since
/// 2026-12-13).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Told {
    /// To everyone in the game: whoever is in `seat` has a car out, the
    /// unit numbered `id`, at `at` facing `yaw`, which blows up of itself
    /// at `until` by the town's clock. Its driver's device takes it from
    /// here, and everyone's blinks its light faster as that comes.
    Out { seat: u8, id: u32, at: [f32; 3], yaw: f32, until: f64 },
    /// To its driver: a move of the car's was not taken, and it is at `at`
    /// facing `yaw` (as `Tell::PutBack` puts a body back).
    PutBack { id: u32, at: [f32; 3], yaw: f32 },
    /// To everyone in the game: the car numbered `id`, of whoever is in
    /// `seat`, is gone at `at`, blown up if `blew` (and out of the world
    /// if not): everyone draws the blast, and its driver's device gives
    /// them their body back [`RC_BACK`] later.
    Over { seat: u8, id: u32, at: [f32; 3], blew: bool },
    /// To one person: a car's blast at `from` has knocked you
    /// ([`knock_of`]), as `Tell::Knocked` knocks for a punch or a
    /// fireball.
    Knocked { from: [f32; 3] },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_comes_out_in_front_on_ground_and_at_your_feet_over_the_void_a_wall_or_a_drop() {
        let at = Vec3::new(10.0, 2.0, -4.0);
        // Facing -Z, up the screen.
        let flat = comes_out(at, 0.0, |_| Some(2.0));
        assert!((flat - Vec3::new(10.0, 2.0, -4.0 - RC_AHEAD)).length() < 1e-5, "{flat}");
        // Facing +X: turned three quarters.
        let right = comes_out(at, -std::f32::consts::FRAC_PI_2, |_| Some(2.2));
        assert!((right - Vec3::new(10.0 + RC_AHEAD, 2.2, -4.0)).length() < 1e-4, "{right}");
        assert_eq!(comes_out(at, 0.0, |_| None), at, "over the void");
        assert_eq!(comes_out(at, 0.0, |_| Some(2.0 + OUT_RISE + 0.1)), at, "a wall");
        assert_eq!(comes_out(at, 0.0, |_| Some(2.0 - OUT_DROP - 0.1)), at, "a drop");
        let below = comes_out(at, 0.0, |_| Some(1.0));
        assert!((below.y - 1.0).abs() < 1e-6, "a step down is ground: {below}");
    }

    #[test]
    fn its_blast_knocks_half_again_as_hard_as_a_fireball_s_and_reaches_an_anchor_by_its_edge() {
        let (back, up) = knock_of(Weapon::RcBomb);
        assert!((back - FIREBALL_KNOCK * 1.5).abs() < 1e-6 && (up - FIREBALL_LIFT * 1.5).abs() < 1e-6);
        assert_eq!(knock_of(Weapon::Fireball), (FIREBALL_KNOCK, FIREBALL_LIFT));
        assert_eq!(knock_of(Weapon::Dynamite), (1.0, 1.0));
        let anchor = Vec2::new(0.0, 130.0);
        let edge = RC_RADIUS + crate::ANCHOR_RADIUS;
        assert!(reaches_anchor(Vec3::new(edge - 0.01, 0.0, 130.0), anchor, 0.0));
        assert!(!reaches_anchor(Vec3::new(edge + 0.01, 0.0, 130.0), anchor, 0.0));
        assert!(!reaches_anchor(Vec3::new(1.0, -BLAST_HEIGHT - 0.1, 130.0), anchor, 0.0), "under the island");
    }

    #[test]
    fn it_blows_up_every_way_it_ends_but_off_the_world() {
        assert!(blows(UnitEnd::Ended) && blows(UnitEnd::Killed) && blows(UnitEnd::RunOver));
        assert!(!blows(UnitEnd::Fell));
    }

    #[test]
    fn its_driving_is_taken_up_to_its_speed_and_a_jump_s_rise_and_no_faster() {
        let mut pace = Pace::new(10.0);
        let mut at = Vec3::ZERO;
        let mut now = 10.0;
        // At its own speed, fifteen moves a second, for five seconds.
        for _ in 0..75 {
            now += 1.0 / 15.0;
            let to = at + Vec3::new(RC_SPEED / 15.0, 0.0, 0.0);
            assert!(pace.take(at, to, now), "at {now}");
            at = to;
        }
        // A jump: up as fast as a body's jump leaves the ground.
        now += 0.1;
        assert!(pace.take(at, at + Vec3::Y * 0.85, now));
        at += Vec3::Y * 0.85;
        // Falling is never too fast.
        now += 0.1;
        assert!(pace.take(at, at - Vec3::Y * 30.0, now));
        at -= Vec3::Y * 30.0;
        // Twice its speed, for long: refused before a second is out.
        let mut refused = None;
        for step in 0..30 {
            now += 1.0 / 15.0;
            let to = at + Vec3::new(2.0 * RC_SPEED / 15.0, 0.0, 0.0);
            if pace.take(at, to, now) {
                at = to;
            } else {
                refused = Some(step);
                break;
            }
        }
        assert!(refused.is_some_and(|step| step < 15), "{refused:?}");
        // A leap across the map, refused; and nothing spent by it.
        let held = pace;
        assert!(!pace.take(at, at + Vec3::new(40.0, 0.0, 0.0), now));
        assert_eq!(pace, held);
        assert!(!pace.take(at, Vec3::NAN, now + 1.0));
    }

    #[test]
    fn a_computer_s_car_steers_at_its_speed_and_comes_to_rest_on_the_point() {
        let at = Vec3::new(0.0, 1.0, 0.0);
        let far = steer(at, Vec2::new(30.0, 0.0));
        assert!((far.length() - RC_SPEED).abs() < 1e-4 && far.x > 0.0, "{far}");
        let near = steer(at, Vec2::new(0.6, 0.0));
        assert!(near.length() < RC_SPEED && near.length() > 0.0, "{near}");
        assert_eq!(steer(at, Vec2::new(ARRIVED * 0.5, 0.0)), Vec2::ZERO);
    }

    #[test]
    fn what_is_asked_and_told_of_it_goes_through_the_wire_as_it_was() {
        let asked = [Asked::Drive { id: 70_000, at: [1.5, -2.0, 130.25], yaw: 1.25 }, Asked::Bomb { id: 3 }];
        for ask in asked {
            assert_eq!(postcard::from_bytes::<Asked>(&postcard::to_allocvec(&ask).unwrap()).unwrap(), ask);
        }
        let told = [
            Told::Out { seat: 5, id: 9, at: [0.0, 1.0, 2.0], yaw: -0.5, until: 1_794_000_020.5 },
            Told::PutBack { id: 9, at: [3.0, 1.0, 2.0], yaw: 0.25 },
            Told::Over { seat: 5, id: 9, at: [3.0, 1.0, 2.0], blew: true },
            Told::Knocked { from: [3.0, 1.0, 2.0] },
        ];
        for tell in told {
            assert_eq!(postcard::from_bytes::<Told>(&postcard::to_allocvec(&tell).unwrap()).unwrap(), tell);
        }
    }
}
