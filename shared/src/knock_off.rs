//! Knock Off, on an island of ice (since 2026-11-18; Hajun: "You spawn on a
//! tiny icy circular island with 2~4 other ppl (fill with ai like bridgewars
//! and its deathmatch so 1v1v1v1) ... Everyone is frozen in place, and before
//! every certain time interval like 10 second, you choose the direction and
//! intensity that you wanna slide. Then after the interval, everyone goes
//! toward that direction and intensity and collide, some ppl will be knocked
//! off. You keep going until last player surviving is the winner ... Map =
//! iceisland"): four seats, every one for themselves, the computer taking the
//! seats people leave, everyone aiming at once and then sliding at once, on
//! `iceisland.glb` ([`Venue::KnockOff`](crate::Venue::KnockOff)). Its rules
//! are in this module, and the server and the device both play by them, as
//! by Bridge Wars' in [`crate::bridge_wars`]; how its table fills, starts and
//! pays is [`crate::table`]'s.
//!
//! A game is a [`Game`], stepped by whoever runs it: the server online, the
//! device offline, each carrying out what it comes to ([`Event`]) and sending
//! or drawing what everyone sees of it ([`KnockRound`]). Turn after turn:
//!
//! 1. **Aim** ([`FIRST_AIM`] the first turn, [`AIM`] after): nobody moves.
//!    Each person sets which way and how hard ([`Ask::Aim`]), seen by
//!    nobody else, and may say they are ready ([`Ask::Ready`]); once every
//!    person still in is, the aim is over. The computer's players weigh
//!    what to do meanwhile, each making up its mind at a moment of its own.
//! 2. **Reveal** ([`REVEAL`]): everyone's arrow is shown.
//! 3. **Slide**: everyone sets off at once and slides until everything on
//!    the ice has stopped, bouncing off each other; whoever's middle passes
//!    the edge goes into the sea and is out ([`Slide`]: the same on every
//!    machine to the bit, from the same start).
//! 4. **Break** ([`BREAK`], mine): the edge of the ice breaks off, and takes
//!    whoever stands on what breaks. How much goes and from which side are
//!    thrown for every break of every game since 2026-12-06 ([`Floe`];
//!    Hajun: "sometimes it shrinks a bunch, sometimes it shrinks normal ...
//!    sometimes just the top region shrinks, somtime right, sometime
//!    center/all equally, etc, rly randomly"), and what goes is seen, thin
//!    and cracked, from the turn's beginning. One break with another the
//!    ice keeps about [`KEEPS`] of its size, which every break kept until
//!    then ([`size_in`]; a twelfth of the island a turn until 2026-11-30).
//!
//! until one is left, who wins ("You keep going until last player surviving
//! is the winner"), or nobody. Places go by when you went in, the last first:
//! by the turn, and in a turn by the moment, to the step of the slide, so
//! that of two who knock each other in, whoever stayed on longer comes
//! first (mine); those the ice broke under after it, together; whoever went
//! in at the very same moment sharing a place ([`table::split`] pays them).
//!
//! **Knock offs** (since 2026-12-06; Hajun, 2026-12-05: "in the knock off
//! minigame results panel, it shows "turns survived" but instead u should
//! show "knock offs" which is the amount of ppl u knocked off directly, and
//! that should be considered in ur sr gain/sr loss slightly too"): whoever
//! goes in, in a slide or with the ice that breaks under them after it, is a
//! knock off of whoever hit them last in that slide ([`Event::Fell`]'s `by`),
//! and of nobody's if nobody hit them; counted for every seat, the
//! computer's too ([`Game::knock_offs`]), they are the results' score, and
//! a few SR on top of the place ([`sr_for`]). The places go as they did.
//!
//! **The island is thrown afresh for every table** (since 2026-11-27, Hajun:
//! "each game, a truly random shape of island forms. check out blobmaker.app,
//! and set both the two sliders all the way to the right side"): a [`Floe`],
//! made from a seed the server throws as the table opens and sends its room
//! ([`Island`]), so that everyone walks about on it while the table waits.
//! **Nobody is stood on a spot as the game begins** (Hajun: "i dont want
//! fixed starting positions ... wherever ur last position was (or nearest
//! surface position before falling into the water if u fell into the water
//! at the start time) is your starting position, so collision matters during
//! waiting period too so u cant start on top of each other"): each begins
//! where they stood as the countdown ended ([`Game::begin`], [`settle`]).

mod computer;
mod floe;
mod hop;
mod loiter;
mod slide;
#[cfg(test)]
mod stand_ins;

use std::f32::consts::TAU;
use std::sync::Arc;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

pub use computer::{PERSONAS, Patch, Persona, Taste, persona_for};
pub use floe::{AREA_RADIUS, Floe, POINTS, RIM, STOOD_BACK};
pub use hop::{COMPUTER_HOPS_IN_PLAY, HOP_FALL_PULL, HOP_RISE_PULL, HOP_SPEED, Hops, computer_may_hop, hop_height, hop_secs, may_hop};
pub use loiter::{Loiter, ROOM};
pub use slide::{Ending, Hit, Slide};

#[cfg(test)]
use crate::bots::Dice;
use crate::table;
use computer::{Habits, Mind};

/// Whether the computer's players play, and walk about before the game, as
/// they did until 2026-12-10 ([`computer`], [`Loiter`]): for the stand-ins
/// to measure that day's changes against, by `RT_KO_BEFORE` in the
/// environment of a test run. Never in the game, which plays as it does now.
#[cfg(test)]
fn as_before() -> bool {
    std::env::var_os("RT_KO_BEFORE").is_some()
}

#[cfg(not(test))]
const fn as_before() -> bool {
    false
}

/// How far the ice reached from the middle while the island was a disc
/// (Hajun's `iceisland.glb`, 24 m across, until 2026-11-27), in metres: the
/// size the ice's breaking was counted against, a twelfth of it a turn
/// until 2026-11-30 ([`size_in`]), and where a seat stands before its
/// island is known ([`arrival`]).
pub const RADIUS: f32 = 12.0;

/// How far out from the deepest spot of the ice toward its own side
/// ([`side`]) each seat arrives while the table waits, as a share of how deep
/// that spot is ([`waiting_spot`]): 7 m out on the disc of 12 it was.
const ARRIVING: f32 = 7.0 / 12.0;

/// How far in from the edge of the ice the first break will leave everyone
/// arrives, at the least, in metres ([`waiting_spot`]; mine): a body's
/// reach, so that whoever never walks anywhere before the game does not
/// begin it on ice that is already going.
const ARRIVES_IN: f32 = BODY;

/// How far out from its middle a body reaches as it slides and hits, in
/// metres: everyone is a disc this wide either way (mine: a little wider
/// than a body, 0.45, so that a hit that looks as though it lands does).
pub const BODY: f32 = 0.6;

/// One step of a slide, in seconds: the server and every device step it by
/// this and nothing else, so that each comes to the same place ([`Slide`]).
pub const STEP: f32 = 1.0 / 120.0;

/// How fast the ice slows whatever slides on it, in metres a second each
/// second: everyone alike, evenly, until they stop.
pub const ICE: f32 = 5.0;

/// How far a slide goes on an empty island for each step of power, in
/// metres, and the most power there is: power is distance (mine), so that
/// the arrow drawn while aiming is as long as the slide, and 10 all but
/// crosses the island (22 m, on ice 24 across). Hajun: "right side is a up
/// down arrow for controlling intensity". It was 2.6, 10 crossing the whole
/// island and more, until whole games of the computer's players were over
/// in two or three turns: a slide that long put whoever it hit in the sea
/// from anywhere, and whoever it missed too.
pub const METRES_A_POWER: f32 = 2.2;
pub const MOST_POWER: u8 = 10;

/// How much of the speed two bodies meet at they part at, along the line
/// between their middles (mine): 0.9, so that one sliding straight into
/// another standing still hands it nearly all of its speed and all but
/// stops, as a curling stone does, and a hit is worth aiming. (0.8 and 0.7
/// made games no longer, nor two who meet head on any likelier to stay on.)
pub const BOUNCE: f32 = 0.9;

/// The longest a slide goes on, in seconds; and how slow everything left on
/// the ice has to be going for it to be over before that, in metres a
/// second.
pub const SLIDE_MOST: f32 = 6.0;
pub const STOPPED: f32 = 0.05;

/// How fast whoever goes over the edge drops toward the sea, in metres a
/// second each second (the game's `FALL_GRAVITY`), and how far below the
/// ice's top they sink at the most, in metres: the ice's depth.
pub const FALL: f32 = 33.0;
pub const SUNK: f32 = 3.0;

/// How long everyone has to aim, in seconds: 12 the first turn, the game
/// being new (mine), and 10 after (Hajun: "before every certain time
/// interval like 10 second, you choose the direction and intensity that you
/// wanna slide").
pub const FIRST_AIM: f32 = 12.0;
pub const AIM: f32 = 10.0;

/// How long everyone's arrow is shown before everyone slides, in seconds.
pub const REVEAL: f32 = 0.8;

/// How long a slide is held once everything on the ice has stopped, in
/// seconds, so that whoever went over last is seen into the sea.
pub const SETTLE: f32 = 0.6;

/// How long the ice takes to break at the end of a turn, in seconds (mine).
pub const BREAK: f32 = 1.2;

/// The first turn, as turns are counted: played on the whole island, as
/// everyone walked about on it before the game.
pub const FIRST_TURN: u16 = 1;

/// The last turn there is: at its end the ice is gone, and whoever is on it
/// goes in with it ([`Floe::across`]).
pub const LAST_TURN: u16 = 13;

/// How far past the edge of the ice someone's middle may be and they still
/// stand, in metres, in a slide and as the ice breaks: a millimetre, so that
/// whoever stands right on the line (as everyone who never moved stood on
/// the one it broke along after the fifth turn, while the island was a disc
/// and everyone began 7 m out) is not put in the sea by how one sum was
/// rounded.
const ON_THE_LINE: f32 = 0.001;

/// How much of its size the ice keeps from one turn to the next, its
/// outline made smaller toward its middle: so that it loses the most at
/// first and less and less as it gets smaller (since 2026-11-30; Hajun:
/// "make it so the size of the island becomes smaller much quicker
/// initially, and then slows as it becomes smaller. i want the game to end
/// a bit quicker than now"). Until then it lost a twelfth of the whole
/// island every turn, the same at the last as at the first. Since
/// 2026-12-06 what a break keeps is thrown for each, this much taking one
/// with another ([`Floe::thrown`]); a round island's breaks keep just this
/// still ([`Floe::round`]).
pub const KEEPS: f32 = 0.85;

/// How big the ice is during `turn` (counted from 1), as a share of the
/// whole island, its outline made smaller toward its middle ([`Floe`]): the
/// whole of it the first turn, and [`KEEPS`] of what it was each turn after,
/// to the last turn there is, after which it is gone (the island's edge
/// cracks and breaks off at the end of every turn, as the shrinking ice of
/// the penguin games does, so that every game ends, and ends with everyone
/// close together: mine). On the disc of 12 m the island was until
/// 2026-11-27: 12, 10.2, 8.7, 7.4, 6.3, 5.3 m out and so on, 1.7 in the
/// last turn, and none; until 2026-11-30, 12, 11 ... 3, 2.25, 1.5, 0.75 m
/// out, and none. Multiplied out a turn at a time, which comes to the same
/// on every machine. Before the first turn, the whole island. Since
/// 2026-12-06, the breaks being thrown, this is how big a round island's
/// ice is ([`Floe::round`]) and what every other island's is held near
/// ([`Floe::across`] is how big an island's own ice is in a turn, and
/// [`Floe::rim_in`] where its edge is).
pub fn size_in(turn: u16) -> f32 {
    if turn > LAST_TURN {
        return 0.0;
    }
    let mut size = 1.0;
    for _ in 1..turn {
        size *= KEEPS;
    }
    size
}

/// How big the ice is once `turn` is over and the edge has broken off: what
/// the next turn is played on.
pub fn size_after(turn: u16) -> f32 {
    size_in(turn.saturating_add(1))
}

/// How fast a slide of `power` sets off, in metres a second: as fast as the
/// ice takes `power` times [`METRES_A_POWER`] to stop.
pub fn speed(power: u8) -> f32 {
    (2.0 * ICE * METRES_A_POWER * f32::from(power.min(MOST_POWER))).sqrt()
}

/// How far a slide of `power` goes on an empty island, in metres: what the
/// arrow drawn while aiming is as long as.
pub fn reach(power: u8) -> f32 {
    METRES_A_POWER * f32::from(power.min(MOST_POWER))
}

/// How someone aiming `way` (across the ground, x and z; any length, and
/// nothing, or anything not a number, is staying put) with `power` sets off:
/// their velocity across the ice, in metres a second. By `+ - * /` and the
/// square root alone, as the slide goes ([`Slide`]).
pub fn launch(way: Vec2, power: u8) -> Vec2 {
    let length_squared = way.x * way.x + way.y * way.y;
    if power == 0 || !length_squared.is_finite() || length_squared < 1e-12 {
        return Vec2::ZERO;
    }
    let length = length_squared.sqrt();
    let speed = speed(power);
    Vec2::new(way.x / length * speed, way.y / length * speed)
}

/// How a game of Knock Off fills, starts and pays: four seats, the computer
/// taking those people leave 10 s after the last person joined, as in
/// Bridge Wars ("fill with ai like bridgewars"); nothing to join, and 400 to
/// first since 2026-12-08 ([`PRIZES`]); 300 to first from 2026-12-06
/// (`table`'s account: Hajun, "no entrance fees, but instead, the last place
/// is -100 coin"); 100 coins to join and 400 to first from 2026-11-29
/// (Hajun: "make every minigame entrance fee to be 100 right now and 1st
/// reward is 400"); 50 to join until then.
pub const SHAPE: table::Shape = table::Shape {
    most: 4,
    fewest: 1,
    computer: true,
    wait: 10.0,
    countdown: 5.0,
    results: 15.0,
    fee: 0,
    first: 400,
};

/// What each place pays, first to fourth: first [`SHAPE`]'s `first`. **400,
/// 200, 100 and nothing** since 2026-12-08 (Hajun: "for knock off make it so
/// its: 1st: 400 coins, 2nd: 200 coins, 3rd: 100 coins, 4th: 0 coins"): the
/// last loses nothing now. 300, 100, 50 and -100 ([`table::LAST`]) from
/// 2026-12-06, with nothing to join (Hajun then: "adjust the 1st 2nd 3rd
/// price accordingly so its 100 less than what it was before"), as each came
/// away with from 2026-11-29, when it was 100 to join and 400, 200, 150 and
/// nothing ("3rd,2nd, 1st should all make a positive return, whereas last
/// place will be just maybe 0 so u lose all 100"; the 200 and 150 mine).
/// 130, 60, 10 and nothing for 50 until then.
pub const PRIZES: [i32; 4] = [SHAPE.first, 200, 100, 0];

/// SR for each knock off made in a game ([`Game::knock_offs`]), on top of
/// what its place does to a person's, won or lost (`rank::apply`'s
/// `bonus`), and the most a game's knock offs give: Hajun's "slightly"
/// (2026-12-05), when a place moves SR by up to [`crate::rank::K`] either
/// way; the numbers the integrator's (2026-12-05), so that three knock offs
/// in a game lost make about a third of the loss up, and more make no more.
pub const SR_A_KNOCK_OFF: i16 = 3;
pub const SR_FOR_KNOCK_OFFS_MOST: i16 = 9;

/// The SR `knock_offs` knock offs in a game give on top of its place
/// (since 2026-12-06): [`SR_A_KNOCK_OFF`] each, [`SR_FOR_KNOCK_OFFS_MOST`]
/// at the most.
pub fn sr_for(knock_offs: u32) -> i16 {
    let sr = i64::from(knock_offs) * i64::from(SR_A_KNOCK_OFF);
    sr.min(i64::from(SR_FOR_KNOCK_OFFS_MOST)) as i16
}

/// Something asked in a game of Knock Off ([`Ask::KnockOff`](crate::Ask::KnockOff)).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Ask {
    /// My aim this turn as it stands: which way across the ice (`x`, `z`,
    /// the game's axes, any length; nothing is staying put) and how hard,
    /// 0 to [`MOST_POWER`]. Sent as it changes while everyone aims; the last
    /// one heard before the aim is over is the slide ([`Game::aim`]).
    Aim { x: f32, z: f32, power: u8 },
    /// I am ready: my aim is as it stands, and once every person still in
    /// is ready the aim is over for everyone ([`Game::ready`]).
    Ready,
}

/// Something told one device in a game of Knock Off
/// ([`Tell::KnockOff`](crate::Tell::KnockOff)).
#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
pub enum Tell {
    /// Your aim as the game holds it ([`Game::aim_of`]): sent to a device
    /// that comes back to the game while everyone aims, so that its arrow
    /// is drawn where it was left. Nobody's aim is sent to anyone else
    /// before the reveal.
    Aimed { x: f32, z: f32, power: u8 },
}

/// Registers this game's own replicated components, after the board
/// ([`table::Board`]): what everyone in a game sees of it ([`KnockRound`]),
/// and the island it is played on ([`Island`], since 2026-11-27).
pub fn register(app: &mut App) {
    app.replicate::<KnockRound>().replicate::<Island>();
}

/// The island a table of Knock Off is played on, on the entity its room is
/// sent, beside the board ([`table::Board`]), from the moment the table opens:
/// the seed its outline is thrown from ([`Floe::thrown`]), which the server
/// throws as the table opens, nobody choosing it. Every device makes the
/// very island the server plays on from it, to the bit, for everyone to walk
/// about on while the table waits and to play every slide on. Eight bytes.
#[derive(Component, Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct Island {
    pub seed: u64,
}

impl Island {
    /// Its outline.
    pub fn floe(&self) -> Floe {
        Floe::thrown(self.seed)
    }
}

/// Which way from the middle of the island the player in `seat` is, as they arrive and as
/// the camera looks over it from their side (of length one): one of the diagonals, an
/// eighth of the turn round from +Z and a quarter on from one seat to the next.
pub fn side(seat: usize) -> Vec2 {
    (Quat::from_rotation_y(seat_angle(seat)) * Vec3::Z).xz()
}

/// The turn about the upright that puts +Z out on `seat`'s side ([`side`]) and points -Z
/// from there at the middle.
fn seat_angle(seat: usize) -> f32 {
    TAU / 8.0 + (seat % SHAPE.most) as f32 * TAU / 4.0
}

/// Where the player in `seat` stands as they arrive on the game's venue before its island
/// is known, and which way they face: 7 m out on their side, as on the disc of 12 m the
/// island was until 2026-11-27, facing the middle. The game stands them on its island as
/// it comes ([`waiting_spot`]).
pub fn arrival(seat: usize) -> (Vec3, Quat) {
    let turn = Quat::from_rotation_y(seat_angle(seat));
    (turn * Vec3::new(0.0, 0.0, ARRIVING * RADIUS), turn)
}

/// Where the player in `seat` stands as they arrive on `floe` while its table waits, and
/// which way they face: round the deepest spot of the ice ([`Floe::middle`]), out from it
/// toward their own side ([`side`]) [`ARRIVING`] of as far as it is deep, facing the
/// middle (mine): so on the ice however it is shaped, at least a third as deep in as its
/// deepest, the four seats apart, and on the round island 7 m out, where the disc stood
/// everyone. (Along their side from the island's own middle, as on the disc, put some in
/// a bay a hand's breadth from the sea.) And since 2026-12-06, the first break being
/// thrown and taking a side of the island as often as not, never on ice it will take: a
/// spot that would be is the nearest to it on what that break leaves, [`ARRIVES_IN`] in
/// (three in a hundred are; none was while every break was even). From there they walk
/// where they like: nobody is stood anywhere as the game begins ([`Game::begin`]).
pub fn waiting_spot(seat: usize, floe: &Floe) -> (Vec3, Quat) {
    let at = floe.middle(FIRST_TURN) + side(seat) * floe.deepest(FIRST_TURN) * ARRIVING;
    let at = floe.nearest_inside(at, FIRST_TURN + 1, ARRIVES_IN);
    (Vec3::new(at.x, 0.0, at.y), Quat::from_rotation_y(seat_angle(seat)))
}

/// Where everyone begins as play begins (Hajun, 2026-11-27: "i dont want fixed starting
/// positions. i want it so that in the "waiting phase" right now where u can move around
/// freely - that is when u choose ur starting position, and when the game start, wherever
/// ur last position was (or nearest surface position before falling into the water if u
/// fell into the water at the start time) is your starting position, so collision matters
/// during waiting period too so u cant start on top of each other"), on `floe` whole (the
/// first turn's ice is the whole island, whatever its breaks are thrown to be), by
/// seat, from where each stood as the countdown ended (`standing`; none, or nothing that is
/// a number, for a seat nobody stood anywhere in, who is put on their [`waiting_spot`]):
/// where they stood, if that is on the ice; if not (in the sea, or on their way into it),
/// the nearest spot on it, [`STOOD_BACK`] in from the edge; and nobody on top of anyone,
/// bodies [`BODY`] out either way, those who overlap (as two devices can each have its own
/// body clear of where it last saw the other's) pushed apart, half each, and kept on the
/// ice, or, where there is no room, the later seat put on the nearest spot clear of the
/// rest. This machine's own sums: the server works it out and sends it, and so does the
/// device offline.
pub fn settle(floe: &Floe, standing: &[Option<Vec2>], seats: usize) -> Vec<Vec2> {
    let clear = 2.0 * BODY + 0.002;
    let mut at: Vec<Vec2> = (0..seats)
        .map(|seat| {
            let stood = standing.get(seat).copied().flatten().filter(|at| at.is_finite());
            let at = stood.unwrap_or_else(|| waiting_spot(seat, floe).0.xz());
            floe.nearest_inside(at, FIRST_TURN, if floe.holds(at, FIRST_TURN) { 0.0 } else { STOOD_BACK })
        })
        .collect();
    for _ in 0..24 {
        let mut moved = false;
        for one in 0..seats {
            for other in one + 1..seats {
                let apart = at[other] - at[one];
                let far = apart.length();
                if far >= clear {
                    continue;
                }
                moved = true;
                let way = apart.try_normalize().unwrap_or_else(|| side(other) - side(one)).normalize_or(Vec2::X);
                let push = (clear - far) * 0.5;
                at[one] = floe.nearest_inside(at[one] - way * push, FIRST_TURN, 0.0);
                at[other] = floe.nearest_inside(at[other] + way * push, FIRST_TURN, 0.0);
            }
        }
        if !moved {
            return at;
        }
    }
    // No room where they stood: each in turn put on the nearest spot clear
    // of those before them.
    for seat in 1..seats {
        if at[..seat].iter().any(|before| before.distance(at[seat]) < clear) {
            let before: Vec<Vec2> = at[..seat].to_vec();
            at[seat] = floe.free_spot(at[seat], &before, FIRST_TURN, STOOD_BACK, clear);
        }
    }
    at
}

/// What each seat is paid, from how the game came out (`results.places`, `scores`, `total`);
/// `people[seat]` is false for the computer's seats, which are paid nothing. By place, of
/// the four ([`PRIZES`]): 400, 200, 100 and nothing, those who went in at the very same
/// moment sharing ([`table::split`]).
pub fn prizes(results: &table::Results, people: &[bool]) -> Vec<i32> {
    table::split(&PRIZES, &results.places)
        .into_iter()
        .enumerate()
        .map(|(seat, coins)| if people.get(seat).copied().unwrap_or(false) { coins } else { 0 })
        .collect()
}

/// How far a turn of Knock Off has got.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum KnockStage {
    /// Everyone aims, nobody moves.
    Aim,
    /// Everyone's arrow is shown.
    Reveal,
    /// Everyone slides.
    Slide,
    /// The edge of the ice breaks off.
    Break,
    /// It is over: one is left, or nobody.
    Over,
}

/// A game of Knock Off as everyone in it sees it: on the entity its table's
/// room is sent, beside the board ([`table::Board`]), and sent to the room
/// whenever any of it changes (each stage, each tick of someone ready, each
/// body going in): 120 bytes at the most, with four seats.
///
/// A device plays each slide itself: from `start` and `launches`, from
/// `since` by the town's clock (the [`Slide`] stepped to the clock less
/// `since`), the same to the bit as the server played it; and as the ice
/// breaks it settles everyone where the server has them (`start` again,
/// which by then is where the slide left them).
#[derive(Component, Serialize, Deserialize, Clone, PartialEq, Debug)]
pub struct KnockRound {
    /// The turn, counted from 1; 0 before the game has begun.
    pub turn: u16,
    pub stage: KnockStage,
    /// When this stage began and when it ends, by the server's clock in
    /// seconds since 1970 (offline the device's own): the clock the game
    /// is stepped by ([`Game::step`]), which every device has for the
    /// town's, so that every device slides everyone at once. An aim ends
    /// early once everyone is ready; a game that is over ends when it
    /// began.
    pub since: f64,
    pub until: f64,
    /// How big the ice is now, as a share of the whole island
    /// ([`Floe::across`]), and how big once this turn's break is over
    /// (nothing, in the last turn). Where its edge is, now and then, is the
    /// island's to say for the turn ([`Floe::rim_in`], [`KnockRound::ice`]:
    /// since 2026-12-06 every break takes its own share from its own side):
    /// the island itself is the table's ([`Island`]), and nothing of its
    /// breaks is sent.
    pub size: f32,
    pub next_size: f32,
    /// Where each seat stood as this turn began, across the ground (x, z):
    /// the slide starts from here. None for whoever is out. While the ice
    /// breaks, where the slide left everyone, those it takes too (their
    /// `out` already says so), which is where the next turn begins.
    pub start: Vec<Option<(f32, f32)>>,
    /// Each seat's launch, a velocity across the ice (x, z) in metres a
    /// second, by seat: empty until the reveal, and again once the slide is
    /// over. Nobody's aim is anywhere in this before the reveal.
    pub launches: Vec<(f32, f32)>,
    /// Who is ready, for the ticks over their heads: people once they say
    /// so, the computer's players once they have made up their minds. Only
    /// while everyone aims.
    pub ready: Vec<bool>,
    /// The turn each seat went in, None while they are in: in a slide, from
    /// the moment they go over as the server plays it by the clock, which is
    /// when every device playing it sees them go; under the ice that breaks,
    /// as it begins to.
    pub out: Vec<Option<u16>>,
    /// Each seat's place, 0 first, as the game places everyone at the end
    /// ([`Game::outcome`], the one rule for it): whoever is out has theirs
    /// from the moment they go in, and everyone has theirs once it is over;
    /// None while they are on the ice. Whoever goes in later can only come
    /// above them, but whoever goes in at the very same moment of the same
    /// slide (someone leaving in it) shares it with them: so a place is
    /// final once the slide it was lost in is over. Sent, not worked out on
    /// each device, so that "You're out! 3rd" is what the results will say,
    /// on a device that has come back in the middle of a game too, which has
    /// none of the slide that put it in, and whatever the moment someone
    /// left in, which only the server knows to the step (since 2026-11-18,
    /// a check of the game having found a device's own reckoning could say
    /// otherwise).
    pub places: Vec<Option<u8>>,
}

impl KnockRound {
    /// The turn whose ice everyone stands on, on `floe`, the game's island
    /// ([`Floe::rim_in`]): this turn's, the first's before the game (the
    /// whole island), and, in a game that was over as its ice broke, what
    /// that break left, the next turn's (told from a game over in the slide
    /// by how big the ice is said to be).
    pub fn ice(&self, floe: &Floe) -> u16 {
        let turn = self.turn.max(FIRST_TURN);
        if self.stage == KnockStage::Over && self.size < floe.across(turn) { turn.saturating_add(1) } else { turn }
    }
}

/// What a step of a game of Knock Off came to that whoever runs it carries
/// out ([`Game::step`]): the headlines, the lines for the chat, the splash.
#[derive(Clone, PartialEq, Debug)]
pub enum Event {
    /// A turn begins, counted from 1: everyone aims.
    Aim { turn: u16 },
    /// Everyone's aim is shown.
    Reveal,
    /// Everyone slides, now.
    Slide,
    /// `seat` has gone into the sea, and is out: over the edge in the
    /// slide, or with the ice that broke under them (`broke`); `by` whoever
    /// last hit them in this turn's slide, if anyone did ("Mochi knocked
    /// Dubu in").
    Fell { seat: usize, by: Option<usize>, broke: bool },
    /// The edge of the ice begins to break off: once it has, it is `size`
    /// of the island ([`Floe::across`]), the next turn's ice. Whoever stands
    /// on what breaks goes in with it ([`Event::Fell`], `broke`, just after).
    Breaks { size: f32 },
    /// It is over: `first` came first, the one left on the ice, or whoever
    /// went in last (several, only if at the very same moment).
    Over { first: Vec<usize> },
}

/// A game of Knock Off: everything of it, as a plain thing stepped by
/// whoever runs it ([`Game::step`]), the server online and the device
/// offline, so that the two never differ. Its clock is the server's (the
/// device's own offline), in seconds since 1970, from [`Game::begin`] on:
/// told it at every step, and going by nothing else, so that it is never
/// behind the clock every device reads what it is sent by.
#[derive(Clone, Debug)]
pub struct Game {
    /// The island it is played on.
    floe: Arc<Floe>,
    /// Each seat's, by seat: a person's (true) or the computer's.
    people: Vec<bool>,
    stage: KnockStage,
    turn: u16,
    /// The clock as it was last told ([`Game::step`]), and when this stage
    /// began and ends.
    now: f64,
    since: f64,
    until: f64,
    /// The turn whose ice everyone stands on ([`Floe::rim_in`]): this
    /// turn's, and once a game is over as its ice broke, what that break
    /// left.
    ice: u16,
    /// Where each seat stands across the ice as this turn began (while the
    /// ice breaks, as the slide left them); none once out.
    stand: Vec<Option<Vec2>>,
    /// Where each seat's body was last, whoever's, out or in; and which way
    /// it faces.
    last: Vec<Vec3>,
    yaw: Vec<f32>,
    /// Each seat's aim this turn: the way (of length one, or nothing) and
    /// the power.
    aims: Vec<(Vec2, u8)>,
    ready: Vec<bool>,
    /// The turn each went in, and when in it: the step of its slide they
    /// went over at, counted from 1; none, for whoever left before it; the
    /// most there is but one, for whoever the ice broke under after it; the
    /// most there is, for whoever left as it broke, after them.
    out: Vec<Option<u16>>,
    went: Vec<u32>,
    /// How many each seat has knocked off so far ([`Game::knock_offs`]).
    knocked: Vec<u32>,
    /// Everyone's launch this turn, from the reveal until the slide is over.
    launches: Vec<Vec2>,
    /// The slide being played, by the clock, and how it comes out, played
    /// out as it began.
    slide: Option<Slide>,
    ending: Option<Ending>,
    /// What everyone has been seen to do at the reveals so far, which the
    /// computer's players guess by.
    habits: Vec<Habits>,
    /// The computer's players, in their seats.
    minds: Vec<Option<Mind>>,
}

impl Game {
    /// A new game at a table of `seats` seats (four; fewer works) on `floe`, `people[seat]`
    /// false for the computer's, whose players are each one of [`PERSONAS`], no two alike,
    /// thrown from `seed`: the same seed on the same island, the same game. Nothing happens
    /// until [`Game::begin`].
    pub fn new(seats: usize, people: &[bool], seed: u64, floe: Arc<Floe>) -> Self {
        Self::with_levels(seats, people, &[], seed, floe)
    }

    /// A new game as [`Game::new`] makes one, each of the computer's players
    /// at its level (since 2026-11-30): `competence[seat]` from 0 (Bronze)
    /// to 1 (Grandmaster), `rank::Tier::competence`; one not given plays as
    /// they all did before levels came (`rank::Tier::BEFORE`).
    pub fn with_levels(seats: usize, people: &[bool], competence: &[f32], seed: u64, floe: Arc<Floe>) -> Self {
        let people: Vec<bool> = (0..seats).map(|seat| people.get(seat).copied().unwrap_or(false)).collect();
        // The computer's kinds, dealt by the seed, each seat its own (since
        // 2026-12-06: the same before the game, `Loiter`).
        let minds = (0..seats)
            .map(|seat| {
                (!people[seat]).then(|| {
                    let level = competence.get(seat).copied().unwrap_or(crate::rank::Tier::BEFORE);
                    Mind::at(persona_for(seed, seat), seed ^ (seat as u64 + 1).wrapping_mul(0xA24B_AED4_963E_E407), level)
                })
            })
            .collect();
        let stand: Vec<Option<Vec2>> = (0..seats).map(|seat| Some(waiting_spot(seat, &floe).0.xz())).collect();
        let middle = floe.middle(FIRST_TURN);
        Self {
            last: stand.iter().map(|at| at.map_or(Vec3::ZERO, |at| Vec3::new(at.x, 0.0, at.y))).collect(),
            yaw: stand.iter().map(|at| at.map_or(0.0, |at| facing(middle - at).unwrap_or(0.0))).collect(),
            stand,
            floe,
            stage: KnockStage::Aim,
            turn: 0,
            now: 0.0,
            since: 0.0,
            until: 0.0,
            ice: FIRST_TURN,
            aims: vec![(Vec2::ZERO, 0); seats],
            ready: vec![false; seats],
            out: vec![None; seats],
            went: vec![0; seats],
            knocked: vec![0; seats],
            launches: Vec::new(),
            slide: None,
            ending: None,
            habits: vec![Habits::default(); seats],
            minds,
            people,
        }
    }

    /// The countdown is over, at `clock` (by the clock every step after is
    /// told the time by, [`Game::step`]): everyone begins where they stood as
    /// it ended (`standing`, by seat: none, or a seat missing, for anyone who
    /// stood nowhere, put on their [`waiting_spot`]), on the ice and nobody on
    /// top of anyone ([`settle`]), facing the middle; and the first turn's aim
    /// begins.
    pub fn begin(&mut self, clock: f64, standing: &[Option<Vec2>]) -> Vec<Event> {
        let mut events = Vec::new();
        if self.turn != 0 {
            return events;
        }
        let seats = self.people.len();
        self.now = clock;
        self.since = clock;
        self.until = clock;
        self.turn = FIRST_TURN;
        self.ice = FIRST_TURN;
        let settled = settle(&self.floe, standing, seats);
        for (seat, &at) in settled.iter().enumerate() {
            if self.out[seat].is_none() {
                self.stand[seat] = Some(at);
                self.last[seat] = Vec3::new(at.x, 0.0, at.y);
            }
        }
        if self.in_play() <= 1 {
            self.finish(&mut events);
        } else {
            self.aim_begins(&mut events);
        }
        events
    }

    /// Whether the player in `seat` is still on the ice.
    pub fn in_play_at(&self, seat: usize) -> bool {
        self.out.get(seat).is_some_and(Option::is_none)
    }

    /// How many are still on the ice.
    fn in_play(&self) -> usize {
        self.out.iter().filter(|out| out.is_none()).count()
    }

    /// Whether `seat` is a person's, still on the ice.
    fn person_in(&self, seat: usize) -> bool {
        self.people.get(seat).copied().unwrap_or(false) && self.in_play_at(seat)
    }

    /// The person in `seat` aims `way` (across the ground, x and z; any length, and nothing is
    /// staying put) with `power` (0 to [`MOST_POWER`]; more is the most): heard only while
    /// everyone aims, from someone still on the ice who has not yet said they are ready, and
    /// only a way that is a number. Their aim until they aim again. Not aiming at all is
    /// staying where you are.
    pub fn aim(&mut self, seat: usize, way: Vec2, power: u8) {
        if self.stage != KnockStage::Aim || self.turn == 0 || !self.person_in(seat) || self.ready[seat] {
            return;
        }
        if !way.x.is_finite() || !way.y.is_finite() {
            return;
        }
        let length = way.length();
        let way = if length > 1e-6 { way / length } else { Vec2::ZERO };
        self.aims[seat] = (way, power.min(MOST_POWER));
    }

    /// The person in `seat` is ready: their aim stays as it is, and once every person still on
    /// the ice is ready the aim is over (the computer is always ready). Heard only while
    /// everyone aims.
    pub fn ready(&mut self, seat: usize) {
        if self.stage != KnockStage::Aim || self.turn == 0 || !self.person_in(seat) {
            return;
        }
        self.ready[seat] = true;
        self.aim_may_end(self.now);
    }

    /// The aim is over, from `from` on, once every person still on the ice is ready (the
    /// computer always is), but never before every one of the computer's players still on
    /// it has thought the turn through ([`Mind::through_at`]: a person quick to be ready
    /// does not cut their thinking short, since 2026-12-06); and with no person on it, once
    /// every one of the computer's players still on it has made up its mind, each at the
    /// moment thrown for it, so that whoever looks on sees them take their time.
    fn aim_may_end(&mut self, from: f64) {
        if self.stage != KnockStage::Aim || self.turn == 0 {
            return;
        }
        let seats = self.people.len();
        if (0..seats).any(|seat| self.person_in(seat)) {
            if (0..seats).filter(|&seat| self.person_in(seat)).all(|seat| self.ready[seat]) {
                let thought_through = (0..seats)
                    .filter(|&seat| self.in_play_at(seat))
                    .filter_map(|seat| self.minds[seat].as_ref())
                    .map(Mind::through_at)
                    .fold(from, f64::max);
                self.until = self.until.min(thought_through);
            }
        } else {
            let minds_done = (0..seats)
                .filter(|&seat| self.in_play_at(seat))
                .filter_map(|seat| self.minds[seat].as_ref())
                .map(Mind::decides_at)
                .fold(from, f64::max);
            self.until = self.until.min(minds_done);
        }
    }

    /// The aim the person in `seat` has this turn, as the game holds it: for a device that
    /// comes back while everyone aims ([`Tell::Aimed`]). None while nobody aims, or for the
    /// computer's.
    pub fn aim_of(&self, seat: usize) -> Option<(Vec2, u8)> {
        (self.stage == KnockStage::Aim && self.person_in(seat)).then(|| self.aims[seat])
    }

    /// The player in `seat` has left for good: they are out now, in this turn, as though they
    /// went in the moment they left (as the ice breaks, after whoever it has begun to take).
    /// Taken off the ice at once while everyone aims or looks at the arrows, and while
    /// everyone aims, the computer's players who have not made up their minds think again
    /// without them; in the slide, theirs goes on as it began (everyone plays it so) and they
    /// are gone once it is over.
    pub fn leave(&mut self, seat: usize) {
        if seat >= self.people.len() || self.out[seat].is_some() || self.stage == KnockStage::Over {
            return;
        }
        self.out[seat] = Some(self.turn);
        self.went[seat] = match self.stage {
            KnockStage::Slide => self.slide.as_ref().map_or(0, |slide| slide.steps() + 1),
            KnockStage::Break => u32::MAX,
            _ => 0,
        };
        self.aims[seat] = (Vec2::ZERO, 0);
        self.ready[seat] = false;
        match self.stage {
            KnockStage::Aim | KnockStage::Reveal | KnockStage::Break => {
                self.stand[seat] = None;
                if let Some(launch) = self.launches.get_mut(seat) {
                    *launch = Vec2::ZERO;
                }
            }
            _ => {}
        }
        if self.stage == KnockStage::Aim && self.turn != 0 {
            for other in 0..self.people.len() {
                if self.out[other].is_none()
                    && let Some(mind) = &mut self.minds[other]
                {
                    mind.replan(other, &self.stand, &self.floe, self.turn, &self.habits, self.now);
                }
            }
        }
        // Those left may all be ready now.
        self.aim_may_end(self.now);
    }

    /// A step of play, at `clock`: the time by the clock [`Game::begin`] was given, the very
    /// one every device reads [`KnockRound::since`] and `until` by (online the server's time
    /// of day, which every device has for the town's clock; offline the device's own, as its
    /// town's clock is). The computer's players think and make up their minds, a slide goes
    /// on, and each stage gives way to the next when its time is up. The game goes by this
    /// alone, never by how long a frame took: a frame that stalls, or a phone put away and
    /// brought back, leaves it where the clock is, not behind it for the rest of the game
    /// (a frame's own time is held to a quarter of a second by the engine, however long it
    /// stalled). Never back: a clock put back a little holds it where it was; one that is
    /// not a number is not heard. Everything that happened, for whoever runs the game to
    /// carry out.
    pub fn step(&mut self, clock: f64) -> Vec<Event> {
        let mut events = Vec::new();
        if self.turn == 0 || self.stage == KnockStage::Over {
            return events;
        }
        if clock.is_finite() && clock > self.now {
            self.now = clock;
        }
        if self.stage == KnockStage::Aim {
            self.think();
        }
        // Each stage over gives way to the next, on the minute it was to:
        // a long step passes through as many as it covers, a whole game's
        // at the most (four a turn).
        let mut stages = 0;
        while self.stage != KnockStage::Over && stages <= 4 * usize::from(LAST_TURN) {
            stages += 1;
            if matches!(self.stage, KnockStage::Aim | KnockStage::Reveal) && self.in_play() <= 1 {
                self.since = self.now.min(self.until);
                self.finish(&mut events);
                break;
            }
            if self.now < self.until {
                break;
            }
            match self.stage {
                KnockStage::Aim => self.reveal(&mut events),
                KnockStage::Reveal => self.slide_begins(&mut events),
                KnockStage::Slide => self.slide_over(&mut events),
                KnockStage::Break => self.broken(&mut events),
                KnockStage::Over => {}
            }
        }
        // Whatever is sliding, as far as the clock has come: a slide that
        // began in this step too.
        if self.stage == KnockStage::Slide {
            self.slide_on(&mut events);
        }
        events
    }

    /// A new turn's aim begins: everyone's aim is nothing again, everyone
    /// faces the middle, and the computer's players begin to think. With
    /// nobody's person on the ice it is over once every one of the computer's
    /// has made up its mind, so that whoever looks on sees them take their
    /// time.
    fn aim_begins(&mut self, events: &mut Vec<Event>) {
        let seats = self.people.len();
        self.stage = KnockStage::Aim;
        self.since = self.until;
        let secs = if self.turn == 1 { FIRST_AIM } else { AIM };
        self.until = self.since + f64::from(secs);
        self.aims = vec![(Vec2::ZERO, 0); seats];
        self.ready = vec![false; seats];
        self.launches.clear();
        self.slide = None;
        self.ending = None;
        let middle = self.floe.middle(self.turn);
        for seat in 0..seats {
            if let Some(at) = self.stand[seat]
                && let Some(yaw) = facing(middle - at)
            {
                self.yaw[seat] = yaw;
            }
        }
        for seat in 0..seats {
            if self.out[seat].is_some() {
                continue;
            }
            if let Some(mind) = &mut self.minds[seat] {
                mind.plan(seat, &self.stand, &self.floe, self.turn, &self.habits, self.since, secs);
            }
        }
        self.aim_may_end(self.since);
        events.push(Event::Aim { turn: self.turn });
    }

    /// The computer's players weigh their moves as far as the clock has
    /// come (as far as the aim's end, at the most), and each makes up its
    /// mind at its moment: as far as each has got is the same however the
    /// steps fall, and no step holds much of it.
    fn think(&mut self) {
        let clock = self.now.min(self.until);
        for seat in 0..self.people.len() {
            if self.out[seat].is_some() {
                continue;
            }
            let Some(mind) = &mut self.minds[seat] else { continue };
            if mind.decided() {
                continue;
            }
            mind.ponder(clock);
            let when = mind.decides_at();
            if self.now >= when {
                self.aims[seat] = mind.decide(when);
                self.ready[seat] = true;
            }
        }
    }

    /// The aim is over: whoever of the computer's has not made up its mind
    /// does, with what it has thought by now, everyone's launch is fixed and
    /// shown, and what everyone did is marked for the computer's players to
    /// go by.
    fn reveal(&mut self, events: &mut Vec<Event>) {
        let seats = self.people.len();
        for seat in 0..seats {
            if self.out[seat].is_none()
                && let Some(mind) = &mut self.minds[seat]
                && !mind.decided()
            {
                self.aims[seat] = mind.decide(self.until);
            }
        }
        self.launches = (0..seats)
            .map(|seat| if self.out[seat].is_none() && self.stand[seat].is_some() { launch(self.aims[seat].0, self.aims[seat].1) } else { Vec2::ZERO })
            .collect();
        for seat in 0..seats {
            if let Some(at) = self.stand[seat].filter(|_| self.out[seat].is_none()) {
                self.habits[seat].saw(seat, at, self.launches[seat], &self.stand, self.floe.middle(self.turn));
                if let Some(yaw) = facing(self.launches[seat]) {
                    self.yaw[seat] = yaw;
                }
            }
        }
        self.ready = vec![false; seats];
        self.stage = KnockStage::Reveal;
        self.since = self.until;
        self.until = self.since + f64::from(REVEAL);
        events.push(Event::Reveal);
    }

    /// Everyone sets off: the slide is played out at once, for how it ends
    /// and how long it takes, and again by the clock, for where everyone is
    /// as it goes.
    fn slide_begins(&mut self, events: &mut Vec<Event>) {
        let start: Vec<Option<Vec2>> = (0..self.people.len()).map(|seat| self.stand[seat].filter(|_| self.out[seat].is_none())).collect();
        let ending = Slide::play_out(&start, &self.launches, &self.floe, self.turn);
        self.stage = KnockStage::Slide;
        self.since = self.until;
        self.until = self.since + f64::from(ending.secs + SETTLE);
        self.slide = Some(Slide::new(&start, &self.launches, &self.floe, self.turn));
        self.ending = Some(ending);
        events.push(Event::Slide);
    }

    /// The slide goes on by the clock: whoever goes over is out the moment
    /// they do.
    fn slide_on(&mut self, events: &mut Vec<Event>) {
        let Some(slide) = &mut self.slide else { return };
        slide.step_to((self.now.min(self.until) - self.since) as f32);
        let mut fell = Vec::new();
        for seat in 0..self.people.len() {
            if let Some(at) = slide.at(seat) {
                self.last[seat] = at;
            }
            if let Some(when) = slide.over_edge(seat)
                && self.out[seat].is_none()
            {
                fell.push((when, seat, slide.hit_by(seat)));
            }
        }
        self.fell(fell, events);
    }

    /// Whoever of `fell` (when in the slide, who, who hit them last) is not
    /// out yet is, now: in the order they went over, however the steps
    /// fell, so that the same game tells the same story at any frame rate.
    fn fell(&mut self, mut fell: Vec<(f32, usize, Option<usize>)>, events: &mut Vec<Event>) {
        fell.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
        for (when, seat, by) in fell {
            if self.out[seat].is_none() {
                self.out[seat] = Some(self.turn);
                self.went[seat] = (when / STEP).round() as u32 + 1;
                self.credit(by);
                events.push(Event::Fell { seat, by, broke: false });
            }
        }
    }

    /// Someone has gone in whom `by` hit last in the slide ([`Event::Fell`]'s
    /// `by`): a knock off of theirs. Nobody's, for whoever nobody hit.
    fn credit(&mut self, by: Option<usize>) {
        if let Some(count) = by.and_then(|by| self.knocked.get_mut(by)) {
            *count += 1;
        }
    }

    /// The slide is over: everyone is where it left them, whoever went over
    /// is out, and the ice breaks; or, with one left or nobody, the game is
    /// over.
    fn slide_over(&mut self, events: &mut Vec<Event>) {
        // The slide played on to its end by the clock, whoever went over
        // seen into the sea where they went, however few steps it was
        // stepped by (a frame that stalled may have gone past all of it).
        self.slide_on(events);
        let ending = self.ending.take().unwrap_or_else(|| Slide::new(&self.stand, &[], &self.floe, self.turn).ending());
        // Catching up with whatever the clock did not get to.
        let fell = (0..self.people.len()).filter_map(|seat| ending.fell[seat].map(|when| (when, seat, ending.by[seat]))).collect();
        self.fell(fell, events);
        for seat in 0..self.people.len() {
            match ending.at[seat] {
                Some(at) if self.out[seat].is_none() => {
                    self.stand[seat] = Some(at);
                    self.last[seat] = Vec3::new(at.x, 0.0, at.y);
                }
                _ => {
                    self.stand[seat] = None;
                    self.last[seat].y = -SUNK;
                }
            }
        }
        self.launches.clear();
        self.slide = None;
        if self.in_play() <= 1 {
            self.since = self.until;
            self.finish(events);
            return;
        }
        // The ice breaks, and takes whoever stands where it breaks.
        self.stage = KnockStage::Break;
        self.since = self.until;
        self.until = self.since + f64::from(BREAK);
        let next = self.turn + 1;
        events.push(Event::Breaks { size: self.floe.across(next) });
        for seat in 0..self.people.len() {
            if let Some(at) = self.stand[seat]
                && self.out[seat].is_none()
                && !self.floe.holds(at, next)
            {
                self.out[seat] = Some(self.turn);
                // After every fall of the slide, and before whoever leaves
                // while it breaks ([`Game::leave`]).
                self.went[seat] = u32::MAX - 1;
                // Knocked onto ice that goes, by whoever hit them last.
                self.credit(ending.by[seat]);
                events.push(Event::Fell { seat, by: ending.by[seat], broke: true });
            }
        }
    }

    /// The ice has broken: whoever it took is in the sea, and the next turn
    /// begins; or, with one left or nobody, the game is over.
    fn broken(&mut self, events: &mut Vec<Event>) {
        self.ice = self.turn + 1;
        for seat in 0..self.people.len() {
            if self.out[seat].is_some() && self.stand[seat].take().is_some() {
                self.last[seat].y = -SUNK;
            }
        }
        if self.in_play() <= 1 {
            self.since = self.until;
            self.finish(events);
            return;
        }
        self.turn += 1;
        self.aim_begins(events);
    }

    /// It is over: whoever is left on the ice came first, or, with nobody
    /// left, whoever went in last.
    fn finish(&mut self, events: &mut Vec<Event>) {
        self.stage = KnockStage::Over;
        self.until = self.since;
        self.launches.clear();
        self.slide = None;
        self.ending = None;
        self.ready = vec![false; self.people.len()];
        let places = self.places();
        events.push(Event::Over {
            first: (0..places.len()).filter(|&seat| places[seat] == 0).collect(),
        });
    }

    /// Everyone's place, 0 first, by when they went in, last first: by the
    /// turn, and in a turn by the moment (those who went in at the very same
    /// one sharing a place), whoever is still on the ice before them all.
    /// (How many turns each was still on the ice at the end of, the results'
    /// score until 2026-12-06, is no longer counted: the score is
    /// [`Game::knock_offs`].)
    fn places(&self) -> Vec<u8> {
        let lasted = |seat: usize| self.out[seat].map_or((u32::MAX, u32::MAX), |turn| (u32::from(turn), self.went[seat]));
        (0..self.out.len())
            .map(|seat| (0..self.out.len()).filter(|&other| lasted(other) > lasted(seat)).count() as u8)
            .collect()
    }

    /// How many `seat` has knocked off so far: how many have gone in whom
    /// they hit last in the slide, into the sea or onto ice that broke after
    /// it ([`Event::Fell`]'s `by`). The results' score (since 2026-12-06).
    pub fn knock_offs(&self, seat: usize) -> u32 {
        self.knocked.get(seat).copied().unwrap_or(0)
    }

    /// Where the body in `seat` is and which way it faces (a turn about the upright, from -Z):
    /// the computer's, which the game alone moves, and everyone's, in play. On the ice, as the
    /// turn began, or as the slide has them; in the sea, under it.
    pub fn at(&self, seat: usize) -> (Vec3, f32) {
        let yaw = self.yaw.get(seat).copied().unwrap_or(0.0);
        if self.stage == KnockStage::Slide
            && let Some(at) = self.slide.as_ref().and_then(|slide| slide.at(seat))
        {
            return (at, yaw);
        }
        match self.stand.get(seat).copied().flatten() {
            Some(at) => (Vec3::new(at.x, 0.0, at.y), yaw),
            None => (self.last.get(seat).copied().unwrap_or(Vec3::new(0.0, -SUNK, 0.0)), yaw),
        }
    }

    /// What everyone in the game is sent of it ([`KnockRound`]): nothing of anyone's aim before
    /// the reveal. Cheap to make and to compare: whoever sends it sends it when it changes.
    pub fn round(&self) -> KnockRound {
        let shown = matches!(self.stage, KnockStage::Reveal | KnockStage::Slide);
        let over = self.stage == KnockStage::Over;
        let places = self.places();
        KnockRound {
            turn: self.turn,
            stage: self.stage,
            since: self.since,
            until: self.until,
            size: self.floe.across(self.ice),
            next_size: if self.stage == KnockStage::Over { self.floe.across(self.ice) } else { self.floe.across(self.turn + 1) },
            start: self.stand.iter().map(|at| at.map(|at| (at.x, at.y))).collect(),
            launches: if shown { self.launches.iter().map(|launch| (launch.x, launch.y)).collect() } else { Vec::new() },
            ready: if self.stage == KnockStage::Aim { self.ready.clone() } else { vec![false; self.ready.len()] },
            out: self.out.clone(),
            places: (0..self.out.len()).map(|seat| (over || self.out[seat].is_some()).then_some(places[seat])).collect(),
        }
    }

    /// Over: each seat's place, 0 first (those who went in at the very same moment tied), and
    /// how many each knocked off (the results' score since 2026-12-06, [`Game::knock_offs`];
    /// the turns each was still on the ice at the end of until then); no total. None while it
    /// is played.
    pub fn outcome(&self) -> Option<(Vec<u8>, Vec<u32>, Option<u32>)> {
        (self.stage == KnockStage::Over).then(|| (self.places(), self.knocked.clone(), None))
    }

    /// How far it has got, and in which turn (0 before it has begun).
    pub fn stage(&self) -> KnockStage {
        self.stage
    }

    pub fn turn(&self) -> u16 {
        self.turn
    }

    /// Which of [`PERSONAS`] the computer's player in `seat` is, by name; None for a person's.
    pub fn persona(&self, seat: usize) -> Option<&'static str> {
        self.minds.get(seat)?.as_ref().map(|mind| mind.persona().name)
    }
}

/// Which way something faces that looks along `way` across the ground: a
/// turn about the upright from -Z, as a body's. None for no way at all.
fn facing(way: Vec2) -> Option<f32> {
    (way.length_squared() > 1e-8).then(|| (-way.x).atan2(-way.y))
}

#[cfg(test)]
mod tests {
    use std::time::{Duration, Instant};

    use super::*;

    /// The clock a test game begins by: a day in November 2026, in seconds
    /// since 1970, as the server's would be.
    const CLOCK: f64 = 1_795_000_000.0;

    /// The round island 12 m out the game was played on until 2026-11-27:
    /// what the turns are tried on, everyone's spot where it was, 7 m out.
    fn round() -> Arc<Floe> {
        Arc::new(Floe::round(RADIUS))
    }

    /// A game on the round island.
    fn on_the_disc(seats: usize, people: &[bool], seed: u64) -> Game {
        Game::new(seats, people, seed, round())
    }

    /// A game on an island of blobmaker's, thrown from the game's own seed:
    /// what whole games are played on, as they are at the tables.
    fn on_a_blob(seats: usize, people: &[bool], seed: u64) -> Game {
        Game::new(seats, people, seed, Arc::new(Floe::thrown(seed ^ 0xF10E)))
    }

    /// Steps `game` on once, `dt` seconds on by its clock from the last
    /// time it was told it.
    fn tick(game: &mut Game, dt: f64) -> Vec<Event> {
        let clock = game.now + dt;
        game.step(clock)
    }

    /// Steps `game` on, `dt` at a time, until it is over or `secs` have
    /// passed; everything it came to, in order.
    fn run(game: &mut Game, dt: f64, secs: f64) -> Vec<Event> {
        let mut events = Vec::new();
        let mut gone = 0.0;
        while game.outcome().is_none() && gone < secs {
            events.extend(tick(game, dt));
            gone += dt;
        }
        events
    }

    /// Steps `game` on until it is at `stage` (or over), `dt` at a time.
    fn run_to(game: &mut Game, stage: KnockStage, dt: f64) -> Vec<Event> {
        let mut events = Vec::new();
        for _ in 0..100_000 {
            if game.stage() == stage || game.outcome().is_some() {
                break;
            }
            events.extend(tick(game, dt));
        }
        events
    }

    #[test]
    fn the_ice_breaks_most_at_first_and_less_and_less_and_then_to_nothing() {
        // As the disc of 12 m would break: 1.8 m off its edge the first
        // turn, then less every turn, to 1.7 m out in the last.
        let sizes: Vec<f32> = (1..=LAST_TURN + 1).map(|turn| (size_in(turn) * RADIUS * 10.0).round() / 10.0).collect();
        assert_eq!(sizes, [12.0, 10.2, 8.7, 7.4, 6.3, 5.3, 4.5, 3.8, 3.3, 2.8, 2.4, 2.0, 1.7, 0.0]);
        assert_eq!(size_in(0), 1.0);
        assert_eq!(size_after(LAST_TURN), 0.0);
        assert_eq!(size_after(u16::MAX), 0.0);
        let mut broke = f32::INFINITY;
        for turn in 1..=LAST_TURN {
            assert!(size_after(turn) < size_in(turn), "turn {turn}");
            // Each turn's break smaller than the one before, but the last.
            let off = size_in(turn) - size_after(turn);
            if turn < LAST_TURN {
                assert!(off < broke, "turn {turn}");
                broke = off;
            }
        }
        // At first a good deal more than the twelfth of the whole it broke
        // by until 2026-11-30: half as much again and more.
        assert!(1.0 - size_in(2) > 1.5 / 12.0);
        assert!(size_in(LAST_TURN) - size_after(LAST_TURN) > 0.0);
        // The arrow is as long as the slide; ten all but crosses the round
        // island, and goes most of the way across one of blobmaker's.
        assert_eq!(reach(10), 10.0 * METRES_A_POWER);
        assert!(reach(MOST_POWER) > 1.8 * RADIUS && reach(MOST_POWER) < 2.0 * RADIUS);
        assert_eq!(reach(200), reach(MOST_POWER));
        assert!((speed(4) * speed(4) / (2.0 * ICE) - reach(4)).abs() < 1e-4);
        assert_eq!(launch(Vec2::new(3.0, 4.0), 0), Vec2::ZERO);
        assert_eq!(launch(Vec2::ZERO, 7), Vec2::ZERO);
        assert_eq!(launch(Vec2::new(f32::NAN, 1.0), 7), Vec2::ZERO);
        assert!((launch(Vec2::new(3.0, 4.0), 7).length() - speed(7)).abs() < 1e-5);
    }

    #[test]
    fn turns_run_aim_reveal_slide_break_one_after_another() {
        // Two people and two of the computer's; the people are ready at
        // once, and aim nowhere.
        let mut game = on_the_disc(4, &[true, false, true, false], 3);
        assert_eq!(game.round().turn, 0);
        assert_eq!(game.step(CLOCK - 0.1), vec![]);
        let begun = game.begin(CLOCK, &[]);
        assert_eq!(begun, vec![Event::Aim { turn: 1 }]);
        let round = game.round();
        assert_eq!((round.stage, round.since, round.until), (KnockStage::Aim, CLOCK, CLOCK + f64::from(FIRST_AIM)));
        assert_eq!((round.size, round.next_size), (1.0, KEEPS));
        // Nobody stood anywhere: everyone on their spot, facing the middle.
        for seat in 0..4 {
            let (at, yaw) = game.at(seat);
            assert_eq!(at, waiting_spot(seat, &game.floe).0);
            let facing = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
            let middle = game.floe.middle(1);
            assert!(facing.xz().distance((middle - at.xz()).normalize()) < 1e-4, "seat {seat} faces {facing}");
        }
        // The stages go by in order, each beginning as the last ended.
        let mut seen = Vec::new();
        for _ in 0..20_000 {
            if game.stage() == KnockStage::Aim {
                game.ready(0);
                game.ready(2);
            }
            let last = game.round();
            let events = tick(&mut game, 1.0 / 60.0);
            let round = game.round();
            if round.stage != last.stage || round.turn != last.turn {
                assert_eq!(round.since, last.until, "{last:?} then {round:?}");
                assert!(round.until >= round.since);
                seen.push((round.turn, round.stage));
            }
            for event in &events {
                if let Event::Fell { seat, .. } = event {
                    assert_eq!(round.out[*seat], Some(round.turn), "{event:?}");
                }
            }
            if game.outcome().is_some() {
                break;
            }
        }
        assert!(game.outcome().is_some(), "never over: {seen:?}");
        let turns = game.turn();
        assert_eq!(game.floe.middle(1), Floe::round(RADIUS).middle(1));
        for (index, &(turn, stage)) in seen.iter().enumerate() {
            let expected = [KnockStage::Reveal, KnockStage::Slide, KnockStage::Break, KnockStage::Aim][index % 4];
            if (turn, stage) == (turns, KnockStage::Over) {
                assert_eq!(index, seen.len() - 1);
                break;
            }
            assert_eq!(stage, expected, "{seen:?}");
            assert_eq!(turn, 1 + (index as u16 + 1) / 4, "{seen:?}");
        }
    }

    #[test]
    fn everyone_begins_where_they_stood_on_the_ice_and_nobody_on_anyone() {
        for seed in 0..80 {
            let floe = Arc::new(Floe::thrown(seed));
            let middle = floe.middle(1);
            let deep = floe.deepest(1);
            // Seat 0 well in; seat 1 two metres out in the sea; seats 2 and 3
            // on top of each other, as two devices each clear of where it
            // last saw the other can be.
            let way = Vec2::from_angle(seed as f32 * 0.7);
            let off = way * (floe.reach_toward(way) + 2.0);
            let standing = [
                Some(middle - Vec2::new(0.5 * deep, 0.0)),
                Some(off),
                Some(middle + Vec2::new(0.4 * deep, 0.05)),
                Some(middle + Vec2::new(0.45 * deep, 0.0)),
            ];
            let mut game = Game::new(4, &[true, true, false, false], seed, Arc::clone(&floe));
            game.begin(CLOCK, &standing);
            let start: Vec<Vec2> = game.round().start.iter().map(|at| at.map(|(x, z)| Vec2::new(x, z)).expect("on the ice")).collect();
            // Where they stood, if that was on the ice and on nobody (seat 1
            // stood back on the ice by them would be on them).
            if start[1].distance(standing[0].unwrap()) >= 2.0 * BODY + 0.01 {
                assert_eq!(start[0], standing[0].unwrap(), "seed {seed}");
            }
            // In the sea: the nearest spot on the ice, a little in.
            assert!(floe.depth(start[1], 1) >= STOOD_BACK * 0.97, "seed {seed}: {}", start[1]);
            assert!(start[1].distance(off) < 2.0 + STOOD_BACK + 0.8, "seed {seed}: {off} to {}", start[1]);
            // On top of each other: pushed apart, half each, a little.
            for seat in [2, 3] {
                assert!(start[seat].distance(standing[seat].unwrap()) < 2.0 * BODY, "seed {seed}: seat {seat} moved to {}", start[seat]);
            }
            for one in 0..4 {
                assert!(floe.holds(start[one], 1), "seed {seed}: seat {one} off the ice at {}", start[one]);
                for other in one + 1..4 {
                    assert!(start[one].distance(start[other]) >= 2.0 * BODY, "seed {seed}: {one} and {other} on each other");
                }
                // The game has them where it says.
                assert_eq!(game.at(one).0, Vec3::new(start[one].x, 0.0, start[one].y));
            }
        }
        // All four on the very same spot, and nobody anywhere: each on the
        // ice, apart.
        for seed in 0..40 {
            let floe = Arc::new(Floe::thrown(seed + 900));
            for standing in [vec![Some(floe.middle(1)); 4], vec![], vec![None, Some(Vec2::new(f32::NAN, 0.0))]] {
                let at = settle(&floe, &standing, 4);
                for one in 0..4 {
                    assert!(floe.holds(at[one], 1), "seed {seed}: {standing:?}");
                    for other in one + 1..4 {
                        assert!(at[one].distance(at[other]) >= 2.0 * BODY, "seed {seed}: {standing:?} {at:?}");
                    }
                }
            }
        }
    }

    #[test]
    fn nobody_s_aim_is_in_the_round_before_the_reveal() {
        let mut game = on_the_disc(4, &[true, true, false, false], 5);
        game.begin(CLOCK, &[]);
        game.aim(0, Vec2::new(-1.0, -1.0), 4);
        game.aim(1, Vec2::new(0.0, 1.0), 12);
        run(&mut game, 0.05, 5.0);
        assert_eq!(game.stage(), KnockStage::Aim);
        let round = game.round();
        assert!(round.launches.is_empty(), "{round:?}");
        // Nothing in it moves, whoever aimed what, and the computer's
        // players face the middle however they have made up their minds.
        let mut other = on_the_disc(4, &[true, true, false, false], 5);
        other.begin(CLOCK, &[]);
        run(&mut other, 0.05, 5.0);
        let theirs = other.round();
        assert_eq!((round.start.clone(), round.out.clone()), (theirs.start.clone(), theirs.out.clone()));
        for seat in 0..4 {
            assert_eq!(game.at(seat), other.at(seat), "seat {seat}");
        }
        // Only your own is yours to know.
        let (way, power) = game.aim_of(0).unwrap();
        assert!(way.distance(Vec2::new(-1.0, -1.0).normalize()) < 1e-6 && power == 4, "{way} {power}");
        assert_eq!(game.aim_of(1), Some((Vec2::Y, MOST_POWER)));
        assert_eq!(game.aim_of(2), None);
        // At the reveal, everyone's, exactly as each will set off.
        run_to(&mut game, KnockStage::Reveal, 0.05);
        let round = game.round();
        assert_eq!(round.launches.len(), 4);
        let launched = launch(way, power);
        assert_eq!(round.launches[0], (launched.x, launched.y));
        assert_eq!(round.launches[1], (0.0, speed(MOST_POWER)));
        assert!(round.ready.iter().all(|ready| !ready));
        // And aiming once it is over is heard by nobody.
        game.aim(0, Vec2::X, 9);
        assert_eq!(game.round().launches[0], (launched.x, launched.y));
        assert_eq!(game.aim_of(0), None);
    }

    #[test]
    fn a_person_ready_at_once_does_not_cut_the_computer_s_thinking_short() {
        // Three of the computer's at Grandmaster, the person ready a third
        // of a second into the aim: it goes on until every one of them has
        // thought the turn through, and ends then, not at its time.
        for seed in [8, 9, 10] {
            let mut game = Game::with_levels(4, &[true, false, false, false], &[1.0; 4], seed, round());
            game.begin(CLOCK, &[]);
            run(&mut game, 0.05, 0.3);
            assert_eq!(game.stage(), KnockStage::Aim);
            game.ready(0);
            let through = (1..4).filter_map(|seat| game.minds[seat].as_ref()).map(Mind::through_at).fold(game.now, f64::max);
            assert!(through > game.now + 0.5, "seed {seed}: thought through at {through}, ready at {}", game.now);
            let events = run_to(&mut game, KnockStage::Reveal, 0.05);
            assert!(events.contains(&Event::Reveal), "{events:?}");
            let ended = game.round().since;
            assert!(ended >= through && ended < through + 0.1, "seed {seed}: over at {ended}, thought through at {through}");
            assert!(ended < CLOCK + f64::from(FIRST_AIM) - 5.0, "seed {seed}: over at {ended}");
        }
    }

    #[test]
    fn the_aim_ends_early_only_once_every_person_is_ready() {
        let mut game = on_the_disc(4, &[true, false, true, false], 8);
        game.begin(CLOCK, &[]);
        run(&mut game, 0.1, 1.0);
        game.ready(0);
        // One of two: the aim goes on.
        run(&mut game, 0.1, 2.0);
        assert_eq!(game.stage(), KnockStage::Aim);
        assert!(game.round().ready[0] && !game.round().ready[2]);
        // Being ready, your aim stays as it was.
        game.aim(0, Vec2::X, 5);
        assert_eq!(game.aim_of(0), Some((Vec2::ZERO, 0)));
        // Ready for nobody else's seat, nor the computer's.
        game.ready(1);
        game.ready(9);
        run(&mut game, 0.1, 1.0);
        assert_eq!(game.stage(), KnockStage::Aim);
        // Both: over at the next step, well before its time, the computer's
        // players having made up their minds then whenever they meant to.
        game.ready(2);
        let when = game.now;
        let events = tick(&mut game, 0.1);
        assert!(events.contains(&Event::Reveal), "{events:?}");
        assert_eq!(game.round().since, when);
        assert!(when < CLOCK + f64::from(FIRST_AIM) - 5.0);
        // A person who never says so holds it to its time.
        let mut game = on_the_disc(4, &[true, false, false, false], 8);
        game.begin(CLOCK, &[]);
        run_to(&mut game, KnockStage::Reveal, 0.1);
        assert!((game.round().since - (CLOCK + f64::from(FIRST_AIM))).abs() < 0.11);
        // The computer alone: over once the last of them has made up its
        // mind, which is a while, and never the whole of it.
        for seed in 0..20 {
            let mut game = on_the_disc(4, &[false; 4], seed);
            game.begin(CLOCK, &[]);
            run_to(&mut game, KnockStage::Reveal, 0.05);
            let took = game.round().since - CLOCK;
            assert!(took > 1.0 && took < f64::from(FIRST_AIM) - 0.3, "seed {seed}: {took} s");
        }
    }

    #[test]
    fn standing_still_the_ice_takes_everyone_and_they_share_first() {
        // Four people who never aim: on their spots, 7 m out, until the
        // ice breaks to 6.3 m at the end of the fourth turn and takes them
        // all (the sixth, to 6 m, until 2026-11-30).
        let mut game = on_the_disc(4, &[true; 4], 1);
        let mut events = game.begin(CLOCK, &[]);
        events.extend(run(&mut game, 0.1, 1000.0));
        let (places, scores, total) = game.outcome().expect("over");
        assert_eq!(game.turn(), 4);
        assert_eq!(places, vec![0; 4]);
        // Nobody hit anyone: no knock offs.
        assert_eq!(scores, vec![0; 4]);
        assert_eq!(total, None);
        let fell: Vec<&Event> = events.iter().filter(|event| matches!(event, Event::Fell { .. })).collect();
        assert_eq!(fell.len(), 4);
        assert!(fell.iter().all(|event| matches!(event, Event::Fell { broke: true, by: None, .. })), "{fell:?}");
        assert_eq!(events.last(), Some(&Event::Over { first: vec![0, 1, 2, 3] }));
        // Shared between them, 700 coins four ways (since 2026-12-08; 350
        // from 2026-12-06, and 750 with a fee of 100 until then).
        let results = table::Results { places, ..default() };
        assert_eq!(prizes(&results, &[true; 4]), vec![175; 4]);
    }

    #[test]
    fn the_last_of_the_ice_takes_whoever_is_left_on_it() {
        // Two people who have kept to the middle of the last floe, touching,
        // standing still: the ice gives out under both at the end of the last
        // turn, at the same moment, and they share first.
        let mut game = on_the_disc(4, &[true; 4], 12);
        game.begin(CLOCK, &[]);
        game.leave(2);
        game.leave(3);
        game.turn = LAST_TURN;
        game.ice = LAST_TURN;
        game.stand[0] = Some(Vec2::new(0.6, 0.0));
        game.stand[1] = Some(Vec2::new(-0.6, 0.0));
        let events = run(&mut game, 0.1, 100.0);
        assert!(events.contains(&Event::Breaks { size: 0.0 }), "{events:?}");
        assert!(events.contains(&Event::Fell { seat: 0, by: None, broke: true }) && events.contains(&Event::Fell { seat: 1, by: None, broke: true }));
        let (places, scores, _) = game.outcome().expect("over");
        assert_eq!(game.turn(), LAST_TURN);
        assert_eq!(places, vec![0, 0, 2, 2]);
        assert_eq!(scores, vec![0; 4]);
    }

    #[test]
    fn places_go_by_when_you_went_in_last_first() {
        let mut game = on_the_disc(4, &[true; 4], 2);
        game.begin(CLOCK, &[]);
        // Seat 3 leaves in the first turn's aim, and is out in it.
        game.leave(3);
        assert_eq!(game.round().out, vec![None, None, None, Some(1)]);
        assert_eq!(game.round().start[3], None);
        // Seat 1 slides off the edge in the first turn: in it too, but
        // later, and so above seat 3.
        game.aim(1, arrival(1).0.xz(), MOST_POWER);
        let events = run_to(&mut game, KnockStage::Break, 0.05);
        assert!(events.contains(&Event::Fell { seat: 1, by: None, broke: false }), "{events:?}");
        assert_eq!(game.round().out, vec![None, Some(1), None, Some(1)]);
        // Seat 2 slides to the middle the second turn; seat 0 stays, and the
        // ice takes it at the end of the fourth.
        run_to(&mut game, KnockStage::Aim, 0.05);
        assert_eq!(game.turn(), 2);
        game.aim(2, -arrival(2).0.xz(), 3);
        run(&mut game, 0.05, 1000.0);
        let (places, scores, _) = game.outcome().expect("over");
        assert_eq!(game.turn(), 4);
        assert_eq!(places, vec![1, 2, 0, 3]);
        assert_eq!(scores, vec![0; 4]);
        let results = table::Results { places, ..default() };
        assert_eq!(prizes(&results, &[true; 4]), vec![200, 100, 400, 0]);
        // Whoever came first is the one still on the ice, and over is over.
        assert!(game.in_play_at(2) && !game.in_play_at(0));
        game.leave(2);
        game.aim(2, Vec2::X, 3);
        assert_eq!(game.outcome().unwrap().0, vec![1, 2, 0, 3]);
        assert_eq!(tick(&mut game, 1.0), vec![]);
    }

    #[test]
    fn of_two_who_go_in_in_one_slide_whoever_stayed_on_longer_comes_first() {
        // The last two slide off the ice in the same slide, one from nearer
        // the edge than the other: the further one lasts longer and wins.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.aim(0, arrival(0).0.xz(), MOST_POWER);
        game.aim(1, arrival(1).0.xz(), 2 * MOST_POWER / 3);
        let events = run(&mut game, 0.05, 100.0);
        let fell: Vec<usize> = events.iter().filter_map(|event| if let Event::Fell { seat, .. } = event { Some(*seat) } else { None }).collect();
        assert_eq!(fell, vec![0, 1]);
        assert_eq!(game.outcome().unwrap().0, vec![1, 0]);
        assert_eq!(events.last(), Some(&Event::Over { first: vec![1] }));
        // And two who go in at the very same moment share it.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.aim(0, arrival(0).0.xz(), MOST_POWER);
        game.aim(1, arrival(1).0.xz(), MOST_POWER);
        run(&mut game, 0.05, 100.0);
        assert_eq!(game.outcome().unwrap().0, vec![0, 0]);
    }

    #[test]
    fn the_last_to_leave_but_one_leaves_the_game_to_them() {
        let mut game = on_the_disc(4, &[true, false, true, false], 4);
        game.begin(CLOCK, &[]);
        run(&mut game, 0.1, 0.5);
        // Two go (the game minds nobody's seat over another's); the two
        // people left play on.
        game.leave(1);
        game.leave(3);
        let events = run(&mut game, 0.1, 0.5);
        assert!(!events.iter().any(|event| matches!(event, Event::Over { .. })));
        // The one's opponent goes; they have won, there and then.
        game.leave(2);
        let events = tick(&mut game, 0.1);
        assert_eq!(events, vec![Event::Over { first: vec![0] }]);
        let (places, scores, _) = game.outcome().unwrap();
        assert_eq!(places, vec![0, 1, 1, 1]);
        assert_eq!(scores, vec![0; 4]);
        // Leaving twice changes nothing.
        game.leave(2);
        assert_eq!(game.outcome().unwrap().0, vec![0, 1, 1, 1]);
    }

    #[test]
    fn someone_leaving_in_the_slide_goes_on_sliding_in_it() {
        // Seat 0 slides at seat 1 hard; seat 1 leaves as everyone slides:
        // the slide is played as it began, everyone's devices playing the
        // same, and seat 1 is gone at its end.
        let mut game = on_the_disc(4, &[true, true, true, true], 6);
        game.begin(CLOCK, &[]);
        game.aim(0, arrival(1).0.xz() - arrival(0).0.xz(), 6);
        for seat in 0..4 {
            game.ready(seat);
        }
        run_to(&mut game, KnockStage::Slide, 0.05);
        let launches = game.round().launches.clone();
        run(&mut game, 0.05, 0.2);
        game.leave(1);
        assert_eq!(game.round().launches, launches);
        assert_eq!(game.round().out[1], Some(1));
        run_to(&mut game, KnockStage::Break, 0.05);
        assert_eq!(game.round().start[1], None);
    }

    #[test]
    fn leaving_as_the_ice_breaks_is_going_in_after_whoever_it_takes() {
        // Three people: two slide out to 11.4 m, past where the ice breaks
        // to 11 at the end of the turn, and it takes them; the third, the
        // one left on it, leaves as it breaks. They went in last of the
        // three, and come first.
        let mut game = on_the_disc(3, &[true; 3], 7);
        game.begin(CLOCK, &[]);
        game.aim(0, arrival(0).0.xz(), 2);
        game.aim(1, arrival(1).0.xz(), 2);
        for seat in 0..3 {
            game.ready(seat);
        }
        let events = run_to(&mut game, KnockStage::Break, 0.05);
        assert!(events.contains(&Event::Fell { seat: 0, by: None, broke: true }) && events.contains(&Event::Fell { seat: 1, by: None, broke: true }), "{events:?}");
        assert_eq!(game.stage(), KnockStage::Break);
        game.leave(2);
        let events = run(&mut game, 0.05, 10.0);
        assert_eq!(events.last(), Some(&Event::Over { first: vec![2] }));
        let (places, scores, _) = game.outcome().expect("over");
        assert_eq!(places, vec![1, 1, 0]);
        assert_eq!(scores, vec![0, 0, 0]);
        let results = table::Results { places, ..default() };
        assert_eq!(prizes(&results, &[true; 3]), vec![150, 150, 400]);
        // With more left on the ice, whoever leaves as it breaks places
        // below those still on it, and above whoever it took.
        let mut game = on_the_disc(4, &[true; 4], 7);
        game.begin(CLOCK, &[]);
        game.aim(0, arrival(0).0.xz(), 2);
        for seat in 0..4 {
            game.ready(seat);
        }
        run_to(&mut game, KnockStage::Break, 0.05);
        assert_eq!(game.round().out, vec![Some(1), None, None, None]);
        game.leave(3);
        run_to(&mut game, KnockStage::Aim, 0.05);
        game.leave(1);
        run(&mut game, 0.05, 1000.0);
        assert_eq!(game.outcome().expect("over").0, vec![3, 1, 0, 2]);
    }

    #[test]
    fn a_knock_off_is_whoever_hit_them_last() {
        // Into the sea: seat 0 slides hard into seat 1 near the edge, and
        // stops about where they met; seat 1 goes in, its knock off.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.stand[0] = Some(Vec2::new(6.0, 0.0));
        game.stand[1] = Some(Vec2::new(9.0, 0.0));
        game.aim(0, Vec2::X, MOST_POWER);
        let events = run(&mut game, 0.05, 100.0);
        assert!(events.contains(&Event::Fell { seat: 1, by: Some(0), broke: false }), "{events:?}");
        let (places, scores, _) = game.outcome().expect("over");
        assert_eq!((places, scores), (vec![0, 1], vec![1, 0]));
        // Down a line: 0 hits 1, 1 hits 2, and 2 goes in: 1's, not 0's.
        let mut game = on_the_disc(3, &[true; 3], 9);
        game.begin(CLOCK, &[]);
        game.stand[0] = Some(Vec2::new(2.0, 0.0));
        game.stand[1] = Some(Vec2::new(5.0, 0.0));
        game.stand[2] = Some(Vec2::new(8.0, 0.0));
        game.aim(0, Vec2::X, MOST_POWER);
        let events = run_to(&mut game, KnockStage::Break, 0.05);
        assert!(events.contains(&Event::Fell { seat: 2, by: Some(1), broke: false }), "{events:?}");
        assert_eq!((0..3).map(|seat| game.knock_offs(seat)).collect::<Vec<_>>(), vec![0, 1, 0]);
        // Only in the way: 0 sends 1 flying, and 1 clips 2, standing, on its
        // way out (`slide`'s own test sees the hit). 1 is 0's, not 2's
        // (since 2026-12-06): 2 did nothing.
        let mut game = on_the_disc(3, &[true; 3], 9);
        game.begin(CLOCK, &[]);
        game.stand[0] = Some(Vec2::new(-3.0, 0.0));
        game.stand[1] = Some(Vec2::new(0.0, 0.0));
        game.stand[2] = Some(Vec2::new(2.5, 0.9));
        game.aim(0, Vec2::X, MOST_POWER);
        let events = run_to(&mut game, KnockStage::Break, 0.05);
        assert!(events.iter().any(|event| matches!(event, Event::Fell { seat: 1, by: Some(0), .. })), "{events:?}");
        assert!(!events.iter().any(|event| matches!(event, Event::Fell { seat: 2, .. })), "{events:?}");
        assert_eq!((0..3).map(|seat| game.knock_offs(seat)).collect::<Vec<_>>(), vec![1, 0, 0]);
        // Running into someone standing and glancing off them into the sea
        // is nobody's: the one run into did nothing.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.stand[0] = Some(Vec2::new(8.9, -6.0));
        game.stand[1] = Some(Vec2::new(8.0, 0.0));
        game.aim(0, Vec2::Y, 6);
        let events = run(&mut game, 0.05, 100.0);
        assert!(events.iter().any(|event| matches!(event, Event::Fell { seat: 0, by: None, .. })), "{events:?}");
        assert!(!events.iter().any(|event| matches!(event, Event::Fell { by: Some(_), .. })), "{events:?}");
        // Onto ice that goes: seat 1 is knocked to 11 m or so of the 12,
        // where the ice breaks to 10.2 after the turn, and goes in with
        // it, seat 0's knock off still.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.stand[0] = Some(Vec2::new(4.0, 0.0));
        game.stand[1] = Some(Vec2::new(6.0, 0.0));
        game.aim(0, Vec2::X, 3);
        let events = run(&mut game, 0.05, 100.0);
        assert!(events.contains(&Event::Fell { seat: 1, by: Some(0), broke: true }), "{events:?}");
        assert_eq!(game.outcome().expect("over").1, vec![1, 0]);
        // Sliding off alone is nobody's.
        let mut game = on_the_disc(2, &[true, true], 9);
        game.begin(CLOCK, &[]);
        game.aim(1, arrival(1).0.xz(), MOST_POWER);
        let events = run(&mut game, 0.05, 100.0);
        assert!(events.contains(&Event::Fell { seat: 1, by: None, broke: false }), "{events:?}");
        assert_eq!(game.outcome().expect("over").1, vec![0, 0]);
        // In whole games of the computer's, both ways a knock off is made
        // come about (`told_by` checks every seat's count against the
        // falls).
        let games: Vec<Told> = (0..60).map(|seed| told(seed, 1.0 / 30.0)).collect();
        let fell = games.iter().flat_map(|game| game.fell.iter());
        let (into_the_sea, onto_going_ice) = fell.fold((0, 0), |(sea, ice), &(_, _, by, broke)| match (by, broke) {
            (Some(_), false) => (sea + 1, ice),
            (Some(_), true) => (sea, ice + 1),
            _ => (sea, ice),
        });
        assert!(into_the_sea > 0 && onto_going_ice > 0, "{into_the_sea} {onto_going_ice}");
    }

    #[test]
    fn knock_offs_give_a_little_sr_and_no_more_than_nine() {
        let sr: Vec<i16> = (0..6).map(sr_for).collect();
        assert_eq!(sr, vec![0, 3, 6, 9, 9, 9]);
        assert_eq!(sr_for(u32::MAX), SR_FOR_KNOCK_OFFS_MOST);
    }

    #[test]
    fn whoever_leaves_as_everyone_aims_is_thought_no_more_of() {
        // A person and three of the computer's on their spots; the person
        // leaves before any of the computer's has made up its mind.
        for seed in 0..20 {
            let mut game = on_the_disc(4, &[true, false, false, false], seed);
            game.begin(CLOCK, &[]);
            tick(&mut game, 0.05);
            game.leave(0);
            // Each thinks again on the ice as it is now, without them (no
            // move sized to stop against them, no guess of what they will
            // do), and makes up its mind when it meant to or once it has
            // thought it through again, whichever is later.
            let when: Vec<Option<f64>> = (0..4).map(|seat| game.minds[seat].as_ref().map(|mind| mind.decides_at())).collect();
            for seat in 1..4 {
                let mind = game.minds[seat].as_ref().expect("the computer's");
                assert!(!mind.decided(), "seed {seed}, seat {seat}");
                assert_eq!(mind.thinking_on().map(|stand| stand[0]), Some(None), "seed {seed}, seat {seat}");
                assert!(mind.decides_at() > game.now, "seed {seed}, seat {seat}");
            }
            // And the aim, nobody's person left on the ice, is over once the
            // last of them has made up its mind.
            let last = when.iter().flatten().copied().fold(f64::MIN, f64::max);
            assert_eq!(game.round().until, last, "seed {seed}");
        }
    }

    #[test]
    fn a_round_goes_whole_and_small() {
        // As long as one gets: four seats, every one of them something.
        let round = KnockRound {
            turn: LAST_TURN,
            stage: KnockStage::Slide,
            since: CLOCK + 600.123,
            until: CLOCK + 605.456,
            size: 0.0625,
            next_size: 0.0,
            start: vec![Some((-3.21, 4.56)); 4],
            launches: vec![(-12.3, 4.5); 4],
            ready: vec![true; 4],
            out: vec![Some(LAST_TURN); 4],
            places: vec![Some(3); 4],
        };
        let bytes = postcard::to_allocvec(&round).unwrap();
        assert!(bytes.len() <= 120, "{} bytes", bytes.len());
        assert_eq!(postcard::from_bytes::<KnockRound>(&bytes).unwrap(), round);
        // And as everyone aims, less: nobody's launch, nobody's place.
        let mut game = on_the_disc(4, &[true, false, false, false], 1);
        game.begin(CLOCK, &[]);
        let bytes = postcard::to_allocvec(&game.round()).unwrap();
        assert!(bytes.len() <= 80, "{} bytes", bytes.len());
        // What is asked and told, as small.
        for ask in [Ask::Aim { x: -0.6, z: 0.8, power: 10 }, Ask::Ready] {
            let bytes = postcard::to_allocvec(&crate::Ask::KnockOff(ask.clone())).unwrap();
            assert!(bytes.len() <= 12, "{ask:?} is {} bytes", bytes.len());
            let crate::Ask::KnockOff(back) = postcard::from_bytes::<crate::Ask>(&bytes).unwrap() else { panic!("not Knock Off's") };
            assert_eq!(back, ask);
        }
        let told = Tell::Aimed { x: 0.6, z: -0.8, power: 3 };
        let bytes = postcard::to_allocvec(&crate::Tell::KnockOff(told.clone())).unwrap();
        let crate::Tell::KnockOff(back) = postcard::from_bytes::<crate::Tell>(&bytes).unwrap() else { panic!("not Knock Off's") };
        assert_eq!(back, told);
    }

    #[test]
    fn where_each_came_is_sent_as_the_results_will_have_it_once_their_slide_is_over() {
        // Whole games of two people and two of the computer's, the people
        // aiming anywhere as hard as they like, and now and then leaving at
        // whatever moment it is (aiming, looking at the arrows, sliding, as
        // the ice breaks): whoever is in the sea has a place in the round
        // from then; once the slide they went in by is over it is the very
        // one the game ends with, and never another; and at the end
        // everyone's is the outcome's. One rule, the game's, for the panel
        // that says where you came and for the results.
        for seed in 0..80 {
            let mut game = on_a_blob(4, &[true, false, true, false], seed);
            let mut dice = Dice::new(seed ^ 0x5EED);
            game.begin(CLOCK, &[]);
            let mut left = [false; 4];
            let mut aimed = 0;
            let mut said: Vec<Option<u8>> = vec![None; 4];
            for _ in 0..200_000 {
                if game.outcome().is_some() {
                    break;
                }
                if game.stage() == KnockStage::Aim && aimed != game.turn() {
                    aimed = game.turn();
                    for seat in [0, 2] {
                        game.aim(seat, Vec2::from_angle(dice.between(0.0, TAU)), (dice.roll() * 11.0) as u8);
                        if dice.roll() < 0.7 {
                            game.ready(seat);
                        }
                    }
                }
                for seat in [0, 2] {
                    if !left[seat] && game.in_play_at(seat) && dice.roll() < 0.004 {
                        left[seat] = true;
                        game.leave(seat);
                    }
                }
                tick(&mut game, 1.0 / 30.0);
                let round = game.round();
                for seat in 0..4 {
                    let Some(went) = round.out[seat] else {
                        // On the ice, with no place yet; but the winner's,
                        // once it is over.
                        let over = round.stage == KnockStage::Over;
                        assert_eq!(round.places[seat].is_some(), over, "seed {seed}: seat {seat} is on the ice");
                        continue;
                    };
                    assert!(round.places[seat].is_some(), "seed {seed}: seat {seat} is in the sea with no place");
                    let slid = went < round.turn || matches!(round.stage, KnockStage::Break | KnockStage::Over);
                    if slid && !left[seat] {
                        match said[seat] {
                            None => said[seat] = round.places[seat],
                            Some(place) => assert_eq!(round.places[seat], Some(place), "seed {seed}: seat {seat}'s place changed"),
                        }
                    }
                }
            }
            let (places, ..) = game.outcome().expect("over");
            assert_eq!(game.round().places, places.iter().map(|&place| Some(place)).collect::<Vec<_>>(), "seed {seed}");
            for seat in 0..4 {
                if let Some(place) = said[seat] {
                    assert_eq!(place, places[seat], "seed {seed}: seat {seat} was told {place} and came {}", places[seat]);
                }
            }
        }
    }

    #[test]
    fn a_device_playing_the_slide_from_the_round_comes_out_where_the_game_does() {
        for seed in 20..30 {
            let mut game = on_a_blob(4, &[false; 4], seed);
            game.begin(CLOCK, &[]);
            let mut slides = 0;
            for _ in 0..100_000 {
                if game.outcome().is_some() {
                    break;
                }
                let before = game.stage();
                tick(&mut game, 1.0 / 30.0);
                if before != KnockStage::Slide && game.stage() == KnockStage::Slide {
                    // What a device is sent, and plays by the clock as its
                    // frames fall, a little behind.
                    let round = game.round();
                    let start: Vec<Option<Vec2>> = round.start.iter().map(|at| at.map(|(x, z)| Vec2::new(x, z))).collect();
                    let launches: Vec<Vec2> = round.launches.iter().map(|&(x, z)| Vec2::new(x, z)).collect();
                    let mut device = Slide::new(&start, &launches, &game.floe, round.ice(&game.floe));
                    let mut clock = round.since + 0.013;
                    while clock < round.until {
                        clock += 1.0 / 57.0;
                        device.step_to((clock - round.since) as f32);
                    }
                    // Where the game has everyone once it is over: about to
                    // break the ice, or, the slide having left one or nobody,
                    // the game over.
                    run_to(&mut game, KnockStage::Break, 1.0 / 30.0);
                    let settled = game.round();
                    for seat in 0..4 {
                        let theirs = device.at(seat).filter(|_| device.over_edge(seat).is_none()).map(|at| (at.x, at.z));
                        if round.out[seat].is_none() {
                            assert_eq!(theirs, settled.start[seat], "seed {seed}, seat {seat}");
                        }
                    }
                    slides += 1;
                }
            }
            assert!(slides >= 1, "seed {seed}");
        }
    }

    /// A game of four of the computer's players, as it went.
    #[derive(Clone, Debug, Default)]
    struct Told {
        seed: u64,
        turns: u16,
        kinds: Vec<&'static str>,
        first: Vec<usize>,
        /// Every fall: who, in which turn, who hit them last, and whether
        /// the ice broke under them.
        fell: Vec<(usize, u16, Option<usize>, bool)>,
        /// How many turns each seat aimed in.
        turns_in: Vec<u16>,
        /// How long the computer took thinking, all told.
        thought: Duration,
        events: Vec<Event>,
        /// Each turn's round as it was revealed (everyone's start and
        /// launch, to the bit, and when it was), and the round once it was
        /// over.
        reveals: Vec<KnockRound>,
        ended: Option<KnockRound>,
    }

    /// A game of four of the computer's players from `seed`, stepped `dt`
    /// at a time.
    fn told(seed: u64, dt: f64) -> Told {
        told_by(seed, |step| CLOCK + f64::from(step) * dt)
    }

    /// A game of four of the computer's players from `seed`, stepped at
    /// the times `clock` gives for its steps, counted from 1. After every
    /// step, the stage it is at began by that time and ends after it: the
    /// game is where the clock is.
    fn told_by(seed: u64, mut clock: impl FnMut(u32) -> f64) -> Told {
        let mut game = on_a_blob(4, &[false; 4], seed);
        let mut events = game.begin(CLOCK, &[]);
        let mut thought = Duration::ZERO;
        let mut reveals = Vec::new();
        for step in 1..1_000_000 {
            if game.outcome().is_some() {
                break;
            }
            let aiming = game.stage() == KnockStage::Aim;
            let now = clock(step);
            let began = Instant::now();
            let stepped = game.step(now);
            if aiming {
                thought += began.elapsed();
            }
            let round = game.round();
            assert!(
                round.stage == KnockStage::Over || (round.since <= now && now < round.until),
                "seed {seed}: at {} the round is {:?} from {} to {}",
                now - CLOCK,
                round.stage,
                round.since - CLOCK,
                round.until - CLOCK
            );
            if stepped.contains(&Event::Reveal) {
                reveals.push(round);
            }
            events.extend(stepped);
        }
        assert!(game.outcome().is_some(), "seed {seed} never ended");
        let fell: Vec<(usize, u16, Option<usize>, bool)> = events
            .iter()
            .filter_map(|event| match *event {
                Event::Fell { seat, by, broke } => Some((seat, game.round().out[seat].unwrap(), by, broke)),
                _ => None,
            })
            .collect();
        // Each seat's knock offs, the results' score, are the falls of
        // those it hit last.
        let (_, scores, _) = game.outcome().expect("over");
        for (seat, &score) in scores.iter().enumerate() {
            let theirs = fell.iter().filter(|&&(_, _, by, _)| by == Some(seat)).count();
            assert_eq!(score as usize, theirs, "seed {seed}: seat {seat}");
        }
        let first = match events.last() {
            Some(Event::Over { first }) => first.clone(),
            other => panic!("seed {seed} ended with {other:?}"),
        };
        Told {
            seed,
            turns: game.turn(),
            kinds: (0..4).map(|seat| game.persona(seat).unwrap()).collect(),
            first,
            fell,
            turns_in: (0..4).map(|seat| game.round().out[seat].unwrap_or(game.turn())).collect(),
            thought,
            events,
            reveals,
            ended: Some(game.round()),
        }
    }

    /// Each seat's move at a reveal, in words: where it stood (how far out),
    /// and how hard it went where (the middle, at someone, or elsewhere).
    fn moves_of(round: &KnockRound, kinds: &[&str]) -> String {
        let start: Vec<Option<Vec2>> = round.start.iter().map(|at| at.map(|(x, z)| Vec2::new(x, z))).collect();
        (0..start.len())
            .filter_map(|seat| {
                let here = start[seat]?;
                let launched = Vec2::new(round.launches[seat].0, round.launches[seat].1);
                let power = launched.length_squared() / (2.0 * ICE * METRES_A_POWER);
                let toward = match launched.try_normalize() {
                    None => String::from("still"),
                    Some(way) => {
                        let at = (0..start.len())
                            .filter(|&other| other != seat)
                            .filter_map(|other| start[other].map(|there| (other, (there - here).normalize_or_zero().dot(way))))
                            .max_by(|a, b| a.1.total_cmp(&b.1));
                        let middle = (-here).normalize_or_zero().dot(way);
                        match at {
                            Some((other, close)) if close > 0.97 && close >= middle => format!("at {other}"),
                            _ if middle > 0.97 => String::from("middle"),
                            _ => format!("{:+.0}deg", way.y.atan2(way.x).to_degrees()),
                        }
                    }
                };
                Some(format!("{seat}:{}@{:.1}m p{power:.0} {toward}", kinds[seat], here.length()))
            })
            .collect::<Vec<_>>()
            .join(" | ")
    }

    /// What many games come to, by the numbers: how long they go, who wins
    /// by kind, how often one goes in by its own move alone.
    #[derive(Debug, Default)]
    struct Tally {
        games: usize,
        turns: Vec<u16>,
        shared_first: usize,
        /// By kind, in `PERSONAS`' order: games played, won outright, won
        /// shared, turns aimed in, slid into the sea by its own move alone
        /// (nobody hit it in that slide: a brush is no hit), gone in at all,
        /// and others it put in.
        played: [u32; 6],
        won: [u32; 6],
        shared: [u32; 6],
        aimed: [u32; 6],
        alone: [u32; 6],
        gone: [u32; 6],
        shoved: [u32; 6],
        broke: u32,
        slid: u32,
        /// How many went in in each turn, from the first, all games told.
        by_turn: [u32; LAST_TURN as usize],
        thought: Duration,
        /// Turns aimed in with only two on the ice (each of the two's), and
        /// how many of those ended in the sea by one's own move alone: the
        /// game handed to the other.
        two_left: u32,
        alone_with_two: u32,
    }

    fn tally(games: &[Told]) -> Tally {
        let kind = |name: &str| PERSONAS.iter().position(|persona| persona.name == name).unwrap();
        let mut tally = Tally { games: games.len(), ..default() };
        for game in games {
            tally.turns.push(game.turns);
            tally.thought += game.thought;
            // How many were on the ice as each turn began.
            let on_the_ice = |turn: u16| 4 - game.fell.iter().filter(|fell| fell.1 < turn).count();
            for turn in 1..=game.turns {
                if on_the_ice(turn) == 2 {
                    tally.two_left += 2;
                }
            }
            for &(_, turn, by, broke) in &game.fell {
                if on_the_ice(turn) == 2 && by.is_none() && !broke {
                    tally.alone_with_two += 1;
                }
            }
            if game.first.len() > 1 {
                tally.shared_first += 1;
            }
            for seat in 0..4 {
                let of = kind(game.kinds[seat]);
                tally.played[of] += 1;
                tally.aimed[of] += u32::from(game.turns_in[seat]);
                if game.first.contains(&seat) {
                    if game.first.len() == 1 {
                        tally.won[of] += 1;
                    } else {
                        tally.shared[of] += 1;
                    }
                }
            }
            for &(seat, turn, by, broke) in &game.fell {
                let of = kind(game.kinds[seat]);
                tally.gone[of] += 1;
                tally.by_turn[usize::from(turn.clamp(1, LAST_TURN) - 1)] += 1;
                if by.is_none() && !broke {
                    tally.alone[of] += 1;
                }
                if let Some(by) = by {
                    tally.shoved[kind(game.kinds[by])] += 1;
                }
                if broke {
                    tally.broke += 1;
                } else {
                    tally.slid += 1;
                }
            }
        }
        tally.turns.sort_unstable();
        tally
    }

    fn print(tally: &Tally) {
        let median = tally.turns[tally.turns.len() / 2];
        let mean = tally.turns.iter().map(|&turns| f32::from(turns)).sum::<f32>() / tally.games as f32;
        let mut by_turns = [0u32; LAST_TURN as usize + 1];
        for &turns in &tally.turns {
            by_turns[usize::from(turns)] += 1;
        }
        println!(
            "{} games: over in {mean:.1} turns on average, {median} the median, by turns {:?}; first shared in {} ({:.0}%); in the sea {} by the slide, {} by the ice breaking; the computer thought {:.2} ms a turn each",
            tally.games,
            &by_turns[1..],
            tally.shared_first,
            100.0 * tally.shared_first as f32 / tally.games as f32,
            tally.slid,
            tally.broke,
            tally.thought.as_secs_f64() * 1000.0 / tally.aimed.iter().sum::<u32>().max(1) as f64,
        );
        println!("in the sea by turn, all games told: {:?}", tally.by_turn);
        println!(
            "with two left: {} turns aimed, {} ({:.1}%) in the sea by their own move alone",
            tally.two_left,
            tally.alone_with_two,
            100.0 * tally.alone_with_two as f32 / tally.two_left.max(1) as f32
        );
        println!("kind     | games | won  (rate) | shared | turns | slid in alone (of turns) | in at all | put in");
        for (of, persona) in PERSONAS.iter().enumerate() {
            println!(
                "{:<8} | {:>5} | {:>4} ({:>3.0}%) | {:>6} | {:>5} | {:>4} ({:>4.1}%)             | {:>9} | {:>6}",
                persona.name,
                tally.played[of],
                tally.won[of],
                100.0 * tally.won[of] as f32 / tally.played[of].max(1) as f32,
                tally.shared[of],
                tally.aimed[of],
                tally.alone[of],
                100.0 * tally.alone[of] as f32 / tally.aimed[of].max(1) as f32,
                tally.gone[of],
                tally.shoved[of],
            );
        }
    }

    #[test]
    fn the_computer_plays_whole_games_that_end_close_and_varied() {
        // Four hundred games: a shared first comes about one game in a
        // hundred, and in two hundred it may well not come at all.
        let games: Vec<Told> = (0..400).map(|seed| told(seed, 1.0 / 30.0)).collect();
        let tally = tally(&games);
        print(&tally);
        // Every game ends, by the last turn there is.
        for game in &games {
            assert!(game.turns >= 1 && game.turns <= LAST_TURN, "seed {}: {} turns", game.seed, game.turns);
            assert!(!game.first.is_empty(), "seed {}", game.seed);
        }
        // Not too short and not too long: half of them by the fourth or
        // fifth turn (since 2026-11-30, the ice breaking most at first and
        // the computer bolder, Hajun: "i want the game to end a bit quicker
        // than now"; the sixth until then).
        let median = tally.turns[tally.turns.len() / 2];
        assert!((3..=6).contains(&median), "median {median} turns");
        // Every kind wins some, and none more than half of the games it is in.
        for (of, persona) in PERSONAS.iter().enumerate() {
            assert!(tally.won[of] > 0, "{} never won", persona.name);
            assert!(2 * tally.won[of] <= tally.played[of], "{} won {} of {}", persona.name, tally.won[of], tally.played[of]);
        }
        // Sliding into the sea by your own move alone, nobody having hit
        // you, is a mistake now and then, not a habit: for every kind.
        for (of, persona) in PERSONAS.iter().enumerate() {
            assert!(
                tally.alone[of] * 100 < 15 * tally.aimed[of],
                "{}: {} of {} turns ended in the sea alone",
                persona.name,
                tally.alone[of],
                tally.aimed[of]
            );
        }
        // A shared first happens, but seldom.
        assert!(tally.shared_first > 0, "first never shared");
        assert!(tally.shared_first * 10 < tally.games, "first shared in {} of {}", tally.shared_first, tally.games);
        // Both ways in happen.
        assert!(tally.slid > 0 && tally.broke > 0, "{tally:?}");
    }

    #[test]
    fn the_same_seed_is_the_same_game_however_its_steps_fall() {
        for seed in [3, 77, 150] {
            let (one, other, finer) = (told(seed, 1.0 / 30.0), told(seed, 1.0 / 30.0), told(seed, 1.0 / 120.0));
            assert_eq!(one.events, other.events, "seed {seed}");
            assert_eq!(one.events, finer.events, "seed {seed}, at 120 a second");
            // Every slide from the same start and launches, to the bit, at
            // the same moments; and the same where it ended.
            assert!(!one.reveals.is_empty(), "seed {seed}");
            assert_eq!(one.reveals, other.reveals, "seed {seed}");
            assert_eq!(one.reveals, finer.reveals, "seed {seed}, at 120 a second");
            assert_eq!(one.ended, finer.ended, "seed {seed}, at 120 a second");
        }
    }

    #[test]
    fn a_game_stepped_through_stalls_is_where_the_clock_is_and_comes_out_the_same() {
        // Frames that now and then stall for seconds, as a server's can, or
        // a phone's put away and brought back: the game goes by the clock it
        // is told, never by how long a frame was, so after every step it is
        // at the stage the clock is in (`told_by` checks), and it comes out
        // as it does stepped evenly.
        for seed in [5, 41, 160] {
            let mut dice = Dice::new(seed + 7);
            let mut at = CLOCK;
            let stalled = told_by(seed, |_| {
                at += if dice.roll() < 0.03 { f64::from(dice.between(0.3, 40.0)) } else { 1.0 / 30.0 };
                at
            });
            let even = told(seed, 1.0 / 30.0);
            assert_eq!(stalled.events, even.events, "seed {seed}");
            assert_eq!(stalled.ended, even.ended, "seed {seed}");
        }
        // A stall longer than a whole game: over in that one step, as it
        // would have come out.
        let mut game = on_a_blob(4, &[false; 4], 41);
        let mut events = game.begin(CLOCK, &[]);
        events.extend(game.step(CLOCK + 3600.0));
        assert!(game.outcome().is_some());
        let even = told(41, 1.0 / 30.0);
        assert_eq!(events, even.events);
        assert_eq!(Some(game.round()), even.ended);
        // A clock put back a little holds the game where it was, and one
        // that is not a number is not heard.
        let mut game = on_a_blob(4, &[false; 4], 2);
        game.begin(CLOCK, &[]);
        game.step(CLOCK + 2.0);
        let round = game.round();
        game.step(CLOCK + 1.5);
        game.step(f64::NAN);
        game.step(f64::INFINITY);
        assert_eq!(game.now, CLOCK + 2.0);
        assert_eq!(game.round(), round);
    }

    /// Four of the computer's players at four levels (since 2026-11-30, the
    /// computer's levels: `rank::Tier`), every seat each level in turn so
    /// that no seat's luck is a level's: how each level placed on average,
    /// from 0 (first) to 3, over `games` games from `from`.
    fn levels_placed(levels: [f32; 4], games: u64, from: u64) -> [f32; 4] {
        levels_ahead(levels, games, from).0
    }

    /// As [`levels_placed`], and how often each level came ahead of each
    /// other (a tie half): `[i][j]` the share of games `i` was ahead of `j`.
    fn levels_ahead(levels: [f32; 4], games: u64, from: u64) -> ([f32; 4], [[f32; 4]; 4]) {
        let mut placed = [0.0f32; 4];
        let mut ahead = [[0.0f32; 4]; 4];
        for seed in from..from + games {
            let turn = (seed % 4) as usize;
            let competence: Vec<f32> = (0..4).map(|seat| levels[(seat + turn) % 4]).collect();
            let mut game = Game::with_levels(4, &[false; 4], &competence, seed, Arc::new(Floe::thrown(seed ^ 0xF10E)));
            game.begin(CLOCK, &[]);
            let mut step = 0u32;
            while game.outcome().is_none() && step < 200_000 {
                step += 1;
                game.step(CLOCK + f64::from(step) / 30.0);
            }
            let (places, ..) = game.outcome().expect("a game ends");
            let mut of_level = [0u8; 4];
            for seat in 0..4 {
                of_level[(seat + turn) % 4] = places[seat];
            }
            for i in 0..4 {
                placed[i] += f32::from(of_level[i]);
                for j in 0..4 {
                    ahead[i][j] += match of_level[i].cmp(&of_level[j]) {
                        std::cmp::Ordering::Less => 1.0,
                        std::cmp::Ordering::Equal => 0.5,
                        std::cmp::Ordering::Greater => 0.0,
                    };
                }
            }
        }
        let n = games as f32;
        (placed.map(|sum| sum / n), ahead.map(|row| row.map(|count| count / n)))
    }

    #[test]
    fn the_computer_s_higher_levels_place_better() {
        // Bronze, the level they all were, Diamond and Grandmaster.
        let levels = [0.0, crate::rank::Tier::BEFORE, 4.0 / 6.0, 1.0];
        let placed = levels_placed(levels, 60, 7000);
        println!("average place by level {levels:?}: {placed:?}");
        assert!(placed[3] < placed[0], "Grandmaster {} not ahead of Bronze {}", placed[3], placed[0]);
        assert!(placed[2] + placed[3] < placed[0] + placed[1], "{placed:?}");
    }

    #[test]
    #[ignore]
    fn many_games_of_the_computer_s_levels() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(200);
        for pair in [[0.0, 1.0 / 6.0, 2.0 / 6.0, 3.0 / 6.0], [3.0 / 6.0, 4.0 / 6.0, 5.0 / 6.0, 1.0], [0.0, 2.0 / 6.0, 4.0 / 6.0, 1.0]] {
            let (placed, ahead) = levels_ahead(pair, count, 9000);
            println!("levels {pair:?}: average place {placed:?}");
            for i in 0..4 {
                println!("  {:.2} ahead of: {:?}", pair[i], ahead[i].map(|share| (share * 100.0).round() / 100.0));
            }
        }
    }

    /// More games, for tuning by: `cargo test -p roundtown_net knock_off::tests::many
    /// -- --ignored --nocapture`, two hundred games, or as many as `RT_GAMES` says, from
    /// the seed 1000, or from the one `RT_FROM` says (one game over again: `RT_FROM=1006
    /// RT_GAMES=1`, which prints how it went).
    #[test]
    #[ignore]
    fn many_games_of_the_computer() {
        let count: u64 = std::env::var("RT_GAMES").ok().and_then(|count| count.parse().ok()).unwrap_or(200);
        let from: u64 = std::env::var("RT_FROM").ok().and_then(|from| from.parse().ok()).unwrap_or(1000);
        let games: Vec<Told> = (from..from + count).map(|seed| told(seed, 1.0 / 30.0)).collect();
        if count <= 6 {
            for game in &games {
                println!("seed {}: {:?}", game.seed, game.kinds);
                let mut reveals = game.reveals.iter();
                for event in &game.events {
                    if *event == Event::Reveal
                        && let Some(round) = reveals.next()
                    {
                        println!("  turn {} on {:.0}% of it: {}", round.turn, round.size * 100.0, moves_of(round, &game.kinds));
                    } else if !matches!(event, Event::Slide | Event::Aim { .. }) {
                        println!("  {event:?}");
                    }
                }
            }
        }
        println!("seed | turns | first          | in the sea (seat, turn, by, broke)");
        for game in &games {
            println!(
                "{:>4} | {:>5} | {:<14} | {:?}",
                game.seed,
                game.turns,
                game.first.iter().map(|&seat| game.kinds[seat]).collect::<Vec<_>>().join(","),
                game.fell,
            );
        }
        print(&tally(&games));
    }
}
