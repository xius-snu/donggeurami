//! The colours and the words of everything drawn over the world, in
//! `assets/ui.ron`, for Hajun to change by hand (2026-11-04: "i think ai
//! cannot rly implement my instructions exactly and precisely how i want
//! it. how can i make it so i can tweak it myself"; and, of a first file
//! that held every size and margin too, "too overfilled with constants ...
//! i just want to be able to change the colors (including transparency) of
//! UI objects like buttons and windows and text. easily ... AND Text. so i
//! want to change some of the text easily like the 'A guest account, kept
//! on this device.' in settings"). Sizes and layout stay in the code. And,
//! since 2026-11-06, every number of how the car you drive goes ([`Car`];
//! Hajun: "put all the constants related to the car in the ron file. like
//! related to movement. so the turning, the boost/reverse, acc/speed,
//! multipliers, etc. i want to modify the numbers by myself while playing
//! on pc"), which `drive` reads every frame, so that a save while driving
//! changes the car at once; since 2026-11-07 every number of the punch
//! and its knockback ([`Melee`]), Minecraft 1.8.9's, the same way; and
//! since the small hours of 2026-11-08 how Bridge Wars is fought
//! ([`Arena`]: the run, the health, the damage, the respawn, the bots'
//! sight and the fall).
//!
//! Everything that draws the screen reads [`ui`] where it spawns: a global,
//! not a resource, so that the plain functions every screen is built from
//! (`hud::words`, `builder::label`, `window::pane` and the rest) can read
//! it without every caller threading it through. The file is compiled in
//! ([`BUILT_IN`]), so a phone shows whatever it said when its app was
//! built, with nothing to copy or package. On desktop it is read again
//! whenever it changes on disk ([`reread`]), within a quarter of a second
//! of a save, and [`UiChanged`] changes that frame, on which whatever stays
//! on the screen is drawn again from it (`hud::restyle`, `signup::redraw`,
//! `settings::redraw`, `tags::recolour`); a dialog, the shop or House
//! Builder's board take it when they next come up. A file that will not
//! read is logged, and the last good one kept.
//!
//! Every field is read, and a field the file has that [`Ui`] has not is an
//! error (`deny_unknown_fields`), so that a misspelt name is not silently
//! ignored; `cargo test` reads the file as built in.

use std::sync::{Arc, LazyLock, RwLock};

use bevy::prelude::*;
use serde::{Deserialize, Deserializer};

/// The file, as it was when this was built.
const BUILT_IN: &str = include_str!("../assets/ui.ron");

/// Where the file is on this PC, for reading again as it changes: only on
/// desktop, and only where the game runs beside its own tree.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const PATH: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/assets/ui.ron");

/// How often the file is looked at for a change, in seconds.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
const LOOK_EVERY: f32 = 0.25;

/// The file as it stands.
static CURRENT: LazyLock<RwLock<Arc<Ui>>> = LazyLock::new(|| RwLock::new(Arc::new(Ui::built_in())));

/// The colours and the words as the file has them now. Read wherever
/// something is spawned on the screen; a handle, so that it costs nothing
/// to read and nothing to hold.
pub(crate) fn ui() -> Arc<Ui> {
    CURRENT
        .read()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
        .clone()
}

/// `template` with each `{name}` of `fills` filled in: "You came {place}".
pub(crate) fn fill(template: &str, fills: &[(&str, &str)]) -> String {
    let mut text = template.to_string();
    for (name, value) in fills {
        text = text.replace(&format!("{{{name}}}"), value);
    }
    text
}

/// Changed in the frame the file has been read again (`DetectChanges`), for
/// whatever stays on the screen to be drawn again from it.
#[derive(Resource, Default)]
pub(crate) struct UiChanged;

/// A colour as the file writes it, as a web page would: `"#rrggbb"`, or
/// `"#rrggbbaa"` with its alpha (`00` invisible, `ff` solid; `"#rgb"` and
/// `"#rgba"` too); or `"rgb(255, 214, 77)"`, `"rgba(255, 214, 77, 0.5)"`,
/// `"hsl(43, 100%, 65%)"` or `"hsla(43, 100%, 65%, 0.5)"`, whichever of them
/// VS Code's colour picker writes back (`editor.defaultColorDecorators`).
fn colour<'de, D: Deserializer<'de>>(deserializer: D) -> Result<Color, D::Error> {
    let text = String::deserialize(deserializer)?;
    parse_colour(&text).map_err(serde::de::Error::custom)
}

/// What colour `text` names, or what is wrong with it.
fn parse_colour(text: &str) -> Result<Color, String> {
    let text = text.trim();
    let wrong =
        || format!("{text:?} is not a colour: #rrggbb, #rrggbbaa, rgb(), rgba(), hsl() or hsla()");
    if text.starts_with('#') {
        return Srgba::hex(text).map(Color::from).map_err(|_| wrong());
    }
    let (name, inside) = text
        .split_once('(')
        .and_then(|(name, rest)| {
            rest.strip_suffix(')')
                .map(|inside| (name.trim().to_ascii_lowercase(), inside))
        })
        .ok_or_else(wrong)?;
    // `rgb(255, 214, 77)`, `rgba(255 214 77 / 50%)`: commas, spaces or a
    // slash between the numbers, each of which may be a percentage of
    // `full`, the most that number can be.
    let parts: Vec<&str> = inside
        .split(|c: char| c == ',' || c == '/' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect();
    let number = |part: &str, full: f32| -> Result<f32, String> {
        let value = match part.strip_suffix('%') {
            Some(percent) => percent
                .trim()
                .parse::<f32>()
                .map(|percent| percent / 100.0 * full),
            None => part.parse::<f32>(),
        };
        value.map_err(|_| format!("{part:?} in {text:?} is not a number"))
    };
    let alpha = parts.get(3).map_or(Ok(1.0), |part| number(part, 1.0))?;
    match (name.as_str(), parts.len()) {
        ("rgb" | "rgba", 3 | 4) => Ok(Color::srgba(
            number(parts[0], 255.0)? / 255.0,
            number(parts[1], 255.0)? / 255.0,
            number(parts[2], 255.0)? / 255.0,
            alpha,
        )),
        ("hsl" | "hsla", 3 | 4) => {
            let hsla = Hsla::new(
                number(parts[0], 360.0)?,
                number(parts[1], 1.0)?,
                number(parts[2], 1.0)?,
                alpha,
            );
            Ok(Color::Srgba(Srgba::from(hsla)))
        }
        _ => Err(wrong()),
    }
}

/// Everything the file says.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Ui {
    pub colours: Colours,
    pub words: Words,
    pub car: Car,
    pub melee: Melee,
    pub arena: Arena,
    /// The Black Market's (since 2026-12-13): its stall's window, the Lucky
    /// Box's words, and a block to each of its nine things.
    pub black: Black,
}

/// The Black Market (since 2026-12-13, `market`, `utility`, `black`; its
/// window's title is `MarketWords::black_market`): what is said across
/// the top of the screen as a Lucky Box opens, `{name}` what it gave, and
/// its colour; and each of its nine things, a block of its own, for each
/// thing's lane to add to.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Black {
    pub lucky_got: String,
    #[serde(deserialize_with = "colour")]
    pub lucky_colour: Color,
    // Ground Slam.
    pub slam: BlackSlam,
    // RC Bomb.
    pub rc: BlackRc,
    // Sleep Dart.
    pub dart: BlackDart,
    // EMP.
    pub emp: BlackEmp,
    // Graveyard.
    pub graveyard: BlackGraveyard,
    // Knight.
    pub knight: BlackKnight,
    // Giant Potion.
    pub giant: BlackGiant,
    // Lucky Box.
    pub lucky: BlackLucky,
    // Lifeline (the Life Grip until 2026-12-15).
    pub grip: BlackGrip,
}

/// Ground Slam's: its name, its card's line (`{seconds}` how long whoever
/// it lands on lies flat), its picture's colour, and the colours of the
/// arch and ring it is aimed with, fill and outline; and since the `slam`
/// lane's work (2026-12-13) what the chat calls it in a kill ("Ana was
/// killed by Bo with a Ground Slam", `words.chat.killed_with`'s
/// `{weapon}`). The ring that goes out where it comes down is in its
/// slammer's team's colour (`colours.arena.team`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackSlam {
    pub name: String,
    pub card: String,
    pub weapon: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_outline: Color,
}

/// The RC Bomb's: its name, its card's line (`{damage}` its blast's), and
/// its picture's colour; its kill's word in the chat (`weapon`), the
/// seconds its car has left over the bomb button (`seconds`, `{seconds}`),
/// its car's body in each team's colour, red, blue, green and yellow
/// (Hajun's four), the light on its aerial lit, and the ring round it
/// (`black::rc`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackRc {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    pub weapon: String,
    pub seconds: String,
    #[serde(deserialize_with = "colour")]
    pub body_red: Color,
    #[serde(deserialize_with = "colour")]
    pub body_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub body_green: Color,
    #[serde(deserialize_with = "colour")]
    pub body_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub light: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_outline: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_rim: Color,
}

impl BlackRc {
    /// The car's body in `team`'s colour.
    pub(crate) fn body(&self, team: usize) -> Color {
        [self.body_red, self.body_blue, self.body_green, self.body_yellow][team % 4]
    }
}

/// The Sleep Dart's: its name, its card's line (`{seconds}` how long
/// whoever it meets sleeps), its picture's colour, and the colours of the
/// band it is aimed with, fill and outline. The `dart` lane's to add to.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackDart {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_outline: Color,
    /// The dart in the air (`black::dart`): its shaft, its point, and the
    /// see-through streak behind it; its fins are its thrower's team's.
    #[serde(deserialize_with = "colour")]
    pub shaft: Color,
    #[serde(deserialize_with = "colour")]
    pub point: Color,
    #[serde(deserialize_with = "colour")]
    pub streak: Color,
    /// Over whoever sleeps: the letters that rise and fade one after
    /// another, each its own (Hajun: "a small "zZZ" animated white sleep
    /// text effect"); the seconds left (`{seconds}`, "as well as the
    /// timer"); the colour of both, and of the stroke round them.
    pub sleep_letters: String,
    pub sleep_seconds: String,
    #[serde(deserialize_with = "colour")]
    pub sleep_colour: Color,
    #[serde(deserialize_with = "colour")]
    pub sleep_stroke: Color,
}

/// The EMP's: its name, its card's line (`{seconds}` how long what it
/// reaches stays off), and its picture's colour; the ring round whoever
/// pressed one, its fill, outline and rim (`black::emp`); and the "X" over
/// whatever it has switched off, and its rim.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackEmp {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_outline: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub off: Color,
    #[serde(deserialize_with = "colour")]
    pub off_rim: Color,
}

/// The Graveyard's: its name, its card's line (`{count}` how many rise),
/// its picture's colour, and the colours of the arch and ring it is aimed
/// with, fill and outline. The `minions` lane's to add to.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackGraveyard {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_outline: Color,
    /// The ring that lies where it was let go, for everyone, until it has
    /// faded (`black::graveyard`): its fill and its rim, whole (the
    /// `minions` lane's).
    #[serde(deserialize_with = "colour")]
    pub ring_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub ring_outline: Color,
    /// What the chat says a kill by one of its zombies was with
    /// (`{weapon}` of `killed_with`).
    pub weapon: String,
}

/// The Knight's: its name, its card's line (`{seconds}` how long it
/// lives), and its picture's colour; what is over it (`{name}` its
/// owner's), and what the chat says a kill by it was with (the `minions`
/// lane's).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackKnight {
    pub name: String,
    pub card: String,
    /// Its card's line since later on 2026-12-15, a Knight guarding your
    /// anchor until it is killed (`knight::GUARDS`; mine, his to change).
    pub guards: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    pub named: String,
    pub weapon: String,
}

/// The Giant Potion's: its name, its card's line (`{seconds}` how long it
/// lasts), and its picture's colour, which is the ring's as it is drunk.
/// The `giant` lane's to add to.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackGiant {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
}

/// The Lucky Box's: its name, its card's line, and its picture's colour.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackLucky {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
}

/// The Lifeline's (the Life Grip's until 2026-12-15): its name, its card's
/// line, and its picture's colour.
/// The `grip` lane's to add to.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlackGrip {
    pub name: String,
    pub card: String,
    #[serde(deserialize_with = "colour")]
    pub picture: Color,
    /// The colour the middle of the ribbon of light from the one who pulls
    /// to the one pulled, and the rim of the bubble round them, are drawn
    /// toward from their team's (`black::grip`, since 2026-12-13): white.
    #[serde(deserialize_with = "colour")]
    pub core: Color,
}

/// How Bridge Wars is fought (`arena`, since the night of 2026-11-07): how
/// fast everyone runs there, in metres a second; the health everyone
/// starts with and what a punch takes off it; how long the dead stay dead,
/// in seconds; how long after the last hit health starts to come back,
/// in seconds, and how much a second; how far a bot sees whoever it goes
/// for, in metres, the least time between its punches, in seconds, and
/// under what share of its health it runs away instead; and how far
/// below the map a body has fallen before it is dead, in metres. The file
/// says what each is; [`Arena::check`] keeps out a number the game would
/// break on.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Arena {
    pub run_speed: f32,
    pub health: f32,
    pub damage: f32,
    pub respawn_secs: f32,
    pub regen_after: f32,
    pub regen_per_sec: f32,
    pub hunt_radius: f32,
    pub bot_punch_every: f32,
    pub flee_below: f32,
    pub fall_to_die: f32,
    /// What a team's respawn anchor starts with: ten punches' worth
    /// (since 2026-11-09; twenty on 2026-11-08).
    pub anchor_health: f32,
    /// How many metres of bridge everyone starts a game with (`bridge`,
    /// since 2026-11-09; Hajun: "players will buy the bridge by meter
    /// count ... for now make each person start with 100m"; 500 since
    /// 2026-11-10: "increase the default bridge meter to 500m instead of
    /// 100"; and none since 2026-11-11, when the shop began to sell it,
    /// 25 m for 4 silver (50 for its first evening), as a game of Bedwars
    /// begins with no blocks: my
    /// call, Hajun not having said).
    pub bridge_metres: f32,
    /// With how many metres of bridge left, and fewer, the number written
    /// in front of you as you build turns from `colours.arena.bridge_left`
    /// to `bridge_low`, and with how many, and fewer, it is `bridge_out`,
    /// shading from the one to the other between (`bridge::show_left`,
    /// since 2026-11-10; Hajun: "white font but orange -> red when its
    /// 10m->5m left").
    pub bridge_low_at: f32,
    pub bridge_red_at: f32,
    /// How far up the camera is fixed over you in a game, in metres, as
    /// `car.overhead` is over the car (since late on 2026-11-11; Hajun: "make the
    /// camera in that mode's default zoom to be zoom in a bit more so the
    /// borders of each players island just fits around perfectly on the
    /// camera on my mobile phone, and lock that zoom so u cannot zoom in
    /// or out"): nothing zooms it (`OrbitCamera::top_down`).
    pub camera_height: f32,
    /// How a sword is held and swung ([`SwordSwing`]).
    pub sword_swing: SwordSwing,
    /// How far a sword held on its edge (`SwordSwing::Chop`) is tilted at
    /// the ready, in degrees from straight up: forward, toward where you
    /// face, and over to the right (`crate::Guard`; since later on
    /// 2026-11-12, Hajun, of 61 and 36: "the sword holding is too tilted
    /// now (both forward tilt and side tilt). make it more straight").
    /// Straight up altogether, the camera over you sees it end on, a dot.
    pub sword_tilt_forward: f32,
    pub sword_tilt_side: f32,
}

/// How a sword is held and swung in Bridge Wars (`sword_offset` and
/// `chop_offset` in `lib.rs`, `gear`): the file's `arena.sword_swing`.
/// Both are kept, to go back and forth between by the one word (Hajun,
/// 2026-11-12: "instead of removing the code for the sword animation now
/// (cuz i might wanna change it back after trying this new way), make a
/// new sword animation").
#[derive(Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SwordSwing {
    /// The first way (2026-11-12): held flat, its flat side up, and swept
    /// level across in front from the right to the left.
    Sweep,
    /// Held on its edge, "narrow", and cut downward from over the right
    /// shoulder to low on the left ("this time instead of holding the
    /// sword flat, hold it narrow and slash downward(?)").
    Chop,
}

impl Arena {
    /// What is wrong with these numbers, if anything: one that is not a
    /// number or less than nothing, a speed, a health or a wait between
    /// punches of nothing, which the game divides by or would spin on, or
    /// a share over 1.
    fn check(&self) -> Result<(), String> {
        let all = [
            ("run_speed", self.run_speed),
            ("health", self.health),
            ("damage", self.damage),
            ("respawn_secs", self.respawn_secs),
            ("regen_after", self.regen_after),
            ("regen_per_sec", self.regen_per_sec),
            ("hunt_radius", self.hunt_radius),
            ("bot_punch_every", self.bot_punch_every),
            ("flee_below", self.flee_below),
            ("fall_to_die", self.fall_to_die),
            ("anchor_health", self.anchor_health),
            ("bridge_metres", self.bridge_metres),
            ("bridge_low_at", self.bridge_low_at),
            ("bridge_red_at", self.bridge_red_at),
            ("camera_height", self.camera_height),
            ("sword_tilt_forward", self.sword_tilt_forward),
            ("sword_tilt_side", self.sword_tilt_side),
        ];
        for (name, value) in all {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("arena.{name} is {value}: it has to be a number, 0 or more"));
            }
        }
        for (name, value) in [
            ("run_speed", self.run_speed),
            ("health", self.health),
            ("bot_punch_every", self.bot_punch_every),
            ("anchor_health", self.anchor_health),
            ("camera_height", self.camera_height),
        ] {
            if value <= 0.0 {
                return Err(format!("arena.{name} is {value}: it has to be more than 0"));
            }
        }
        if self.flee_below > 1.0 {
            return Err(format!("arena.flee_below is {}: it is a share, 0 to 1", self.flee_below));
        }
        for (name, value) in [("sword_tilt_forward", self.sword_tilt_forward), ("sword_tilt_side", self.sword_tilt_side)] {
            if value > 90.0 {
                return Err(format!("arena.{name} is {value}: it is degrees from straight up, 0 to 90"));
            }
        }
        if self.bridge_red_at > self.bridge_low_at {
            return Err(format!(
                "arena.bridge_red_at is {} and arena.bridge_low_at {}: the number turns red with fewer metres left than it turns orange with",
                self.bridge_red_at, self.bridge_low_at
            ));
        }
        Ok(())
    }
}

/// How the car you drive goes (`drive`): every number of it, in metres,
/// seconds and degrees, for tuning while playing. The file says what each
/// is; [`Car::check`] keeps out a number the car would break on.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Car {
    /// Speeds, in metres a second: with the stick pushed all the way, with
    /// the jump button held, and with the fist held.
    pub cruise: f32,
    pub boost: f32,
    pub reverse: f32,
    /// In metres a second a second: gaining speed cruising, gaining it
    /// boosting or reversing, and losing it.
    pub accel: f32,
    pub boost_accel: f32,
    pub brake: f32,
    /// The tightest circle, as the radius its back wheels go round, in
    /// metres, up to `easy_speed` metres a second; wider in proportion
    /// faster.
    pub tightest: f32,
    pub easy_speed: f32,
    /// How fast the front wheels turn, in degrees a second, and how far off
    /// the stick, in degrees, they are turned all the way.
    pub steer_rate: f32,
    pub full_lock_at: f32,
    /// The least speed, in metres a second, its steering turns it at with
    /// the stick pushed: stopped against a wall, it comes round.
    pub creep: f32,
    /// The camera straight down over the car, in metres: where it starts,
    /// and the nearest and the furthest it zooms. Only with the camera over
    /// the car (`drive::OVERHEAD`, as it was until 2026-11-29).
    pub overhead: f32,
    pub overhead_nearest: f32,
    pub overhead_furthest: f32,
    /// The camera behind the car (since 2026-11-29, `drive`): how far out
    /// it stands as you get in, in metres, and the nearest and the furthest
    /// it zooms; how far down it looks as you get in, in degrees from level;
    /// and how quickly it comes round behind the car as the car turns, as
    /// so much of the angle left a second, which is also how quickly a
    /// stick held to one side turns the car (the stick steers by where the
    /// camera would be, left alone: `drive::Drive::ahead`).
    pub behind: f32,
    pub behind_nearest: f32,
    pub behind_furthest: f32,
    pub behind_tilt: f32,
    pub follow: f32,
    /// How far round from the stick's up, in degrees, the stick is pulled
    /// back before it backs the car rather than driving it round (with the
    /// camera behind the car; 180 never).
    pub backs_from: f32,
    /// How its nose and its tail are felt for walls: each a circle of this
    /// radius, in metres, its middle this far back from the car's very end,
    /// between these heights over your feet; and how much of the move it
    /// asked for the car has to make, as a share, before it counts as
    /// stopped by what it met.
    pub end_radius: f32,
    pub end_back: f32,
    pub felt_low: f32,
    pub felt_high: f32,
    pub stopped_short: f32,
    /// The gun (the gift button held, in the car): how fast a bullet goes,
    /// in metres a second; how long between bullets while the button is
    /// held, in seconds; how far a bullet goes from where it was fired, in
    /// metres, before it is gone; and its radius, in metres.
    pub bullet_speed: f32,
    pub bullet_every: f32,
    pub bullet_range: f32,
    pub bullet_radius: f32,
    /// How fast a car of each rarity goes, and how quickly it gets there,
    /// as so many times the speeds and the gains above (since 2026-11-25;
    /// Hajun: "make rare cars be slow and slow accel, epic cars a bit
    /// faster, legendary a bit more faster, mythic more more faster, and
    /// yang even faster. the current car speed is like epic~legendary
    /// level"): `cruise`, `boost` and `reverse` by `speed`, `accel` and
    /// `boost_accel` by `pickup` ([`Car::of`]).
    pub speed: ByRarity,
    pub pickup: ByRarity,
}

/// A number for each rarity of thing (`roundtown_net::bag::Rarity`).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ByRarity {
    pub common: f32,
    pub uncommon: f32,
    pub rare: f32,
    pub epic: f32,
    pub legendary: f32,
    pub mythic: f32,
    pub transcendent: f32,
}

impl ByRarity {
    pub(crate) fn of(&self, rarity: roundtown_net::bag::Rarity) -> f32 {
        use roundtown_net::bag::Rarity;
        match rarity {
            Rarity::Common => self.common,
            Rarity::Uncommon => self.uncommon,
            Rarity::Rare => self.rare,
            Rarity::Epic => self.epic,
            Rarity::Legendary => self.legendary,
            Rarity::Mythic => self.mythic,
            Rarity::Transcendent => self.transcendent,
        }
    }

    fn all(&self) -> [(&'static str, f32); 7] {
        [
            ("common", self.common),
            ("uncommon", self.uncommon),
            ("rare", self.rare),
            ("epic", self.epic),
            ("legendary", self.legendary),
            ("mythic", self.mythic),
            ("transcendent", self.transcendent),
        ]
    }

    /// The most of them.
    pub(crate) fn most(&self) -> f32 {
        self.all().into_iter().map(|(_, value)| value).fold(0.0, f32::max)
    }
}

impl Car {
    /// These numbers for a car of `rarity`: its speeds by
    /// [`Car::speed`], how fast it gains them by [`Car::pickup`], and the
    /// rest as they are.
    pub(crate) fn of(&self, rarity: roundtown_net::bag::Rarity) -> Car {
        let (speed, pickup) = (self.speed.of(rarity), self.pickup.of(rarity));
        Car {
            cruise: self.cruise * speed,
            boost: self.boost * speed,
            reverse: self.reverse * speed,
            accel: self.accel * pickup,
            boost_accel: self.boost_accel * pickup,
            ..*self
        }
    }

    /// What is wrong with these numbers, if anything: one that is not a
    /// number, or less than nothing (a rate under 0 would panic a clamp),
    /// one the car divides by at 0, or a range inside out.
    fn check(&self) -> Result<(), String> {
        let all = [
            ("cruise", self.cruise),
            ("boost", self.boost),
            ("reverse", self.reverse),
            ("accel", self.accel),
            ("boost_accel", self.boost_accel),
            ("brake", self.brake),
            ("tightest", self.tightest),
            ("easy_speed", self.easy_speed),
            ("steer_rate", self.steer_rate),
            ("full_lock_at", self.full_lock_at),
            ("creep", self.creep),
            ("overhead", self.overhead),
            ("overhead_nearest", self.overhead_nearest),
            ("overhead_furthest", self.overhead_furthest),
            ("behind", self.behind),
            ("behind_nearest", self.behind_nearest),
            ("behind_furthest", self.behind_furthest),
            ("behind_tilt", self.behind_tilt),
            ("follow", self.follow),
            ("backs_from", self.backs_from),
            ("end_radius", self.end_radius),
            ("end_back", self.end_back),
            ("felt_low", self.felt_low),
            ("felt_high", self.felt_high),
            ("stopped_short", self.stopped_short),
            ("bullet_speed", self.bullet_speed),
            ("bullet_every", self.bullet_every),
            ("bullet_range", self.bullet_range),
            ("bullet_radius", self.bullet_radius),
        ];
        for (name, value) in all {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("car.{name} is {value}: it has to be a number, 0 or more"));
            }
        }
        for (name, value) in [
            ("tightest", self.tightest),
            ("easy_speed", self.easy_speed),
            ("full_lock_at", self.full_lock_at),
            ("overhead_nearest", self.overhead_nearest),
            ("behind_nearest", self.behind_nearest),
            ("bullet_every", self.bullet_every),
            ("bullet_radius", self.bullet_radius),
        ] {
            if value <= 0.0 {
                return Err(format!("car.{name} is {value}: it has to be more than 0"));
            }
        }
        for (list, by) in [("speed", &self.speed), ("pickup", &self.pickup)] {
            for (name, value) in by.all() {
                if !value.is_finite() || value <= 0.0 {
                    return Err(format!("car.{list}.{name} is {value}: it has to be a number more than 0"));
                }
            }
        }
        if !(self.overhead_nearest <= self.overhead && self.overhead <= self.overhead_furthest) {
            return Err(format!(
                "car.overhead is {}: it has to be between overhead_nearest ({}) and overhead_furthest ({})",
                self.overhead, self.overhead_nearest, self.overhead_furthest
            ));
        }
        if !(self.behind_nearest <= self.behind && self.behind <= self.behind_furthest) {
            return Err(format!(
                "car.behind is {}: it has to be between behind_nearest ({}) and behind_furthest ({})",
                self.behind, self.behind_nearest, self.behind_furthest
            ));
        }
        if self.behind_tilt > 90.0 {
            return Err(format!(
                "car.behind_tilt is {}: it is degrees down from level, 0 to 90",
                self.behind_tilt
            ));
        }
        if !(90.0..=180.0).contains(&self.backs_from) {
            return Err(format!(
                "car.backs_from is {}: it is degrees round from the stick's up, 90 (straight out to the side) to 180 (straight back, which is never)",
                self.backs_from
            ));
        }
        if self.felt_low >= self.felt_high {
            return Err(format!(
                "car.felt_low ({}) has to be under car.felt_high ({})",
                self.felt_low, self.felt_high
            ));
        }
        if self.stopped_short > 1.0 {
            return Err(format!("car.stopped_short is {}: it is a share, 0 to 1", self.stopped_short));
        }
        Ok(())
    }
}

/// How a punch lands and knocks back whoever it hits (`start_punch`,
/// `Shove::knock`): Minecraft 1.8.9's sword, as Hajun asked (2026-11-07:
/// "pressing melee (the punch) actually deals 'knockback' (minecraft 1.8.9
/// bedwars style melee knockback) ... make the melee time/cooldown numbers
/// similar to minecraft 1.8.9 sword melee"), in metres, seconds and
/// degrees, Minecraft's blocks a tick made metres a second (times 20). The
/// file says what each is; [`Melee::check`] keeps out a number the punch
/// would break on.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Melee {
    /// The swing: the arm out, and back, in seconds.
    pub swing_out: f32,
    pub swing_back: f32,
    /// The range a punch lands in, the band drawn round you (`range`):
    /// how far it reaches and how near it begins, in metres in front of
    /// your middle, how wide it is where it begins, in metres, and how far
    /// it opens out from there, in degrees, the whole cone.
    pub reach: f32,
    pub near: f32,
    pub width: f32,
    pub cone: f32,
    /// How long after a punch lands on a body no other moves it, in
    /// seconds.
    pub hurt_time: f32,
    /// How fast a body is knocked, in metres a second: away from the
    /// puncher, and that much more if the puncher was on the move; and up.
    pub knock_back: f32,
    pub sprint_bonus: f32,
    pub knock_up: f32,
    /// What is left of the knock each twentieth of a second, from 0 to 1,
    /// in the air and on the ground.
    pub air_drag: f32,
    pub ground_drag: f32,
}

impl Melee {
    /// How long a punch takes, out and back, in seconds.
    pub(crate) fn swing(&self) -> f32 {
        self.swing_out + self.swing_back
    }

    /// What is wrong with these numbers, if anything: one that is not a
    /// number or less than nothing, a swing of no time (which the arm's
    /// reach divides by), a cone of nothing or wider than all round, or
    /// not under 180 with a width (whose sides would never meet), a near
    /// edge past the reach, or a drag that would make a knock grow.
    fn check(&self) -> Result<(), String> {
        let all = [
            ("swing_out", self.swing_out),
            ("swing_back", self.swing_back),
            ("reach", self.reach),
            ("near", self.near),
            ("width", self.width),
            ("cone", self.cone),
            ("hurt_time", self.hurt_time),
            ("knock_back", self.knock_back),
            ("sprint_bonus", self.sprint_bonus),
            ("knock_up", self.knock_up),
            ("air_drag", self.air_drag),
            ("ground_drag", self.ground_drag),
        ];
        for (name, value) in all {
            if !value.is_finite() || value < 0.0 {
                return Err(format!("melee.{name} is {value}: it has to be a number, 0 or more"));
            }
        }
        for (name, value) in [("swing_out", self.swing_out), ("swing_back", self.swing_back), ("cone", self.cone)] {
            if value <= 0.0 {
                return Err(format!("melee.{name} is {value}: it has to be more than 0"));
            }
        }
        if self.cone > 360.0 {
            return Err(format!("melee.cone is {}: it is in degrees, all round at most", self.cone));
        }
        if self.width > 0.0 && self.cone >= 180.0 {
            return Err(format!(
                "melee.cone is {}: with a width the sides have to open out from a point, under 180",
                self.cone
            ));
        }
        if self.near >= self.reach {
            return Err(format!("melee.near ({}) has to be under melee.reach ({})", self.near, self.reach));
        }
        for (name, value) in [("air_drag", self.air_drag), ("ground_drag", self.ground_drag)] {
            if value > 1.0 {
                return Err(format!("melee.{name} is {value}: it is a share, 0 to 1"));
            }
        }
        Ok(())
    }
}

/// The colours: what every screen shares, then each screen's own.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Colours {
    #[serde(deserialize_with = "colour")]
    pub text: Color,
    #[serde(deserialize_with = "colour")]
    pub text_soft: Color,
    #[serde(deserialize_with = "colour")]
    pub text_shadow: Color,
    #[serde(deserialize_with = "colour")]
    pub gold: Color,
    #[serde(deserialize_with = "colour")]
    pub gold_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub on_gold: Color,
    #[serde(deserialize_with = "colour")]
    pub warn: Color,
    #[serde(deserialize_with = "colour")]
    pub dim: Color,
    #[serde(deserialize_with = "colour")]
    pub panel: Color,
    #[serde(deserialize_with = "colour")]
    pub panel_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub quiet: Color,
    #[serde(deserialize_with = "colour")]
    pub quiet_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub off: Color,
    #[serde(deserialize_with = "colour")]
    pub off_text: Color,
    #[serde(deserialize_with = "colour")]
    pub close: Color,
    #[serde(deserialize_with = "colour")]
    pub close_rim: Color,
    pub hud: HudColours,
    pub intro: IntroColours,
    pub signup: SignupColours,
    pub house_builder: HouseBuilderColours,
    pub shop: ShopColours,
    pub talk: TalkColours,
    pub edit_menu: EditMenuColours,
    pub melee: MeleeColours,
    pub arena: ArenaColours,
    pub window: WindowColours,
    pub chat: ChatColours,
    pub blend_in: BlendInColours,
    pub knock_off: KnockOffColours,
    pub bridge_race: BridgeRaceColours,
    pub last_stand: LastStandColours,
    pub land: LandColours,
    pub bag: BagColours,
    pub storage: StorageColours,
    pub house: HouseColours,
    pub search: SearchColours,
    pub vote: VoteColours,
    pub coins: CoinColours,
    pub profile: ProfileColours,
    pub rank: RankColours,
}

/// Your profile (`profile`, since 2026-11-30, Hajun's
/// `profiletabdesign1.png` to `3`): the plate of the title everyone has to
/// begin with, Newcomer, and the word on a title's plate; the pencil
/// beside it; and the round buttons of the box that chooses one, and the
/// dot in the one you wear. The window's own are the windows' (`window`).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProfileColours {
    #[serde(deserialize_with = "colour")]
    pub newcomer: Color,
    #[serde(deserialize_with = "colour")]
    pub title_words: Color,
    #[serde(deserialize_with = "colour")]
    pub pencil: Color,
    #[serde(deserialize_with = "colour")]
    pub radio: Color,
    #[serde(deserialize_with = "colour")]
    pub radio_dot: Color,
}

/// Ranks' colours (`rank`, `games`, `leaderboard`, since 2026-11-30): the
/// selector's cards as Hajun drew them, black and lit, their words and the
/// fainter second line of the band; each game's band from its left end to
/// its right, another game's, and one blocked out; the season's line; the
/// Leaderboard button, at rest and lit; the board's window, your own row
/// on it, and the stroke round each row's place on its badge (since later
/// on 2026-11-30: black, as round the number of Hajun's `top100.png`); a
/// change for the better and the worse; the plate that says it after a game; and
/// each tier's title plate, on the profile and under a name in the town (since
/// 2026-12-03 the main colour of the tier's badge, Hajun's), and a Top 100's.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct RankColours {
    #[serde(deserialize_with = "colour")]
    pub card: Color,
    #[serde(deserialize_with = "colour")]
    pub card_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub words: Color,
    #[serde(deserialize_with = "colour")]
    pub soft: Color,
    #[serde(deserialize_with = "colour")]
    pub season: Color,
    #[serde(deserialize_with = "colour")]
    pub button: Color,
    #[serde(deserialize_with = "colour")]
    pub button_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub board: Color,
    #[serde(deserialize_with = "colour")]
    pub bridge_wars_from: Color,
    #[serde(deserialize_with = "colour")]
    pub bridge_wars_to: Color,
    #[serde(deserialize_with = "colour")]
    pub knock_off_from: Color,
    #[serde(deserialize_with = "colour")]
    pub knock_off_to: Color,
    #[serde(deserialize_with = "colour")]
    pub home_builders_from: Color,
    #[serde(deserialize_with = "colour")]
    pub home_builders_to: Color,
    #[serde(deserialize_with = "colour")]
    pub blend_in_from: Color,
    #[serde(deserialize_with = "colour")]
    pub blend_in_to: Color,
    #[serde(deserialize_with = "colour")]
    pub other_from: Color,
    #[serde(deserialize_with = "colour")]
    pub other_to: Color,
    #[serde(deserialize_with = "colour")]
    pub off_from: Color,
    #[serde(deserialize_with = "colour")]
    pub off_to: Color,
    #[serde(deserialize_with = "colour")]
    pub mine: Color,
    #[serde(deserialize_with = "colour")]
    pub stroke: Color,
    #[serde(deserialize_with = "colour")]
    pub up: Color,
    #[serde(deserialize_with = "colour")]
    pub down: Color,
    #[serde(deserialize_with = "colour")]
    pub plate: Color,
    #[serde(deserialize_with = "colour")]
    pub bronze: Color,
    #[serde(deserialize_with = "colour")]
    pub silver: Color,
    #[serde(deserialize_with = "colour")]
    pub gold: Color,
    #[serde(deserialize_with = "colour")]
    pub platinum: Color,
    #[serde(deserialize_with = "colour")]
    pub diamond: Color,
    #[serde(deserialize_with = "colour")]
    pub master: Color,
    #[serde(deserialize_with = "colour")]
    pub grandmaster: Color,
    #[serde(deserialize_with = "colour")]
    pub top: Color,
}

/// The bar top centre while you search for a game, standing in the town
/// (`search`, since 2026-11-30, Hajun's `matchmakingdesign.png`): its
/// plate, see-through dark; the words on it and the fainter time under
/// them; the line after the game's name; and Cancel, at rest and lit, and
/// its word.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchColours {
    #[serde(deserialize_with = "colour")]
    pub plate: Color,
    #[serde(deserialize_with = "colour")]
    pub words: Color,
    #[serde(deserialize_with = "colour")]
    pub soft: Color,
    #[serde(deserialize_with = "colour")]
    pub line: Color,
    #[serde(deserialize_with = "colour")]
    pub cancel: Color,
    #[serde(deserialize_with = "colour")]
    pub cancel_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub cancel_words: Color,
}

/// The map vote before a game of Bridge Wars (`vote`, since 2026-12-18,
/// Hajun's `votemapselectiondesign.png` to `3`): the screen behind it, the
/// title and the seconds left; a card's edge, and your vote's and the
/// winner's; a map's name and Random Map's words; how many votes and
/// "Winner"; a vote's bar and the stroke round the one the tick is on,
/// and the stroke where a dark one would not be seen (Random Map's fill,
/// a picture dark under its votes); Random Map's fill and its "?"; and the
/// black on a picture at its top and at its bottom.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct VoteColours {
    #[serde(deserialize_with = "colour")]
    pub background: Color,
    #[serde(deserialize_with = "colour")]
    pub title: Color,
    #[serde(deserialize_with = "colour")]
    pub countdown: Color,
    #[serde(deserialize_with = "colour")]
    pub edge: Color,
    #[serde(deserialize_with = "colour")]
    pub chosen: Color,
    #[serde(deserialize_with = "colour")]
    pub name: Color,
    #[serde(deserialize_with = "colour")]
    pub votes: Color,
    #[serde(deserialize_with = "colour")]
    pub bar: Color,
    #[serde(deserialize_with = "colour")]
    pub tick: Color,
    #[serde(deserialize_with = "colour")]
    pub tick_on_dark: Color,
    #[serde(deserialize_with = "colour")]
    pub random: Color,
    #[serde(deserialize_with = "colour")]
    pub icon: Color,
    #[serde(deserialize_with = "colour")]
    pub shade_top: Color,
    #[serde(deserialize_with = "colour")]
    pub shade_bottom: Color,
}

/// The coins that fly into your balance (`coins`, since 2026-11-30): what
/// is added, written over where they burst out ("+400"), and the stroke
/// round it (Hajun's: "white text ... with black stroke").
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct CoinColours {
    #[serde(deserialize_with = "colour")]
    pub words: Color,
    #[serde(deserialize_with = "colour")]
    pub stroke: Color,
}

/// The bag's colours (`bag`, since 2026-11-21): the colour each rarity's
/// name is written in on the panel, the rarest first (Hajun's, with their
/// prices: "u can see the names are colored, they indicate the rarity");
/// how many of a thing there are, after its name ("x1"); what it costs,
/// under its name in the shop, with the coins for it and without them; and
/// the shop's two buttons, Buy and Sell,
/// each lit under the pointer, and the words on them, as their picture of
/// it has them (`bagandinventorypanel2.png`: a brighter red than a window's
/// no, and a little see-through, the thing's picture behind them), with
/// one that cannot be pressed and the words on that.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BagColours {
    /// Over Mythic (since 2026-11-25): the ten-floor houses and the Yang.
    #[serde(deserialize_with = "colour")]
    pub transcendent: Color,
    #[serde(deserialize_with = "colour")]
    pub mythic: Color,
    #[serde(deserialize_with = "colour")]
    pub legendary: Color,
    #[serde(deserialize_with = "colour")]
    pub epic: Color,
    #[serde(deserialize_with = "colour")]
    pub rare: Color,
    #[serde(deserialize_with = "colour")]
    pub uncommon: Color,
    #[serde(deserialize_with = "colour")]
    pub common: Color,
    #[serde(deserialize_with = "colour")]
    pub count: Color,
    #[serde(deserialize_with = "colour")]
    pub price: Color,
    #[serde(deserialize_with = "colour")]
    pub price_cannot_afford: Color,
    #[serde(deserialize_with = "colour")]
    pub buy: Color,
    #[serde(deserialize_with = "colour")]
    pub buy_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub sell: Color,
    #[serde(deserialize_with = "colour")]
    pub sell_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub on_deal: Color,
    #[serde(deserialize_with = "colour")]
    pub deal_off: Color,
    #[serde(deserialize_with = "colour")]
    pub on_deal_off: Color,
    /// The line lit on the ground along the four edges of your plot while
    /// edit mode is on (`customize`, since 2026-11-23), as see-through as
    /// its alpha says.
    #[serde(deserialize_with = "colour")]
    pub editing_edge: Color,
    /// The line round the card of the house that stands on your plot, in
    /// its settings (`build::house`, since 2026-12-06).
    #[serde(deserialize_with = "colour")]
    pub house_chosen: Color,
}

impl BagColours {
    /// The colour a thing of `rarity` has its name written in.
    pub(crate) fn rarity(&self, rarity: roundtown_net::bag::Rarity) -> Color {
        use roundtown_net::bag::Rarity;
        match rarity {
            Rarity::Transcendent => self.transcendent,
            Rarity::Mythic => self.mythic,
            Rarity::Legendary => self.legendary,
            Rarity::Epic => self.epic,
            Rarity::Rare => self.rare,
            Rarity::Uncommon => self.uncommon,
            Rarity::Common => self.common,
        }
    }
}

/// The colours of what keeps things (`storage`, since 2026-11-27): each
/// square slot of its window, lit under the pointer; the plus in an empty
/// one; the number in a full one's corner and the stroke round it; and the
/// bar that says how many are to go in, along its length and as far as the
/// number.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct StorageColours {
    #[serde(deserialize_with = "colour")]
    pub slot: Color,
    #[serde(deserialize_with = "colour")]
    pub slot_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub plus: Color,
    #[serde(deserialize_with = "colour")]
    pub count: Color,
    #[serde(deserialize_with = "colour")]
    pub count_stroke: Color,
    #[serde(deserialize_with = "colour")]
    pub bar: Color,
    #[serde(deserialize_with = "colour")]
    pub bar_fill: Color,
}

/// The land's colours (`land`, since 2026-11-20): the words on the sign of
/// a plot, which say whose it is.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct LandColours {
    #[serde(deserialize_with = "colour")]
    pub sign: Color,
}

/// Blend In's own colours (`blend_in`, since 2026-11-18), each game's in a
/// block of its own so that the four games' own work never meets in this
/// file: the colour that is the game's, on what is drawn over the world
/// for it (the plate's grey under it, by day and by night), and the hider's
/// name among the points; the dashed line on the ground at the ring past
/// which nobody walks, and the light rising off it as you come near it;
/// the glow on the ground round each seeker; the column of light over the
/// hider once a round is over; what blacks a seeker's screen out while the
/// hider hides; and the tick by each who has chosen.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlendInColours {
    #[serde(deserialize_with = "colour")]
    pub accent: Color,
    #[serde(deserialize_with = "colour")]
    pub ring: Color,
    #[serde(deserialize_with = "colour")]
    pub wall: Color,
    #[serde(deserialize_with = "colour")]
    pub glow: Color,
    #[serde(deserialize_with = "colour")]
    pub column: Color,
    #[serde(deserialize_with = "colour")]
    pub blind: Color,
    #[serde(deserialize_with = "colour")]
    pub tick: Color,
}

/// Knock Off's own colours (`knock_off`), as Blend In's are: its accent;
/// each seat's colour, on its arrow, the ring at its feet and its name; the
/// dark rim round what lies on the ice; the power bar's steps filled and
/// not; Ready pressed, and the tick over whoever is ready; the cracks where
/// the ice will break, the band of it that will (see-through), and the
/// moon on the rest by night; the puff of ice where two meet, and the
/// splash; and the slabs the edge breaks into, until the island's own ice
/// is there.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct KnockOffColours {
    #[serde(deserialize_with = "colour")]
    pub accent: Color,
    #[serde(deserialize_with = "colour")]
    pub seat_red: Color,
    #[serde(deserialize_with = "colour")]
    pub seat_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub seat_green: Color,
    #[serde(deserialize_with = "colour")]
    pub seat_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub rim: Color,
    #[serde(deserialize_with = "colour")]
    pub power: Color,
    #[serde(deserialize_with = "colour")]
    pub power_off: Color,
    #[serde(deserialize_with = "colour")]
    pub ready: Color,
    #[serde(deserialize_with = "colour")]
    pub cracks: Color,
    #[serde(deserialize_with = "colour")]
    pub thin_ice: Color,
    #[serde(deserialize_with = "colour")]
    pub sheen: Color,
    #[serde(deserialize_with = "colour")]
    pub dust: Color,
    #[serde(deserialize_with = "colour")]
    pub splash: Color,
    #[serde(deserialize_with = "colour")]
    pub slab: Color,
}

/// Bridge Race's own colours (`bridge_race`), as Blend In's are: its
/// accent, the golden island's gold, in which the arrow at the edge of the
/// screen points the way to it and says how far; the dark under each
/// team's bar on the plate top centre, which fills in the team's colour
/// (`colours.arena.team_red` and `team_blue`) as its bridge gets across;
/// "+3m" rising off you as a grant of bridge comes; and how solid the
/// teams' colours are drawn in the bars, in the ring round the golden
/// island and in "Hold! 2" (since 2026-11-18, the same day: until then
/// written into the code, out of Hajun's hands), from 0, none of it, to 1,
/// all of it ([`BridgeRaceColours::solid`]). And, since a play-test later
/// that day: the dark band under the ring's arcs while a team holds the
/// golden island, which edges them off the island's lilac; the ring round
/// the plank button that fills toward the next grant of bridge, and the
/// faint one it fills over; and on the minimap top right the rim round
/// your own dot (everyone's in their team's colour).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BridgeRaceColours {
    #[serde(deserialize_with = "colour")]
    pub accent: Color,
    #[serde(deserialize_with = "colour")]
    pub bar_back: Color,
    #[serde(deserialize_with = "colour")]
    pub granted: Color,
    pub bar_strength: f32,
    pub ring_strength: f32,
    pub hold_strength: f32,
    #[serde(deserialize_with = "colour")]
    pub ring_edge: Color,
    #[serde(deserialize_with = "colour")]
    pub next_grant: Color,
    #[serde(deserialize_with = "colour")]
    pub next_grant_track: Color,
    #[serde(deserialize_with = "colour")]
    pub map_you: Color,
}

impl BridgeRaceColours {
    /// `colour` drawn as solid as `strength` says, whatever its own alpha:
    /// a strength out of 0 to 1 held to it.
    pub(crate) fn solid(colour: Color, strength: f32) -> Color {
        colour.with_alpha(if strength.is_finite() { strength.clamp(0.0, 1.0) } else { 1.0 })
    }
}

/// Last Stand's own colours (`last_stand`), as Blend In's are; and what its
/// game draws over the world and in it: each kind of zombie's skin and
/// hair, the zombies' look being Bridge Wars' (a walker is painted as its
/// zombies are) in a tint of each kind's own, which by night is also what
/// each glows; the anchor's bar over the crystal and under the plate, the
/// white the crystal flashes as it is hit, and the red its bar on the
/// plate and its arrow round you flash as it is hit (since 2026-11-18);
/// the anchor's beam; and a spitter's ball and its splash.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct LastStandColours {
    #[serde(deserialize_with = "colour")]
    pub accent: Color,
    #[serde(deserialize_with = "colour")]
    pub walker_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub walker_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub runner_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub runner_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub brute_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub brute_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub spitter_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub spitter_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub leaper_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub leaper_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub giant_skin: Color,
    #[serde(deserialize_with = "colour")]
    pub giant_hair: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_flash: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_hit: Color,
    #[serde(deserialize_with = "colour")]
    pub beam: Color,
    #[serde(deserialize_with = "colour")]
    pub spit: Color,
    #[serde(deserialize_with = "colour")]
    pub splat: Color,
    #[serde(deserialize_with = "colour")]
    pub hit: Color,
}

impl LastStandColours {
    /// A zombie of `kind`'s skin and hair.
    pub(crate) fn paint(&self, kind: roundtown_net::last_stand::Kind) -> (Color, Color) {
        use roundtown_net::last_stand::Kind;
        match kind {
            Kind::Walker => (self.walker_skin, self.walker_hair),
            Kind::Runner => (self.runner_skin, self.runner_hair),
            Kind::Brute => (self.brute_skin, self.brute_hair),
            Kind::Spitter => (self.spitter_skin, self.spitter_hair),
            Kind::Leaper => (self.leaper_skin, self.leaper_hair),
            Kind::Giant => (self.giant_skin, self.giant_hair),
        }
    }
}

/// The chat on the left of the screen (`chat`, since 2026-11-14): what
/// shows behind the lines said while a line is typed; the thin stroke
/// round each line's words, which is all that sets them off from the
/// world the rest of the time; how much of itself a line in sight is drawn
/// with while nothing is typed, by where it stands, the lowest line first,
/// from 1, all of it, to 0, none (every one 1 since 2026-11-15: no line is
/// faded, and other numbers bring the fading back, `chat::strength_at`); a
/// line someone said, and the name before
/// it where they are on no team (in Bridge Wars a name is its team's
/// colour, `arena.team_*`); a line about what has happened in a game; the
/// box a line is typed into, at rest and while it is typed into, the words
/// typed, and the words that stand in it until something is; the
/// arrow that sends a line, with something to send and with nothing; and
/// one of the things the big speech bubble offers to say (`quick`), and
/// its words.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChatColours {
    #[serde(deserialize_with = "colour")]
    pub back: Color,
    #[serde(deserialize_with = "colour")]
    pub stroke: Color,
    pub strengths: [f32; 3],
    #[serde(deserialize_with = "colour")]
    pub text: Color,
    #[serde(deserialize_with = "colour")]
    pub name: Color,
    #[serde(deserialize_with = "colour")]
    pub event: Color,
    #[serde(deserialize_with = "colour")]
    pub field: Color,
    #[serde(deserialize_with = "colour")]
    pub field_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub typed: Color,
    #[serde(deserialize_with = "colour")]
    pub hint: Color,
    #[serde(deserialize_with = "colour")]
    pub send: Color,
    #[serde(deserialize_with = "colour")]
    pub send_off: Color,
    #[serde(deserialize_with = "colour")]
    pub quick: Color,
    #[serde(deserialize_with = "colour")]
    pub quick_text: Color,
    /// The bubble over the head of whoever said one of the things to say at
    /// a press, and its words (`speech`, since 2026-11-27).
    #[serde(deserialize_with = "colour")]
    pub bubble: Color,
    #[serde(deserialize_with = "colour")]
    pub bubble_text: Color,
}

/// Houses' colours (`rating`, the House tab of the friends' panel; since
/// 2026-11-27): a star given and one not, the stars along the bottom of
/// the screen and the plate behind them, and the words to choose from in a
/// rating, at rest, lit under the pointer and chosen, and the words on
/// them, chosen and not.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HouseColours {
    #[serde(deserialize_with = "colour")]
    pub star: Color,
    #[serde(deserialize_with = "colour")]
    pub star_off: Color,
    #[serde(deserialize_with = "colour")]
    pub plate: Color,
    /// The pencil beside your stars on a house you have rated (since
    /// 2026-11-30).
    #[serde(deserialize_with = "colour")]
    pub pencil: Color,
    #[serde(deserialize_with = "colour")]
    pub word: Color,
    #[serde(deserialize_with = "colour")]
    pub word_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub word_on: Color,
    #[serde(deserialize_with = "colour")]
    pub word_text: Color,
    #[serde(deserialize_with = "colour")]
    pub word_on_text: Color,
}

/// The windows (`window`): the friends' panel (`friends`, since
/// 2026-11-13), in the colours of Hajun's sketches of it
/// (`friendtabdesign1.png` to `4`), and, since 2026-11-14, when Hajun
/// asked for its style everywhere ("I want to use this same design style
/// throughout the project"), the settings' window, the game selector and
/// Bridge Wars' two shops, all drawn by `crate::window` (the block was
/// `friends` until then, and the settings and the shops had a grey of
/// their own). The window, a
/// box that comes up over it (Add Friend, a question, a message being
/// written) and the dark over the window behind such a box; the line under
/// the tab that is shown, and the picture of one that is not; a heading; a
/// friend's name, here and not, and the line under it that says where they
/// are, which are every window's words, plain, faint and small; a card
/// that is pressed to choose what is on it, lit under the pointer, and one
/// that cannot be chosen;
/// the disc behind someone's picture, the picture, and the dot on its
/// corner, here and not; a round button on a row, lit under the pointer,
/// the picture on it, and the picture on one that cannot be pressed; the
/// box something is typed into; yes and no, each lit under the pointer,
/// and the words on them; the count of what waits in your inbox, on the
/// speech bubble's corner and the envelope's, and the number in it; the
/// gear's menu, an entry lit under the pointer, and its outline; the line
/// that says what the server made of something; and the words that are
/// pressed ("Add friend"), and those that only say ("Requested"). And,
/// since 2026-11-18, your own row among the results of a game of one of
/// the four (`table`), behind it, picked out from the rest (mine).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct WindowColours {
    #[serde(deserialize_with = "colour")]
    pub card: Color,
    #[serde(deserialize_with = "colour")]
    pub card_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub card_off: Color,
    #[serde(deserialize_with = "colour")]
    pub panel: Color,
    #[serde(deserialize_with = "colour")]
    pub popup: Color,
    #[serde(deserialize_with = "colour")]
    pub scrim: Color,
    #[serde(deserialize_with = "colour")]
    pub line: Color,
    #[serde(deserialize_with = "colour")]
    pub tab_off: Color,
    #[serde(deserialize_with = "colour")]
    pub title: Color,
    #[serde(deserialize_with = "colour")]
    pub name: Color,
    #[serde(deserialize_with = "colour")]
    pub name_off: Color,
    #[serde(deserialize_with = "colour")]
    pub status: Color,
    #[serde(deserialize_with = "colour")]
    pub avatar: Color,
    #[serde(deserialize_with = "colour")]
    pub avatar_mark: Color,
    #[serde(deserialize_with = "colour")]
    pub online: Color,
    #[serde(deserialize_with = "colour")]
    pub offline: Color,
    #[serde(deserialize_with = "colour")]
    pub button: Color,
    #[serde(deserialize_with = "colour")]
    pub button_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub button_mark: Color,
    #[serde(deserialize_with = "colour")]
    pub button_off: Color,
    #[serde(deserialize_with = "colour")]
    pub field: Color,
    #[serde(deserialize_with = "colour")]
    pub hint: Color,
    #[serde(deserialize_with = "colour")]
    pub yes: Color,
    #[serde(deserialize_with = "colour")]
    pub yes_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub no: Color,
    #[serde(deserialize_with = "colour")]
    pub no_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub on_choice: Color,
    #[serde(deserialize_with = "colour")]
    pub badge: Color,
    #[serde(deserialize_with = "colour")]
    pub badge_text: Color,
    #[serde(deserialize_with = "colour")]
    pub menu: Color,
    #[serde(deserialize_with = "colour")]
    pub menu_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub menu_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub notice: Color,
    #[serde(deserialize_with = "colour")]
    pub link: Color,
    #[serde(deserialize_with = "colour")]
    pub link_off: Color,
    #[serde(deserialize_with = "colour")]
    pub row_mine: Color,
    #[serde(deserialize_with = "colour")]
    pub bar: Color,
    #[serde(deserialize_with = "colour")]
    pub bar_fill: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HudColours {
    #[serde(deserialize_with = "colour")]
    pub button: Color,
    #[serde(deserialize_with = "colour")]
    pub button_held: Color,
    #[serde(deserialize_with = "colour")]
    pub button_mark: Color,
    #[serde(deserialize_with = "colour")]
    pub name_plate: Color,
    #[serde(deserialize_with = "colour")]
    pub icon: Color,
}

/// The opening, as the app starts (`intro`): the cover the town loads
/// under; what says so on it while it does (since 2026-11-16, Hajun's
/// `loadingscreendesign.png`): the word, the bar along the bottom, how
/// much of the bar is filled, and the share written on it; the town's
/// name over the town as the cover opens; and the ring of dust that goes
/// out from your feet as you land.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct IntroColours {
    #[serde(deserialize_with = "colour")]
    pub cover: Color,
    #[serde(deserialize_with = "colour")]
    pub loading: Color,
    #[serde(deserialize_with = "colour")]
    pub bar: Color,
    #[serde(deserialize_with = "colour")]
    pub bar_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub bar_text: Color,
    #[serde(deserialize_with = "colour")]
    pub title: Color,
    #[serde(deserialize_with = "colour")]
    pub dust: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SignupColours {
    #[serde(deserialize_with = "colour")]
    pub page: Color,
    #[serde(deserialize_with = "colour")]
    pub field: Color,
    #[serde(deserialize_with = "colour")]
    pub field_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub chosen: Color,
    #[serde(deserialize_with = "colour")]
    pub paper: Color,
    #[serde(deserialize_with = "colour")]
    pub paper_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub ink: Color,
    #[serde(deserialize_with = "colour")]
    pub arrow: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HouseBuilderColours {
    #[serde(deserialize_with = "colour")]
    pub star_off: Color,
    #[serde(deserialize_with = "colour")]
    pub results: Color,
    #[serde(deserialize_with = "colour")]
    pub row: Color,
    #[serde(deserialize_with = "colour")]
    pub your_row: Color,
    #[serde(deserialize_with = "colour")]
    pub silver: Color,
    #[serde(deserialize_with = "colour")]
    pub bronze: Color,
    #[serde(deserialize_with = "colour")]
    pub no_prize: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShopColours {
    #[serde(deserialize_with = "colour")]
    pub window: Color,
    #[serde(deserialize_with = "colour")]
    pub hammer_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub handle: Color,
    #[serde(deserialize_with = "colour")]
    pub card: Color,
    #[serde(deserialize_with = "colour")]
    pub card_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub card_off: Color,
    #[serde(deserialize_with = "colour")]
    pub picture_off: Color,
    #[serde(deserialize_with = "colour")]
    pub name_off: Color,
    #[serde(deserialize_with = "colour")]
    pub note: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct TalkColours {
    #[serde(deserialize_with = "colour")]
    pub ink: Color,
    #[serde(deserialize_with = "colour")]
    pub paper: Color,
    #[serde(deserialize_with = "colour")]
    pub paper_lit: Color,
    #[serde(deserialize_with = "colour")]
    pub greyed: Color,
}

#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct EditMenuColours {
    #[serde(deserialize_with = "colour")]
    pub icon: Color,
    #[serde(deserialize_with = "colour")]
    pub trash: Color,
    #[serde(deserialize_with = "colour")]
    pub trash_held: Color,
    #[serde(deserialize_with = "colour")]
    pub trash_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub confirm: Color,
    #[serde(deserialize_with = "colour")]
    pub confirm_held: Color,
    #[serde(deserialize_with = "colour")]
    pub confirm_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub confirm_off: Color,
    #[serde(deserialize_with = "colour")]
    pub confirm_off_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub turn: Color,
    #[serde(deserialize_with = "colour")]
    pub turn_held: Color,
    #[serde(deserialize_with = "colour")]
    pub turn_rim: Color,
}

/// The punch's hit range, the sector drawn round you on the ground
/// (`range`): its outline, and the fill inside it, each as see-through as
/// its alpha says.
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct MeleeColours {
    #[serde(deserialize_with = "colour")]
    pub outline: Color,
    #[serde(deserialize_with = "colour")]
    pub fill: Color,
}

/// Bridge Wars' own (`arena`, and `hud`'s layout there): your health bar,
/// its fill, what shows behind it and its rim; the rim of an empty slot
/// among the buttons bottom right, the marks on the rim of one with
/// something aimed on it (`hud::slot_tick`, off since 2026-12-15) and the
/// triangles outside it (`hud::aim_arrow`); a damage number; the names and the
/// health bars over everyone else's head, a teammate's and an enemy's; the
/// respawn anchors' bars, your team's and another's; the planks of the
/// bridges (`bridge`), their tops and their sides; the minimap; the
/// metres of bridge left as they are written in front of you while you
/// build, with plenty, with few and with next to none; the four things the
/// generators make, as their pictures are tinted beside their counts and
/// in the shop (`hud`, `market`); and the line that says what the
/// timetable has just done (`arena::alert`).
#[derive(Deserialize, Clone, Copy, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArenaColours {
    #[serde(deserialize_with = "colour")]
    pub hp: Color,
    #[serde(deserialize_with = "colour")]
    pub hp_back: Color,
    #[serde(deserialize_with = "colour")]
    pub hp_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub slot_rim: Color,
    #[serde(deserialize_with = "colour")]
    pub slot_tick: Color,
    #[serde(deserialize_with = "colour")]
    pub slot_arrow: Color,
    #[serde(deserialize_with = "colour")]
    pub damage: Color,
    #[serde(deserialize_with = "colour")]
    pub team_red: Color,
    #[serde(deserialize_with = "colour")]
    pub team_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub team_green: Color,
    #[serde(deserialize_with = "colour")]
    pub team_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub zombie: Color,
    #[serde(deserialize_with = "colour")]
    pub hp_ally: Color,
    #[serde(deserialize_with = "colour")]
    pub hp_enemy: Color,
    #[serde(deserialize_with = "colour")]
    pub compass: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_mine: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_enemy: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_red: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_green: Color,
    #[serde(deserialize_with = "colour")]
    pub anchor_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub plank: Color,
    #[serde(deserialize_with = "colour")]
    pub plank_side: Color,
    /// The top of a plank a stick of dynamite has doomed, until it falls
    /// (`bridge::Bridges::doom`), and the plank as it falls.
    #[serde(deserialize_with = "colour")]
    pub plank_doomed: Color,
    #[serde(deserialize_with = "colour")]
    pub map_land: Color,
    #[serde(deserialize_with = "colour")]
    pub map_back: Color,
    #[serde(deserialize_with = "colour")]
    pub map_me: Color,
    #[serde(deserialize_with = "colour")]
    pub map_mate: Color,
    #[serde(deserialize_with = "colour")]
    pub bridge_left: Color,
    #[serde(deserialize_with = "colour")]
    pub bridge_low: Color,
    #[serde(deserialize_with = "colour")]
    pub bridge_out: Color,
    /// The metres of bridge you have, written small inside the bridge
    /// button, under its plank (`hud::BridgeCount`).
    #[serde(deserialize_with = "colour")]
    pub bridge_count: Color,
    /// What the shops sell, as each one's picture is tinted on its card
    /// and on the second button (`market`, `utility`), and, for the
    /// shields, the ball of force round whoever has one (`gear`): the
    /// three swords, the three shields, the fireball, the three potions,
    /// the generator, the heal pool and the trap.
    #[serde(deserialize_with = "colour")]
    pub sword_basic: Color,
    #[serde(deserialize_with = "colour")]
    pub sword_silver: Color,
    #[serde(deserialize_with = "colour")]
    pub sword_aura: Color,
    #[serde(deserialize_with = "colour")]
    pub shield_basic: Color,
    #[serde(deserialize_with = "colour")]
    pub shield_advanced: Color,
    #[serde(deserialize_with = "colour")]
    pub shield_aura: Color,
    #[serde(deserialize_with = "colour")]
    pub fireball: Color,
    #[serde(deserialize_with = "colour")]
    pub potion_speed: Color,
    #[serde(deserialize_with = "colour")]
    pub potion_invisibility: Color,
    #[serde(deserialize_with = "colour")]
    pub potion_healing: Color,
    /// The leap potion (since 2026-11-14); the sparks someone running
    /// fast and someone leaping leave behind them (`trail`); and what is
    /// written over you while you are unseen (`utility`).
    #[serde(deserialize_with = "colour")]
    pub potion_leap: Color,
    #[serde(deserialize_with = "colour")]
    pub trail_speed: Color,
    #[serde(deserialize_with = "colour")]
    pub trail_leap: Color,
    #[serde(deserialize_with = "colour")]
    pub unseen_text: Color,
    /// A stick of dynamite (`dynamite`, since 2026-11-13): its two
    /// sticks, which is also what its picture is tinted on its card and
    /// its button; its fuse; and the ring on the ground round where one
    /// lies, as far as its blast will reach, its outline and its fill.
    /// The dark rim round that ring is the aim band's, `aim_rim`.
    #[serde(deserialize_with = "colour")]
    pub dynamite: Color,
    #[serde(deserialize_with = "colour")]
    pub dynamite_fuse: Color,
    #[serde(deserialize_with = "colour")]
    pub blast_outline: Color,
    #[serde(deserialize_with = "colour")]
    pub blast_fill: Color,
    /// The trap that is thrown (`snare`, since 2026-12-06): what its
    /// picture is tinted on its card and its button; and the seconds
    /// left written over whoever one holds.
    #[serde(deserialize_with = "colour")]
    pub snare: Color,
    #[serde(deserialize_with = "colour")]
    pub snared: Color,
    /// The sentry that is thrown (since 2026-12-12, `sentry`): what its
    /// picture is tinted on its card and its button; and, team by team,
    /// its stand and its ball (Hajun's `standcolordark` and
    /// `isospherecolorbright` in his model), which its shots are drawn in.
    #[serde(deserialize_with = "colour")]
    pub sentry: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_stand_red: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_ball_red: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_stand_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_ball_blue: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_stand_green: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_ball_green: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_stand_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub sentry_ball_yellow: Color,
    #[serde(deserialize_with = "colour")]
    pub heal_pool: Color,
    #[serde(deserialize_with = "colour")]
    pub trap: Color,
    /// The pips on an upgrade's card that say how far it has been taken:
    /// one taken, and one still to take.
    #[serde(deserialize_with = "colour")]
    pub pip: Color,
    #[serde(deserialize_with = "colour")]
    pub pip_off: Color,
    /// The band on the ground that shows where a fireball or a builder
    /// will go while you aim it (`utility`): its outline and its fill, as
    /// the punch's range has them (`colours.melee`), and the dark rim
    /// round it, which is what shows it over the sky (since 2026-11-12).
    #[serde(deserialize_with = "colour")]
    pub aim_outline: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_fill: Color,
    #[serde(deserialize_with = "colour")]
    pub aim_rim: Color,
    /// The time left of a drink, written in front of you while a potion
    /// is at your mouth (`utility`).
    #[serde(deserialize_with = "colour")]
    pub drink: Color,
    /// The seconds left on the road, written over whoever a bus has run
    /// over (`arena::squash`).
    #[serde(deserialize_with = "colour")]
    pub squashed: Color,
    /// What covers the screen, all but a small circle round you, while a
    /// trap has you blinded (`gear`).
    #[serde(deserialize_with = "colour")]
    pub blind: Color,
    #[serde(deserialize_with = "colour")]
    pub item_silver: Color,
    #[serde(deserialize_with = "colour")]
    pub item_gold: Color,
    #[serde(deserialize_with = "colour")]
    pub item_sapphire: Color,
    #[serde(deserialize_with = "colour")]
    pub item_amethyst: Color,
    /// Your skulls' picture, beside their count and on the Black Market's
    /// cards (since 2026-12-15).
    #[serde(deserialize_with = "colour")]
    pub item_skull: Color,
    #[serde(deserialize_with = "colour")]
    pub alert: Color,
    /// What is written over and under a sapphire or an amethyst generator
    /// (`arena::write_over_generators`).
    #[serde(deserialize_with = "colour")]
    pub generator: Color,
}

impl ArenaColours {
    /// A team's colour, by its number: red, blue, green and yellow
    /// (Hajun, 2026-11-12: "team should be red, blue, green, yellow. and
    /// the name color should indicate the team"). A zombie's, which is on
    /// no team, for any number past the four.
    pub(crate) fn team(&self, team: u8) -> Color {
        [self.team_red, self.team_blue, self.team_green, self.team_yellow]
            .get(usize::from(team))
            .copied()
            .unwrap_or(self.zombie)
    }

    /// The colour of a team's respawn anchor, the pillar itself, by the
    /// team's number: red, blue, green and yellow, as its names are
    /// (Hajun, 2026-11-13: "make the color of your spawn anchor (right now
    /// its purple) ... your team's color. so red blue green yellow glow").
    pub(crate) fn anchor(&self, team: usize) -> Color {
        [self.anchor_red, self.anchor_blue, self.anchor_green, self.anchor_yellow][team % 4]
    }

    /// The colour of a team's sentries' stand, and of their ball, which
    /// their shots are drawn in, by the team's number (Hajun, 2026-12-12:
    /// "the material's hex color depends on which team color the person
    /// who threw it is on").
    pub(crate) fn sentry_stand(&self, team: usize) -> Color {
        [self.sentry_stand_red, self.sentry_stand_blue, self.sentry_stand_green, self.sentry_stand_yellow][team % 4]
    }
    pub(crate) fn sentry_ball(&self, team: usize) -> Color {
        [self.sentry_ball_red, self.sentry_ball_blue, self.sentry_ball_green, self.sentry_ball_yellow][team % 4]
    }

    /// The colour a sword's picture is tinted, by its tier, 1 to 3.
    pub(crate) fn sword(&self, tier: u8) -> Color {
        [self.sword_basic, self.sword_silver, self.sword_aura][usize::from(tier.clamp(1, 3)) - 1]
    }

    /// The colour a shield's picture is tinted, and the ball of force
    /// round whoever has it, by its tier, 1 to 3.
    pub(crate) fn shield(&self, tier: u8) -> Color {
        [self.shield_basic, self.shield_advanced, self.shield_aura][usize::from(tier.clamp(1, 3)) - 1]
    }

    /// The colour `item`'s picture is tinted, beside its count and in the
    /// shop.
    pub(crate) fn item(&self, item: roundtown_net::Item) -> Color {
        match item {
            roundtown_net::Item::Silver => self.item_silver,
            roundtown_net::Item::Gold => self.item_gold,
            roundtown_net::Item::Sapphire => self.item_sapphire,
            roundtown_net::Item::Amethyst => self.item_amethyst,
            roundtown_net::Item::Skull => self.item_skull,
        }
    }
}

/// The words, screen by screen. One with `{something}` in it is filled in
/// with [`fill`].
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct Words {
    /// On the cover the app opens under, while the town loads (`intro`).
    pub loading: String,
    pub welcome: String,
    pub signup: SignupWords,
    pub settings: SettingsWords,
    pub house_builder: HouseBuilderWords,
    pub shop: ShopWords,
    pub talk: TalkWords,
    pub online: OnlineWords,
    pub games: GamesWords,
    pub arena: ArenaWords,
    pub market: MarketWords,
    pub friends: FriendsWords,
    pub chat: ChatWords,
    pub table: TableWords,
    pub blend_in: BlendInWords,
    pub knock_off: KnockOffWords,
    pub bridge_race: BridgeRaceWords,
    pub last_stand: LastStandWords,
    pub land: LandWords,
    pub bag: BagWords,
    pub storage: StorageWords,
    pub house: HouseWords,
    pub search: SearchWords,
    pub vote: VoteWords,
    pub coins: CoinWords,
    pub profile: ProfileWords,
    pub rank: RankWords,
}

/// Your profile (`profile`, since 2026-11-30): the words before your coins,
/// the heading of the box that chooses a title, and the titles there are;
/// and what stands under "My House:" offline (since 2026-12-04, your
/// house's page being there: its other words are [`HouseWords`]).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ProfileWords {
    pub balance: String,
    pub choose_title: String,
    pub newcomer: String,
    pub house_offline: String,
}

/// Ranks' words (`rank`, `games`, `leaderboard`, since 2026-11-30): the
/// selector's title (`{season}`), its Leaderboard button, a card's second
/// band line, the heading over a badge offline or with a Top 100 place,
/// what is under the badge (`{sr}`), a group's average (`{sr}`), a card
/// offline, when the season ends (`{count}`), the tiers' names; the board's
/// heading, a row's games (`{count}`), and what it says empty, on its way
/// and offline; what a game did, after it (`{tier}`, `{sr}`, `{delta}`);
/// and a season's title (`{season}`, `{game}`, `{tier}`, `{top}`). (No
/// placements' words since later on 2026-11-30: everyone begins at
/// Bronze.)
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct RankWords {
    pub title: String,
    pub leaderboard: String,
    pub tap_to_play: String,
    /// A card's second line while you search for a game (since later on
    /// 2026-11-30): the game searched for, and the others.
    pub searching: String,
    pub searching_other: String,
    pub unranked: String,
    /// Over the badge in the Top 100: your place in it (`{place}`; since
    /// 2026-12-06, Hajun's "Top 2").
    pub top: String,
    pub sr: String,
    /// Under the SR on a card (since 2026-12-03): how much more (`{sr}`)
    /// the tier over yours (`{tier}`) wants; and (since 2026-12-06) how far
    /// over the line of the tier you are in you are, where the next is
    /// more than 125 off. In the Top 100, `{tier}` is a place, as `top`
    /// writes it.
    pub more_to: String,
    pub above: String,
    pub group: String,
    pub offline: String,
    pub ends_days: String,
    pub ends_day: String,
    pub ends_hours: String,
    pub ends_soon: String,
    /// A season that ended while the app was open, said across the screen
    /// (`rank::say_season`, since 2026-12-06): `season_over` (`{season}`)
    /// over the title it gave you (`season_title`, `{title}`), how many
    /// (`season_titles`, `{count}`), or the season begun (`season_begun`,
    /// `{season}`).
    pub season_over: String,
    pub season_title: String,
    pub season_titles: String,
    pub season_begun: String,
    pub bronze: String,
    pub silver: String,
    pub gold: String,
    pub platinum: String,
    pub diamond: String,
    pub master: String,
    pub grandmaster: String,
    pub board: String,
    pub games_played: String,
    pub board_empty: String,
    pub board_waiting: String,
    pub board_offline: String,
    pub promoted: String,
    pub demoted: String,
    pub changed: String,
    /// A season's title (`{season}`, `{tier}`, `{game}`): "S1 Grandmaster
    /// Bridge Wars"; and in the Top 100 at its end (`{season}`, `{place}`,
    /// `{game}`): "S1 Top 2 Bridge Wars" (Hajun's, 2026-12-05).
    pub title_tier: String,
    pub title_top: String,
    /// The title of your rank in a game as it is now (`{tier}`, `{game}`;
    /// since 2026-12-03, turned off since 2026-12-06,
    /// `roundtown_net::rank::RANK_TITLES`): "Gold Bridge Wars".
    pub title_rank: String,
}

/// The bar top centre while you search for a game (`search`, since
/// 2026-11-30): searching, with how many of the game's seats are people's
/// (`{people}`, `{seats}`); found, every seat taken; the time since you
/// chose it (`{time}`); and the button that gives it up.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SearchWords {
    pub searching: String,
    pub found: String,
    pub elapsed: String,
    pub cancel: String,
}

/// The map vote before a game of Bridge Wars (`vote`, since 2026-12-18,
/// Hajun's `votemapselectiondesign.png` to `3`): the title while it is
/// open, as the tick goes round and over the result; "Winner" under the
/// winner's name; Random Map; how many votes, one and more (`{count}`);
/// and what each map is called on its card.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct VoteWords {
    pub title: String,
    pub selecting: String,
    pub result: String,
    pub winner: String,
    pub random: String,
    pub one_vote: String,
    pub votes: String,
    pub town: String,
    pub mars: String,
    pub volcano: String,
    pub atoll: String,
    pub city: String,
}

/// The coins that fly into your balance (`coins`, since 2026-11-30): what
/// is written over where they burst out, `{coins}` how many ("+400").
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct CoinWords {
    pub won: String,
}

/// Houses' words (since 2026-11-27): rating one (`rating`), the line over
/// the stars along the bottom (`{name}`, whose land it is), the words to
/// choose from in a rating, in the order the server keeps them by, the
/// line over them, the two buttons, and what is said across the screen as
/// your rating is kept, as someone visits your house (`{name}`) and as
/// someone rates it; and the House tab of the friends' panel: a house's
/// title (`{name}`), its stats one by one, the heading over its ratings
/// (`{count}`), what a house with none says, the board's heading
/// (`{count}`), what an empty board says, the row of your own place
/// further down, what is said with your house not rated yet, and while
/// either is on its way.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HouseWords {
    pub rate: String,
    /// Over your stars on a house you have rated (Hajun's, 2026-11-30:
    /// "You rated this house:").
    pub you_rated: String,
    pub adjectives: Vec<String>,
    pub pick_words: String,
    pub cancel: String,
    pub submit: String,
    pub thanks: String,
    pub visiting: String,
    pub rated: String,
    pub whose: String,
    /// Over your own house's stats (Hajun's, 2026-11-27: "My House:").
    pub my_house: String,
    pub worth: String,
    pub things: String,
    pub visitors: String,
    pub visitors_week: String,
    pub ratings: String,
    pub average: String,
    /// The card to the right of the stars on average, a house's Popularity
    /// (`roundtown_net::house::popularity`, since 2026-12-06, Hajun's word
    /// for it), the number the board goes by and shows on each row.
    pub popularity: String,
    pub ratings_heading: String,
    pub no_ratings: String,
    pub board_heading: String,
    pub no_board: String,
    pub your_place: String,
    pub unrated: String,
    pub waiting: String,
}

/// The bag's words (`bag::panel`, since 2026-11-21): the categories down
/// the left of its two tabs; how many of a thing there are, after its name
/// (`{count}`); the two buttons on a thing in the shop, each followed by
/// the coin and a price; what a category with nothing in it says; why
/// something cannot be done, along the window's top; what is said
/// across the screen when a thing is put down off your land; and what each
/// thing is called, by its kind (`roundtown_net::bag::THINGS`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BagWords {
    pub owned: String,
    pub all: String,
    pub buildings: String,
    pub vehicles: String,
    pub utilities: String,
    pub cosmetics: String,
    pub count: String,
    pub buy: String,
    pub sell: String,
    pub nothing: String,
    pub on_your_land: String,
    pub one_house: String,
    pub house_first: String,
    pub no_coins: String,
    /// The same, for a thing sold for gems (since 2026-11-25).
    pub no_gems: String,
    pub off_your_land: String,
    /// Across the screen, when a thing is put down in something else.
    pub in_the_way: String,
    /// Across the screen, when a thing that hangs from a ceiling is put
    /// down under none (since 2026-11-25).
    pub no_ceiling: String,
    /// Across the screen, the first few times a thing of yours is tapped
    /// again and again with edit mode off (`stand::hint_at_edit_mode`):
    /// not said while `customize::HINTS` is off, as it is since 2026-11-23.
    pub edit_hint: String,
    /// On the plate along the top of the screen while edit mode is on
    /// (`customize`, since 2026-11-23; Hajun's words for it).
    pub editing: String,
    /// Over the window a colour to paint with is chosen in (`customize`).
    pub paint_title: String,
    /// The house of your plot (`build::house`, since 2026-12-06): over the
    /// window it is first chosen in, and over its settings; the names of its
    /// two shapes; how many floors a card shows (`{count}`, one and more);
    /// the button that unlocks the next, and what is said at ten; the box
    /// that asks before things go back into the bag (one, and `{count}`),
    /// and its two buttons.
    pub choose_house: String,
    pub house_title: String,
    pub square_house: String,
    pub flat_house: String,
    pub floor: String,
    pub floors: String,
    pub unlock_next: String,
    pub all_unlocked: String,
    pub goes_back: String,
    pub go_back: String,
    /// The same, when what is kept in any of the things goes back with it
    /// (since 2026-12-06): one thing, and `{count}` things.
    pub goes_back_holding: String,
    pub go_back_holding: String,
    pub cancel: String,
    pub change: String,
    pub names: Vec<(String, String)>,
}

impl BagWords {
    /// What the thing that goes by `kind` is called: its kind itself, if
    /// the file has no name for it.
    pub(crate) fn name<'a>(&'a self, kind: &'a str) -> &'a str {
        self.names.iter().find(|(of, _)| of == kind).map_or(kind, |(_, name)| name.as_str())
    }
}

/// The words of what keeps things (`storage`, since 2026-11-27): the title
/// of the box things to put in are chosen in; what it says with nothing in
/// your bag that can go in, and with no food where only food goes; the box
/// that asks how many, and its button; how many are in a slot, in its
/// corner (`{count}`); and said across the screen, what has come into your
/// bag (`{name}`, `{count}`; Hajun: "shows quick message like "_____ x1 has
/// been added to your inventory""), that it has no room for more of it
/// (`{name}`), and that a thing with too much in it for the bag cannot be
/// put away in it.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct StorageWords {
    pub choose: String,
    pub nothing: String,
    pub no_food: String,
    pub how_many: String,
    pub ok: String,
    pub count: String,
    pub added: String,
    pub bag_full: String,
    pub no_room: String,
    pub current: String,
    pub put_in: String,
    pub take_out: String,
    pub how_many_coins: String,
    pub coins: String,
    pub put: String,
    pub took: String,
    pub not_empty: String,
}

/// The land's words (`land`, since 2026-11-20): what the sign of a plot
/// says, `{name}` being whose it is (Hajun: "the plotsign should just say
/// "hajun's land"") and, since later on 2026-12-06, `{place}` the word for
/// it they chose ([`PlaceWords`]). A `\n` in it begins a new line on the
/// board. And what someone of the computer's goes by who walks the land of
/// a real person who is not here (`resident`, since 2026-11-24; Hajun: "if
/// the npc is named after a real person, it should say like "bunnihihi's
/// bot""), `{name}` being that person. And the box your sign is changed in
/// (`land::sign`, since 2026-12-06): its title, the box with your name in
/// it beside the word dropped down (`{name}`, since later that day), what
/// it says when the server has not answered Confirm, and its two buttons;
/// and what the box words of your own were typed into said under them
/// when they had a common swear word in them and when they did not fit on
/// the board (that box off since later that day,
/// `roundtown_net::land::WORDS`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct LandWords {
    pub sign: String,
    pub bot: String,
    pub places: PlaceWords,
    pub sign_title: String,
    pub sign_whose: String,
    pub sign_unsaved: String,
    pub cancel: String,
    pub confirm: String,
    pub sign_refused: String,
    pub sign_long: String,
}

/// The words that may follow a name on a plot's sign
/// (`roundtown_net::land::Place`, since later on 2026-12-06), one for each
/// of Hajun's nine, as the box your sign is changed in drops them down.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct PlaceWords {
    pub land: String,
    pub house: String,
    pub shop: String,
    pub wonderland: String,
    pub island: String,
    pub apartment: String,
    pub building: String,
    pub lounge: String,
    pub property: String,
}

impl PlaceWords {
    /// The words for `place`.
    pub(crate) fn of(&self, place: roundtown_net::land::Place) -> &str {
        use roundtown_net::land::Place;
        match place {
            Place::Land => &self.land,
            Place::House => &self.house,
            Place::Shop => &self.shop,
            Place::Wonderland => &self.wonderland,
            Place::Island => &self.island,
            Place::Apartment => &self.apartment,
            Place::Building => &self.building,
            Place::Lounge => &self.lounge,
            Place::Property => &self.property,
        }
    }
}

/// The tables the four games of 2026-11-18 are played at (`table`): what
/// the board top centre says under the game's name while the table fills,
/// `{count}` of its `{seats}` taken, with `{time}` to go before it begins,
/// before the computer comes for the seats left, and how many people more
/// it wants before it can begin, one or `{count}`; what it says as it
/// counts down (`{seconds}`); the button under it that leaves, and the
/// results' two; the results' title (`{game}`), the line under them
/// (`{time}`), and the places, first to fourth. And the box the phone's
/// back button opens in any game (`back`, since 2026-12-06): what it asks,
/// and its Cancel, its Leave being the table's.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct TableWords {
    pub players: String,
    pub players_for: String,
    pub bots_join: String,
    pub one_more: String,
    pub more: String,
    pub starting: String,
    pub leave: String,
    pub play_again: String,
    pub results: String,
    pub back_in: String,
    pub places: [String; 4],
    pub leave_match: String,
    pub cancel: String,
}

/// Blend In's own words (`blend_in`, since 2026-11-18), each game's in a
/// block of its own so that the four games' own work never meets in this
/// file: what its score is called among the results (`table`); the window
/// each round begins with (its title, `{round}` of `{rounds}`; what you
/// are this round; over the box, what it holds; a name turned down, or the
/// hider's none of the town's; Ready, and what it says once pressed;
/// beside the one hiding, what they do); what a wrong swing costs
/// (`{first}`, `{second}`, `{third}`); the plate top centre (`{time}`) and
/// the line under it; what is said across the screen as each part of a
/// round begins and ends (`{name}`, `{names}`, `{guise}`, `{time}`,
/// `{seconds}`), and on a seeker's black screen; the chat's lines
/// (`{seeker}`, `{hider}`, `{guise}`); and under your name top left while
/// you are dressed as someone else.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BlendInWords {
    pub score: String,
    pub round_of: String,
    pub hiding_line: String,
    pub seeking_line: String,
    pub name: String,
    pub refused: String,
    pub odd_name: String,
    pub ready: String,
    pub waiting: String,
    pub hides: String,
    pub stun_rule: String,
    pub choosing: String,
    pub hide: String,
    pub hiding: String,
    pub seek: String,
    pub stay_hidden: String,
    pub next_round: String,
    pub last_round: String,
    pub round: String,
    pub hide_title: String,
    pub hide_caption: String,
    pub blind: String,
    pub seek_title: String,
    pub seek_caption: String,
    pub hidden_title: String,
    pub hidden_caption: String,
    pub wrong: String,
    pub found: String,
    pub stayed: String,
    pub hid_as: String,
    pub void: String,
    pub wins: String,
    pub win_together: String,
    pub and: String,
    pub draw: String,
    pub struck: String,
    pub found_as_line: String,
    pub stayed_as_line: String,
    pub found_line: String,
    pub stayed_line: String,
    pub void_line: String,
    pub ring_line: String,
    pub you: String,
}

/// Knock Off's own words (`knock_off`), as Blend In's are: what its score
/// is called among the results; the plate top centre's, and what is under
/// your name once you are out; the headlines'; the chat's, as each goes
/// into the sea; who won, or who shared first, and what joins their names;
/// and the panel's for whoever is out.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct KnockOffWords {
    pub score: String,
    pub turn: String,
    pub last_turn: String,
    pub aim: String,
    pub ready: String,
    pub set: String,
    pub sliding: String,
    pub breaks: String,
    pub watch_aim: String,
    pub watching: String,
    pub went_in: String,
    pub go: String,
    pub how: String,
    pub last_turn_headline: String,
    pub wins: String,
    pub win_together: String,
    pub you_win: String,
    pub slid_in: String,
    pub knocked_in: String,
    pub knocked_each_other: String,
    pub broke_under: String,
    pub knocked_onto_breaking: String,
    pub knocked_each_other_onto_breaking: String,
    pub left: String,
    pub won: String,
    pub won_together: String,
    pub and: String,
    pub out: String,
    pub out_line: String,
    pub watch: String,
    pub leave: String,
}

/// Bridge Race's own words (`bridge_race`), as Blend In's are: what its
/// score is called among the results; its two teams; across the screen as
/// it begins ("Go!", and your team, `{team}`) and as it ends (who won,
/// `{team}`, or a draw, over how it came to an end: your team held the
/// golden island, the other, `{team}`, both at once, the time run out, or
/// every one of a team, `{team}`, gone); on the plate top centre, under
/// each team's bar, how far its bridge still has to go (`{metres}`), that
/// it is across, or how many of it stand on the golden island (`{count}`
/// of `{of}`); over the golden island while a team holds it (`{seconds}`),
/// and as a team's hold on it is broken; rising off you as a grant of
/// bridge comes (`{metres}`); by the arrow toward the golden island
/// (`{metres}`); over the gap, as your bridge's end is a jump from the
/// golden island; across the screen while you wait to stand again after a
/// fall (`{seconds}`, counting down in halves); in the upper half and the
/// chat as a stick comes to your button, as a team's bridge reaches the
/// golden island and as a team holds it (`{team}`); in the upper half, a
/// moment after "Go!", to a team of two; and in the chat who fell into the
/// void (`{name}`), by whose doing (`{killer}`), whose stick holed whose
/// bridge (`{name}`, `{team}`), and whose went into the void (`{name}`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct BridgeRaceWords {
    pub score: String,
    pub red: String,
    pub blue: String,
    pub go: String,
    pub your_team: String,
    pub wins: String,
    pub draw: String,
    pub won: String,
    pub lost: String,
    pub together: String,
    pub times_up: String,
    pub team_left: String,
    pub to_go: String,
    pub across: String,
    pub on_island: String,
    pub next_item: String,
    pub hold: String,
    pub hold_broken: String,
    pub granted: String,
    pub away: String,
    pub jump: String,
    pub back_in: String,
    pub dynamite: String,
    pub reached: String,
    pub holding: String,
    pub one_bridge: String,
    pub fell: String,
    pub knocked: String,
    pub blew: String,
    pub missed: String,
}

/// Last Stand's own words (`last_stand`), as Blend In's are: what its score
/// is called among the results, and the line under them (`{waves}`
/// cleared, the team's `{score}`); the plate top centre, in a wave (Wave
/// `{wave}`, `{count}` left) and between waves (the next in `{time}`,
/// before the first, after one `{wave}` cleared, `{new}` in the next, and
/// `{count}` of `{of}` ready; in the first break, where to buy what), the
/// anchor's health in its bar (`{left}` of `{most}`), and its Ready
/// button; what is said across the screen (the play begun, a wave come,
/// with the kinds new in it, a wave cleared, the anchor broken and what
/// that means, the anchor under attack, the end at wave `{wave}`); while
/// you are dead, and out; what is written over each kind of zombie, and
/// over the generators' pads (their `{level}`, the `{items}` they make,
/// all four, how many times as `{fast}` as at first); what the chat says
/// (`{name}` bought `{ware}` at level `{level}`, is down, is out, has
/// left, brought down a giant; the anchor broken; a wave cleared); and the
/// shops' titles and what their cards say that is not Bridge Wars' own
/// (`words.market`'s are its swords', shields' and things' names): a
/// sword's and a stick's `{damage}`, the six upgrades' names and lines (an
/// endless one's next `{level}`, Protection's `{share}`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct LastStandWords {
    pub score: String,
    pub total: String,
    pub wave: String,
    pub left: String,
    pub next_wave: String,
    pub get_ready: String,
    pub cleared_caption: String,
    pub next_new: String,
    pub tip: String,
    pub ready_count: String,
    pub anchor_health: String,
    pub ready: String,
    pub go: String,
    pub go_caption: String,
    pub runners: String,
    pub brutes: String,
    pub spitters: String,
    pub leapers: String,
    pub a_giant: String,
    pub giants: String,
    pub cleared: String,
    pub anchor_broken: String,
    pub anchor_broken_caption: String,
    pub under_attack: String,
    pub fell: String,
    pub back_in: String,
    pub out: String,
    pub out_line: String,
    pub kinds: [String; 6],
    pub generator: String,
    pub generator_level: String,
    pub generator_all: String,
    pub generator_fast: String,
    pub bought_line: String,
    pub down_line: String,
    pub out_chat: String,
    pub left_line: String,
    pub slain_line: String,
    pub anchor_line: String,
    pub cleared_line: String,
    pub items_title: String,
    pub upgrades_title: String,
    pub sword_stat: String,
    pub dynamite_stat: String,
    pub forge: [String; 4],
    pub forge_stats: [String; 4],
    pub sharpness: String,
    pub protection: String,
    pub protection_stat: String,
    pub fortify: String,
    pub beam: String,
    pub lucky: String,
    pub lucky_stat: String,
    pub level: String,
    pub found: String,
    pub found_sword: String,
    pub found_thing: String,
}

/// The chat box (`chat`): what stands in the box a line is typed into
/// until something is typed; a line someone said (`{name}`, `{text}`); and
/// what a game of Bridge Wars says as it goes: someone fell off the world
/// (`{name}`), was knocked off it (`{killer}`, `{name}`), or was killed,
/// with a bare hand or with something (`{weapon}`: one of the three
/// swords, by tier, a fireball or dynamite); someone bought something for
/// your team (`{name}`, `{ware}`, as the upgrade shop's cards call it);
/// someone broke a team's anchor (`{name}`, `{team}`); and a bus killed
/// someone (`{name}`). And what the
/// big speech bubble offers to say at a press (`quick`), nearest the
/// bubble first: the first six of them that are lines at all are offered.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ChatWords {
    pub hint: String,
    pub quick: Vec<String>,
    /// What the speech bubble offers to say in the games (since
    /// 2026-11-27, when the box to type into was put away everywhere).
    pub quick_games: Vec<String>,
    pub said: String,
    pub fell: String,
    pub knocked: String,
    pub killed: String,
    pub killed_with: String,
    pub swords: [String; 3],
    pub fireball: String,
    pub dynamite: String,
    /// What killed someone a sentry shot (since 2026-12-12): its thrower
    /// is the killer.
    pub sentry: String,
    pub bought: String,
    pub anchor_broken: String,
    /// A bus ran someone over, and it killed them (`{name}`; since
    /// 2026-11-16).
    pub run_over: String,
    /// An anchor's laser shot someone dead (`{name}`), `{team}`'s (since
    /// 2026-11-30).
    pub zapped: String,
    /// `{team}` out of the game, every one of it dead with its anchor gone
    /// (since later on 2026-11-30, `arena::eliminate`).
    pub eliminated: String,
}

/// The friends' panel (`friends`): its headings, with `{online}` and `{all}`
/// of your friends, `{count}` and `{most}` of your group; who leads a
/// group, and which of it is you; a level; what an empty list, an empty
/// inbox and no connection say. Add Friend: its title, what is pressed
/// beside someone found and what stands there once they are asked or your
/// friend, yes and no to someone who asked you, "My ID" and what copying
/// it says, and what finding nobody says. The inbox: what someone asking
/// to be your friend or asking you into their group is doing, and the
/// buttons beside each and beside a message. The two questions (`{name}`),
/// and their buttons. The gear's menu, and leaving a group. Writing a
/// message (`{name}`). Where a friend is: `{channel}` of the town,
/// `{game}`, and how long gone (`{time}`, made of the three pairs after
/// it, one and many, each with its `{n}`). What the server made of
/// something asked ([`SaidWords`]), what is said across the screen as your
/// group's leader takes you into a game (`{game}`), and what the game
/// selector says to anyone else in a group.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct FriendsWords {
    pub friends: String,
    pub group: String,
    pub leader: String,
    pub you: String,
    pub level: String,
    pub no_friends: String,
    pub no_mail: String,
    pub not_online: String,
    pub add_friend: String,
    pub add: String,
    pub asked: String,
    pub is_friend: String,
    pub accept: String,
    pub reject: String,
    pub my_id: String,
    pub copied: String,
    pub search_hint: String,
    pub nobody: String,
    pub wants_friend: String,
    pub wants_group: String,
    pub join: String,
    pub reply: String,
    pub seen: String,
    pub invite_ask: String,
    pub remove_ask: String,
    pub cancel: String,
    pub yes: String,
    pub message: String,
    pub remove: String,
    pub leave: String,
    pub message_to: String,
    pub send: String,
    pub in_town: String,
    pub at_home: String,
    pub in_queue: String,
    pub in_game: String,
    pub offline: String,
    pub offline_for: String,
    pub moments: String,
    pub minutes: [String; 2],
    pub hours: [String; 2],
    pub days: [String; 2],
    pub said: SaidWords,
    pub summoned: String,
    pub only_leader: String,
    /// Across the screen as a friend asks you into their group, and as
    /// someone comes into the group you are in (`{name}`; since
    /// 2026-12-03, `friends::hear`).
    pub invited_you: String,
    pub joined: String,
}

/// What the friends' panel says of what the server made of something
/// asked, one line to each `roundtown_net::social::Outcome`.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SaidWords {
    pub asked: String,
    pub befriended: String,
    pub unfriended: String,
    pub already: String,
    pub full: String,
    pub theirs_full: String,
    pub no_such: String,
    pub not_friend: String,
    pub offline: String,
    pub invited: String,
    pub not_leader: String,
    pub group_full: String,
    pub stale: String,
    pub sent: String,
    pub inbox_full: String,
    pub not_a_message: String,
    pub left_behind: String,
    /// You have been moved to the channel of the town your group is in
    /// (`roundtown_net::social::Outcome::Gathered`).
    pub gathered: String,
}

/// The game selector (`games`): its title, and the games on it, each by its
/// name and the line under it: Bridge Wars and Home Builders, the card for
/// a game to come (put away since 2026-11-18, when the four games came,
/// `games::COMING_SOON`), and the four of 2026-11-18. What Bridge Wars
/// costs, what one of the four does and what one says that you cannot pay
/// for (`{coins}`; Home Builders' card says its own in House Builder's
/// words); what Blend In says offline, where it is not to be had; and what
/// is said across the screen as the server turns a game down, for want of
/// coins, or for your being in the middle of something else. (That only a
/// group's leader starts a game is said by `friends`, for every game.)
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct GamesWords {
    pub title: String,
    pub bridge_wars: String,
    pub home_builders: String,
    pub coming_soon: String,
    pub coming_soon_note: String,
    pub free: String,
    pub bridge_wars_line: String,
    pub home_builders_line: String,
    pub blend_in: String,
    pub blend_in_line: String,
    pub knock_off: String,
    pub knock_off_line: String,
    pub bridge_race: String,
    pub bridge_race_line: String,
    pub last_stand: String,
    pub last_stand_line: String,
    pub price: String,
    pub needs_coins: String,
    /// What first place is paid, under the price on each card (since
    /// 2026-11-29), `{coins}` the coin's picture and how many.
    pub reward: String,
    /// Along the selector's foot where the price and the reward stood (since
    /// 2026-12-06, `games::COSTS_IN_THE_FOOT`).
    pub earn: String,
    pub online_only: String,
    pub refused_coins: String,
    pub refused_busy: String,
}

/// Bridge Wars' board, headlines and panels (`arena`).
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ArenaWords {
    pub name: String,
    pub players: String,
    pub waiting: String,
    pub match_found: String,
    pub fight: String,
    pub died: String,
    /// A team as it is written, `{team}` its colour's word, one of the
    /// four after it; and what is said of your own as the fight begins.
    pub team: String,
    pub team_red: String,
    pub team_blue: String,
    pub team_green: String,
    pub team_yellow: String,
    pub your_team: String,
    /// Whose view it is, along the bottom of the screen, in a game the
    /// computer plays alone (`arena::watch`).
    pub watching: String,
    pub out: String,
    pub anchor_gone: String,
    pub anchor_destroyed: String,
    pub your_anchor_destroyed: String,
    /// A team out of the game (`{team}`; since later on 2026-11-30,
    /// `arena::eliminate`).
    pub team_eliminated: String,
    /// Out before your teammate (`arena::out`, since 2026-12-03): the lines
    /// under "You're out!" (`{name}` theirs; the second online only), the
    /// button that has you look on at them, and whose view it is while you
    /// do (`{name}`).
    pub mate_plays_on: String,
    pub reward_either_way: String,
    pub spectate: String,
    pub spectating: String,
    /// Where your team came (`{place}`, one of `table.places`): the
    /// panel's title, and a line of the plate after a game you had left
    /// (`rank`).
    pub placed: String,
    pub victory: String,
    pub defeat: String,
    pub times_up: String,
    pub team_wins: String,
    pub play_again: String,
    pub exit: String,
    /// The scoreboard at the end (`arena::scores`, since 2026-12-08): each
    /// row's number down its left (`{number}`, 1 to 8), and what is over
    /// the column of kills.
    pub scores_number: String,
    pub kills: String,
    /// What the generators make, as each is called in a line about it.
    pub silver: String,
    pub gold: String,
    pub sapphire: String,
    pub amethyst: String,
    /// What the Black Market is paid in (since 2026-12-15); what is
    /// written beside your skulls as more come in (`{skulls}`); and what
    /// is said across your screen the first time in a game you have a
    /// whole one (`black::skulls`).
    pub skull: String,
    pub skulls_won: String,
    pub skulls_hint: String,
    /// The lines that say what the timetable has just done, in the upper
    /// half of the screen: a generator's tier raised (`{item}`, and
    /// `{level}` as I, II or III), every anchor broken, and sudden death;
    /// and the line under "Time's up!" when nobody has won.
    pub tier_up: String,
    pub anchors_broken: String,
    pub sudden_death: String,
    /// Said half a minute before a game's time is up (`rules::DRAW_SOON`):
    /// `{seconds}` is how long is left.
    pub draw_soon: String,
    pub draw: String,
    /// Over a sapphire or an amethyst generator, its level (`{item}`,
    /// `{level}` as 1, 2 or 3), and under it the count to its next thing
    /// (`{item}`, `{seconds}`).
    pub generator: String,
    pub generator_next: String,
    /// The lines said as a trap goes off: to you, blinded by one, and to
    /// the team whose trap it was.
    pub blinded: String,
    pub trap_sprung: String,
    /// The lines said across the screen as a trap that was thrown shuts
    /// on someone (`snare`, since 2026-12-06): to whoever threw it, in
    /// Hajun's words, and to whoever it holds.
    pub snare_sprung: String,
    pub snared: String,
    /// The line said across your screen as your Knight comes by your
    /// anchor (since later on 2026-12-15, Hajun's words: "Knight spawned at
    /// your anchor"; `arena::black::knight::spawned`).
    pub knight_spawned: String,
    /// The line said when your team's anchor has been hit and still
    /// stands, no oftener than every few seconds (`arena`).
    pub anchor_attacked: String,
    /// What is written over you while you are unseen, with the seconds
    /// it still lasts (`{seconds}`; `utility`).
    pub invisible: String,
}

impl ArenaWords {
    /// What `item` is called.
    pub(crate) fn item(&self, item: roundtown_net::Item) -> &str {
        match item {
            roundtown_net::Item::Silver => &self.silver,
            roundtown_net::Item::Gold => &self.gold,
            roundtown_net::Item::Sapphire => &self.sapphire,
            roundtown_net::Item::Amethyst => &self.amethyst,
            roundtown_net::Item::Skull => &self.skull,
        }
    }
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SignupWords {
    pub title: String,
    pub start: String,
    pub have_account: String,
    pub log_in: String,
    pub not_available: String,
    pub choose_name: String,
    pub name_hint: String,
    pub name_refused: String,
    pub save: String,
    pub choose_character: String,
    pub change_later: String,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct SettingsWords {
    pub graphics: String,
    pub controls: String,
    pub audio: String,
    pub accounts: String,
    pub not_signed_up: String,
    pub guest: String,
    pub not_online: String,
    pub sign_in_google: String,
    pub sign_in_apple: String,
    pub delete_account: String,
    pub edit_name: String,
    pub cancel: String,
    pub save: String,
    pub delete_sure: String,
    pub delete_warning: String,
    pub delete: String,
    pub deleting: String,
    pub not_online_try: String,
    pub could_not_delete: String,
    pub music: String,
    pub music_volume: String,
    pub effects_volume: String,
    pub percent: String,
    pub shadows: String,
    pub shadows_about: String,
    pub clouds: String,
    pub clouds_about: String,
    pub on: String,
    pub off: String,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct HouseBuilderWords {
    pub name: String,
    pub rules: String,
    pub pitch: String,
    pub cannot_pay: String,
    pub play: String,
    pub later: String,
    pub players: String,
    pub waiting: String,
    pub match_found: String,
    pub build_a_house: String,
    pub theme_is: String,
    pub who_lives_there: String,
    pub theme: String,
    pub purse: String,
    pub your_house: String,
    pub a_house: String,
    pub whose_house: String,
    pub rate: String,
    pub being_rated: String,
    pub you_won: String,
    pub you_came: String,
    pub you: String,
    pub back_in: String,
    pub exit: String,
    pub play_again: String,
    pub price: String,
    pub need_coins: String,
    pub reconnecting: String,
    pub lost_connection: String,
}

/// Bridge Wars' two shops (`market`, since 2026-11-12): their titles; what
/// a card says in place of a price when the thing is yours already, when
/// there is no more of it to buy, and when the second button holds
/// something else; and each thing's name and the one line under it, in
/// which `{...}` is a number out of the rules (`roundtown_net::bridge_wars`).
/// A sword's and a shield's are by tier, a generator's by its step.
#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct MarketWords {
    pub items: String,
    pub upgrades: String,
    /// The Black Market's (since 2026-12-13).
    pub black_market: String,
    pub owned: String,
    pub max: String,
    pub taken: String,
    pub bridge: String,
    pub bridge_stat: String,
    pub swords: [String; 3],
    pub sword_stat: String,
    pub shields: [String; 3],
    pub shield_stat: String,
    pub fireball: String,
    pub fireball_stat: String,
    pub builder: String,
    pub builder_stat: String,
    pub speed: String,
    pub speed_stat: String,
    pub invisibility: String,
    pub invisibility_stat: String,
    pub healing: String,
    pub healing_stat: String,
    pub dynamite: String,
    pub dynamite_stat: String,
    /// The leap potion (`{times}` as high, for `{seconds}`).
    pub leap: String,
    pub leap_stat: String,
    /// The trap that is thrown (`{seconds}` is how long it holds whoever
    /// steps on it; since 2026-12-06). The team's Blindness Trap is
    /// `trap`, below.
    pub snare: String,
    pub snare_stat: String,
    /// The sentry that is thrown (`{damage}` a shot every `{seconds}`;
    /// since 2026-12-12).
    pub sentry: String,
    pub sentry_stat: String,
    pub forge: [String; 4],
    pub forge_stats: [String; 4],
    pub stronger_swords: String,
    pub stronger_swords_stat: String,
    pub better_shields: String,
    pub better_shields_stat: String,
    pub heal_pool: String,
    pub heal_pool_stat: String,
    pub trap: String,
    pub trap_stat: String,
    /// The Player Compass Tracker's card.
    pub compass: String,
    pub compass_stat: String,
    /// The team's building quickened, by its step, and the line under
    /// each (`{percent}` of a run).
    pub build_speed: [String; 3],
    pub build_speed_stat: String,
    /// The anchor's laser, by its step, and the line under each
    /// (`{damage}` a shot, every `{seconds}`); and its fortifying, by its
    /// step, and the line under each (`{health}` more); since 2026-11-30.
    pub anchor_laser: [String; 3],
    pub anchor_laser_stat: String,
    pub fortify: [String; 3],
    pub fortify_stat: String,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct ShopWords {
    pub one_house: String,
    pub house_first_openings: String,
    pub house_first_hangings: String,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct TalkWords {
    pub house_builder: String,
    pub someone: String,
    /// What the town's AIs say, and what you say back.
    pub small_talk: Vec<(String, String)>,
}

#[derive(Deserialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub(crate) struct OnlineWords {
    pub new_version: String,
    pub update_to_play: String,
}

impl Ui {
    /// The file as compiled in. `cargo test` reads it, so a build whose tests
    /// pass cannot fail here.
    pub(crate) fn built_in() -> Self {
        read(BUILT_IN)
            .unwrap_or_else(|error| panic!("assets/ui.ron, as built in, will not read: {error}"))
    }
}

/// What `text` says, or what is wrong with it, with the line and column.
fn read(text: &str) -> Result<Ui, String> {
    let ui: Ui = ron::from_str(text).map_err(|error| error.to_string())?;
    if ui.words.talk.small_talk.is_empty() {
        return Err("talk.small_talk has nothing in it".into());
    }
    ui.car.check()?;
    ui.melee.check()?;
    ui.arena.check()?;
    Ok(ui)
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<UiChanged>();
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    app.init_resource::<Watch>().add_systems(PreUpdate, reread);
}

/// The file on disk, as last looked at.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
#[derive(Resource, Default)]
struct Watch {
    /// When it was last written, as of the last look: nothing until the
    /// first look, so that the file on disk is read as the app opens, in
    /// case it has changed since the build.
    written: Option<std::time::SystemTime>,
    /// What was wrong with it at the last look, if anything, so that the
    /// same thing is not logged four times a second.
    wrong: Option<String>,
    /// Seconds since it was last looked at.
    since: f32,
}

/// Reads the file again whenever it has been written since the last look,
/// and if what it says differs, makes that what [`ui`] gives and changes
/// [`UiChanged`]. A file that will not read is logged once, and looked at
/// again every look until it does, as an editor may have been caught halfway
/// through writing it.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn reread(time: Res<Time<Real>>, mut watch: ResMut<Watch>, mut changed: ResMut<UiChanged>) {
    watch.since += time.delta_secs();
    if watch.since < LOOK_EVERY && watch.written.is_some() {
        return;
    }
    watch.since = 0.0;
    let Ok(written) = std::fs::metadata(PATH).and_then(|file| file.modified()) else {
        return;
    };
    if watch.written == Some(written) && watch.wrong.is_none() {
        return;
    }
    watch.written = Some(written);
    let said = std::fs::read_to_string(PATH)
        .map_err(|error| error.to_string())
        .and_then(|text| read(&text));
    match said {
        Ok(new) => {
            if watch.wrong.take().is_some() {
                info!("assets/ui.ron reads again");
            }
            if *ui() != new {
                *CURRENT
                    .write()
                    .unwrap_or_else(|poisoned| poisoned.into_inner()) = Arc::new(new);
                changed.set_changed();
                info!("assets/ui.ron has changed: the screen is drawn from it again, and the car goes by it");
            }
        }
        Err(error) => {
            if watch.wrong.as_ref() != Some(&error) {
                warn!("assets/ui.ron will not read ({error}): the last good one is kept");
                watch.wrong = Some(error);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_built_in_reads() {
        let ui = Ui::built_in();
        assert_eq!(ui.words.signup.title, "Donggeurami Town");
        assert!(ui.words.talk.small_talk.len() > 10);
        // Every word is of what the game's fonts draw (plain ASCII until
        // 2026-11-14; Korean and Vietnamese too since).
        let drawn = |words: &str| words.chars().all(roundtown_net::text::allowed);
        for (says, back) in &ui.words.talk.small_talk {
            assert!(drawn(says) && drawn(back), "{says}");
        }
        assert!(drawn(&ui.words.settings.guest));
        assert!(drawn("안녕, Việt Nam!") && !drawn("\u{1F600}"));
        // A colour's alpha is read: the dark behind a dialog is see-through.
        assert!(ui.colours.dim.alpha() < 1.0);
        assert_eq!(ui.colours.text.alpha(), 1.0);
        // The car's numbers are read, and hang together.
        assert!(ui.car.boost > ui.car.cruise && ui.car.cruise > ui.car.creep);
        assert!(ui.car.overhead_nearest < ui.car.overhead && ui.car.overhead < ui.car.overhead_furthest);
        assert!(ui.car.behind_nearest < ui.car.behind && ui.car.behind < ui.car.behind_furthest);
        // The camera behind the car: inside out, tipped past straight down,
        // or the stick backing the car from its side or never past
        // straight back, is refused, whatever the file has just now.
        assert!(ui.car.check().is_ok());
        for (car, wrong) in [
            (Car { behind: ui.car.behind_furthest + 1.0, ..ui.car }, "car.behind "),
            (Car { behind_nearest: 0.0, ..ui.car }, "car.behind_nearest"),
            (Car { behind_tilt: 95.0, ..ui.car }, "car.behind_tilt"),
            (Car { follow: -1.0, ..ui.car }, "car.follow"),
            (Car { backs_from: 60.0, ..ui.car }, "car.backs_from"),
            (Car { backs_from: 181.0, ..ui.car }, "car.backs_from"),
        ] {
            assert!(car.check().unwrap_err().contains(wrong), "{wrong}");
        }
        // Bridge Wars' too: a run faster than a walk, and a punch that takes
        // several to kill.
        assert!(ui.arena.run_speed > crate::MOVE_SPEED);
        assert!(ui.arena.damage > 0.0 && ui.arena.damage < ui.arena.health);
        assert!(read(&BUILT_IN.replacen("camera_height: 15.5", "camera_height: 0", 1)).unwrap_err().contains("camera_height"));
        assert!(read(&BUILT_IN.replacen("run_speed: 10.0", "run_speed: 0", 1)).unwrap_err().contains("run_speed"));
        // A sword's tilt at the ready is degrees from straight up: none is
        // straight up, and past lying flat, or less than none, is refused,
        // whatever the file has just now.
        assert!(ui.arena.check().is_ok());
        for (forward, side, wrong) in [(0.0, 0.0, None), (90.0, 90.0, None), (120.0, 10.0, Some("sword_tilt_forward")), (30.0, 91.0, Some("sword_tilt_side")), (-5.0, 10.0, Some("sword_tilt_forward")), (30.0, f32::NAN, Some("sword_tilt_side"))] {
            let arena = Arena {
                sword_tilt_forward: forward,
                sword_tilt_side: side,
                ..ui.arena
            };
            match wrong {
                None => assert!(arena.check().is_ok(), "{forward} and {side}"),
                Some(field) => assert!(arena.check().unwrap_err().contains(field), "{forward} and {side}"),
            }
        }
    }

    #[test]
    fn every_word_of_the_four_games_tables_is_one_the_fonts_draw() {
        // The words of 2026-11-18: the selector's, the tables', and each
        // game's own, every one of them drawn by Inter or Pretendard
        // (`roundtown_net::text::allowed`), and none of them empty.
        let ui = Ui::built_in();
        let (games, table) = (&ui.words.games, &ui.words.table);
        let mut words: Vec<&str> = vec![
            &games.bridge_wars_line,
            &games.home_builders_line,
            &games.blend_in,
            &games.blend_in_line,
            &games.knock_off,
            &games.knock_off_line,
            &games.bridge_race,
            &games.bridge_race_line,
            &games.last_stand,
            &games.last_stand_line,
            &games.price,
            &games.needs_coins,
            &games.online_only,
            &games.refused_coins,
            &games.refused_busy,
            &table.players,
            &table.players_for,
            &table.bots_join,
            &table.one_more,
            &table.more,
            &table.starting,
            &table.leave,
            &table.play_again,
            &table.results,
            &table.back_in,
            &ui.words.blend_in.score,
            &ui.words.knock_off.score,
            &ui.words.bridge_race.score,
            &ui.words.last_stand.score,
        ];
        words.extend(table.places.iter().map(String::as_str));
        for said in words {
            assert!(!said.trim().is_empty(), "an empty word");
            assert!(said.chars().all(roundtown_net::text::allowed), "{said:?} has a letter the fonts do not draw");
        }
        // What is filled in is there to be filled.
        assert!(games.price.contains("{coins}") && games.needs_coins.contains("{coins}"));
        assert!(table.results.contains("{game}") && table.back_in.contains("{time}"));
        assert!(table.bots_join.contains("{time}") && table.starting.contains("{seconds}"));
        assert!(table.players.contains("{count}") && table.players.contains("{seats}"));
        // Your own row of the results is picked out, and only a little.
        let mine = ui.colours.window.row_mine;
        assert!(mine.alpha() > 0.0 && mine.alpha() < 0.5, "{mine:?}");
    }

    #[test]
    fn a_car_number_the_car_would_break_on_will_not_read() {
        let with = |field: &str, value: &str| -> String {
            let line = BUILT_IN
                .lines()
                .find(|line| line.trim_start().starts_with(&format!("{field}:")))
                .unwrap_or_else(|| panic!("no car.{field} in the file"));
            let number = line.trim_start().strip_prefix(&format!("{field}:")).unwrap().trim().trim_end_matches(',');
            BUILT_IN.replacen(line, &line.replace(number, value), 1)
        };
        // Divided by.
        assert!(read(&with("easy_speed", "0.0")).unwrap_err().contains("easy_speed"));
        assert!(read(&with("full_lock_at", "0")).unwrap_err().contains("full_lock_at"));
        // A rate under 0 would panic a clamp; a gun firing every 0 s would
        // spawn without end.
        assert!(read(&with("brake", "-1.0")).unwrap_err().contains("brake"));
        assert!(read(&with("bullet_every", "0")).unwrap_err().contains("bullet_every"));
        assert!(read(&with("steer_rate", "NaN")).is_err());
        // Ranges inside out.
        assert!(read(&with("overhead", "100.0")).unwrap_err().contains("overhead"));
        assert!(read(&with("felt_high", "0.1")).unwrap_err().contains("felt_high"));
        assert!(read(&with("stopped_short", "2.0")).unwrap_err().contains("stopped_short"));
        // Any sensible number reads, written with a point or without.
        assert_eq!(read(&with("cruise", "15")).unwrap().car.cruise, 15.0);
        assert_eq!(read(&with("boost", "25.5")).unwrap().car.boost, 25.5);
        assert_eq!(read(&with("end_back", "0")).unwrap().car.end_back, 0.0);
    }

    #[test]
    fn a_file_that_will_not_read_says_what_is_wrong() {
        assert!(read("(colours: (").is_err());
        let misspelt = BUILT_IN.replacen("gold:", "glod:", 1);
        let error = read(&misspelt).unwrap_err();
        assert!(error.contains("glod") || error.contains("gold"), "{error}");
        // The line taken out, whichever way the file's lines end.
        let missing = BUILT_IN.replacen("        text: \"#ffffff\",", "", 1);
        assert!(read(&missing).unwrap_err().contains("text"));
        let not_a_colour = BUILT_IN.replacen("\"#ffffff\"", "\"white\"", 1);
        assert!(read(&not_a_colour).unwrap_err().contains("white"));
    }

    #[test]
    fn a_colour_reads_in_any_web_form() {
        let close = |a: Color, b: Color| {
            let (a, b) = (a.to_srgba(), b.to_srgba());
            [
                a.red - b.red,
                a.green - b.green,
                a.blue - b.blue,
                a.alpha - b.alpha,
            ]
            .iter()
            .all(|off| off.abs() < 0.01)
        };
        let gold = Color::srgba(1.0, 0.84, 0.3, 1.0);
        for text in [
            "#ffd64c",
            "#FFD64CFF",
            " #ffd64c ",
            "rgb(255, 214, 76)",
            "rgba(255, 214, 76, 1)",
            "rgb(255 214 76 / 100%)",
            "hsl(46, 100%, 65%)",
            "hsla(46, 100%, 65%, 1.0)",
        ] {
            let colour = parse_colour(text).unwrap();
            assert!(close(colour, gold), "{text}: {colour:?}");
        }
        // Alpha, as hex, as a number and as a percentage.
        assert!(close(
            parse_colour("#fff8").unwrap(),
            Color::srgba(1.0, 1.0, 1.0, 0.533)
        ));
        assert!(close(
            parse_colour("#00000073").unwrap(),
            Color::srgba(0.0, 0.0, 0.0, 0.45)
        ));
        assert!(close(
            parse_colour("rgba(0, 0, 0, 45%)").unwrap(),
            Color::srgba(0.0, 0.0, 0.0, 0.45)
        ));
        for bad in [
            "#ffd64",
            "gold",
            "rgb(255, 214)",
            "rgba(1, 2, 3, 4, 5)",
            "(1.0, 0.84, 0.3, 1.0)",
            "",
        ] {
            assert!(parse_colour(bad).is_err(), "{bad}");
        }
    }

    #[test]
    fn a_word_is_filled_in() {
        assert_eq!(
            fill("You came {place}", &[("place", "3rd")]),
            "You came 3rd"
        );
        assert_eq!(
            fill("{count}/{seats} Players", &[("count", "3"), ("seats", "8")]),
            "3/8 Players"
        );
        assert_eq!(fill("Play", &[("place", "3rd")]), "Play");
    }
}
