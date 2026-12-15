//! Land (the game's `land`, since 2026-11-20): the town's 48 plots, whose
//! each is, and what fills the ones nobody who is here has.
//!
//! **The plots** are the planes of the material `plot` in the town's map,
//! which the game reads as the map spawns; the server has no map, and goes
//! by their middles as they are written here ([`HOMES`]), **numbered as
//! Hajun numbered them** (`plotorder.png`, 2026-11-23): the twelve round
//! the pond first, then the next ring, then the outer one, each number a
//! quarter of a turn on from the one before. A plot's number here is that
//! number less one, and **a seat of the town is a plot**: the seat the
//! server gives you ([`Tell::Arrive`](crate::Tell::Arrive)) is the number
//! of your plot, and you arrive in front of it, a little way out from the
//! middle of its front edge, facing it ([`arrival`], [`FRONTS`]; Hajun,
//! 2026-12-05: "right now u spawn in the middle of your plot. i want it to
//! spawn outside ur plot, small margin from the front edge of ur plot in
//! the center, with ur camera facing toward ur land"; in the middle of it,
//! facing the fountain, from 2026-11-20 until then).
//!
//! **A number says which plot, and nothing of who gets it** (Hajun,
//! 2026-11-24: "for the plot numbers, just keep them as a reference number
//! rather than a player joined order placement or land value order ... i
//! just need the numbers so i can later tell you oh plot number ## should
//! be fixed like blah blah, not necessarily for fixed placement"; the day
//! before they were "priority order", and whoever came had the lowest).
//! **Where anything is, is thrown as a channel opens** ("every time, its
//! random location on all the plots, whether its a real player or an npc
//! or a offline real player ... every time a channel is created/launched
//! the plot order is gona be shuffled so the player who joined gona be
//! placed in a random plot location. and their plot location lasts until
//! the channel is closed due to no real player on that channel after a
//! time. and it shuffles on another launch"): an [`Order`], the 48 plots
//! shuffled, and everything below is said of a **place** in it, the plot
//! of the first place being any of the 48.
//!
//! **All 48 were always filled** (Hajun, 2026-11-23: "i want to change it so
//! that at all times, there are 48 plots filled"), until the made-up land
//! was turned off (2026-11-25, [`crate::premade::FILLS`]: "just remove all
//! npc plots and their npcs. keep the ai bots for the offline players tho,
//! and keep offline player plots"): a plot no real person's land fills is
//! bare now, nobody's, with no sign. An [`Estate`] keeps for one channel
//! of the town:
//!
//! * **Whoever is in the channel has a plot**, a channel holding as many
//!   people as there are plots (since 2026-11-24; Hajun: "channel size for
//!   real players should be increased from 16 to 48"; one of the first
//!   sixteen for the day before). Whoever opens it has the first place.
//!   Whoever comes after has the place their own land fills, if it fills
//!   one, with someone of the computer's walking it ("if the real player
//!   joins and there is an npc of them in that channel, then that real
//!   person should just take that npc's plot location"); otherwise the
//!   first place a made-up lot fills, so that no real person's land is
//!   moved for them, and with none of those left the first that real land
//!   fills; and of those, one that nobody is standing on before one that
//!   someone is ("unless there is a real player standing on that plot,
//!   then replace the next"). **It is theirs for as long as they are in
//!   the channel**, wherever they go from it: into a game ("when u go to
//!   minigame, your house should remain there and u should count as
//!   someone who is on that channel"), and for [`GRACE`] seconds after
//!   their connection has gone, a phone's going whenever its app is put
//!   away.
//! * **The rest are filled with the land of people who are not here**,
//!   each as it stood when it was taken up ([`Lot`]): real people's in
//!   the places after the first, the worthiest first by what stands on it
//!   at the shop's prices ([`worth`]: which of it is shown, when there is
//!   more of it than there are plots, and no longer where), and then the
//!   made-up ones ([`crate::premade`]: "if there are still unfilled plots,
//!   fill with fake plots that are premade"), each place its own: bare
//!   plots while those are turned off ([`Lot::shown`]).
//! * **Someone of the computer's walks every plot that nobody of the
//!   channel has** ([`Holder::Minded`]), in its owner's look (since
//!   2026-11-24: "there should be a character for all 48 plot not just the
//!   first 16 ... if theres just 1 real player online in a channel, then
//!   there should be 47 npcs, each on their plot"; the first sixteen for
//!   the day before): every device walks its own (the game's `resident`),
//!   the server only says which plots.
//!
//! A filling stays where it is put for as long as the channel is open:
//! the made-up lot of the place someone takes is gone until they are, and
//! nothing else moves. The channel is closed when the last of it has been
//! gone for [`GRACE`], and whoever opens it next throws the order again.
//!
//! **Nobody's land is in two channels at once** (Hajun, 2026-11-24: "what
//! matters is that there is no duplicate plots across channels (Npc plot
//! duplicates are ok) and thats solveable by when u first join u first
//! check if your plot is present in a certain channel due to another
//! person being on a channel that summoned ur plot, and if its present,
//! just go to that channel and take that land plot"). Whoever keeps the
//! channels sees to it with what an estate says and does: someone coming
//! into the town goes to the channel their land fills a plot of
//! ([`Estate::shows`]) and takes that plot; a channel opens with no land
//! that is in another already, filling a plot or its owner's own
//! ([`Estate::has`]); and whoever is in one channel has nothing in any
//! other ([`Estate::forget`], and [`Estate::leave`] without `kept`),
//! which their group's being elsewhere can make of them. A made-up lot
//! may be in every channel.
//!
//! **A plot's sign says whose land it is: its owner's name, and the word
//! for it they chose** (since later on 2026-12-06; Hajun: "for the plot
//! sign, i actually dont want free text cuz thats a bit risky, so instead
//! the popup will be a uneditable textbox with just "username's " and the
//! next part is a dropdown that is default selected as "land", and u can
//! press the dropdown to change it from "land" to "house" or "shop" or
//! "wonderland" or "island" or "apartment" or "building" or "lounge" or
//! "property""): "Hajun's shop" ([`Place`], [`Sign`]). The owner asks
//! ([`Ask::Place`]), the server keeps it with the account and answers
//! ([`Tell::Signed`]), and it goes to everyone as the rest of a plot does
//! ([`Deed::sign`]), each device saying it in its own words, under
//! whatever name its owner goes by now.
//!
//! From the morning of that day until then a sign could say words of its
//! owner's own instead (Hajun, 2026-12-05: "ur plot's sign ... when u press
//! it, it gives a small popup where it has the current name "username's
//! land" in a textbox and u can edit the whole thing"), held to one rule
//! on both sides ([`sign`]: at most [`SIGN_LINES`] lines of [`SIGN_LINE`]
//! widths, of what the game writes, [`crate::text`], with no common swear
//! word). That is turned off on both sides, as typed chat is ([`WORDS`],
//! `chat::TYPED`), and kept behind the switch.

use bevy::math::{Quat, Vec2, Vec3};
use serde::{Deserialize, Serialize};

use crate::bag::{Paint, Standing, thing};
use crate::text;

/// How many plots the town has, which is how many people a channel of it
/// holds ([`TOWN_SEATS`](crate::TOWN_SEATS)): a plot each. Every one that
/// nobody of the channel has is walked by someone of the computer's.
pub const PLOTS: usize = 48;

/// The middle of each plot across the ground (x and z), in metres, in
/// Hajun's order (`plotorder.png`): his plot 1 is the first. His picture is
/// Blender's top view, its +X to the right and its +Y up (read off the
/// navigation gizmo in its corner, whose ball toward the map is the bare
/// ring Blender draws for -X in a view down an axis), and a point of the
/// map (x, y) in Blender is (-x, y) across the game's ground: his plot 1,
/// right of the pond and just over the street that runs right from it, is
/// at (-90, 25) here. A test of the game's holds these to the map: after
/// an export of the town's map that moves a plot, they have to be written
/// again, and the server deployed.
pub const HOMES: [[f32; 2]; PLOTS] = [
    // 1 to 12: round the pond.
    [-90.0, 25.0],
    [25.0, 90.0],
    [90.0, -25.0],
    [-25.0, -90.0],
    [-25.0, 90.0],
    [90.0, 25.0],
    [25.0, -90.0],
    [-90.0, -25.0],
    [-66.0, 66.0],
    [66.0, 66.0],
    [66.0, -66.0],
    [-66.0, -66.0],
    // 13 to 28: the ring behind them.
    [-125.0, 25.0],
    [25.0, 125.0],
    [125.0, -25.0],
    [-25.0, -125.0],
    [-25.0, 125.0],
    [125.0, 25.0],
    [25.0, -125.0],
    [-125.0, -25.0],
    [-107.385, 64.895],
    [64.895, 107.385],
    [107.385, -64.895],
    [-64.895, -107.385],
    [-64.895, 107.385],
    [107.385, 64.895],
    [64.895, -107.385],
    [-107.385, -64.895],
    // 29 to 48: the outer ring.
    [-160.0, 25.0],
    [25.0, 160.0],
    [160.0, -25.0],
    [-25.0, -160.0],
    [-25.0, 160.0],
    [160.0, 25.0],
    [25.0, -160.0],
    [-160.0, -25.0],
    [-145.5, 80.5],
    [80.5, 145.5],
    [145.5, -80.5],
    [-80.5, -145.5],
    [-80.5, 145.5],
    [145.5, 80.5],
    [80.5, -145.5],
    [-145.5, -80.5],
    [-110.5, 110.5],
    [110.5, 110.5],
    [110.5, -110.5],
    [-110.5, -110.5],
];

/// Which way the front of each plot looks, out over the side its sign
/// stands on, at the street along that side or at the pond, plot by plot
/// as [`HOMES`] has them: in degrees round from the game's +X toward its
/// +Z, so that a front at 0 looks along +X and one at 90 along +Z
/// ([`front`]). The game finds each off the map (its `land`: the side with
/// a street along it that is most toward the pond, or with no street the
/// side most toward the pond), and the server has no map: a test of the
/// game's holds these to the map, as it does the middles, and after an
/// export of the town's map that turns a plot or moves a street they have
/// to be written again, and the server deployed. Each is the plot's own
/// turn ([`crate::house::TURNS`]) and so many quarter turns, and his
/// numbers going round in fours, each four is one front turned a quarter
/// back each time.
pub const FRONTS: [f32; PLOTS] = [
    // 1 to 12: round the pond, all at its ring road.
    0.0, 270.0, 180.0, 90.0, //
    270.0, 180.0, 90.0, 0.0, //
    315.0, 225.0, 135.0, 45.0, //
    // 13 to 28: the ring behind them. The first eight at the streets that
    // run out from the pond, across them from each other; the eight
    // between, with no street, at the pond.
    270.0, 180.0, 90.0, 0.0, //
    0.0, 270.0, 180.0, 90.0, //
    325.0, 235.0, 145.0, 55.0, //
    305.0, 215.0, 125.0, 35.0, //
    // 29 to 48: the outer ring. Eight at those streets, eight at the road
    // round the town's edge, their backs to the pond, and the four at the
    // corners, with no street, at the pond.
    270.0, 180.0, 90.0, 0.0, //
    0.0, 270.0, 180.0, 90.0, //
    150.0, 60.0, 330.0, 240.0, //
    120.0, 30.0, 300.0, 210.0, //
    315.0, 225.0, 135.0, 45.0,
];

/// How far out from the front edge of their plot its holder arrives, in
/// metres (Hajun, 2026-12-05: "small margin from the front edge of ur plot
/// in the center"). Mine: two steps clear of the plot's edge, on the
/// pavement in front of every one of the 48, short of every street (a test
/// of the game's stands someone there on each: ground under them, nothing
/// in their way, no bus's lane), and near enough to begin changing the
/// plot from (the game's `customize::NEAR`, 3 m).
pub const ARRIVES_OUT: f32 = 2.0;

/// How far from the middle of a plot someone may stand and be on it, as
/// far as taking it from under them goes, in metres: its corner, the plot
/// being 24 m square, however it is turned. No two plots are nearer than
/// twice this.
pub const ON_A_PLOT: f32 = 17.0;

/// How long a plot is kept for someone whose connection has gone, as they
/// left it, with nobody of the computer's on it, in seconds: a phone's
/// goes whenever its app is put away, and whoever is back within this
/// finds their land where it was, and so does everyone else. As long as
/// that, a channel nobody is left in stays as it was too. Mine.
pub const GRACE: f64 = 300.0;

/// Which way the front of the plot numbered `plot` looks, across the
/// ground (x and z), one long ([`FRONTS`]). `None` past the town's plots.
pub fn front(plot: usize) -> Option<Vec2> {
    let (sin, cos) = FRONTS.get(plot)?.to_radians().sin_cos();
    Some(Vec2::new(cos, sin))
}

/// Where whoever has the plot numbered `plot` stands on arriving in the
/// town, and which way they face: in front of it, [`ARRIVES_OUT`] out from
/// the middle of its front edge, facing it, so that a camera behind them
/// looks at their land (the words are Hajun's, at [`ARRIVES_OUT`]). The
/// one place for the server and for every device: the server stands
/// whoever it seats there, and a device arrives there offline, back from a
/// game, and wherever the server says no other place. `None` past the
/// town's plots.
pub fn arrival(plot: usize) -> Option<(Vec3, Quat)> {
    let home = Vec2::from(*HOMES.get(plot)?);
    let front = front(plot)?;
    let at = home + front * (crate::house::PLOT_HALF + ARRIVES_OUT);
    // A turn of this much about the upright points -Z back along the
    // front, at the plot.
    Some((Vec3::new(at.x, 0.0, at.y), Quat::from_rotation_y(front.x.atan2(front.y))))
}

/// How many lines a sign's board has room for (Hajun: "max 2 lines"), and
/// how wide each may be, in widths ([`text::length`]: a Hangul syllable is
/// two). Mine, by the board: the words that every sign begins with are a
/// name and "'s" on its first line, 18 widths for the longest name there
/// is ([`crate::profile::LONGEST`]), which is what the board has always
/// had to take; a line of eighteen of the widest letter there is fills it
/// from side to side with letters five centimetres tall, on a board 1.3 m
/// wide (a test of the game's draws it), and anything longer would only be
/// drawn smaller still.
pub const SIGN_LINES: usize = 2;
pub const SIGN_LINE: usize = 18;

/// Why a sign cannot say what was asked ([`sign`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Unwritten {
    /// There is more of it than the board has room for: more lines than
    /// [`SIGN_LINES`], or a line wider than [`SIGN_LINE`].
    Long,
    /// It has a common swear word in it ([`text::swears`]), as a name may
    /// not.
    Rude,
}

/// `words` as a sign may say them, for the box they are typed into and for
/// the server, which takes nothing a device says of them on trust: each
/// line of them (a new line between two) cleaned as anything written is
/// ([`text::clean`]: its letters put together, what the game does not
/// write left out, the spaces round it trimmed) and a line with nothing
/// left in it left out; `Ok(None)` with nothing left at all, which is the
/// sign as every sign begins, saying whose land it is; refused with more
/// lines than [`SIGN_LINES`], a line wider than [`SIGN_LINE`], or a common
/// swear word on a line or across the two as they are read, one after the
/// other. What it gives back it gives back again, cleaned twice or once.
pub fn sign(words: &str) -> Result<Option<String>, Unwritten> {
    let lines: Vec<String> = words.split('\n').map(text::clean).filter(|line| !line.is_empty()).collect();
    if lines.is_empty() {
        return Ok(None);
    }
    if lines.len() > SIGN_LINES || lines.iter().any(|line| text::length(line) > SIGN_LINE) {
        return Err(Unwritten::Long);
    }
    if text::swears(&lines.join(" ")) {
        return Err(Unwritten::Rude);
    }
    Ok(Some(lines.join("\n")))
}

/// Whether a sign may say words of its owner's own ([`sign`], [`Ask::Sign`],
/// [`Sign::Words`]): from the morning of 2026-12-06, and not since later
/// that day (Hajun: "for the plot sign, i actually dont want free text cuz
/// thats a bit risky"). Off on both sides, as typed chat is
/// (`chat::TYPED`): the server lets no words through and has a sign say
/// none it kept, and the device's box for them is not put up; what does
/// all that is kept behind it.
pub const WORDS: bool = false;

/// The word after its owner's name on a plot's sign (since later on
/// 2026-12-06), "Hajun's shop": Hajun's nine, in his order, which the box
/// your sign is changed in drops down ("default selected as "land"").
/// Each device says it in its own words (`words.land.places`); what goes
/// between them is which it is, and what is kept, by the server
/// (`players.place`) and by a device offline, its [`Place::key`].
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug, Default)]
pub enum Place {
    #[default]
    Land,
    House,
    Shop,
    Wonderland,
    Island,
    Apartment,
    Building,
    Lounge,
    Property,
}

impl Place {
    /// Every one, in Hajun's order.
    pub const ALL: [Place; 9] = [
        Place::Land,
        Place::House,
        Place::Shop,
        Place::Wonderland,
        Place::Island,
        Place::Apartment,
        Place::Building,
        Place::Lounge,
        Place::Property,
    ];

    /// What it is kept as: Hajun's word for it.
    pub fn key(self) -> &'static str {
        match self {
            Place::Land => "land",
            Place::House => "house",
            Place::Shop => "shop",
            Place::Wonderland => "wonderland",
            Place::Island => "island",
            Place::Apartment => "apartment",
            Place::Building => "building",
            Place::Lounge => "lounge",
            Place::Property => "property",
        }
    }

    /// The one kept as `key`, if any is.
    pub fn from_key(key: &str) -> Option<Place> {
        Self::ALL.into_iter().find(|place| place.key() == key)
    }
}

/// What a plot's sign says (since later on 2026-12-06): whose land it is, by
/// its owner's name and the word for it they chose ([`Place`]), "Hajun's
/// land" as every sign begins; or, while signs may be written on
/// ([`WORDS`], off), words of its owner's own, as [`sign`] gives them back.
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Sign {
    Says(Place),
    Words(String),
}

impl Default for Sign {
    fn default() -> Self {
        Sign::Says(Place::Land)
    }
}

impl Sign {
    /// What a sign kept from before says now, read back by the server as it
    /// starts and by a device offline: words of its owner's own held to the
    /// rule again ([`sign`]), and none while signs may not be written on
    /// ([`WORDS`]); in place of what may not be said, whose land it is, as
    /// every sign begins.
    pub fn as_kept(self) -> Sign {
        match self {
            Sign::Words(words) if WORDS => sign(&words).ok().flatten().map_or_else(Sign::default, Sign::Words),
            Sign::Words(_) => Sign::default(),
            says => says,
        }
    }
}

/// What a device asks about land (since 2026-12-06).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Ask {
    /// Write this on the sign of my plot (the morning of 2026-12-06): its
    /// lines, a new line between two, or nothing, for it to say whose land
    /// it is again, as every sign begins. Only while signs may be written
    /// on ([`WORDS`], off since later that day): the server does nothing
    /// with it otherwise and answers nothing, as with a line of chat typed.
    /// It is my own sign and nobody else's, there being no way to name
    /// another. The server goes by the rule ([`sign`]) whatever the
    /// device's box let through, keeps it with my account, tells everyone
    /// in my channel ([`Deed::sign`]), and answers ([`Tell::Signed`]).
    Sign(String),
    /// The sign of my plot is to say this word after my name (since later
    /// on 2026-12-06): mine and nobody else's, kept with my account, told
    /// to everyone in my channel ([`Deed::sign`]) and answered
    /// ([`Tell::Signed`]).
    Place(Place),
}

/// What the server tells a device about land (since 2026-12-06).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub enum Tell {
    /// What came of [`Ask::Place`] (or of [`Ask::Sign`]): what your sign
    /// says now, as it is kept, or why it cannot say what was asked, and
    /// says what it said. For the box to go, or to say why not.
    Signed(Result<Sign, Unwritten>),
}

/// The plot someone standing `at`, across the ground, is on, if any
/// ([`ON_A_PLOT`]).
pub fn plot_at(at: Vec2) -> Option<usize> {
    HOMES.iter().position(|&home| Vec2::from(home).distance(at) <= ON_A_PLOT)
}

/// What a plot is worth: what stands on it, each thing at what the shop
/// sells one for (Hajun, 2026-11-23: "land valuation (total sum or placed
/// asset's buy price)"), in coins: one sold for gems at what its rarity
/// costs in coins (`Thing::worth`). Nothing, for nothing standing. **Its
/// house is worth what its floors cost to unlock** since 2026-12-06
/// (`bag::floors_worth`: one floor nothing, three 4,000, ten 294,000),
/// whatever one was once bought for, a house being a setting of the plot
/// now and its floors the only thing of it that is paid for (the
/// integrator's call, built in `Thing::worth`).
pub fn worth(stands: &[Standing]) -> u32 {
    stands
        .iter()
        .filter_map(|stood| thing(&stood.kind))
        .fold(0u32, |sum, thing| sum.saturating_add(thing.worth()))
}

/// The accounts the made-up lots go under ([`crate::premade`]): this and
/// the 47 after it, the plot's number added. No real account is one of
/// them: the database counts accounts up from 1, and a server run without
/// one takes the hash of a device's own bytes.
pub const PREMADE: u64 = 0x5052_454D_4144_0000;

/// Whether `who` is one of the made-up owners.
pub fn is_premade(who: u64) -> bool {
    (PREMADE..PREMADE + PLOTS as u64).contains(&who)
}

/// Someone's land as it stood when it was taken up to fill a plot: whose,
/// what they go by and how they look, for whoever of the computer's walks
/// it, and what stands on it, with what of that is painted.
#[derive(Clone, PartialEq, Debug)]
pub struct Lot {
    pub who: u64,
    pub name: String,
    pub look: String,
    pub stands: Vec<Standing>,
    pub paints: Vec<Paint>,
}

impl Lot {
    /// What it is worth ([`worth`]).
    pub fn worth(&self) -> u32 {
        worth(&self.stands)
    }

    /// Whether it is one of the made-up ones.
    pub fn premade(&self) -> bool {
        is_premade(self.who)
    }

    /// Whether a plot it fills is told of and shown: real land always, and
    /// made-up land while that fills plots ([`crate::premade::FILLS`]).
    /// A place filled with a made-up lot that is not shown is a bare plot,
    /// nobody's: no sign on it, nothing standing and nobody walking it.
    pub fn shown(&self) -> bool {
        crate::premade::FILLS || !self.premade()
    }
}

/// Who is on a plot, as a device is told of it ([`Deed`]).
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Holder {
    /// Its owner, who is in your channel of the town and in the town now.
    Here,
    /// Its owner, who is in your channel and away from the town: in a
    /// game, at home, or gone a moment ago ([`GRACE`]). Nobody walks it.
    Away,
    /// Nobody who is here: someone of the computer's walks it under its
    /// owner's name, each device its own (the game's `resident`).
    Minded,
    /// Nobody at all: what stands on it, and its sign. Said of nothing
    /// since 2026-11-24, every plot having someone; the plots past the
    /// first sixteen that nobody of the channel had, for the day before.
    /// Kept for the apps that know it.
    Nobody,
}

/// One plot of your channel of the town, as the server says whose it is
/// ([`Tell::Plots`](crate::Tell::Plots)): its number ([`HOMES`]); whose, by
/// their [`Member::id`](crate::Member::id), or by a made-up owner's
/// ([`PREMADE`]); the name on its sign, and the look of whoever walks it;
/// who is on it; and what its owner has written on its sign, if anything.
/// What stands on it comes as what stands on anyone's plot does
/// ([`bag::Tell::Theirs`](crate::bag::Tell::Theirs), by `who`).
#[derive(Serialize, Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Deed {
    pub plot: u8,
    pub who: u64,
    pub name: String,
    pub look: String,
    pub holder: Holder,
    /// What its sign says ([`Sign`], since 2026-12-06): whose land it is,
    /// by the name its owner has now (`name`) and the word they chose, in
    /// the words of whoever's device reads it ("land", as every sign
    /// begins); or, while signs may be written on ([`WORDS`], off), words
    /// its owner wrote themselves. Whoever keeps the channels puts it on
    /// ([`Estate::deeds`] knows nobody's).
    pub sign: Sign,
}

/// The order the plots of a channel are taken in, thrown afresh as the
/// channel opens (the module's own account has Hajun's words): `place`,
/// counted from 0, has the plot [`Order::plot`] says. Whoever opens the
/// channel has the first place, real people's land the places after it,
/// and each made-up lot its own place, so that every one of them stands
/// somewhere else from one opening of a channel to the next.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Order([u8; PLOTS]);

impl Order {
    /// The plots by their numbers, the first place plot 1's: what the
    /// tests go by, and a scripted run of the game.
    pub fn numbered() -> Self {
        Self(std::array::from_fn(|place| place as u8))
    }

    /// The plots shuffled by `seed`, every plot as likely as any other in
    /// every place.
    pub fn thrown(seed: u64) -> Self {
        let mut order = Self::numbered();
        let mut state = seed;
        for last in (1..PLOTS).rev() {
            state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
            let mut dice = state;
            dice = (dice ^ (dice >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            dice = (dice ^ (dice >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            dice ^= dice >> 31;
            order.0.swap(last, (dice % (last as u64 + 1)) as usize);
        }
        order
    }

    /// The plot of `place`.
    pub fn plot(&self, place: usize) -> usize {
        usize::from(self.0[place % PLOTS])
    }

    /// The place `plot` has.
    pub fn place(&self, plot: usize) -> Option<usize> {
        self.0.iter().position(|&has| usize::from(has) == plot)
    }
}

/// The plots this device fills by itself, with no server to say, in the
/// `order` it has thrown: none since the made-up land fills nothing
/// ([`crate::premade::FILLS`]), there being no real person's land without
/// a server; and while it does, every one but `mine` ([`made_up_deeds`]).
pub fn offline_deeds(mine: usize, order: &Order) -> Vec<Deed> {
    if !crate::premade::FILLS {
        return Vec::new();
    }
    made_up_deeds(mine, order)
}

/// Every plot but `mine` in `order`, each place with its own made-up lot
/// ([`crate::premade::lot`]) and someone walking it.
fn made_up_deeds(mine: usize, order: &Order) -> Vec<Deed> {
    let mut deeds: Vec<Deed> = (0..PLOTS)
        .filter(|&place| order.plot(place) != mine)
        .map(|place| {
            let lot = crate::premade::lot(place);
            Deed {
                plot: order.plot(place) as u8,
                who: lot.who,
                name: lot.name,
                look: lot.look,
                holder: Holder::Minded,
                sign: Sign::default(),
            }
        })
        .collect();
    deeds.sort_by_key(|deed| deed.plot);
    deeds
}

/// What is on one place of a channel.
#[derive(Clone, PartialEq, Debug)]
enum Slot {
    /// Someone's who is in the channel: in the town, or `away` from it in
    /// a game or at home.
    Held { who: u64, away: bool },
    /// Someone's whose connection went at `since`, as they left it.
    Left { lot: Lot, since: f64 },
    /// Nobody's who is in the channel: filled with this.
    Filled(Lot),
}

/// The plots of one channel of the town: who of the channel has which, and
/// what fills the rest (the module's own account says how). It knows
/// nothing of the world: whoever keeps one says who comes and goes, and
/// when ([`Estate::join`], [`Estate::away`], [`Estate::leave`],
/// [`Estate::tick`]), and asks whose each plot is ([`Estate::deeds`]) and
/// what stands on those nobody here has ([`Estate::lot`]). **What it is
/// asked and what it answers is always a plot, by its number; what it
/// keeps is by place** ([`Order`]).
#[derive(Clone, PartialEq, Debug)]
pub struct Estate {
    /// What is on each place.
    slots: Vec<Slot>,
    /// Real people's land that fills no plot just now, the worthiest
    /// first.
    spare: Vec<Lot>,
    /// The places that have been filled with something else since that
    /// was last asked ([`Estate::take_news`]).
    news: Vec<usize>,
    /// Which plot each place is, as thrown when the channel opened.
    order: Order,
}

impl Estate {
    /// A channel as `first` comes into it, with nobody else in it, its
    /// plots taken in `order`: theirs is the first place, and the rest are
    /// filled with `lots`, real people's land that has anything standing
    /// on it, the worthiest first, and then with the made-up ones. Worked
    /// out now, and as it is for as long as anyone is in the channel.
    pub fn open(first: u64, lots: Vec<Lot>, order: Order) -> Self {
        let mut spare: Vec<Lot> = Vec::new();
        for lot in lots {
            let known = spare.iter().any(|other| other.who == lot.who);
            if lot.who != first && !lot.premade() && !lot.stands.is_empty() && !known {
                spare.push(lot);
            }
        }
        spare.sort_by_key(rank);
        let mut filling = spare.into_iter();
        let slots = (0..PLOTS)
            .map(|place| match place {
                0 => Slot::Held { who: first, away: false },
                _ => Slot::Filled(filling.next().unwrap_or_else(|| crate::premade::lot(place))),
            })
            .collect();
        Self {
            slots,
            spare: filling.collect(),
            news: Vec::new(),
            order,
        }
    }

    /// The place `who` has, in the channel or gone from it a moment ago.
    fn place_of(&self, who: u64) -> Option<usize> {
        self.slots.iter().position(|slot| match slot {
            Slot::Held { who: holder, .. } => *holder == who,
            Slot::Left { lot, .. } => lot.who == who,
            Slot::Filled(_) => false,
        })
    }

    /// The plot `who` has, in the channel or gone from it a moment ago.
    pub fn plot_of(&self, who: u64) -> Option<usize> {
        self.place_of(who).map(|place| self.order.plot(place))
    }

    /// How many are in the channel, those gone a moment ago among them.
    pub fn count(&self) -> usize {
        self.slots.iter().filter(|slot| !matches!(slot, Slot::Filled(_))).count()
    }

    /// How many more it has room for: someone to every plot.
    pub fn room(&self) -> usize {
        PLOTS.saturating_sub(self.count())
    }

    /// Whether nobody is left in it, nor anyone it is kept for: a channel
    /// to be worked out afresh, in an order thrown again, by whoever comes
    /// into it next.
    pub fn deserted(&self) -> bool {
        self.count() == 0
    }

    /// Whether the land of `who` fills a plot here, someone of the
    /// computer's walking it: the plot that is theirs if they come.
    pub fn shows(&self, who: u64) -> bool {
        self.slots.iter().any(|slot| matches!(slot, Slot::Filled(lot) if lot.who == who))
    }

    /// Whether anything of `who` is here: a plot they have, or one kept
    /// for them, or their land filling one.
    pub fn has(&self, who: u64) -> bool {
        self.place_of(who).is_some() || self.shows(who)
    }

    /// `who` comes into the channel, or back to it: the plot they have.
    /// The one they had, if they never left, or left a moment ago; else
    /// the one their own land fills, if it fills one; else the first place
    /// a made-up lot fills, which is gone until they are, and with none of
    /// those the first that real land fills, which goes among the spare;
    /// and a plot nobody stands on (`busy`) before one somebody does.
    /// `None` with the channel full.
    pub fn join(&mut self, who: u64, busy: impl Fn(usize) -> bool) -> Option<usize> {
        if let Some(place) = self.place_of(who) {
            self.slots[place] = Slot::Held { who, away: false };
            return Some(self.order.plot(place));
        }
        if self.room() == 0 {
            return None;
        }
        let theirs = |slot: &Slot| matches!(slot, Slot::Filled(lot) if lot.who == who);
        let place = match self.slots.iter().position(theirs) {
            Some(own) => own,
            None => {
                let free = |place: usize| match &self.slots[place] {
                    Slot::Filled(lot) => Some((busy(self.order.plot(place)), !lot.premade(), place)),
                    _ => None,
                };
                (0..PLOTS).filter_map(free).min()?.2
            }
        };
        // Their own land fills nothing while they are here themselves.
        self.spare.retain(|lot| lot.who != who);
        let was = std::mem::replace(&mut self.slots[place], Slot::Held { who, away: false });
        if let Slot::Filled(lot) = was
            && lot.who != who
        {
            self.set_aside(lot);
        }
        self.settle(Vec::new());
        Some(self.order.plot(place))
    }

    /// `who`, of the channel, has gone from the town into a game or home
    /// (`away`), or is back in it: their plot is theirs all the while.
    /// Whether that changed anything.
    pub fn away(&mut self, who: u64, away: bool) -> bool {
        for slot in &mut self.slots {
            if let Slot::Held { who: holder, away: was } = slot
                && *holder == who
                && *was != away
            {
                *was = away;
                return true;
            }
        }
        false
    }

    /// `who` is gone from the channel at `now`, their land as they leave
    /// it being `lot`. With `kept`, their connection has gone: the plot is
    /// kept as it is for [`GRACE`] ([`Estate::tick`]). Without, they are
    /// in another channel now, and nothing of theirs is in two at once:
    /// the plot is filled with something else straight away (with their
    /// own land, for the day before 2026-11-24). The plot it was.
    pub fn leave(&mut self, who: u64, lot: Option<Lot>, now: f64, kept: bool) -> Option<usize> {
        let place = self.slots.iter().position(|slot| matches!(slot, Slot::Held { who: holder, .. } if *holder == who))?;
        match lot {
            Some(lot) if kept => self.slots[place] = Slot::Left { lot, since: now },
            _ => self.settle(vec![place]),
        }
        Some(self.order.plot(place))
    }

    /// Lets go, at `now`, of every plot kept longer than [`GRACE`] for
    /// someone whose connection went: filled with their land from here on,
    /// with someone of the computer's on it, or, with nothing standing on
    /// it, with something else. Whether any was.
    pub fn tick(&mut self, now: f64) -> bool {
        self.tick_within(now, GRACE)
    }

    /// As [`Estate::tick`], a plot being kept `grace` seconds: the server
    /// run to try out what becomes of someone who is back after theirs was
    /// let go of keeps them a few seconds (its `RT_LAND_GRACE`), so that
    /// nobody waits five minutes to see it.
    pub fn tick_within(&mut self, now: f64, grace: f64) -> bool {
        let mut bare = Vec::new();
        let mut changed = false;
        for (place, slot) in self.slots.iter_mut().enumerate() {
            let Slot::Left { lot, since } = slot else {
                continue;
            };
            if now - *since <= grace {
                continue;
            }
            changed = true;
            if lot.stands.is_empty() {
                bare.push(place);
            } else {
                *slot = Slot::Filled(lot.clone());
            }
        }
        // Still theirs to look at until something else is put there.
        for &place in &bare {
            self.slots[place] = Slot::Filled(crate::premade::lot(place));
        }
        self.settle(bare);
        changed
    }

    /// The account `who` is no more, or they are in another channel now:
    /// their land fills nothing here from here on, and no plot is kept
    /// for them. Whether that changed anything.
    pub fn forget(&mut self, who: u64) -> bool {
        let spare = self.spare.len();
        self.spare.retain(|lot| lot.who != who);
        let bare: Vec<usize> = (0..self.slots.len())
            .filter(|&place| match &self.slots[place] {
                Slot::Left { lot, .. } | Slot::Filled(lot) => lot.who == who,
                Slot::Held { .. } => false,
            })
            .collect();
        for &place in &bare {
            self.slots[place] = Slot::Filled(crate::premade::lot(place));
        }
        let changed = !bare.is_empty() || self.spare.len() != spare;
        self.settle(bare);
        changed
    }

    /// Puts `lot`, real land that fills nothing now, among the spare, the
    /// worthiest first.
    fn set_aside(&mut self, lot: Lot) {
        if lot.premade() || self.spare.iter().any(|other| other.who == lot.who) {
            return;
        }
        let at = self.spare.partition_point(|other| rank(other) <= rank(&lot));
        self.spare.insert(at, lot);
    }

    /// Fills each of the `bare` places, with the worthiest spare land or,
    /// with none, the place's own made-up lot; then has real people's land
    /// shown before any made-up one, the worthiest spare going to the
    /// first place a made-up one fills; and, with no made-up one left to
    /// give way, has the worthiest shown, a spare one taking the place of
    /// the least of those that fill one if it is worth more.
    fn settle(&mut self, mut bare: Vec<usize>) {
        bare.sort_unstable();
        for place in bare {
            let lot = if self.spare.is_empty() { crate::premade::lot(place) } else { self.spare.remove(0) };
            self.slots[place] = Slot::Filled(lot);
            self.news.push(place);
        }
        while !self.spare.is_empty() {
            let made_up = self.slots.iter().position(|slot| matches!(slot, Slot::Filled(lot) if lot.premade()));
            let Some(place) = made_up else {
                break;
            };
            self.slots[place] = Slot::Filled(self.spare.remove(0));
            self.news.push(place);
        }
        loop {
            let least = self
                .slots
                .iter()
                .enumerate()
                .filter_map(|(place, slot)| match slot {
                    Slot::Filled(lot) => Some((place, lot.worth())),
                    _ => None,
                })
                .min_by_key(|&(place, worth)| (worth, std::cmp::Reverse(place)));
            let (Some(best), Some((place, worth))) = (self.spare.first(), least) else {
                break;
            };
            if best.worth() <= worth {
                break;
            }
            let was = std::mem::replace(&mut self.slots[place], Slot::Filled(self.spare.remove(0)));
            if let Slot::Filled(lot) = was {
                self.set_aside(lot);
            }
            self.news.push(place);
        }
        self.news.sort_unstable();
        self.news.dedup();
    }

    /// The plots filled with something else since this was last asked,
    /// each once, by number: whoever is in the channel is to be told what
    /// stands on each now ([`Estate::lot`]).
    pub fn take_news(&mut self) -> Vec<usize> {
        let mut plots: Vec<usize> = std::mem::take(&mut self.news).into_iter().map(|place| self.order.plot(place)).collect();
        plots.sort_unstable();
        plots
    }

    /// Whether any plot has been filled with something else since that was
    /// last asked.
    pub fn has_news(&self) -> bool {
        !self.news.is_empty()
    }

    /// The land that fills `plot`, or is kept on it for someone who went a
    /// moment ago: none on a plot someone of the channel has, whose own
    /// bag says what stands there.
    pub fn lot(&self, plot: usize) -> Option<&Lot> {
        self.any_lot(plot).filter(|lot| lot.shown())
    }

    /// The land that fills `plot`, as [`Estate::lot`], or the made-up lot
    /// of its place where that is not shown ([`Lot::shown`]).
    fn any_lot(&self, plot: usize) -> Option<&Lot> {
        match self.slots.get(self.order.place(plot)?)? {
            Slot::Left { lot, .. } | Slot::Filled(lot) => Some(lot),
            Slot::Held { .. } => None,
        }
    }

    /// Whose land is on `plot`, to be visited and rated
    /// (`crate::house`, since 2026-11-27): whoever of the channel has it,
    /// here or away, or had it a moment ago, or whose land fills it. Real
    /// land alone: a made-up lot, shown or not, is nobody's.
    pub fn owner(&self, plot: usize) -> Option<u64> {
        match self.slots.get(self.order.place(plot)?)? {
            Slot::Held { who, .. } => Some(*who),
            Slot::Left { lot, .. } => Some(lot.who),
            Slot::Filled(lot) if !lot.premade() => Some(lot.who),
            Slot::Filled(_) => None,
        }
    }

    /// Everyone of the channel who has a plot and has not gone: each
    /// plot, whose, and whether they are away from the town.
    pub fn held(&self) -> impl Iterator<Item = (usize, u64, bool)> + '_ {
        self.slots.iter().enumerate().filter_map(|(place, slot)| match slot {
            Slot::Held { who, away } => Some((self.order.plot(place), *who, *away)),
            _ => None,
        })
    }

    /// Whose every plot is, as a device is told ([`Deed`]), by the plots'
    /// numbers, given the name and the look of someone of the channel
    /// (`known`: whoever is not is left out until they are). A bare plot,
    /// one whose made-up lot is not shown ([`Lot::shown`]), is nobody's,
    /// and left out: no sign stands on it and nobody walks it. What anyone
    /// has written on their sign is not an estate's to know ([`Deed::sign`],
    /// `None` on every one here): it is their account's, wherever their
    /// land is, and whoever keeps the channels puts it on.
    pub fn deeds(&self, known: impl Fn(u64) -> Option<(String, String)>) -> Vec<Deed> {
        self.deeds_of(known, Lot::shown)
    }

    /// Whose every plot is, as [`Estate::deeds`], the land that fills one
    /// told of where `shown` says.
    fn deeds_of(&self, known: impl Fn(u64) -> Option<(String, String)>, shown: impl Fn(&Lot) -> bool) -> Vec<Deed> {
        let mut deeds: Vec<Deed> = self
            .slots
            .iter()
            .enumerate()
            .filter_map(|(place, slot)| {
                let (who, (name, look), holder) = match slot {
                    Slot::Held { who, away } => (*who, known(*who)?, if *away { Holder::Away } else { Holder::Here }),
                    Slot::Left { lot, .. } => (lot.who, (lot.name.clone(), lot.look.clone()), Holder::Away),
                    Slot::Filled(lot) if shown(lot) => (lot.who, (lot.name.clone(), lot.look.clone()), Holder::Minded),
                    Slot::Filled(_) => return None,
                };
                Some(Deed {
                    plot: self.order.plot(place) as u8,
                    who,
                    name,
                    look,
                    holder,
                    sign: Sign::default(),
                })
            })
            .collect();
        deeds.sort_by_key(|deed| deed.plot);
        deeds
    }
}

/// What land is ranked by: the worthiest first, and of two worth the
/// same, the older account.
fn rank(lot: &Lot) -> (std::cmp::Reverse<u32>, u64) {
    (std::cmp::Reverse(lot.worth()), lot.who)
}

#[cfg(test)]
mod tests {
    use bevy::math::Vec3Swizzles;

    use super::*;
    use crate::At;

    /// Real land of `who` with `chairs` cafe chairs on it, fifty coins
    /// each.
    fn land(who: u64, chairs: usize) -> Lot {
        Lot {
            who,
            name: format!("Person {who}"),
            look: "girl".into(),
            stands: (0..chairs)
                .map(|n| Standing {
                    id: n as u32 + 1,
                    kind: "cafechair".into(),
                    at: At::Ground {
                        x: n as f32,
                        y: 0.0,
                        z: 0.0,
                        yaw: 0.0,
                    },
                })
                .collect(),
            paints: Vec::new(),
        }
    }

    /// Whose every plot is, made-up land told of as if it filled plots
    /// ([`crate::premade::FILLS`]), which is what the rules below are
    /// said of: it is where nobody's land is, shown or not.
    fn whose(estate: &Estate) -> Vec<u64> {
        all_deeds(estate, |who| Some((format!("Person {who}"), "boy".into()))).iter().map(|deed| deed.who).collect()
    }

    fn all_deeds(estate: &Estate, known: impl Fn(u64) -> Option<(String, String)>) -> Vec<Deed> {
        estate.deeds_of(known, |_| true)
    }

    fn nobody_standing(_: usize) -> bool {
        false
    }

    #[test]
    fn the_plots_are_in_hajun_s_order_each_a_quarter_turn_on_from_the_one_before() {
        // Forty-eight, no two the same, none nearer another than someone
        // standing on one could be on both.
        for (a, home) in HOMES.iter().enumerate() {
            for other in &HOMES[a + 1..] {
                assert!(Vec2::from(*home).distance(Vec2::from(*other)) >= 2.0 * ON_A_PLOT, "{home:?} and {other:?}");
            }
        }
        // His numbers go round in fours: 1, 2, 3, 4 are one plot turned a
        // quarter each time, and so on.
        for four in HOMES.chunks(4) {
            for pair in four.windows(2) {
                assert!(Vec2::from(pair[1]).distance(Vec2::new(pair[0][1], -pair[0][0])) < 1e-3, "{pair:?}");
            }
        }
        // The twelve round the pond first, then the next ring, then the
        // outer one.
        let out = |plot: usize| Vec2::from(HOMES[plot]).length();
        assert!((0..12).all(|plot| out(plot) < 95.0));
        assert!((12..28).all(|plot| (120.0..130.0).contains(&out(plot))));
        assert!((28..48).all(|plot| out(plot) > 150.0));
        assert_eq!(HOMES[0], [-90.0, 25.0]);
        assert_eq!(plot_at(Vec2::new(-80.0, 30.0)), Some(0));
        assert_eq!(plot_at(Vec2::new(25.0, 100.0)), Some(1));
        assert_eq!(plot_at(Vec2::ZERO), None);
    }

    #[test]
    fn whoever_has_a_plot_arrives_in_front_of_the_middle_of_its_front_edge_facing_it() {
        use crate::house::{PLOT_HALF, TURNS, on_plot, plot_under};
        for plot in 0..PLOTS {
            let home = Vec2::from(HOMES[plot]);
            let front = front(plot).unwrap();
            // A front looks out over one of the plot's four sides: the
            // plot's own turn and whole quarter turns.
            let quarters = (FRONTS[plot] - TURNS[plot]) / 90.0;
            assert!((quarters - quarters.round()).abs() < 1e-4, "plot {}: {} against {}", plot + 1, FRONTS[plot], TURNS[plot]);
            assert!((0.0..360.0).contains(&FRONTS[plot]) && (front.length() - 1.0).abs() < 1e-5);
            let (at, turn) = arrival(plot).unwrap();
            // Out from the middle of the front edge, square to it: the
            // edge's middle is on the plot, and a step out from it is not.
            let edge = home + front * PLOT_HALF;
            assert!(on_plot(plot, edge - front * 0.01) && !on_plot(plot, edge + front * 0.01), "plot {}", plot + 1);
            assert!(at.xz().distance(edge + front * ARRIVES_OUT) < 1e-3 && at.y == 0.0, "plot {}", plot + 1);
            assert!((at.xz().distance(home) - (PLOT_HALF + ARRIVES_OUT)).abs() < 1e-3);
            // Off the plot, and off every other; by it, as far as a plot
            // being taken from under someone goes.
            assert_eq!(plot_under(at.xz()), None, "plot {}", plot + 1);
            assert_eq!(plot_at(at.xz()), Some(plot));
            // Facing the plot: straight at its middle.
            let ahead = (turn * Vec3::NEG_Z).xz();
            assert!(ahead.distance((home - at.xz()).normalize()) < 1e-4, "plot {}: facing {ahead}", plot + 1);
        }
        // His numbers go round in fours, and so do the fronts: each a
        // quarter turn back from the one before, as the plots are.
        for four in 0..PLOTS / 4 {
            for nth in 0..3 {
                let (a, b) = (front(four * 4 + nth).unwrap(), front(four * 4 + nth + 1).unwrap());
                assert!(b.distance(Vec2::new(a.y, -a.x)) < 1e-4, "plots {} and {}", four * 4 + nth + 1, four * 4 + nth + 2);
            }
        }
        // His plot 1, right of the pond in his picture: its front looks at
        // the pond's ring road, along the game's +X, and its holder
        // arrives two metres out from that edge, looking back at it.
        let (at, turn) = arrival(0).unwrap();
        assert_eq!(at, Vec3::new(-76.0, 0.0, 25.0));
        assert!((turn * Vec3::NEG_Z).distance(Vec3::NEG_X) < 1e-5);
        assert!(arrival(PLOTS).is_none() && front(PLOTS).is_none());
    }

    #[test]
    fn a_plot_is_its_holder_s_or_its_filler_s_to_visit_and_a_made_up_one_nobody_s() {
        // One of the channel, the land of two who are not, and made-up
        // land on the rest.
        let mut estate = Estate::open(7, vec![land(20, 3), land(30, 1)], Order::numbered());
        assert_eq!(estate.owner(0), Some(7), "the holder's");
        let owners: Vec<Option<u64>> = (0..PLOTS).map(|plot| estate.owner(plot)).collect();
        assert!(owners.contains(&Some(20)) && owners.contains(&Some(30)));
        assert_eq!(owners.iter().filter(|owner| owner.is_some()).count(), 3, "the made-up lots are nobody's");
        // Gone a moment ago, it is still theirs; and someone coming takes
        // the land of who is not here, which is then theirs.
        estate.leave(7, Some(land(7, 2)), 10.0, true);
        assert_eq!(estate.owner(0), Some(7));
        let plot = estate.join(9, nobody_standing).unwrap();
        assert_eq!(estate.owner(plot), Some(9));
        assert_eq!(estate.owner(PLOTS), None);
    }

    #[test]
    fn land_is_worth_what_stands_on_it_at_the_shop_s_prices() {
        assert_eq!(worth(&[]), 0);
        // Three cafe chairs, 1,000 each since 2026-12-15 (Hajun's list:
        // Uncommon, and its prices), and a street lamp, Epic, 5,000.
        assert_eq!(land(1, 3).worth(), 3_000);
        let mut lamp = land(2, 1);
        lamp.stands[0].kind = crate::bag::LAMP.into();
        assert_eq!(lamp.worth(), 5_000);
        // What there is no such thing as is worth nothing.
        lamp.stands[0].kind = "a_castle".into();
        assert_eq!(lamp.worth(), 0);
    }

    #[test]
    fn a_channel_opens_with_its_first_in_the_first_place_and_the_worthiest_land_after() {
        // Land with nothing on it fills nothing, nor the newcomer's own.
        let lots = vec![land(5, 1), land(6, 4), land(7, 0), land(8, 2), land(9, 4), land(1, 30)];
        let estate = Estate::open(1, lots, Order::numbered());
        let whose = whose(&estate);
        assert_eq!(whose.len(), PLOTS);
        // The worthiest first, the older account of two worth the same.
        assert_eq!(&whose[..5], &[1, 6, 9, 8, 5]);
        // Then the made-up ones, each place its own.
        for (plot, who) in whose.iter().enumerate().skip(5) {
            assert_eq!(*who, PREMADE + plot as u64);
        }
        assert_eq!((estate.count(), estate.room()), (1, PLOTS - 1));
        // Someone walks every plot that nobody here has: 47 of them, with
        // one person in the channel.
        let deeds = all_deeds(&estate, |_| Some(("Hajun".into(), "boy".into())));
        assert_eq!(deeds[0].holder, Holder::Here);
        assert!(deeds[1..].iter().all(|deed| deed.holder == Holder::Minded));
        assert_eq!((deeds[1].name.as_str(), deeds[1].look.as_str()), ("Person 6", "girl"));
        // Someone of the channel whose name is not known yet is left out.
        assert_eq!(all_deeds(&estate, |_| None).len(), PLOTS - 1);
        // What stands on a plot nobody here has is the land's own.
        assert_eq!(estate.lot(1).map(Lot::worth), Some(4_000));
        assert!(estate.lot(0).is_none());
    }

    #[test]
    fn where_everything_is_is_thrown_as_a_channel_opens() {
        // An order is every plot once, and no two seeds' alike.
        let (one, other) = (Order::thrown(1), Order::thrown(2));
        for order in [&one, &other] {
            let mut plots: Vec<usize> = (0..PLOTS).map(|place| order.plot(place)).collect();
            assert!((0..PLOTS).all(|place| order.place(order.plot(place)) == Some(place)));
            plots.sort_unstable();
            assert_eq!(plots, (0..PLOTS).collect::<Vec<_>>());
        }
        assert_ne!(one, other);
        assert_eq!(one, Order::thrown(1));
        assert_ne!(one, Order::numbered());
        // Thrown many times, whoever opens a channel is on every plot
        // about as often as on any other.
        let mut first = [0u32; PLOTS];
        for seed in 0..4_800 {
            first[Order::thrown(seed).plot(0)] += 1;
        }
        assert!(first.iter().all(|&times| (50..=150).contains(&times)), "{first:?}");

        // A channel in a thrown order: the same rules, said of other plots.
        let order = Order::thrown(7);
        let mut estate = Estate::open(1, vec![land(6, 4), land(8, 2)], order.clone());
        assert_eq!(estate.plot_of(1), Some(order.plot(0)));
        let deeds = all_deeds(&estate, |who| Some((format!("Person {who}"), "boy".into())));
        // Told by the plots' numbers, every plot once.
        assert!(deeds.iter().enumerate().all(|(plot, deed)| usize::from(deed.plot) == plot));
        let on = |estate: &Estate, plot: usize| all_deeds(&estate, |_| Some(("x".into(), "boy".into())))[plot].who;
        assert_eq!((on(&estate, order.plot(0)), on(&estate, order.plot(1)), on(&estate, order.plot(2))), (1, 6, 8));
        // A made-up lot is its place's, wherever that is this time.
        for place in 3..PLOTS {
            assert_eq!(on(&estate, order.plot(place)), PREMADE + place as u64);
            assert_eq!(estate.any_lot(order.plot(place)).map(|lot| lot.who), Some(PREMADE + place as u64));
        }
        assert!(estate.lot(order.plot(0)).is_none());
        // Whoever comes is asked about, and given, a plot by its number.
        assert_eq!(estate.join(2, |plot| plot == order.plot(3)), Some(order.plot(4)));
        assert_eq!(estate.plot_of(2), Some(order.plot(4)));
        let mut held: Vec<(usize, u64, bool)> = estate.held().collect();
        held.sort_unstable();
        let mut wanted = vec![(order.plot(0), 1, false), (order.plot(4), 2, false)];
        wanted.sort_unstable();
        assert_eq!(held, wanted);
        // Gone, and the while over: their land fills it, where it was.
        assert_eq!(estate.leave(2, Some(land(2, 1)), 0.0, true), Some(order.plot(4)));
        assert!(estate.tick(GRACE + 1.0));
        assert_eq!((on(&estate, order.plot(4)), estate.shows(2)), (2, true));
        assert_eq!(estate.lot(order.plot(4)).map(|lot| lot.who), Some(2));
        // Withdrawn, the channel is told of that plot by its number.
        assert!(estate.forget(2));
        assert_eq!(estate.take_news(), [order.plot(4)]);
        assert_eq!(on(&estate, order.plot(4)), PREMADE + 4);
    }

    #[test]
    fn whoever_comes_takes_a_made_up_lot_s_place_and_no_real_land_moves() {
        let mut estate = Estate::open(1, vec![land(6, 4), land(8, 2)], Order::numbered());
        assert_eq!(&whose(&estate)[..4], &[1, 6, 8, PREMADE + 3]);
        // The second: the first place a made-up lot fills. Nothing else
        // is anywhere else for it, and nobody is told of any plot.
        assert_eq!(estate.join(2, nobody_standing), Some(3));
        assert_eq!(&whose(&estate)[..5], &[1, 6, 8, 2, PREMADE + 4]);
        assert!(estate.take_news().is_empty());
        // Come again, they have what they had.
        assert_eq!(estate.join(2, nobody_standing), Some(3));
        assert!(estate.take_news().is_empty());
        // With someone standing on the next, the one after it.
        assert_eq!(estate.join(3, |plot| plot == 4), Some(5));
        assert_eq!(&whose(&estate)[..7], &[1, 6, 8, 2, PREMADE + 4, 3, PREMADE + 6]);
        // With someone standing on every made-up one, a plot real land
        // fills, which goes to the first place a made-up one fills.
        assert_eq!(estate.join(4, |plot| plot > 2), Some(1));
        assert_eq!(&whose(&estate)[..7], &[1, 4, 8, 2, 6, 3, PREMADE + 6]);
        assert_eq!(estate.take_news(), [4]);
        // With someone on every one of them, the first made-up one all
        // the same.
        assert_eq!(estate.join(5, |_| true), Some(6));
        assert_eq!(&whose(&estate)[..8], &[1, 4, 8, 2, 6, 3, 5, PREMADE + 7]);
    }

    #[test]
    fn someone_whose_own_land_fills_a_plot_takes_that_plot() {
        // Someone walks it under their name, and they come in its place.
        let mut estate = Estate::open(1, vec![land(6, 4), land(8, 2), land(9, 1)], Order::numbered());
        assert_eq!(estate.join(8, nobody_standing), Some(2));
        assert_eq!(&whose(&estate)[..5], &[1, 6, 8, 9, PREMADE + 4]);
        assert!(estate.take_news().is_empty());
        // Wherever it is, with someone standing on it too.
        let lots: Vec<Lot> = (0..20).map(|n| land(100 + n, 30 - n as usize)).collect();
        let mut estate = Estate::open(1, lots, Order::numbered());
        assert_eq!(whose(&estate)[18], 117);
        let before = whose(&estate);
        assert_eq!(estate.join(117, |plot| plot == 18), Some(18));
        assert_eq!(whose(&estate), before);
        assert!(estate.take_news().is_empty());
        assert_eq!(all_deeds(&estate, |_| Some(("x".into(), "boy".into())))[18].holder, Holder::Here);
    }

    #[test]
    fn a_plot_is_its_holder_s_in_a_game_and_for_a_while_after_their_connection_goes() {
        let mut estate = Estate::open(1, vec![land(6, 4)], Order::numbered());
        assert_eq!(estate.join(2, nobody_standing), Some(2));
        estate.take_news();
        let holder = |estate: &Estate, plot: usize| all_deeds(&estate, |_| Some(("x".into(), "boy".into())))[plot].holder;
        // Into a game: theirs, nobody walking it.
        assert!(estate.away(2, true));
        assert!(!estate.away(2, true));
        assert_eq!(holder(&estate, 2), Holder::Away);
        assert_eq!((estate.count(), estate.plot_of(2)), (2, Some(2)));
        // Back: here.
        assert_eq!(estate.join(2, nobody_standing), Some(2));
        assert_eq!(holder(&estate, 2), Holder::Here);
        // Their connection gone: kept as they left it, nobody on it, and
        // counted in the channel.
        assert_eq!(estate.leave(2, Some(land(2, 3)), 100.0, true), Some(2));
        assert_eq!(holder(&estate, 2), Holder::Away);
        assert_eq!((estate.count(), estate.lot(2).map(Lot::worth)), (2, Some(3_000)));
        assert!(!estate.tick(100.0 + GRACE));
        // Back within that: theirs again, where it was.
        assert_eq!(estate.join(2, nobody_standing), Some(2));
        assert_eq!((holder(&estate, 2), estate.lot(2)), (Holder::Here, None));
        // Gone for longer: their land fills the plot from here on, and
        // someone walks it under their name.
        estate.leave(2, Some(land(2, 3)), 200.0, true);
        assert!(estate.tick(200.1 + GRACE));
        assert_eq!((holder(&estate, 2), estate.count()), (Holder::Minded, 1));
        assert_eq!(whose(&estate)[2], 2);
        // And back after that, they take it where it stands.
        assert_eq!(estate.join(2, |_| true), Some(2));
        // With nothing standing on it, the plot goes to something else.
        estate.leave(2, Some(land(2, 0)), 900.0, true);
        assert!(estate.tick(901.0 + GRACE));
        assert_eq!(whose(&estate)[2], PREMADE + 2);
        assert_eq!(estate.take_news(), [2]);
        // The last of them gone, and the while over, nobody is left.
        estate.leave(1, None, 2_000.0, true);
        assert!(estate.deserted());
    }

    #[test]
    fn nobody_s_land_is_in_two_channels_at_once() {
        let mut estate = Estate::open(1, vec![land(6, 4)], Order::numbered());
        assert_eq!(estate.join(2, nobody_standing), Some(2));
        estate.take_news();
        // Gone to another channel, with land: none of it stays here, and
        // the place has its own made-up lot again.
        assert_eq!(estate.leave(2, Some(land(2, 2)), 0.0, false), Some(2));
        assert_eq!((whose(&estate)[2], estate.count()), (PREMADE + 2, 1));
        assert!(!estate.shows(2));
        assert_eq!(estate.take_news(), [2]);
        // Someone whose land fills a plot here: theirs to come to. Come
        // into another channel instead, it fills nothing here, and the
        // channel is told of that plot once.
        assert!(estate.shows(6) && !estate.shows(7) && !estate.shows(1));
        assert!(estate.forget(6));
        assert!(!estate.shows(6));
        assert_eq!((whose(&estate)[1], estate.take_news()), (PREMADE + 1, vec![1]));
        assert!(!estate.forget(6));
        assert!(estate.take_news().is_empty());
        // And one whose connection went a moment ago, in another channel
        // now: no plot is kept for them here.
        assert_eq!(estate.join(3, nobody_standing), Some(1));
        estate.leave(3, Some(land(3, 2)), 10.0, true);
        assert!(estate.has(1) && estate.has(3) && !estate.shows(3) && !estate.has(6));
        assert!(estate.forget(3));
        assert_eq!((estate.count(), estate.plot_of(3), estate.has(3)), (1, None, false));
        // Land that is only spare is forgotten too.
        let lots: Vec<Lot> = (0..50).map(|n| land(100 + n, 60 - n as usize)).collect();
        let mut estate = Estate::open(1, lots, Order::numbered());
        assert!(!estate.shows(149) && estate.forget(149) && !estate.forget(149));
    }

    #[test]
    fn a_channel_holds_as_many_as_there_are_plots() {
        let mut estate = Estate::open(1, Vec::new(), Order::numbered());
        for who in 2..=PLOTS as u64 {
            assert_eq!(estate.join(who, nobody_standing), Some(who as usize - 1));
        }
        assert_eq!((estate.count(), estate.room()), (PLOTS, 0));
        assert_eq!(estate.join(100, nobody_standing), None);
        // Nobody of the computer's walks anywhere.
        let deeds = all_deeds(&estate, |_| Some(("x".into(), "boy".into())));
        assert!(deeds.iter().all(|deed| deed.holder == Holder::Here));
        // One in a game is still one of them.
        estate.away(5, true);
        assert_eq!(estate.join(100, nobody_standing), None);
        // One gone to another channel makes room, and someone walks their
        // plot until the next person has it.
        estate.leave(5, None, 0.0, false);
        assert_eq!(all_deeds(&estate, |_| Some(("x".into(), "boy".into())))[4].holder, Holder::Minded);
        assert_eq!(estate.join(100, nobody_standing), Some(4));
    }

    #[test]
    fn real_land_is_shown_before_made_up_and_the_worthiest_of_it() {
        // More real land than plots to fill: the least of it is spare, and
        // comes when a plot is free.
        let lots: Vec<Lot> = (0..50).map(|n| land(100 + n, 60 - n as usize)).collect();
        let mut estate = Estate::open(1, lots, Order::numbered());
        let shown = whose(&estate);
        assert!(shown.iter().all(|who| !is_premade(*who)));
        assert_eq!((shown[1], shown[47]), (100, 146));
        // Someone comes, with no made-up lot to take the place of: what
        // they took the place of, worth more than the least shown, takes
        // its place.
        estate.join(2, nobody_standing);
        let shown = whose(&estate);
        assert_eq!((shown[1], shown[47]), (2, 100));
        assert!(!shown.contains(&146));
        // An account that is no more fills nothing.
        estate.forget(100);
        let shown = whose(&estate);
        assert!(!shown.contains(&100) && shown.contains(&146));
    }

    #[test]
    fn whose_each_plot_is_goes_last_of_what_is_told_and_all_of_them_in_a_couple_of_kilobytes() {
        use crate::Tell;
        use crate::social::Outcome;
        let deeds = all_deeds(&Estate::open(1, vec![land(6, 4)], Order::numbered()), |_| Some(("Hajooon".into(), "boy_whitejeans".into())));
        let bytes = postcard::to_allocvec(&Tell::Plots(deeds.clone())).unwrap();
        // After everything an app from before this was told: who rests
        // was the twenty-first, numbered 20.
        assert_eq!(bytes[0], 21);
        assert!(bytes.len() < 2_048, "{} bytes", bytes.len());
        let Tell::Plots(back) = postcard::from_bytes(&bytes).unwrap() else {
            panic!("not the plots");
        };
        assert_eq!(back, deeds);
        // And what a group gathered into one channel is told, the last of
        // its kind.
        assert_eq!(postcard::to_allocvec(&Outcome::Gathered).unwrap(), [17]);
        assert_eq!(postcard::to_allocvec(&[Holder::Here, Holder::Away, Holder::Minded, Holder::Nobody]).unwrap(), [0, 1, 2, 3]);
    }

    #[test]
    fn a_sign_says_two_lines_of_eighteen_widths_of_what_the_game_writes() {
        // Nothing, or nothing but spaces and new lines, is the sign as
        // every sign begins.
        for nothing in ["", "   ", "\n", " \n \n ", "\r\n", "\u{1F3E0}"] {
            assert_eq!(sign(nothing), Ok(None), "{nothing:?}");
        }
        // The whole of it is the owner's: a line, or two.
        assert_eq!(sign("Hajun Shop"), Ok(Some("Hajun Shop".into())));
        assert_eq!(sign("  Hajun's \n  land  "), Ok(Some("Hajun's\nland".into())));
        // A line with nothing on it is no line; a new line as Windows
        // writes one is a new line; a tab is a space.
        assert_eq!(sign("\nHajun Shop\n"), Ok(Some("Hajun Shop".into())));
        assert_eq!(sign("Hajun\n\n \nShop"), Ok(Some("Hajun\nShop".into())));
        assert_eq!(sign("Hajun\r\nShop"), Ok(Some("Hajun\nShop".into())));
        assert_eq!(sign("Hajun\tShop"), Ok(Some("Hajun Shop".into())));
        // What the game does not write is left out, and a letter typed in
        // pieces is put together: a Vietnamese vowel and its marks, a
        // Hangul syllable's parts.
        assert_eq!(sign("\u{1F3E0} Home \u{1F3E0}"), Ok(Some("Home".into())));
        assert_eq!(sign("Tie\u{302}\u{301}ng Vie\u{323}\u{302}t"), Ok(Some("Ti\u{1EBF}ng Vi\u{1EC7}t".into())));
        assert_eq!(sign("\u{1112}\u{1161}\u{11AB}"), Ok(Some("\u{D55C}".into())));
        // As wide as a line may be, in widths: eighteen Latin letters, or
        // nine Hangul syllables, on each of two lines; and no wider.
        let wide = "W".repeat(SIGN_LINE);
        let hangul = "\u{D558}".repeat(SIGN_LINE / 2);
        assert_eq!(sign(&format!("{wide}\n{wide}")), Ok(Some(format!("{wide}\n{wide}"))));
        assert_eq!(sign(&format!("{hangul}\n{hangul}")), Ok(Some(format!("{hangul}\n{hangul}"))));
        assert_eq!(sign(&format!("{wide}W")), Err(Unwritten::Long));
        assert_eq!(sign(&format!("{wide}\n{wide}W")), Err(Unwritten::Long));
        assert_eq!(sign(&format!("{hangul}\u{D558}")), Err(Unwritten::Long));
        assert_eq!(sign(&format!("{hangul}W")), Err(Unwritten::Long));
        // Marks are no width: eighteen vowels with two marks each are
        // eighteen.
        assert!(sign(&"e\u{302}\u{301}".repeat(SIGN_LINE)).is_ok());
        // Spaces round a line are not counted against it.
        assert!(sign(&format!("   {wide}   \n   {wide}   ")).is_ok());
        // No more lines than the board has room for.
        assert_eq!(sign("a\nb\nc"), Err(Unwritten::Long));
        // The words every sign begins with fit, under the longest name
        // there is.
        let longest = "W".repeat(crate::profile::LONGEST);
        assert!(sign(&format!("{longest}'s\nland")).is_ok());
        // What it gives back it gives back again.
        for words in ["Hajun Shop", "  a \n b ", "Tie\u{302}\u{301}ng\nVie\u{323}\u{302}t", "\u{D558}\u{C900}\n\u{AC00}\u{AC8C}"] {
            let once = sign(words).unwrap().unwrap();
            assert_eq!(sign(&once), Ok(Some(once.clone())), "{words:?}");
        }
    }

    #[test]
    fn a_sign_says_its_owner_s_name_and_one_of_hajun_s_nine_words_land_until_another_is_chosen() {
        assert_eq!(
            Place::ALL.map(Place::key),
            ["land", "house", "shop", "wonderland", "island", "apartment", "building", "lounge", "property"]
        );
        assert_eq!((Place::default(), Sign::default()), (Place::Land, Sign::Says(Place::Land)));
        for place in Place::ALL {
            assert_eq!(Place::from_key(place.key()), Some(place));
        }
        for unknown in ["", "Land", "land ", "Hajun Shop", "Hajun\nShop"] {
            assert_eq!(Place::from_key(unknown), None, "{unknown:?}");
        }
        // And nothing of anyone's own on one (Hajun: "i actually dont want
        // free text cuz thats a bit risky"): words kept from the morning it
        // could, read back, say whose land it is.
        assert!(!WORDS);
        assert_eq!(Sign::Words("Hajun Shop".into()).as_kept(), Sign::default());
        assert_eq!(Sign::Says(Place::Wonderland).as_kept(), Sign::Says(Place::Wonderland));
    }

    #[test]
    fn a_sign_with_a_swear_word_on_it_is_refused_as_a_name_is() {
        assert_eq!(sign("fuck"), Err(Unwritten::Rude));
        assert_eq!(sign("Hajun's\nshitty shop"), Err(Unwritten::Rude));
        assert_eq!(sign("\u{C528}\u{BC1C}"), Err(Unwritten::Rude));
        // Across the two lines, as they are read one after the other: a
        // word that is one only by itself is one on a line of its own.
        assert_eq!(sign("big\ndick"), Err(Unwritten::Rude));
        // Everyday words that have one in them are let be, as in a name
        // and in the chat; and two lines are two words, not one run
        // together.
        assert_eq!(sign("Classic\nCocktails"), Ok(Some("Classic\nCocktails".into())));
        assert_eq!(sign("Smash\nIt"), Ok(Some("Smash\nIt".into())));
        // Too long is said before rude: there is no reading it either way.
        assert_eq!(sign(&format!("fuck{}", "W".repeat(SIGN_LINE))), Err(Unwritten::Long));
    }

    #[test]
    fn what_a_sign_says_goes_over_the_wire_with_its_deed_and_is_asked_and_answered() {
        use crate::{Ask as Asked, Tell as Told};
        // Asked and answered: each comes back as it went.
        let asked = postcard::to_allocvec(&Asked::Land(Ask::Place(Place::Wonderland))).unwrap();
        assert!(matches!(postcard::from_bytes(&asked).unwrap(), Asked::Land(Ask::Place(Place::Wonderland))));
        let asked = postcard::to_allocvec(&Asked::Land(Ask::Sign("Hajun\nShop".into()))).unwrap();
        assert!(matches!(postcard::from_bytes(&asked).unwrap(), Asked::Land(Ask::Sign(words)) if words == "Hajun\nShop"));
        for answer in [
            Ok(Sign::Says(Place::Shop)),
            Ok(Sign::default()),
            Ok(Sign::Words("Hajun\nShop".into())),
            Err(Unwritten::Long),
            Err(Unwritten::Rude),
        ] {
            let told = postcard::to_allocvec(&Told::Land(Tell::Signed(answer.clone()))).unwrap();
            assert!(matches!(postcard::from_bytes(&told).unwrap(), Told::Land(Tell::Signed(back)) if back == answer));
        }
        // A deed with its sign: two bytes, whichever word it says (two
        // more than it was before 2026-12-06, one more than in the
        // morning's, for a sign with nothing of its own); words of its
        // owner's own, as many more as there are of them.
        let plain = Deed {
            plot: 3,
            who: 7,
            name: "Hajooon".into(),
            look: "boy_whitejeans".into(),
            holder: Holder::Here,
            sign: Sign::default(),
        };
        let shop = Deed {
            sign: Sign::Says(Place::Shop),
            ..plain.clone()
        };
        let written = Deed {
            sign: Sign::Words("Hajun\nShop".into()),
            ..plain.clone()
        };
        let [short, chosen, long] = [&plain, &shop, &written].map(|deed| postcard::to_allocvec(deed).unwrap());
        assert_eq!(chosen.len(), short.len());
        assert_eq!(long.len(), short.len() + "Hajun\nShop".len());
        assert_eq!(postcard::from_bytes::<Deed>(&long).unwrap(), written);
        assert_eq!(postcard::from_bytes::<Deed>(&chosen).unwrap(), shop);
        assert_eq!(postcard::from_bytes::<Deed>(&short).unwrap(), plain);
        // A whole channel, every one of 48 with the longest name and the
        // most a sign can say, in Hangul, three bytes a syllable: under
        // six kilobytes.
        let most = format!("{0}\n{0}", "\u{D558}".repeat(SIGN_LINE / 2));
        assert_eq!(sign(&most), Ok(Some(most.clone())));
        let all: Vec<Deed> = (0..PLOTS)
            .map(|plot| Deed {
                plot: plot as u8,
                who: u64::MAX - plot as u64,
                name: "\u{D558}".repeat(crate::profile::LONGEST / 2),
                look: "boy_whitejeans".into(),
                holder: Holder::Here,
                sign: Sign::Words(most.clone()),
            })
            .collect();
        let bytes = postcard::to_allocvec(&Told::Plots(all)).unwrap();
        assert!(bytes.len() < 6_000, "{} bytes", bytes.len());
    }

    #[test]
    fn with_no_made_up_land_a_plot_nobody_s_land_fills_is_bare() {
        // Turned off (Hajun, 2026-11-25: "just remove all npc plots and
        // their npcs"), which is what the town is now.
        assert!(!crate::premade::FILLS);
        // Two people's land, worth something, and one in the channel.
        let mut estate = Estate::open(1, vec![land(6, 4), land(8, 2), land(9, 0)], Order::numbered());
        let deeds = estate.deeds(|_| Some(("Hajun".into(), "boy".into())));
        // Theirs, and each of the two walked under their own name ("keep
        // the ai bots for the offline players"); nothing else is anybody's,
        // so no sign stands on it, nor anybody on it, nor anything.
        let whose: Vec<(u8, u64, Holder)> = deeds.iter().map(|deed| (deed.plot, deed.who, deed.holder)).collect();
        assert_eq!(whose, [(0, 1, Holder::Here), (1, 6, Holder::Minded), (2, 8, Holder::Minded)]);
        assert!((3..PLOTS).all(|plot| estate.lot(plot).is_none()));
        assert_eq!(estate.lot(1).map(|lot| lot.who), Some(6));
        // Whoever comes takes a bare plot, and no real land moves for them.
        assert_eq!(estate.join(2, nobody_standing), Some(3));
        assert!(estate.take_news().is_empty());
        let whose: Vec<u64> = estate.deeds(|_| Some(("x".into(), "boy".into()))).iter().map(|deed| deed.who).collect();
        assert_eq!(whose, [1, 6, 8, 2]);
        // Gone to another channel: the plot is bare again, and the channel
        // is told so; nothing is told of what stands there, there being
        // nothing.
        estate.leave(2, Some(land(2, 3)), 0.0, false);
        assert_eq!(estate.take_news(), [3]);
        assert!(estate.lot(3).is_none());
        assert_eq!(estate.deeds(|_| Some(("x".into(), "boy".into()))).len(), 3);
        // Offline, with no real person's land to fill anything, every plot
        // but yours is bare.
        assert!(offline_deeds(0, &Order::numbered()).is_empty());
        assert!(offline_deeds(7, &Order::thrown(3)).is_empty());
    }

    #[test]
    fn offline_every_plot_but_yours_has_a_made_up_owner_while_that_land_fills_plots() {
        let deeds = made_up_deeds(0, &Order::numbered());
        assert_eq!(deeds.len(), PLOTS - 1);
        assert!(deeds.iter().all(|deed| deed.plot != 0 && is_premade(deed.who)));
        assert!(deeds.iter().all(|deed| deed.holder == Holder::Minded));
        let elsewhere = made_up_deeds(5, &Order::numbered());
        assert!(elsewhere.iter().any(|deed| deed.plot == 0) && elsewhere.iter().all(|deed| deed.plot != 5));
        // No two of them go by one name.
        let mut names: Vec<&str> = deeds.iter().map(|deed| deed.name.as_str()).collect();
        names.sort_unstable();
        names.dedup();
        assert_eq!(names.len(), PLOTS - 1);
        // In an order the device has thrown, you on the plot of its first
        // place: each made-up owner on the plot of their own place, said
        // by the plots' numbers.
        let order = Order::thrown(3);
        let thrown = made_up_deeds(order.plot(0), &order);
        assert_eq!(thrown.len(), PLOTS - 1);
        assert!(thrown.windows(2).all(|pair| pair[0].plot < pair[1].plot));
        for deed in &thrown {
            assert_eq!(order.place(usize::from(deed.plot)).map(|place| PREMADE + place as u64), Some(deed.who));
            assert_eq!(crate::premade::of(deed.who).map(|lot| lot.name), Some(deed.name.clone()));
        }
        assert!(crate::premade::of(7).is_none());
    }
}
