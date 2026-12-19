//! Bridge Wars' two shops, at the market stands on each island (the item
//! shop since 2026-11-11, selling only the bridge; both, with everything
//! in Hajun's `bridgewarsgameevent.txt`, since 2026-11-12): the **item
//! shop** at the red-roofed stand, which sells what is yours alone, the
//! bridge, three swords, three shields and five things for the second
//! button; and the **upgrade shop** at the blue one, which sells what is
//! your whole team's, a faster generator, stronger swords, better shields,
//! a heal pool and blindness traps.
//!
//! **Where the shops are is the map's**: Hajun drew a white outline on the
//! ground in front of every stand, in a material called `activation`
//! ([`ACTIVATION_MATERIAL`]); the one at a stand roofed in
//! [`RED_ROOF_MATERIAL`] is an item shop and the one at a stand roofed in
//! [`BLUE_ROOF_MATERIAL`] an upgrade shop ([`shop_zones`], read once the
//! map has spawned). Move a stand and its outline in Blender and the shop
//! follows. The server has no map, and sells only to someone near where
//! the shops stood when it was built (`roundtown_net::ARENA_SHOPS`,
//! `ARENA_UPGRADE_SHOPS`): a test keeps the two together.
//!
//! **Standing in an outline opens its shop** ([`watch`]): a window over
//! the middle of the screen with a card for everything it sells (Hajun:
//! "you may organize shoplayout in your own way, but keep it easy for
//! people to be able to understand right away without too much text").
//! A card is a picture, a name, one short line of what it does, and its
//! price, the picture of what it is paid in and how many; the swords, the
//! shields and the things for the second button are a row each, so that a
//! name is a word. What cannot be bought is blocked out, and says why in
//! place of a price: yours already, no more of it to have, or the second
//! button holding something else; what you cannot pay for is blocked out
//! with its price. An upgrade that goes by steps is one card, which shows
//! the next step, with a pip for each step taken. All of it white on
//! the dark of a window, but for the pictures, which are tinted as the
//! things are: **the window is drawn as the friends' panel is** (`window`,
//! since 2026-11-14, when Hajun asked for that panel's style everywhere),
//! dark and see-through, its title along its top from the left, the bare
//! white cross in its corner, and its cards the dark of that panel's
//! buttons, fainter where a thing cannot be bought. (Until then it was the
//! grey of your name's plate, its title in its middle and its cross a disc
//! hung off its corner.) Its margin is narrower than that panel's, and its
//! cross a little smaller: three rows of cards have to fit between the
//! time and the bottom of the screen, short of the buttons on the right.
//!
//! It is not a dialog: the fight goes on round it and you can walk, and
//! only a press on it is its own. A tap on a card buys it, at once
//! ([`press`], `arena::Want`): offline out of what you hold, by the
//! shops' rules; online asked of the server, which takes the price and
//! sends what everyone has. The window is put up again as what you hold
//! or have changes, which is how a card you can now pay for lights up.
//! The cross on its corner shuts it, and so does a press anywhere else on
//! the screen, which goes on to do whatever else it does, the stick
//! included ([`shut_by_hand`]), and Escape; shut that way it stays shut
//! until you have stepped out of the outline and in again. Stepping out
//! of it shuts it too, as does dying, and the game's end.
//!
//! **Shops anywhere a map has them** (since 2026-11-18, for Last Stand:
//! "item shops/upgrade shops"): every map's outlines at red and blue
//! stands are read as it spawns, kept by venue, each at its own height
//! ([`Shops`], [`Zone`]); a shop opens on the venue of the fight being
//! played (`arena::Fighting::venue`). What its window shows is a list of
//! cards ([`Stall`], [`Offer`]): on Bridge Wars' map Bridge Wars' own, as
//! they always were ([`bridge_wars_stall`], from its shelves and
//! [`offer`]); on any other, what the fight's game hands over ([`Stalls`]),
//! and nothing, no window, where it hands nothing (Bridge Race's stands
//! are scenery). A card pressed asks for what it sells ([`Pick`]): one of
//! Bridge Wars' wares as `arena::Want`, as ever; another game's own, which
//! are not Bridge Wars' (Last Stand's), by the number the game gave the
//! card, as [`Picked`]; either read by that game itself.
//!
//! **The Black Market** (since 2026-12-13; Hajun: "it has a black market
//! stall near the center of the map"): on each of Bridge Wars' maps one
//! more stand, roofed in black ([`BLACK_ROOF_MATERIALS`]), whose outline
//! opens a window of the same pieces titled "Black Market"
//! (`words.market.black_market` in the file): a card to each of its nine
//! things this game's stall sells (`arena::BlackStock`, said nowhere
//! else), each its picture, its name, its line and its price in amethyst
//! ([`black_stall`]); since 2026-12-15, when it began to sell all eight in
//! every game, two rows of four, where it was one row of four; and since
//! 2026-12-16 the cheapest first ([`PRICE_ORDER`]).

use bevy::gltf::GltfMaterialName;
use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;
use roundtown_net::bridge_wars::black::{self, Stock};
use roundtown_net::bridge_wars::{self as rules, Shop, price};
use roundtown_net::{Item, Purse, Utility, Ware};

use crate::arena::{BlackStock, Fighting, InArena, Outfit, Resources, Want};
use crate::builder;
use crate::hud::{self, DialogUp, Picture, Pictures, TakesPress};
use crate::island::{Land, Venue, is_material};
use crate::ui::{fill, ui};
use crate::window;
use crate::{Dead, Player};

/// What the outlines on the ground in front of the stands are made of in
/// the map, and what the stands of the two shops are roofed with.
pub(crate) const ACTIVATION_MATERIAL: &str = "activation";
pub(crate) const RED_ROOF_MATERIAL: &str = "RoofTiles_Red";
pub(crate) const BLUE_ROOF_MATERIAL: &str = "bluemarket";
/// What the Black Market's stand is roofed with (since 2026-12-13): the
/// town's map's `RoofTiles_Black` and Mars's `BlackMarketBLack`, as Hajun
/// named them, either.
pub(crate) const BLACK_ROOF_MATERIALS: [&str; 2] = ["RoofTiles_Black", "BlackMarketBLack"];
/// How far apart two corners can be and still be one outline's, or one
/// roof's, in metres: an outline is 1.5 m by 2.5, its long sides drawn
/// with a corner at each end and none between, and the two on an island
/// are 8.5 m apart.
const ONE_THING: f32 = 3.0;
/// How far the middle of a shop's outline can be from the middle of its
/// stand's roof, in metres: the outline lies under the front of it, 0.3 m
/// off; the other stand on the island is 10 m away.
const AT_ITS_STAND: f32 = 2.0;
/// How far over or under the ground an outline marks your feet may be and
/// still be standing in it, in metres: not jumping over it. (Over or under
/// the islands' top, Bridge Wars' 0.25 m, until 2026-11-18, which is the
/// ground under every one of its outlines: [`OUTLINE_OVER`].)
const ON_THE_GROUND: f32 = 0.6;
/// How far over the ground it marks an outline is drawn, in metres: every
/// one Hajun has drawn lies two centimetres over its ground, so as not to
/// flicker into it (measured 2026-11-18: Bridge Wars' eight at 0.27 over
/// its islands' 0.25; Last Stand's two and Bridge Race's four at 0.02 over
/// land at 0, before the two maps are stood up). Taken off an outline's
/// height for the ground under it ([`Zone::floor`]), so that on Bridge
/// Wars' map a shop opens for feet exactly as high as it always did.
const OUTLINE_OVER: f32 = 0.02;
/// Sizes, as shares of the short side of the screen: how far down the
/// screen each shop's window begins, as a share of the screen's height,
/// the item shop's, which is three rows, higher, both under the time and
/// the line under it; the row along the window's top that its title
/// stands in, and how far in from the window's edge the title begins; a
/// card, its picture, its name, the line under it, its price with the
/// picture of what it is paid in, and a pip; the gap between cards and the
/// window's own margin; and the cross in its corner, with how far in from
/// the corner its middle is. An upgrade's card is taller: its name is two
/// words, on two lines, and it has its pips besides.
const TOP_ITEMS: f32 = 16.0;
const TOP_UPGRADES: f32 = 24.0;
/// And the Black Market's, one row (since 2026-12-13), and two since
/// 2026-12-15: as low as the upgrade shop's, mine; its two rows end a
/// tenth of the screen higher than the item shop's three.
const TOP_BLACK: f32 = 24.0;
/// How many cards the Black Market's window has to a row at the most
/// (since 2026-12-15, when it began to sell all eight: two rows of four,
/// each as wide as its one row of four was; mine).
const BLACK_ROW: usize = 4;
/// Whether the Black Market's window shows what it sells the cheapest
/// first (since 2026-12-16, Hajun: "order the blackmarket shop stall by
/// increasing price order"; [`shown_order`]). Off, in the nine's order, as
/// until then.
const PRICE_ORDER: bool = true;
/// Whether a price in skulls (the Black Market's, since 2026-12-15) you
/// cannot pay is written red, the bag's shop's red, on its card faded as
/// any card you cannot afford is (mine, by how the skulls were asked for:
/// "red when you cannot afford it", as the bag's prices are). The other
/// stands' prices as they were.
const SKULLS_SHORT_RED: bool = true;
const HEADER: f32 = 6.0;
const TITLE_IN: f32 = 1.2;
const CARD_WIDTH: f32 = 15.5;
/// A card in a row of six, which the things for the buttons are since the
/// dynamite (2026-11-13): narrower, so that the row ends short of the
/// buttons on the right of a screen no wider than sixteen by nine, where
/// six cards of the other width reached under the second button.
const NARROW_CARD: f32 = 14.0;
const CARD_HEIGHT: f32 = 17.2;
const UPGRADE_CARD_HEIGHT: f32 = 21.5;
const PICTURE: f32 = 6.0;
const NAME: f32 = 2.3;
const STAT: f32 = 2.0;
const PRICE: f32 = 2.7;
const PRICE_ICON: f32 = 2.9;
const PIP: f32 = 1.1;
const GAP: f32 = 1.1;
const PAD: f32 = 1.8;
const CLOSE: f32 = 7.0;
const CLOSE_IN: f32 = PAD + HEADER * 0.5;

/// One shop as its map has it: the box round its outline across the
/// ground, as its lowest and highest corners, and how high the ground it
/// marks is, where feet stand in it: the highest of the outline's corners
/// less what an outline is drawn over its ground ([`OUTLINE_OVER`]; since
/// 2026-11-18, each outline by its own height; every outline was taken to
/// lie on the islands' top, Bridge Wars' 0.25 m, until then, which is
/// what each of Bridge Wars' still comes to).
///
/// The box is turned as its outline is (since later on 2026-12-11): Mars's
/// outlines lie at 45° with their islands, on the diagonals, and a box
/// square to the world round one would open its shop half a metre off its
/// outline. `low` and `high` are its corners in its own frame, whose first
/// side runs along `turn`; every outline of the town's map and Last
/// Stand's is square to the world, `turn` [`Vec2::X`], and its box what it
/// always was.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Zone {
    pub(crate) low: Vec2,
    pub(crate) high: Vec2,
    pub(crate) floor: f32,
    pub(crate) turn: Vec2,
}

impl Zone {
    /// Its middle, across the ground.
    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn middle(&self) -> Vec2 {
        let middle = (self.low + self.high) * 0.5;
        self.turn * middle.x + self.turn.perp() * middle.y
    }

    /// Where `at`, across the ground, is in its own frame.
    fn own(&self, at: Vec2) -> Vec2 {
        own(self.turn, at)
    }

    /// Whether someone whose feet are at `at` stands in it: within its box
    /// across the ground, and on the ground there, not jumping over it
    /// ([`ON_THE_GROUND`]).
    pub(crate) fn holds(&self, at: Vec3) -> bool {
        self.holds_within(at, 0.0)
    }

    /// Whether someone whose feet are at `at` stands in it, or within
    /// `margin` of it across the ground ([`margin`]).
    pub(crate) fn holds_within(&self, at: Vec3, margin: f32) -> bool {
        let across = self.own(at.xz());
        (at.y - self.floor).abs() <= ON_THE_GROUND
            && across.cmpge(self.low - Vec2::splat(margin)).all()
            && across.cmple(self.high + Vec2::splat(margin)).all()
    }
}

/// Where `at`, across the ground, is in a frame whose first side runs
/// along `turn`.
fn own(turn: Vec2, at: Vec2) -> Vec2 {
    Vec2::new(at.dot(turn), at.dot(turn.perp()))
}

/// The turn of the box that fits `corners` tightest, from square to the
/// world to a right angle, a quarter of a degree at a time, and the box
/// in it: an outline is a rectangle, its corners cut, turned as its island
/// is. Square to the world wins a tie, and is exactly [`Vec2::X`].
fn tightest(corners: &[Vec2]) -> (Vec2, Vec2, Vec2) {
    let mut best: Option<(f32, Vec2, Vec2, Vec2)> = None;
    for step in 0..360 {
        let turn = if step == 0 { Vec2::X } else { Vec2::from_angle((step as f32 * 0.25).to_radians()) };
        let (low, high) = corners
            .iter()
            .map(|corner| own(turn, *corner))
            .fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), corner| (low.min(corner), high.max(corner)));
        let area = (high - low).element_product();
        if best.is_none_or(|(least, ..)| area < least - 1e-4) {
            best = Some((area, turn, low, high));
        }
    }
    best.map_or((Vec2::X, Vec2::ZERO, Vec2::ZERO), |(_, turn, low, high)| (turn, low, high))
}

/// How far round a shop's outline someone may stand and be in it, on
/// `venue`'s map, in metres: on Last Stand's, half a metre, about a body's
/// width, so that the shop opens as your body comes onto the outline and
/// not once your feet are in it (since the evening of 2026-11-18; Hajun:
/// "right now the shops seem to only open when u rly go inside deep into
/// the shop, so make it a bit more sensitive by increasing the activation
/// detection area to similar as build wars"; its outlines are Bridge Wars'
/// size, measured, and the wait it had in a wave is shorter too,
/// `last_stand`); none on Bridge Wars' own, as ever.
fn margin(venue: Venue) -> f32 {
    if venue == Venue::LastStand { 0.5 } else { 0.0 }
}

/// The roof of one stand, as a body under it meets it (since 2026-12-14):
/// the box round the whole stand across the ground, turned as the stand
/// is ([`tightest`]), which its roof covers from post to post, and the
/// ground the stand is on, the lowest of its corners, its posts' feet.
///
/// **Under a stand's roof a body keeps to the ground** (`crate::Motion`,
/// `crate::support`, `crate::resolve_player_solids`; Hajun, of the Black
/// Market's on the morning it came out: "jumping while inside the black
/// marketstall or getting hit, it make u stuck there"). An outline lies
/// under the front of its stand's roof, so whoever shops stands under the
/// roof, at the counter. The counter's top is 0.63 m over the ground and
/// the roof slopes down to 2.13 m at the front: a jump there, or a blow's
/// lift, took the legs higher than the counter, the roof's low front then
/// shoved the body back over it, and it came down standing on the
/// counter, between the roof's slope before it and the shelves behind,
/// with no way off. (And without a jump: the foot of a post at either end
/// of a stand is a step, 0.12 m, and the rail behind it another, 0.48 m
/// on, level with the counter.) So under a roof nothing lifts a body,
/// nothing higher than a step over the stand's ground holds it up, and
/// its legs meet the counter and the rails from a step over that ground
/// whatever height its feet are at, so that one coming in through the
/// air, or stood on a post's foot, is stopped at them as a walker is.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Roof {
    low: Vec2,
    high: Vec2,
    turn: Vec2,
    /// The ground its stand is on.
    pub(crate) foot: f32,
}

impl Roof {
    /// Whether the middle of a body whose feet are at `at` is under it:
    /// within its box across the ground, its feet within a step under the
    /// stand's ground and lower over it than a body is tall. (Whoever
    /// stands on the roof is over it: the lowest of it is higher than
    /// that, or nobody would walk in under it.)
    pub(crate) fn over(&self, at: Vec3) -> bool {
        let across = own(self.turn, at.xz());
        at.y > self.foot - crate::LAND_STEP_UP
            && at.y < self.foot + crate::PLAYER_HEIGHT
            && across.cmpge(self.low).all()
            && across.cmple(self.high).all()
    }
}

/// How far past the corners of a stand's roof, square to the world, any
/// of the stand itself may reach, in metres: its posts stand 8 cm past
/// each end of the roof's tiles, and the next stand is metres off.
const ROUND_A_ROOF: f32 = 0.5;

/// The roofs of the stands roofed in one material, given every corner of
/// every part in it across the ground, `roofs`, and every corner of every
/// object that has such a part, `stood`: one to each lot of the roofs'
/// corners ([`boxes`]), the box round every corner of the stand under it
/// and the lowest of them.
pub(crate) fn roofs_of(roofs: &[Vec2], stood: &[Vec3]) -> Vec<Roof> {
    boxes(roofs)
        .into_iter()
        .filter_map(|(low, high)| {
            let (low, high) = (low - ROUND_A_ROOF, high + ROUND_A_ROOF);
            let own: Vec<Vec3> = stood
                .iter()
                .copied()
                .filter(|corner| corner.xz().cmpge(low).all() && corner.xz().cmple(high).all())
                .collect();
            let foot = own.iter().map(|corner| corner.y).fold(f32::INFINITY, f32::min);
            let across: Vec<Vec2> = own.iter().map(|corner| corner.xz()).collect();
            let (turn, low, high) = tightest(&across);
            foot.is_finite().then_some(Roof { low, high, turn, foot })
        })
        .collect()
}

/// One map's shops: the outlines at its red stands, item shops, at its
/// blue ones, upgrade shops, and at its black one, the Black Market (since
/// 2026-12-13; none on a map without one); and the roof of every one of
/// those stands ([`Roof`], since 2026-12-14).
#[derive(Clone, Default, Debug)]
pub(crate) struct Stands {
    pub(crate) items: Vec<Zone>,
    pub(crate) upgrades: Vec<Zone>,
    pub(crate) black: Vec<Zone>,
    pub(crate) roofs: Vec<Roof>,
}

impl Stands {
    /// Which shop someone whose feet are at `at` stands in, if any, or
    /// within `margin` of.
    pub(crate) fn at(&self, at: Vec3, margin: f32) -> Option<Shop> {
        let within = |zones: &[Zone]| zones.iter().any(|zone| zone.holds_within(at, margin));
        if within(&self.items) {
            Some(Shop::Items)
        } else if within(&self.upgrades) {
            Some(Shop::Upgrades)
        } else if within(&self.black) {
            Some(Shop::BlackMarket)
        } else {
            None
        }
    }
}

/// Where the shops are, as each map has them, by its venue: read off every
/// map with outlines at its stands as it spawns ([`read_map`]): Bridge
/// Wars' and, since 2026-11-18, Last Stand's (Bridge Wars' alone until
/// then). Whether a shop there opens, and what it sells, is the fight's
/// ([`watch`]).
#[derive(Resource, Default, Debug)]
pub(crate) struct Shops(Vec<(Venue, Stands)>);

impl Shops {
    /// `venue`'s shops, if its map has any.
    pub(crate) fn on(&self, venue: Venue) -> Option<&Stands> {
        self.0.iter().find(|(on, _)| *on == venue).map(|(_, stands)| stands)
    }

    /// Which shop someone standing on `venue` with their feet at `at` is
    /// in, if any ([`margin`] round each outline there).
    pub(crate) fn at(&self, venue: Venue, at: Vec3) -> Option<Shop> {
        self.on(venue)?.at(at, margin(venue))
    }

    /// The roofs of `venue`'s stands, which a body under one keeps to the
    /// ground under ([`Roof`]); none on a map without shops.
    pub(crate) fn roofs(&self, venue: Venue) -> &[Roof] {
        self.on(venue).map_or(&[], |stands| stands.roofs.as_slice())
    }

    /// `venue`'s shops are `stands`, as its map has been read.
    fn set(&mut self, venue: Venue, stands: Stands) {
        self.0.retain(|(on, _)| *on != venue);
        self.0.push((venue, stands));
    }
}

/// What a shop's window shows (since 2026-11-18): its title, and a row of
/// cards to each of its shelves, each card as it stands for you now
/// ([`Offer`]). Bridge Wars' are made here, as they always were
/// ([`bridge_wars_stall`]); another fight's game makes its own of its own
/// wares and rules, Last Stand's swords at its own prices and its endless
/// upgrades, and hands them over ([`Stalls`]). The window lays them out
/// the same either way: a row of six or more of narrower cards, an upgrade
/// shop's taller ones, its title along its top.
#[derive(Clone, PartialEq, Debug, Default)]
pub(crate) struct Stall {
    pub(crate) title: String,
    pub(crate) shelves: Vec<Vec<Offer>>,
}

/// The shops' goods in a fight other than Bridge Wars, as its game hands
/// them to the window (since 2026-11-18): on `venue`, the fight's, what its
/// item shop and its upgrade shop show; a shop with no shelves shows
/// nothing, and does not open. **The fight's game owns it**: it writes it
/// as its game begins and then only as anything on it changes (the window
/// is put up again whenever it does, as it is whenever what you hold or
/// have changes), each card as it stands for you, and `Stalls::default()`
/// once as its game ends. On Bridge Wars' map its own are shown whatever
/// this holds.
#[derive(Resource, Clone, PartialEq, Debug, Default)]
pub(crate) struct Stalls {
    pub(crate) venue: Option<Venue>,
    pub(crate) items: Stall,
    pub(crate) upgrades: Stall,
}

/// Which shop's outline you are standing in, and whether you have shut it
/// by hand since you stepped into it.
#[derive(Resource, Default)]
struct Counter {
    inside: Option<Shop>,
    shut: bool,
}

/// A shop's window, and which shop's (put away while you drive an RC
/// Bomb's car, `arena::black::rc`).
#[derive(Component)]
pub(crate) struct ShopWindow(Shop);
/// A card: what a tap on it asks for ([`Pick`]), at which of the shops.
#[derive(Component)]
pub(crate) struct Card {
    pub(crate) pick: Pick,
    pub(crate) shop: Shop,
}
/// The cross on the window's corner.
#[derive(Component)]
struct CloseShop;

/// What a card asks for as it is pressed ([`press`]): one of Bridge Wars'
/// wares, asked for as `arena::Want`, as every card of its own is
/// ([`offer`]); or, on a card of another fight's game, the number that
/// game gave it, said as [`Picked`] for the game to read and make its own
/// ware of again (since 2026-11-18: Last Stand sells wares of its own,
/// `last_stand::Ware`, that are not Bridge Wars' and that nothing here
/// knows, its endless upgrades among them; mine, a number rather than any
/// one game's wares, so that the window needs to know none of them).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Pick {
    Ware(Ware),
    #[cfg_attr(not(test), allow(dead_code))]
    Own(u16),
}

/// A card of another fight's game pressed in its shop's window
/// ([`Pick::Own`], since 2026-11-18): on the fight's venue, at which of
/// its shops, and the number its game gave the card. The game reads it
/// itself, with a reader of its own, as Bridge Wars reads `arena::Want`;
/// written only while the fight is on.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Picked {
    pub(crate) venue: Venue,
    pub(crate) shop: Shop,
    pub(crate) pick: u16,
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Counter>()
        .init_resource::<Shops>()
        .init_resource::<Stalls>()
        .add_message::<Picked>()
        .add_observer(read_map)
        .add_observer(press)
        .add_systems(Update, (shut_by_hand, watch).chain().after(crate::move_bodies));
}

/// Reads the shops off a map once it has spawned, any map's: every corner
/// of every outline and of every red and every blue roof, where the map
/// puts them, kept by its venue if there are any ([`Shops`]); and, for the
/// ground each roofed stand is on ([`Roof`]), every corner of every object
/// with a roof among its parts.
#[allow(clippy::too_many_arguments)]
fn read_map(
    ready: On<WorldInstanceReady>,
    lands: Query<&Venue, With<Land>>,
    children: Query<&Children>,
    parents: Query<&ChildOf>,
    parts: Query<(&Mesh3d, &GltfMaterialName)>,
    every: Query<&Mesh3d>,
    placement: TransformHelper,
    meshes: Res<Assets<Mesh>>,
    mut shops: ResMut<Shops>,
) {
    // The map's own model, not a body's on it.
    let Ok(&venue) = lands.get(ready.entity) else {
        return;
    };
    let (mut outlines, mut red, mut blue, mut black) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    // The objects in Blender with a roof among their parts: the stands.
    let mut roofed: Vec<Entity> = Vec::new();
    for part in children.iter_descendants(ready.entity) {
        let Ok((mesh, material)) = parts.get(part) else {
            continue;
        };
        let outline = is_material(&material.0, ACTIVATION_MATERIAL);
        let roof = if is_material(&material.0, RED_ROOF_MATERIAL) {
            Some(&mut red)
        } else if is_material(&material.0, BLUE_ROOF_MATERIAL) {
            Some(&mut blue)
        } else if BLACK_ROOF_MATERIALS.iter().any(|roof| is_material(&material.0, roof)) {
            Some(&mut black)
        } else {
            None
        };
        if !outline && roof.is_none() {
            continue;
        }
        // A mesh of one material is a child of its object.
        if roof.is_some() {
            let object = parents.get(part).map_or(part, ChildOf::parent);
            if !roofed.contains(&object) {
                roofed.push(object);
            }
        }
        let (Some(mesh), Ok(place)) = (meshes.get(&mesh.0), placement.compute_global_transform(part)) else {
            continue;
        };
        let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
            continue;
        };
        let placed = points.iter().map(|&point| place.transform_point(Vec3::from(point)));
        match roof {
            Some(corners) => corners.extend(placed.map(|corner| corner.xz())),
            None => outlines.extend(placed),
        }
    }
    let mut stood: Vec<Vec3> = Vec::new();
    for object in roofed {
        for part in std::iter::once(object).chain(children.iter_descendants(object)) {
            let Ok(mesh) = every.get(part) else {
                continue;
            };
            let (Some(mesh), Ok(place)) = (meshes.get(&mesh.0), placement.compute_global_transform(part)) else {
                continue;
            };
            let Some(VertexAttributeValues::Float32x3(points)) = mesh.attribute(Mesh::ATTRIBUTE_POSITION) else {
                continue;
            };
            stood.extend(points.iter().map(|&point| place.transform_point(Vec3::from(point))));
        }
    }
    let stands = Stands {
        items: shop_zones(&outlines, &red),
        upgrades: shop_zones(&outlines, &blue),
        black: shop_zones(&outlines, &black),
        roofs: [&red, &blue, &black].into_iter().flat_map(|roofs| roofs_of(roofs, &stood)).collect(),
    };
    if stands.items.is_empty() && stands.upgrades.is_empty() {
        // Bridge Wars' map has to have them; any other may not.
        if venue.is_arena() {
            warn!(
                "Bridge Wars' map has no outlines in {ACTIVATION_MATERIAL:?} at stands roofed in {RED_ROOF_MATERIAL:?} or {BLUE_ROOF_MATERIAL:?}"
            );
        }
        return;
    }
    if venue.is_arena() && (stands.items.is_empty() || stands.upgrades.is_empty()) {
        warn!(
            "Bridge Wars' map has {} outlines in {ACTIVATION_MATERIAL:?} at stands roofed in {RED_ROOF_MATERIAL:?} and {} at stands in {BLUE_ROOF_MATERIAL:?}",
            stands.items.len(),
            stands.upgrades.len()
        );
    }
    if venue.is_arena() && stands.black.len() != 1 {
        warn!("Bridge Wars' map has {} outlines at a stand roofed in {BLACK_ROOF_MATERIALS:?}, not one", stands.black.len());
    }
    let stood_under = [&red, &blue, &black].into_iter().map(|roofs| boxes(roofs).len()).sum::<usize>();
    if stands.roofs.len() != stood_under {
        warn!(
            "{venue:?}: {stood_under} roofed stands and the ground under {} of them: under the others a jump may leave a body on the counter",
            stands.roofs.len()
        );
    }
    info!(
        "{venue:?}'s shops: {} item shops, {} upgrade shops and {} black market, under {} roofs",
        stands.items.len(),
        stands.upgrades.len(),
        stands.black.len(),
        stands.roofs.len()
    );
    shops.set(venue, stands);
}

/// The shops at the stands with these `roofs`, given every corner of every
/// outline on the ground and of every such roof, across the ground: the
/// box round each outline whose middle is at the middle of one of them,
/// turned as the outline is ([`tightest`]), on the ground the outline
/// marks (the highest of its corners, less [`OUTLINE_OVER`]).
pub(crate) fn shop_zones(outlines: &[Vec3], roofs: &[Vec2]) -> Vec<Zone> {
    let middle = |(low, high): &(Vec2, Vec2)| (*low + *high) * 0.5;
    let roofs: Vec<Vec2> = boxes(roofs).iter().map(middle).collect();
    let across: Vec<Vec2> = outlines.iter().map(|corner| corner.xz()).collect();
    boxes(&across)
        .into_iter()
        .filter(|outline| roofs.iter().any(|roof| roof.distance(middle(outline)) <= AT_ITS_STAND))
        .map(|(low, high)| {
            let in_it = |corner: &&Vec3| corner.xz().cmpge(low).all() && corner.xz().cmple(high).all();
            let corners: Vec<Vec2> = outlines.iter().filter(in_it).map(|corner| corner.xz()).collect();
            let (turn, low, high) = tightest(&corners);
            Zone {
                low,
                high,
                floor: outlines.iter().filter(in_it).map(|corner| corner.y).fold(f32::NEG_INFINITY, f32::max) - OUTLINE_OVER,
                turn,
            }
        })
        .collect()
}

/// The box round each lot of `corners` no more than [`ONE_THING`] apart,
/// as its lowest and highest corners.
fn boxes(corners: &[Vec2]) -> Vec<(Vec2, Vec2)> {
    let mut boxes: Vec<(Vec2, Vec2)> = Vec::new();
    for &corner in corners {
        let near = boxes
            .iter_mut()
            .find(|(low, high)| corner.cmpge(*low - ONE_THING).all() && corner.cmple(*high + ONE_THING).all());
        match near {
            Some((low, high)) => {
                *low = low.min(corner);
                *high = high.max(corner);
            }
            None => boxes.push((corner, corner)),
        }
    }
    // Two lots that grew to within reach of each other are one thing's.
    let mut merged = true;
    while merged {
        merged = false;
        'all: for i in 0..boxes.len() {
            for j in i + 1..boxes.len() {
                let ((a, b), (c, d)) = (boxes[i], boxes[j]);
                if (a - ONE_THING).cmple(d).all() && (c - ONE_THING).cmple(b).all() {
                    boxes[i] = (a.min(c), b.max(d));
                    boxes.swap_remove(j);
                    merged = true;
                    break 'all;
                }
            }
        }
    }
    boxes
}

/// Whether someone whose feet are at `at` stands in one of `zones`.
#[cfg_attr(not(test), allow(dead_code))]
pub(crate) fn in_a_shop(zones: &[Zone], at: Vec3) -> bool {
    zones.iter().any(|zone| zone.holds(at))
}

/// Opens a shop as you step into its outline in a game that is on, and
/// shuts it as you step out of it, die, or the game ends; shut by hand
/// ([`shut_by_hand`], [`press`]), it stays shut until you have stepped
/// out and in again. Up, it is put up again whenever what you hold or
/// have changes, so that every card says how it stands.
///
/// In any fight (since 2026-11-18): on the fight's venue, at its map's
/// stands, showing what is sold there ([`stall_of`]); where nothing is,
/// no window.
#[allow(clippy::too_many_arguments)]
fn watch(
    fighting: Res<Fighting>,
    (shops, stalls): (Res<Shops>, Res<Stalls>),
    dialog: Res<DialogUp>,
    (stock, black): (Res<Resources>, Res<BlackStock>),
    outfit: Res<Outfit>,
    me: Query<(&Transform, &Venue, Has<Dead>), With<Player>>,
    windows: Query<(Entity, &ShopWindow)>,
    mut counter: ResMut<Counter>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut pictures: ResMut<Pictures>,
    mut commands: Commands,
) {
    let you = me.single().ok().map(|(at, &venue, dead)| (at.translation, venue, dead));
    // Whether you stand in it is asked as though no dialog were up, so
    // that one coming and going (the back button's box, since 2026-12-06)
    // puts the shop away meanwhile without forgetting that you had shut
    // it, which it did: shut, then the box and Cancel, and it was up again.
    let inside = shop_open(&fighting, false, you, &shops, &stalls);
    let up = windows.iter().next();
    let Some((venue, shop)) = inside else {
        if let Some((window, _)) = up {
            commands.entity(window).despawn();
        }
        if counter.inside.is_some() || counter.shut {
            *counter = Counter::default();
        }
        return;
    };
    if counter.inside != Some(shop) {
        *counter = Counter {
            inside: Some(shop),
            shut: false,
        };
    }
    if counter.shut || dialog.0 {
        if let Some((window, _)) = up {
            commands.entity(window).despawn();
        }
        return;
    }
    let fresh = up.is_some_and(|(_, which)| which.0 == shop)
        && !stock.is_changed()
        && !outfit.is_changed()
        && !stalls.is_changed()
        && !black.is_changed();
    if fresh {
        return;
    }
    if let Some((window, _)) = up {
        commands.entity(window).despawn();
    }
    let stall = stall_of(venue, shop, &outfit, &stock.held, &stalls, black.0);
    // (A stall with nothing to sell puts up no window: the Black Market's
    // in a game that has not said what it sells.)
    if stall.shelves.iter().all(Vec::is_empty) {
        return;
    }
    open(&mut commands, &assets, &mut images, &mut pictures, shop, &stall);
}

/// Which shop is open to `you` (where your feet are, on which venue, and
/// whether you are dead), if any, and on which venue: in a game that is
/// on, with no `dialog` up, alive, standing on the fight's venue in the
/// outline of a shop there that sells something ([`sells`]). Watched, the
/// computer's player in your seat does its own buying (`arena::watch`).
fn shop_open(fighting: &Fighting, dialog: bool, you: Option<(Vec3, Venue, bool)>, shops: &Shops, stalls: &Stalls) -> Option<(Venue, Shop)> {
    if !fighting.playing || fighting.watched || dialog {
        return None;
    }
    let (at, venue, dead) = you?;
    if fighting.venue != Some(venue) || dead {
        return None;
    }
    let shop = shops.at(venue, at)?;
    sells(venue, shop, stalls).then_some((venue, shop))
}

/// Whether anything is sold at the `shop` of `venue`'s map: always on
/// Bridge Wars' map, what Bridge Wars sells; on any other, whatever the
/// fight's game hands over for it ([`Stalls`]), if anything.
fn sells(venue: Venue, shop: Shop, stalls: &Stalls) -> bool {
    venue.is_arena() || (stalls.venue == Some(venue) && !stalls.of(shop).shelves.is_empty())
}

/// What the window of the `shop` of `venue`'s map shows, for someone with
/// `outfit` holding `held`: Bridge Wars' own on its map
/// ([`bridge_wars_stall`]; at the Black Market, what `black` says its game
/// sells, [`black_stall`]); elsewhere, what the fight's game hands over
/// ([`Stalls`]).
fn stall_of(venue: Venue, shop: Shop, outfit: &Outfit, held: &Purse, stalls: &Stalls, black: Option<Stock>) -> Stall {
    match (venue.is_arena(), shop) {
        (true, Shop::BlackMarket) => black.map_or_else(Stall::default, |sold| black_stall(&sold, outfit, held)),
        (true, _) => bridge_wars_stall(shop, outfit, held),
        (false, _) => stalls.of(shop).clone(),
    }
}

/// A stall with nothing on it.
static NOTHING: Stall = Stall {
    title: String::new(),
    shelves: Vec::new(),
};

impl Stalls {
    /// What `shop` shows: nothing at a Black Market, which is Bridge Wars'
    /// alone.
    pub(crate) fn of(&self, shop: Shop) -> &Stall {
        match shop {
            Shop::Items => &self.items,
            Shop::Upgrades => &self.upgrades,
            Shop::BlackMarket => &NOTHING,
        }
    }
}

/// The Black Market's window (since 2026-12-13), for someone with `outfit`
/// holding `held`: its title out of the file, and a card to each of its
/// nine things that `sold` says this game's stall sells, the cheapest
/// first ([`shown_order`]), each as [`offer`] makes Bridge Wars' cards; in
/// rows of four at the most ([`BLACK_ROW`], [`rows`]). One row of four
/// until 2026-12-15 (Hajun: "4 of these items should be chosen at random
/// on each game with no separate anouncement"; one row, the
/// integrator's), and since then, all eight sold in every game ("ok lets
/// change it so every game all 8 items are sold."), two: since 2026-12-16
/// the Lifeline, the Sleep Dart, the EMP and the Ground Slam over the RC
/// Bomb, the Giant Potion, the Graveyard and the Knight (until then in the
/// nine's order, the Ground Slam, the RC Bomb, the Sleep Dart and the EMP
/// over the Graveyard, the Knight, the Giant Potion and the Lifeline).
pub(crate) fn black_stall(sold: &Stock, outfit: &Outfit, held: &Purse) -> Stall {
    let cards = shown_order(sold).into_iter().map(|utility| offer(Ware::Utility(utility), outfit, held)).collect();
    Stall {
        title: ui().words.market.black_market.clone(),
        shelves: rows(cards, BLACK_ROW),
    }
}

/// What `sold` sells, in the order the Black Market's window shows it:
/// since 2026-12-16 the cheapest first (Hajun: "order the blackmarket shop
/// stall by increasing price order"; [`PRICE_ORDER`]), by what someone
/// holding none of it pays ([`price`]: skulls, or amethyst with skulls
/// off), and of a price A to Z by the name its card shows ([`black_name`];
/// mine, as Hajun has the bag's shop within a rarity since 2026-12-15).
/// The window's own order alone: what the stall sells, and whatever goes
/// by it, are as they were. Off, the nine's order.
fn shown_order(sold: &Stock) -> Vec<Utility> {
    let mut kinds: Vec<Utility> = sold.iter().copied().collect();
    if PRICE_ORDER {
        let bare = Outfit::default();
        kinds.sort_by_cached_key(|&kind| {
            let cost = price(Ware::Utility(kind), &bare.kit, &bare.team).map_or(u16::MAX, |(_, cost)| cost);
            (cost, black_name(kind).to_lowercase())
        });
    }
    kinds
}

/// `cards` in rows of `most` at the most, in their order, as few rows as
/// that leaves and as even as they come, any longer row first: eight two
/// rows of four, four one row, seven a row of four over one of three, and
/// nine three rows of three. None for none.
fn rows<T>(mut cards: Vec<T>, most: usize) -> Vec<Vec<T>> {
    let count = cards.len().div_ceil(most.max(1));
    (0..count)
        .map(|row| {
            let take = cards.len().div_ceil(count - row);
            cards.drain(..take).collect()
        })
        .collect()
}

/// Bridge Wars' own `shop`, for someone with `outfit` holding `held`: its
/// title out of the file, and a card for everything on its shelves
/// ([`shelves`], [`offer`]), as the window has always shown them.
pub(crate) fn bridge_wars_stall(shop: Shop, outfit: &Outfit, held: &Purse) -> Stall {
    let words = &ui().words.market;
    Stall {
        title: match shop {
            Shop::Items => words.items.clone(),
            Shop::Upgrades => words.upgrades.clone(),
            Shop::BlackMarket => ui().words.market.black_market.clone(),
        },
        shelves: shelves(shop)
            .into_iter()
            .map(|shelf| shelf.into_iter().map(|ware| offer(ware, outfit, held)).collect())
            .collect(),
    }
}

/// What each shop sells, a row of cards to a kind of thing.
fn shelves(shop: Shop) -> Vec<Vec<Ware>> {
    match shop {
        // What builds bridges, and the swords; the shields, the tracker
        // and the trap; and what is thrown, then what is drunk. (Seven
        // things go on the buttons since the leap potion, 2026-11-14: a
        // row of seven cards would reach under the buttons on the right,
        // so the Bridge Builder stands beside the bridge it builds. And
        // eight since the trap, 2026-12-06, which for the same reason
        // stands beside the tracker, the other thing that is for finding
        // and stopping people, and not in the row of what is thrown. And
        // nine since the sentry, 2026-12-12, the sixth of that row, beside
        // the trap, the other thing that is thrown to stay where it lands:
        // mine.)
        Shop::Items => vec![
            vec![Ware::Bridge, Ware::Utility(Utility::Builder), Ware::Sword(1), Ware::Sword(2), Ware::Sword(3)],
            vec![
                Ware::Shield(1),
                Ware::Shield(2),
                Ware::Shield(3),
                Ware::Compass,
                Ware::Utility(Utility::Snare),
                Ware::Utility(Utility::Sentry),
            ],
            [
                Utility::Fireball,
                Utility::Dynamite,
                Utility::Speed,
                Utility::Leap,
                Utility::Invisibility,
                Utility::Healing,
            ]
            .into_iter()
            .map(Ware::Utility)
            .collect(),
        ],
        // The team's own: its generator, swords, shields and building;
        // and its island's, the heal pool, the trap and, since
        // 2026-11-30, its anchor's laser and fortifying (one row of six
        // until then); the fortifying not since 2026-12-11 (Hajun:
        // "remove the "fortify anchor" upgrade from the upgrade shop";
        // `rules::FORTIFY_SOLD`, off), the row three cards.
        Shop::Upgrades => vec![
            vec![Ware::Forge, Ware::StrongerSwords, Ware::BetterShields, Ware::BuildSpeed],
            [Ware::HealPool, Ware::Trap, Ware::AnchorLaser, Ware::FortifyAnchor]
                .into_iter()
                .filter(|ware| *ware != Ware::FortifyAnchor || rules::FORTIFY_SOLD)
                .collect(),
        ],
        // What the Black Market sells is its game's ([`black_stall`]).
        Shop::BlackMarket => Vec::new(),
    }
}

/// How a card stands for you: to be bought, for so many of an item, which
/// you have or have not; yours already; with no more of it to have; or,
/// for something that goes on a button, with every button taken by
/// another kind. Each but the first says so in the file's word
/// (`words.market`); an upgrade that never ends is never `Max`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum State {
    Buy { item: Item, cost: u16, able: bool },
    Owned,
    Max,
    Taken,
}

/// Everything a card shows: what it sells, which a tap on it asks for
/// ([`Pick`]: `arena::Want` for Bridge Wars' wares, [`Picked`] for
/// another game's); its picture and the colour that is tinted; its name
/// and the line under it; how many of its steps have been taken, of how
/// many, for an upgrade that goes by steps (none for one that goes on
/// without end, whose step its line can say); how many of it are on your
/// buttons; and how it stands for you. Any fight's game makes its own
/// cards of these (a [`Stall`]), as [`offer`] does Bridge Wars'.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Offer {
    pub(crate) pick: Pick,
    pub(crate) picture: Picture,
    pub(crate) tint: Color,
    pub(crate) name: String,
    pub(crate) stat: String,
    pub(crate) pips: Option<(u8, u8)>,
    pub(crate) held: u8,
    pub(crate) state: State,
}

/// The picture of something for the second button, and the colour it is
/// tinted: on its card here, and on the button (`utility`). The
/// dynamite's is in two colours of its own, and tinted white, which
/// leaves it as it is (`hud::Picture::in_its_own_colours`). The trap's
/// is the trap lying open, seen from over it.
pub(crate) fn look_of(utility: Utility) -> (Picture, Color) {
    let file = ui();
    let colours = file.colours;
    match utility {
        Utility::Fireball => (Picture::Fireball, colours.arena.fireball),
        Utility::Builder => (Picture::Builder, colours.hud.icon),
        Utility::Speed => (Picture::Flask, colours.arena.potion_speed),
        Utility::Invisibility => (Picture::Flask, colours.arena.potion_invisibility),
        Utility::Healing => (Picture::Flask, colours.arena.potion_healing),
        Utility::Dynamite => (Picture::Dynamite, Color::WHITE),
        Utility::Leap => (Picture::Flask, colours.arena.potion_leap),
        Utility::Snare => (Picture::Snare, colours.arena.snare),
        Utility::Sentry => (Picture::Sentry, colours.arena.sentry),
        // The Black Market's (since 2026-12-13), each in its own colour out
        // of its own block of the file (`black`).
        Utility::Slam => (Picture::Slam, file.black.slam.picture),
        Utility::RcBomb => (Picture::RcBomb, file.black.rc.picture),
        Utility::Dart => (Picture::Dart, file.black.dart.picture),
        Utility::Emp => (Picture::Emp, file.black.emp.picture),
        Utility::Graveyard => (Picture::Graveyard, file.black.graveyard.picture),
        Utility::Knight => (Picture::Knight, file.black.knight.picture),
        Utility::Giant => (Picture::Giant, file.black.giant.picture),
        Utility::LuckyBox => (Picture::LuckyBox, file.black.lucky.picture),
        Utility::Grip => (Picture::Grip, file.black.grip.picture),
    }
}

/// What one of the Black Market's nine is called, out of its block of the
/// file (`black`); nothing for anything else, whose name is the shops'
/// (`words.market`).
pub(crate) fn black_name(utility: Utility) -> String {
    let black = &ui().black;
    match utility {
        Utility::Slam => black.slam.name.clone(),
        Utility::RcBomb => black.rc.name.clone(),
        Utility::Dart => black.dart.name.clone(),
        Utility::Emp => black.emp.name.clone(),
        Utility::Graveyard => black.graveyard.name.clone(),
        Utility::Knight => black.knight.name.clone(),
        Utility::Giant => black.giant.name.clone(),
        Utility::LuckyBox => black.lucky.name.clone(),
        Utility::Grip => black.grip.name.clone(),
        _ => String::new(),
    }
}

/// The card for `ware` in Bridge Wars' shops, as it stands for someone
/// with `outfit` holding `held`: its words out of the file, its numbers
/// out of the rules.
pub(crate) fn offer(ware: Ware, outfit: &Outfit, held: &Purse) -> Offer {
    let file = ui();
    let (words, colours) = (&file.words.market, file.colours);
    let (kit, team) = (&outfit.kit, &outfit.team);
    let whole = |number: f32| format!("{number:.0}");
    let percent = |share: f32| format!("{:.0}", share * 100.0);
    let tier = |tier: u8| usize::from(tier.clamp(1, 3));
    let (picture, tint, name, stat, pips) = match ware {
        Ware::Bridge => (
            Picture::Plank,
            colours.hud.icon,
            words.bridge.clone(),
            fill(&words.bridge_stat, &[("metres", &whole(rules::BRIDGE_A_BUY))]),
            None,
        ),
        Ware::Sword(sword) => (
            Picture::Sword,
            colours.arena.sword(sword),
            words.swords[tier(sword) - 1].clone(),
            fill(&words.sword_stat, &[("damage", &whole(rules::SWORD_DAMAGE[tier(sword)]))]),
            None,
        ),
        Ware::Shield(shield) => (
            Picture::Shield,
            // The ball of force's own colour, solid.
            colours.arena.shield(shield).with_alpha(1.0),
            words.shields[tier(shield) - 1].clone(),
            fill(&words.shield_stat, &[("share", &percent(rules::SHIELD_SHARE[tier(shield)]))]),
            None,
        ),
        Ware::Utility(utility) => {
            let (picture, tint) = look_of(utility);
            let (name, stat) = match utility {
                Utility::Fireball => (
                    &words.fireball,
                    fill(&words.fireball_stat, &[("damage", &whole(rules::FIREBALL_DAMAGE))]),
                ),
                Utility::Builder => (
                    &words.builder,
                    fill(&words.builder_stat, &[("metres", &whole(rules::BUILDER_METRES))]),
                ),
                Utility::Speed => (
                    &words.speed,
                    fill(
                        &words.speed_stat,
                        &[("more", &percent(rules::FAST - 1.0)), ("seconds", &whole(rules::FAST_SECS))],
                    ),
                ),
                Utility::Invisibility => (
                    &words.invisibility,
                    fill(&words.invisibility_stat, &[("seconds", &whole(rules::UNSEEN_SECS))]),
                ),
                Utility::Healing => (&words.healing, fill(&words.healing_stat, &[("share", &percent(rules::HEALING))])),
                Utility::Dynamite => (
                    &words.dynamite,
                    fill(&words.dynamite_stat, &[("damage", &whole(rules::DYNAMITE_DAMAGE))]),
                ),
                Utility::Leap => (
                    &words.leap,
                    fill(
                        &words.leap_stat,
                        &[("times", &whole(rules::LEAP)), ("seconds", &whole(rules::LEAP_SECS))],
                    ),
                ),
                Utility::Snare => (&words.snare, fill(&words.snare_stat, &[("seconds", &whole(rules::SNARE_HOLDS))])),
                Utility::Sentry => (
                    &words.sentry,
                    fill(
                        &words.sentry_stat,
                        &[("damage", &whole(rules::SENTRY_DAMAGE)), ("seconds", &format!("{}", rules::SENTRY_EVERY))],
                    ),
                ),
                // The Black Market's (since 2026-12-13): each its name and
                // its card's line out of its own block of the file, the
                // numbers in it its rules'.
                Utility::Slam => (
                    &file.black.slam.name,
                    fill(&file.black.slam.card, &[("seconds", &whole(black::slam::SLAM_FLAT))]),
                ),
                Utility::RcBomb => (
                    &file.black.rc.name,
                    fill(&file.black.rc.card, &[("damage", &whole(black::rc::RC_DAMAGE))]),
                ),
                Utility::Dart => (
                    &file.black.dart.name,
                    fill(&file.black.dart.card, &[("seconds", &whole(black::dart::DART_SLEEP))]),
                ),
                Utility::Emp => (
                    &file.black.emp.name,
                    fill(&file.black.emp.card, &[("seconds", &whole(black::emp::EMP_SECS + black::emp::EMP_AFTER))]),
                ),
                Utility::Graveyard => (
                    &file.black.graveyard.name,
                    fill(&file.black.graveyard.card, &[("count", &black::graveyard::GHOULS.to_string())]),
                ),
                // (Guarding your anchor until it is killed since later on
                // 2026-12-15, `knight::GUARDS`.)
                Utility::Knight if black::knight::GUARDS => (&file.black.knight.name, file.black.knight.guards.clone()),
                Utility::Knight => (
                    &file.black.knight.name,
                    fill(&file.black.knight.card, &[("seconds", &whole(black::knight::KNIGHT_SECS))]),
                ),
                Utility::Giant => (
                    &file.black.giant.name,
                    fill(&file.black.giant.card, &[("seconds", &whole(black::giant::GIANT_SECS))]),
                ),
                Utility::LuckyBox => (&file.black.lucky.name, file.black.lucky.card.clone()),
                Utility::Grip => (&file.black.grip.name, file.black.grip.card.clone()),
            };
            (picture, tint, name.clone(), stat, None)
        }
        Ware::Forge => {
            // The next step, or, with every step taken, the last.
            let step = usize::from(team.forge.min(rules::FORGE_MOST - 1));
            let tint = match step {
                2 => colours.arena.item_amethyst,
                3 => colours.arena.fireball,
                _ => colours.hud.icon,
            };
            (
                Picture::Forge,
                tint,
                words.forge[step].clone(),
                words.forge_stats[step].clone(),
                Some((team.forge, rules::FORGE_MOST)),
            )
        }
        Ware::StrongerSwords => (
            Picture::SwordPlus,
            colours.hud.icon,
            words.stronger_swords.clone(),
            fill(&words.stronger_swords_stat, &[("damage", &whole(rules::STRONGER_SWORDS))]),
            None,
        ),
        Ware::BetterShields => (
            Picture::ShieldPlus,
            colours.hud.icon,
            words.better_shields.clone(),
            fill(&words.better_shields_stat, &[("share", &percent(rules::BETTER_SHIELDS))]),
            Some((team.shields, rules::BETTER_SHIELDS_MOST)),
        ),
        Ware::HealPool => (
            Picture::Cross,
            colours.arena.heal_pool,
            words.heal_pool.clone(),
            fill(
                &words.heal_pool_stat,
                &[("health", &whole(rules::HEAL_POOL)), ("seconds", &format!("{}", rules::HEAL_POOL_EVERY))],
            ),
            None,
        ),
        Ware::Trap => (
            Picture::Eye,
            colours.arena.trap,
            words.trap.clone(),
            fill(&words.trap_stat, &[("seconds", &whole(rules::BLIND_SECS))]),
            Some((team.traps, rules::TRAPS_MOST)),
        ),
        Ware::Compass => (
            Picture::Compass,
            colours.arena.compass.with_alpha(1.0),
            words.compass.clone(),
            words.compass_stat.clone(),
            None,
        ),
        Ware::BuildSpeed => {
            // The next step, or, with every step taken, the last: how
            // fast the team builds once it has it.
            let step = usize::from(team.build_speed.min(rules::BUILD_SPEED_MOST - 1));
            (
                Picture::BuilderPlus,
                colours.hud.icon,
                words.build_speed[step].clone(),
                fill(&words.build_speed_stat, &[("percent", &percent(rules::BUILD_PACE[step + 1]))]),
                Some((team.build_speed, rules::BUILD_SPEED_MOST)),
            )
        }
        // The anchor's laser, step by step: what the next shoots for, or,
        // with every step taken, the last (since 2026-11-30).
        Ware::AnchorLaser => {
            let step = usize::from(team.laser.min(rules::LASER_MOST - 1));
            (
                Picture::Beam,
                colours.arena.anchor_mine.with_alpha(1.0),
                words.anchor_laser[step].clone(),
                fill(
                    &words.anchor_laser_stat,
                    &[("damage", &whole(rules::LASER_DAMAGE[step + 1])), ("seconds", &format!("{}", rules::LASER_EVERY))],
                ),
                Some((team.laser, rules::LASER_MOST)),
            )
        }
        Ware::FortifyAnchor => {
            let step = usize::from(team.fortify.min(rules::FORTIFY_MOST - 1));
            (
                Picture::Crystal,
                colours.arena.anchor_mine.with_alpha(1.0),
                words.fortify[step].clone(),
                fill(&words.fortify_stat, &[("health", &whole(rules::FORTIFY))]),
                Some((team.fortify, rules::FORTIFY_MOST)),
            )
        }
    };
    let state = match price(ware, kit, team) {
        Some((item, cost)) => State::Buy {
            item,
            cost,
            able: held[item.index()] >= cost,
        },
        None => match ware {
            Ware::Sword(_) | Ware::Shield(_) | Ware::StrongerSwords | Ware::HealPool | Ware::Compass => State::Owned,
            // A Knight that guards of yours alive (since later on
            // 2026-12-15, Hajun's: "u cannot buy another knight item while
            // ur knight is still alive"): the most there is, its button or
            // not.
            Ware::Utility(Utility::Knight) if black::knight::GUARDS && kit.knight_until != 0 => State::Max,
            // None of it, and not to be had: every button holds another
            // kind (five buttons since 2026-11-13; with the one there was,
            // any other kind on it); or, for a Lucky Box, which takes a
            // button of its own each, every button holds something.
            Ware::Utility(utility) if kit.slot_for(utility).is_none() => State::Taken,
            _ => State::Max,
        },
    };
    let on_the_button = match ware {
        Ware::Utility(utility) => kit.held(utility),
        _ => 0,
    };
    Offer {
        pick: Pick::Ware(ware),
        picture,
        tint,
        name,
        stat,
        pips,
        held: on_the_button,
        state,
    }
}

/// How wide a card is in a row of `cards` of them, as a share of the short
/// side of the screen.
fn card_width(cards: usize) -> f32 {
    if cards > 5 { NARROW_CARD } else { CARD_WIDTH }
}

/// How wide a row of `cards` of them makes the window, margins and all.
#[cfg(test)]
fn row_width(cards: usize) -> f32 {
    cards as f32 * card_width(cards) + cards.saturating_sub(1) as f32 * GAP + 2.0 * PAD
}

/// A shop's window, drawn as the friends' panel is (`window`): its title
/// along its top, from the left, the cross in its corner, and a row of
/// cards to each of its shelves, as the `stall` has them; where it stands
/// on the screen, and how tall its cards are, by which `shop` it is.
fn open(
    commands: &mut Commands,
    assets: &AssetServer,
    images: &mut Assets<Image>,
    pictures: &mut Pictures,
    shop: Shop,
    stall: &Stall,
) {
    let colours = ui().colours.window;
    let top = match shop {
        Shop::Items => TOP_ITEMS,
        Shop::Upgrades => TOP_UPGRADES,
        Shop::BlackMarket => TOP_BLACK,
    };
    commands
        .spawn((
            InArena,
            ShopWindow(shop),
            window::pane(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Vh(top),
                align_items: AlignItems::Center,
                row_gap: Val::VMin(GAP),
                padding: UiRect::all(Val::VMin(PAD)),
                ..default()
            }),
            // Half its own width back, so that it is centred.
            UiTransform::from_translation(Val2::new(Val::Percent(-50.0), Val::ZERO)),
            // Under a dialog, and under the line that says what the
            // game's timetable has just done (`arena::alert`).
            GlobalZIndex(builder::DIALOG_LAYER - 2),
        ))
        .with_children(|pane| {
            // As wide as the window, whatever its rows come to, so that
            // the title begins at its left.
            pane.spawn((
                Node {
                    align_self: AlignSelf::Stretch,
                    height: Val::VMin(HEADER),
                    align_items: AlignItems::Center,
                    padding: UiRect::left(Val::VMin(TITLE_IN)),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
                children![window::words(stall.title.clone(), window::TITLE, colours.title)],
            ));
            for shelf in &stall.shelves {
                pane.spawn((
                    Node {
                        column_gap: Val::VMin(GAP),
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                    .with_children(|row| {
                        let height = match shop {
                            Shop::Items | Shop::BlackMarket => CARD_HEIGHT,
                            Shop::Upgrades => UPGRADE_CARD_HEIGHT,
                        };
                        let width = card_width(shelf.len());
                        for offer in shelf {
                            card(row, images, pictures, shop, offer, width, height);
                        }
                    });
            }
            pane.spawn(window::cross_at(assets.load("icons/close.png"), CloseShop, CLOSE, CLOSE_IN, CLOSE_IN));
        });
}

/// One card of `shop`'s, `width` wide and `height` tall: the picture, the
/// name, the line under it, the pips of an upgrade that goes by steps,
/// and the price, or why there is none. Lit under the pointer only if it
/// can be bought; blocked out otherwise.
fn card(
    row: &mut ChildSpawnerCommands,
    images: &mut Assets<Image>,
    pictures: &mut Pictures,
    shop: Shop,
    offer: &Offer,
    width: f32,
    height: f32,
) {
    let file = ui();
    let (colours, words) = (file.colours, &file.words.market);
    let able = matches!(offer.state, State::Buy { able: true, .. });
    // A window's card, as a game's is in the selector: dark, its words
    // white and the line under them fainter; and blocked out, fainter
    // altogether.
    let (look, ink, soft) = window::card(able);
    let tint = if able || offer.state == State::Owned {
        // Yours already, it keeps its colour.
        offer.tint
    } else {
        // Out of reach, it is blocked out with the rest.
        offer.tint.with_alpha(offer.tint.alpha() * 0.35)
    };
    row.spawn((
        Card { pick: offer.pick, shop },
        TakesPress,
        Button,
        Node {
            width: Val::VMin(width),
            height: Val::VMin(height),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            padding: UiRect::axes(Val::VMin(0.6), Val::VMin(1.0)),
            border_radius: BorderRadius::all(Val::VMin(window::CARD_ROUNDED)),
            ..default()
        },
        BackgroundColor(look.idle),
        look,
    ))
    .with_children(|card| {
        card.spawn((
            ImageNode::new(pictures.of(images, offer.picture)).with_color(tint),
            Node {
                width: Val::VMin(PICTURE),
                height: Val::VMin(PICTURE),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ));
        card.spawn((
            builder::label(offer.name.clone(), NAME, ink),
            Node {
                max_width: Val::Percent(100.0),
                ..default()
            },
        ));
        card.spawn(builder::label(offer.stat.clone(), STAT, soft));
        // Its steps, a pip to each: those taken lit.
        if let Some((taken, of)) = offer.pips {
            {
                card.spawn((
                    Node {
                        column_gap: Val::VMin(PIP * 0.6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|pips| {
                    for pip in 0..of {
                        pips.spawn((
                            Node {
                                width: Val::VMin(PIP),
                                height: Val::VMin(PIP),
                                border_radius: BorderRadius::all(Val::Percent(50.0)),
                                ..default()
                            },
                            BackgroundColor(if pip < taken { colours.arena.pip } else { colours.arena.pip_off }),
                            Pickable::IGNORE,
                        ));
                    }
                });
            }
        }
        match offer.state {
            State::Buy { item, cost, .. } => {
                card.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: Val::VMin(0.8),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|price| {
                    let coin = colours.arena.item(item);
                    price.spawn((
                        ImageNode::new(images.add(hud::item_picture(item)))
                            .with_color(if able { coin } else { coin.with_alpha(0.4) }),
                        Node {
                            width: Val::VMin(PRICE_ICON),
                            height: Val::VMin(PRICE_ICON),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                    // (Skulls in halves, "1" or "2.5", and red when you
                    // are short: since 2026-12-15.)
                    let ink = if SKULLS_SHORT_RED && item == Item::Skull && !able { colours.bag.price_cannot_afford } else { ink };
                    price.spawn(builder::label(item.shown(cost), PRICE, ink));
                });
            }
            State::Owned => {
                card.spawn(builder::label(words.owned.clone(), STAT, soft));
            }
            State::Max => {
                card.spawn(builder::label(words.max.clone(), STAT, soft));
            }
            State::Taken => {
                card.spawn(builder::label(words.taken.clone(), STAT, soft));
            }
        }
        // How many of it are on your second button, in the card's corner.
        if offer.held > 0 {
            card.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::VMin(1.0),
                    top: Val::VMin(0.6),
                    ..default()
                },
                Pickable::IGNORE,
                children![builder::label(format!("x{}", offer.held), STAT, colours.window.name)],
            ));
        }
    });
}

/// A tap on a card asks for what it sells, at once ([`asked`]: Bridge
/// Wars' `arena::sell`, which knows whether you can have it, or the
/// fight's own game); a tap on the cross shuts the shop.
fn press(
    click: On<Pointer<Click>>,
    cards: Query<&Card>,
    closes: Query<(), With<CloseShop>>,
    fighting: Res<Fighting>,
    mut counter: ResMut<Counter>,
    mut wants: MessageWriter<Want>,
    mut picked: MessageWriter<Picked>,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if closes.contains(click.entity) {
        counter.shut = true;
        return;
    }
    let Ok(card) = cards.get(click.entity) else {
        return;
    };
    let (want, pick) = asked(card, &fighting);
    if let Some(want) = want {
        wants.write(want);
    }
    if let Some(pick) = pick {
        picked.write(pick);
    }
}

/// What a press on `card` asks for, as the fight stands: while it is on,
/// one of Bridge Wars' wares as `arena::Want`, wherever it is pressed, as
/// every card did until 2026-11-18; another game's own as [`Picked`], on
/// the fight's venue, at the card's shop. Nothing out of a fight.
fn asked(card: &Card, fighting: &Fighting) -> (Option<Want>, Option<Picked>) {
    if !fighting.playing {
        return (None, None);
    }
    match card.pick {
        Pick::Ware(ware) => (Some(Want(ware)), None),
        Pick::Own(pick) => (
            None,
            fighting.venue.map(|venue| Picked {
                venue,
                shop: card.shop,
                pick,
            }),
        ),
    }
}

/// Shuts the shop at a press anywhere on the screen but on its window, a
/// finger's or the mouse's, and at Escape. The press is not taken: it goes
/// on to whatever it was on, so that touching the stick walks you away.
fn shut_by_hand(
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    keyboard: Res<ButtonInput<KeyCode>>,
    screens: Query<&Window>,
    windows: Query<(&ComputedNode, &UiGlobalTransform), With<ShopWindow>>,
    mut counter: ResMut<Counter>,
) {
    let (Ok((node, place)), Ok(screen)) = (windows.single(), screens.single()) else {
        return;
    };
    // Not before it has been laid out: it is nowhere yet.
    if node.size().min_element() <= 0.0 {
        return;
    }
    let mut presses: Vec<Vec2> = touches.iter_just_pressed().map(|touch| touch.position()).collect();
    if mouse.just_pressed(MouseButton::Left)
        && let Some(cursor) = screen.cursor_position()
    {
        presses.push(cursor);
    }
    let elsewhere = presses
        .iter()
        .any(|&press| !node.contains_point(*place, press * screen.scale_factor()));
    if elsewhere || keyboard.just_pressed(KeyCode::Escape) {
        counter.shut = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn on_last_stand_s_map_a_shop_opens_as_your_body_comes_onto_its_outline_and_on_bridge_wars_as_your_feet_do() {
        // Last Stand's item shop's outline, as measured off the map.
        let zone = Zone {
            low: Vec2::new(-1.11, -5.74),
            high: Vec2::new(1.38, -4.24),
            floor: 0.25,
            turn: Vec2::X,
        };
        // A third of a metre short of it, coming from the anchor: open on
        // Last Stand's map, where a body's half width is over it; not on
        // Bridge Wars', as ever.
        let short = Vec3::new(0.1, 0.25, -3.9);
        assert!(!zone.holds(short));
        assert!(zone.holds_within(short, margin(Venue::LastStand)));
        assert!(!zone.holds_within(short, margin(Venue::Arena(roundtown_net::ArenaMap::Town))));
        // A metre short of it, no; nor jumping over it.
        assert!(!zone.holds_within(Vec3::new(0.1, 0.25, -3.2), margin(Venue::LastStand)));
        assert!(!zone.holds_within(Vec3::new(0.1, 1.5, -4.5), margin(Venue::LastStand)));
    }
    use crate::island;
    use roundtown_net::{ARENA_TEAMS, ArenaMap};

    /// Every corner of the map's parts in `material`, where they are.
    fn corners_up(parts: &[island::glb::Part], material: &str) -> Vec<Vec3> {
        parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|name| is_material(name, material)))
            .flat_map(|part| part.triangles.iter().flatten().copied())
            .collect()
    }

    /// Every corner of the map's parts in `material`, across the ground.
    fn corners_of(parts: &[island::glb::Part], material: &str) -> Vec<Vec2> {
        corners_up(parts, material).iter().map(|corner| corner.xz()).collect()
    }

    #[test]
    fn the_shops_are_the_outlines_at_the_red_and_the_blue_stands_where_the_server_has_them() {
        ArenaMap::ALL.into_iter().for_each(the_shops_are_the_outlines_at_the_red_and_the_blue_stands_where_the_server_has_them_on);
    }

    fn the_shops_are_the_outlines_at_the_red_and_the_blue_stands_where_the_server_has_them_on(arena: ArenaMap) {
        let layout = arena.layout();
        let parts = island::glb::read_venue(Venue::Arena(arena));
        let outlines = corners_up(&parts, ACTIVATION_MATERIAL);
        let roofs = corners_of(&parts, RED_ROOF_MATERIAL);
        let blue = corners_of(&parts, BLUE_ROOF_MATERIAL);
        // Two outlines to an island, one at a red stand and one at a blue;
        // and since 2026-12-13 a ninth, at the Black Market's stand
        // ([`the_black_market_is_the_outline_at_the_black_stand_where_the_server_has_it`]).
        assert_eq!(boxes(&corners_of(&parts, ACTIVATION_MATERIAL)).len(), 2 * ARENA_TEAMS + 1);
        assert_eq!(boxes(&roofs).len(), ARENA_TEAMS);
        assert_eq!(boxes(&blue).len(), ARENA_TEAMS);
        let zones = shop_zones(&outlines, &roofs);
        assert_eq!(zones.len(), ARENA_TEAMS, "{zones:?}");
        let upgrades = shop_zones(&outlines, &blue);
        assert_eq!(upgrades.len(), ARENA_TEAMS, "{upgrades:?}");
        let shops = Stands {
            items: zones.clone(),
            upgrades: upgrades.clone(),
            black: Vec::new(),
            roofs: Vec::new(),
        };
        let land: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| !part.skinned)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        let map = island::Island::new(&land);
        for team in 0..ARENA_TEAMS {
            // Where the server takes each team's shop to be is the middle
            // of an outline, 1.5 m by 2.5, on that team's island.
            let shop = layout.shops[team];
            let zone = zones
                .iter()
                .find(|zone| zone.middle().distance(shop) < 0.1)
                .unwrap_or_else(|| panic!("team {team}: no outline at {shop}, of {zones:?}"));
            let size = zone.high - zone.low;
            assert!((size.min_element() - 1.5).abs() < 0.1 && (size.max_element() - 2.49).abs() < 0.1, "{size}");
            assert!(shop.distance(layout.islands[team]) < layout.island_radius - 2.0);
            // Someone can stand in it: there is ground under its nearer
            // half, which the stand's counter leaves clear, and standing
            // there is standing in the shop; and nobody arrives in one,
            // nor comes back up in one, nor is one where a zombie rises.
            let nearer = shop + (layout.islands[team] - shop).normalize() * 0.45;
            let ground = map.floor(nearer, 1.0).expect("ground in the outline");
            assert!((ground - layout.floor()).abs() < 0.03, "{ground}");
            let body = [(crate::PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT)];
            assert!(map.walls_round(nearer, &body).is_empty(), "team {team}: the stand fills its own outline");
            assert!(in_a_shop(&zones, Vec3::new(nearer.x, ground, nearer.y)));
            assert!(!in_a_shop(&zones, Vec3::new(nearer.x, ground + 1.5, nearer.y)), "jumping over it");
            assert_eq!(shops.at(Vec3::new(nearer.x, ground, nearer.y), 0.0), Some(Shop::Items));
            // And its upgrade shop the same, at the blue stand across the
            // island's middle: an outline of its own, with room to stand.
            let shop = layout.upgrade_shops[team];
            assert!(
                upgrades.iter().any(|zone| zone.middle().distance(shop) < 0.1),
                "team {team}: no outline at {shop}, of {upgrades:?}"
            );
            let nearer = shop + (layout.islands[team] - shop).normalize() * 0.45;
            let ground = map.floor(nearer, 1.0).expect("ground in the outline");
            let body = [(crate::PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT)];
            assert!(map.walls_round(nearer, &body).is_empty(), "team {team}: the blue stand fills its own outline");
            assert_eq!(shops.at(Vec3::new(nearer.x, ground, nearer.y), 0.0), Some(Shop::Upgrades));
            assert_eq!(shops.at(Vec3::new(layout.islands[team].x, ground, layout.islands[team].y), 0.0), None);
        }
        for seat in 0..roundtown_net::ARENA_SEATS {
            let at = island::arrival(Venue::Arena(arena), seat).translation;
            assert!(!in_a_shop(&zones, at.with_y(layout.floor())), "seat {seat} arrives in a shop");
        }
        for zombie in 0..roundtown_net::bridge_wars::ZOMBIES {
            let at = roundtown_net::bridge_wars::zombie_spot(layout, zombie);
            assert!(!in_a_shop(&zones, Vec3::new(at.x, layout.floor(), at.y)), "zombie {zombie}");
        }
    }

    /// The roof of every stand of a map, as [`read_map`] gathers them: an
    /// object in Blender is a node of the model, and the stands are the
    /// nodes with a part in one of the roofs' materials.
    fn roofs_on(parts: &[island::glb::Part]) -> Vec<Roof> {
        let colours: [&[&str]; 3] = [&[RED_ROOF_MATERIAL], &[BLUE_ROOF_MATERIAL], &BLACK_ROOF_MATERIALS];
        let roof = |part: &island::glb::Part| {
            colours
                .iter()
                .flat_map(|materials| materials.iter())
                .any(|material| part.material.as_deref().is_some_and(|name| is_material(name, material)))
        };
        let roofed: Vec<&str> = parts.iter().filter(|part| roof(part)).map(|part| part.node.as_str()).collect();
        let stood: Vec<Vec3> = parts
            .iter()
            .filter(|part| roofed.contains(&part.node.as_str()))
            .flat_map(|part| part.triangles.iter().flatten().copied())
            .collect();
        colours
            .iter()
            .flat_map(|materials| {
                let corners: Vec<Vec2> = materials.iter().flat_map(|material| corners_of(parts, material)).collect();
                roofs_of(&corners, &stood)
            })
            .collect()
    }

    /// A map's land as a body meets it, every part but a skinned one.
    fn land_of(parts: &[island::glb::Part]) -> island::Island {
        let land: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| !part.skinned)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        island::Island::new(&land)
    }

    #[test]
    fn every_stand_has_a_roof_over_the_ground_it_stands_on_and_its_outline_lies_under_it() {
        for arena in ArenaMap::ALL {
            let parts = island::glb::read_venue(Venue::Arena(arena));
            let roofs = roofs_on(&parts);
            // A red and a blue stand to an island, and the black one.
            assert_eq!(roofs.len(), 2 * ARENA_TEAMS + 1, "{arena:?}: {roofs:?}");
            let outlines = corners_up(&parts, ACTIVATION_MATERIAL);
            let mut zones = shop_zones(&outlines, &corners_of(&parts, RED_ROOF_MATERIAL));
            zones.extend(shop_zones(&outlines, &corners_of(&parts, BLUE_ROOF_MATERIAL)));
            let black: Vec<Vec2> = BLACK_ROOF_MATERIALS.iter().flat_map(|roof| corners_of(&parts, roof)).collect();
            zones.extend(shop_zones(&outlines, &black));
            assert_eq!(zones.len(), roofs.len(), "{arena:?}");
            for roof in &roofs {
                // As long and as deep as Hajun's stand, 2.89 m by 1.29,
                // however it is turned, on the islands' top.
                let size = roof.high - roof.low;
                assert!((size.max_element() - 2.89).abs() < 0.05 && (size.min_element() - 1.29).abs() < 0.05, "{arena:?}: {size}");
                assert!((roof.foot - arena.layout().floor()).abs() < 0.05, "{arena:?}: its foot at {}", roof.foot);
            }
            // Whoever stands in the middle of a shop's outline stands
            // under its stand's roof: which is why a body has to keep to
            // the ground there. On the roof, or jumping over it, not.
            for zone in &zones {
                let middle = zone.middle();
                let feet = Vec3::new(middle.x, zone.floor, middle.y);
                let over: Vec<&Roof> = roofs.iter().filter(|roof| roof.over(feet)).collect();
                assert_eq!(over.len(), 1, "{arena:?}: the outline at {middle} under {over:?}");
                assert!(!over[0].over(feet + Vec3::Y * 2.2), "{arena:?}: standing on the roof is not under it");
                assert!(!over[0].over(feet - Vec3::Y * 3.0), "{arena:?}: nor falling under the island");
            }
        }
        // Last Stand's two are roofed too.
        let parts = island::glb::read_venue(Venue::LastStand);
        let roofs = roofs_on(&parts);
        assert_eq!(roofs.len(), 2, "{roofs:?}");
    }

    /// How high over a stand's ground a body under its roof may be stood
    /// and be on nothing but the ground or the foot of one of its posts,
    /// 0.12 m up, or its lowest shelf, 0.2: its counter is 0.63 m up.
    const ON_A_FOOT: f32 = 0.3;

    /// What a body went through under a stand's roof, over a scene of
    /// [`at_a_stand`]: the highest its feet ended a frame standing on
    /// anything while it was within the roof's box, over the stand's
    /// ground; and whether, walked out the stand's front afterwards, it
    /// came out from under the roof.
    struct Stood {
        highest: f32,
        out: bool,
    }

    /// Plays one scene at a stand: a body put at `from`, on the ground,
    /// which walks `walk` for the first `held` seconds, jumps at `jumps`
    /// seconds if that is given, and is knocked from `blow` if that is, in
    /// the first frame; a second and a half of it, and then a second and
    /// a half walking `out`.
    #[allow(clippy::too_many_arguments)]
    fn at_a_stand(
        map: &island::Island,
        roofs: &[Roof],
        roof: &Roof,
        from: Vec3,
        walk: Vec2,
        held: f32,
        jumps: Option<f32>,
        blow: Option<Vec2>,
        out: Vec2,
    ) -> Stood {
        const DT: f32 = 1.0 / 120.0;
        let motion = crate::Motion {
            ground: crate::Ground {
                island: map,
                decks: &[],
                bottomless: true,
                roofs,
            },
            solids: &[],
            stays_ashore: false,
            dt: DT,
            elapsed: 0.0,
            melee: ui().melee,
        };
        let mut transform = Transform::from_translation(from);
        let mut jump = crate::PlayerJump::default();
        let mut shove = crate::Shove::default();
        if let Some(from) = blow {
            assert!(shove.knock(&mut jump, from, transform.translation.xz(), true));
        }
        let within = |at: Vec3| {
            let across = own(roof.turn, at.xz());
            across.cmpge(roof.low).all() && across.cmple(roof.high).all() && at.y < roof.foot + crate::PLAYER_HEIGHT
        };
        let mut highest = f32::NEG_INFINITY;
        let frames = (1.5 / DT) as usize;
        for frame in 0..2 * frames {
            let time = frame as f32 * DT;
            let way = if frame >= frames {
                out
            } else if time < held {
                walk
            } else {
                Vec2::ZERO
            };
            let intent = crate::Intent {
                walk: Vec3::new(way.x, 0.0, way.y),
                jump: frame < frames && jumps.is_some_and(|at| (time - at).abs() < DT * 0.5),
                // As fast as Bridge Wars' run.
                sprint: 10.0 / 7.0,
                ..Default::default()
            };
            let footing = motion.step(&mut transform, &mut jump, &mut shove, &intent);
            if footing.is_some() && within(transform.translation) {
                highest = highest.max(transform.translation.y - roof.foot);
            }
        }
        Stood {
            highest,
            out: !within(transform.translation),
        }
    }

    /// Where a body can stand on the ground under `roof`, and the way out
    /// from under it there: the open front of the stand, before its
    /// counter.
    fn under_the_roof(map: &island::Island, roof: &Roof) -> (Vec<Vec3>, Vec2) {
        let mut spots = Vec::new();
        let size = roof.high - roof.low;
        let (across, along) = ((size.x / 0.15) as usize, (size.y / 0.15) as usize);
        for i in 0..=across {
            for j in 0..=along {
                let own = roof.low + Vec2::new(i as f32 * size.x / across as f32, j as f32 * size.y / along as f32);
                let spot = roof.turn * own.x + roof.turn.perp() * own.y;
                let Some(ground) = map.floor(spot, roof.foot + crate::LAND_STEP_UP) else {
                    continue;
                };
                let body = [
                    (crate::LEG_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::HIP_HEIGHT),
                    (crate::PLAYER_RADIUS, ground + crate::WAIST_HEIGHT, ground + crate::PLAYER_HEIGHT),
                ];
                if (ground - roof.foot).abs() < 0.05 && map.walls_round(spot, &body).is_empty() {
                    spots.push(Vec3::new(spot.x, ground, spot.y));
                }
            }
        }
        let middle = (roof.low + roof.high) * 0.5;
        let middle = roof.turn * middle.x + roof.turn.perp() * middle.y;
        let mean = spots.iter().map(|spot| spot.xz()).sum::<Vec2>() / spots.len().max(1) as f32;
        (spots, (mean - middle).normalize_or_zero())
    }

    /// Every scene tried at one stand: from several places under its roof,
    /// a walk into the counter, and from each of those and from as far in
    /// as the counter lets a body, a jump on the spot, a jump with the
    /// stick held each way, and a blow from each way; and a run at the
    /// stand from in front of it with a jump on the way in. The highest anyone ended a frame standing under the roof,
    /// over the stand's ground, and how many of the scenes ended with the
    /// body unable to walk out the front.
    fn tried_at(map: &island::Island, roofs: &[Roof], roof: &Roof) -> (f32, usize, usize) {
        let (spots, out) = under_the_roof(map, roof);
        assert!(spots.len() >= 6, "nowhere to stand under the roof {roof:?}: {spots:?}");
        let ways = [out, -out, out.perp(), -out.perp()];
        let (mut highest, mut stuck, mut scenes) = (f32::NEG_INFINITY, 0, 0);
        let mut tally = |stood: Stood| {
            highest = highest.max(stood.highest);
            stuck += usize::from(!stood.out);
            scenes += 1;
        };
        // Six of them, spread over the open front.
        for spot in spots.iter().step_by((spots.len() / 6).max(1)).copied() {
            // Walked into the counter, with no jump and no blow: which
            // alone climbed it from some places, by the foot of a post and
            // the rail over it.
            tally(at_a_stand(map, roofs, roof, spot, -out, 0.5, None, None, out));
            // As it stands there, and as far in as the counter lets it.
            let mut pressed = Transform::from_translation(spot);
            {
                let motion = crate::Motion {
                    ground: crate::Ground {
                        island: map,
                        decks: &[],
                        bottomless: true,
                        roofs,
                    },
                    solids: &[],
                    stays_ashore: false,
                    dt: 1.0 / 120.0,
                    elapsed: 0.0,
                    melee: ui().melee,
                };
                let (mut jump, mut shove) = (crate::PlayerJump::default(), crate::Shove::default());
                let intent = crate::Intent {
                    walk: Vec3::new(-out.x, 0.0, -out.y),
                    ..Default::default()
                };
                for _ in 0..60 {
                    motion.step(&mut pressed, &mut jump, &mut shove, &intent);
                }
            }
            for from in [spot, pressed.translation] {
                tally(at_a_stand(map, roofs, roof, from, Vec2::ZERO, 0.0, Some(0.0), None, out));
                for way in ways {
                    tally(at_a_stand(map, roofs, roof, from, way, 0.6, Some(0.0), None, out));
                    tally(at_a_stand(map, roofs, roof, from, Vec2::ZERO, 0.0, None, Some(from.xz() + way), out));
                    tally(at_a_stand(map, roofs, roof, from, -out, 0.6, None, Some(from.xz() + way), out));
                }
            }
        }
        // Run at it from in front, jumping on the way in.
        let middle = (roof.low + roof.high) * 0.5;
        let middle = roof.turn * middle.x + roof.turn.perp() * middle.y;
        for side in [-0.8, 0.0, 0.8] {
            for back in [1.2, 1.6, 2.0, 2.4, 2.8] {
                let from = middle + out * back + out.perp() * side;
                let Some(ground) = map.floor(from, roof.foot + crate::LAND_STEP_UP) else {
                    continue;
                };
                for jumps in [0.0, 0.05, 0.1, 0.15, 0.2] {
                    tally(at_a_stand(map, roofs, roof, Vec3::new(from.x, ground, from.y), -out, 1.0, Some(jumps), None, out));
                }
            }
        }
        (highest, stuck, scenes)
    }

    #[test]
    fn under_a_stand_s_roof_a_jump_or_a_blow_leaves_a_body_on_the_ground_and_free_to_walk_out() {
        for arena in ArenaMap::ALL {
            let parts = island::glb::read_venue(Venue::Arena(arena));
            let (map, roofs) = (land_of(&parts), roofs_on(&parts));
            for roof in &roofs {
                let (highest, stuck, scenes) = tried_at(&map, &roofs, roof);
                assert!(scenes > 150, "{arena:?}: {scenes} scenes");
                // Never stood on the counter, 0.63 m up, nor on anything
                // of the stand but the feet of its posts; and out by its
                // front every time.
                assert!(highest < ON_A_FOOT, "{arena:?}: stood {highest} m over the ground under {roof:?}");
                assert_eq!(stuck, 0, "{arena:?}: {stuck} of {scenes} scenes ended under {roof:?} with no way out");
            }
        }
    }

    /// However a body comes to be on a stand, it does not stay there: put
    /// on the counter, a shelf or a rail of every stand, as a leap or a
    /// pull through the air might leave it (a Ground Slam's, a Life
    /// Grip's), or dropped in from half a metre over one, it is on the
    /// ground a moment later and walks away.
    #[test]
    fn a_body_put_on_a_stand_s_counter_comes_down_to_the_ground_and_walks_away() {
        for arena in ArenaMap::ALL {
            let parts = island::glb::read_venue(Venue::Arena(arena));
            let (map, roofs) = (land_of(&parts), roofs_on(&parts));
            for roof in &roofs {
                let (_, out) = under_the_roof(&map, roof);
                let size = roof.high - roof.low;
                let (across, along) = ((size.x / 0.2) as usize, (size.y / 0.2) as usize);
                let (mut scenes, mut on_it) = (0, 0);
                for i in 0..=across {
                    for j in 0..=along {
                        let own = roof.low + Vec2::new(i as f32 * size.x / across as f32, j as f32 * size.y / along as f32);
                        let spot = roof.turn * own.x + roof.turn.perp() * own.y;
                        // The highest thing of the stand there that a body
                        // under its roof could be on: its counter, 0.63 m
                        // up, a shelf, a rail, the foot of a post.
                        let Some(top) = map.floor(spot, roof.foot + 1.2) else {
                            continue;
                        };
                        on_it += usize::from(top > roof.foot + 0.5);
                        for drop in [0.0, 0.5] {
                            let from = Vec3::new(spot.x, top + drop, spot.y);
                            let stood = at_a_stand(&map, &roofs, roof, from, Vec2::ZERO, 0.0, None, None, out);
                            assert!(
                                stood.highest < ON_A_FOOT,
                                "{arena:?}: put at {from}, stood {} m over the ground under {roof:?}",
                                stood.highest
                            );
                            assert!(stood.out, "{arena:?}: put at {from}, never out from under {roof:?}");
                            scenes += 1;
                        }
                    }
                }
                // The scenes were on the counter, not round it.
                assert!(scenes > 150 && on_it > 20, "{arena:?}: {scenes} scenes, {on_it} on the counter");
            }
        }
    }

    /// What the rule is for (Hajun, 2026-12-14: "jumping while inside the
    /// black marketstall or getting hit, it make u stuck there"): with no
    /// roofs told to the ground, as APK 91 had it, the same scenes at the
    /// Black Market's stand leave bodies standing on its counter with no
    /// way off, on the town's map and on Mars, where he was (and where a
    /// walk into the counter from the right place was enough).
    ///
    /// On the volcano (since later on 2026-12-14) the same scenes have
    /// bodies up on the counter too, and every one of them walks off it
    /// again: the rule keeps them off it there all the same; and so on the
    /// atoll (since 2026-12-17).
    #[test]
    fn without_the_roofs_a_jump_at_the_black_market_leaves_a_body_on_its_counter() {
        for arena in ArenaMap::ALL {
            let parts = island::glb::read_venue(Venue::Arena(arena));
            let (map, roofs) = (land_of(&parts), roofs_on(&parts));
            let black: Vec<Vec2> = BLACK_ROOF_MATERIALS.iter().flat_map(|roof| corners_of(&parts, roof)).collect();
            let (low, high) = boxes(&black)[0];
            let roof = roofs
                .iter()
                .find(|roof| {
                    let middle = (roof.low + roof.high) * 0.5;
                    let middle = roof.turn * middle.x + roof.turn.perp() * middle.y;
                    middle.cmpge(low).all() && middle.cmple(high).all()
                })
                .expect("the black stand's roof");
            let (highest, stuck, scenes) = tried_at(&map, &[], roof);
            assert!(highest > 0.5, "{arena:?}: nobody was left on the counter: {highest}");
            assert!(stuck > 0 || matches!(arena, ArenaMap::Volcano | ArenaMap::Atoll), "{arena:?}: everyone walked out: {stuck} of {scenes}");
            println!("{arena:?}: without the roofs {stuck} of {scenes} scenes end on the black stand, {highest:.2} m up");
        }
    }

    #[test]
    fn the_black_market_is_the_outline_at_the_black_stand_where_the_server_has_it() {
        ArenaMap::ALL.into_iter().for_each(the_black_market_is_the_outline_at_the_black_stand_where_the_server_has_it_on);
    }

    /// The Black Market's stand (since 2026-12-13) on `arena`'s map: one
    /// outline at a stand roofed in black, by either of Hajun's names for
    /// it, where the server has it (`Layout::black_market`), with room to
    /// stand in it, which is standing at the Black Market and at no other
    /// shop; no team's island, and nobody arrives or rises in it.
    fn the_black_market_is_the_outline_at_the_black_stand_where_the_server_has_it_on(arena: ArenaMap) {
        let layout = arena.layout();
        let parts = island::glb::read_venue(Venue::Arena(arena));
        let outlines = corners_up(&parts, ACTIVATION_MATERIAL);
        let roofs: Vec<Vec2> = BLACK_ROOF_MATERIALS.iter().flat_map(|roof| corners_of(&parts, roof)).collect();
        assert!(!roofs.is_empty(), "{arena:?}: no roof in {BLACK_ROOF_MATERIALS:?}");
        let black = shop_zones(&outlines, &roofs);
        assert_eq!(black.len(), 1, "{arena:?}: {black:?}");
        let zone = black[0];
        assert!(
            zone.middle().distance(layout.black_market) < 0.1,
            "{arena:?}: the outline is at {}, the server's Black Market at {}",
            zone.middle(),
            layout.black_market
        );
        // As big as the other shops' outlines, 1.5 m by 2.5.
        let size = zone.high - zone.low;
        assert!((size.min_element() - 1.5).abs() < 0.1 && (size.max_element() - 2.49).abs() < 0.1, "{arena:?}: {size}");
        // Near the middle of the map, on no team's island and at no team's
        // shop: the stall is everyone's.
        assert!(layout.black_market.length() < 10.0, "{arena:?}: {}", layout.black_market);
        for team in 0..ARENA_TEAMS {
            assert!(layout.black_market.distance(layout.islands[team]) > layout.island_radius);
        }
        let shops = Stands {
            items: shop_zones(&outlines, &corners_of(&parts, RED_ROOF_MATERIAL)),
            upgrades: shop_zones(&outlines, &corners_of(&parts, BLUE_ROOF_MATERIAL)),
            black: black.clone(),
            roofs: Vec::new(),
        };
        // Someone can stand in it: somewhere in it there is ground a body
        // fits on, and standing there is standing at the Black Market,
        // which the server agrees with, and at no other shop; jumping over
        // it is not.
        let land: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| !part.skinned)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        let map = island::Island::new(&land);
        let middle = zone.middle();
        let spots = [Vec2::ZERO, Vec2::X, -Vec2::X, Vec2::Y, -Vec2::Y].map(|way| middle + way * 0.45);
        let stands = spots.into_iter().find_map(|spot| {
            let ground = map.floor(spot, zone.floor + 1.0)?;
            let body = [(crate::PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT)];
            ((ground - zone.floor).abs() < 0.1 && map.walls_round(spot, &body).is_empty()).then_some((spot, ground))
        });
        let (spot, ground) = stands.unwrap_or_else(|| panic!("{arena:?}: nowhere to stand in the Black Market's outline"));
        let feet = Vec3::new(spot.x, ground, spot.y);
        assert_eq!(shops.at(feet, 0.0), Some(Shop::BlackMarket), "{arena:?}");
        assert_eq!(shops.at(feet + Vec3::Y * 1.5, 0.0), None, "{arena:?}: jumping over it");
        assert!(rules::at_a_shop(layout, spot, Shop::BlackMarket));
        assert!(!rules::at_a_shop(layout, spot, Shop::Items) && !rules::at_a_shop(layout, spot, Shop::Upgrades));
        for seat in 0..roundtown_net::ARENA_SEATS {
            let at = island::arrival(Venue::Arena(arena), seat).translation;
            assert!(!in_a_shop(&black, at), "{arena:?}: seat {seat} arrives in the Black Market");
        }
        for zombie in 0..rules::ZOMBIES {
            let at = rules::zombie_spot(layout, zombie);
            assert!(!in_a_shop(&black, Vec3::new(at.x, zone.floor, at.y)), "{arena:?}: zombie {zombie}");
        }
    }

    #[test]
    fn the_black_market_shows_what_its_game_sells_for_skulls_all_eight_in_two_rows_of_four() {
        use roundtown_net::bridge_wars::black::{self, Stock};
        let bare = Outfit::default();
        // What it is paid in: skulls since 2026-12-15 (`black::skulls`),
        // in halves; amethyst with that off. Enough of it for anything.
        let paid_in = if black::skulls::SKULLS { Item::Skull } else { Item::Amethyst };
        let mut rich: Purse = [0; 5];
        rich[paid_in.index()] = 10;
        // Every game's since 2026-12-15 (`black::ALL_SOLD`): its own
        // title, and two rows of four cards, since 2026-12-16 the cheapest
        // first, and of a price A to Z by name (`PRICE_ORDER`): the
        // Lifeline and the Sleep Dart at one skull, the EMP, the Ground
        // Slam and the RC Bomb at two, the Giant Potion, the Graveyard and
        // the Knight at three.
        let every = black::every();
        let stall = black_stall(&every, &bare, &rich);
        assert_eq!(stall.title, ui().words.market.black_market);
        assert_eq!(stall.title, "Black Market");
        let shown: Vec<Vec<Pick>> = stall.shelves.iter().map(|row| row.iter().map(|card| card.pick).collect()).collect();
        let picks = |kinds: [Utility; 4]| kinds.map(|kind| Pick::Ware(Ware::Utility(kind))).to_vec();
        if black::skulls::SKULLS {
            assert_eq!(
                shown,
                [
                    picks([Utility::Grip, Utility::Dart, Utility::Emp, Utility::Slam]),
                    picks([Utility::RcBomb, Utility::Giant, Utility::Graveyard, Utility::Knight]),
                ]
            );
        }
        // So whatever the stall is paid in: no card dearer than the one
        // after it, nor of its price later by name.
        let kind_of = |pick: Pick| match pick {
            Pick::Ware(Ware::Utility(kind)) => kind,
            other => panic!("not one of the stall's: {other:?}"),
        };
        let order: Vec<Utility> = shown.concat().into_iter().map(kind_of).collect();
        assert_eq!(order.len(), every.len());
        let cost = |kind: Utility| price(Ware::Utility(kind), &bare.kit, &bare.team).map(|(_, cost)| cost);
        for pair in order.windows(2) {
            let (first, then) = (pair[0], pair[1]);
            let named = |kind: Utility| black_name(kind).to_lowercase();
            assert!(cost(first).is_some() && cost(then).is_some(), "{first:?}, {then:?}");
            assert!(
                cost(first) < cost(then) || (cost(first) == cost(then) && named(first) < named(then)),
                "{first:?} ({:?}) before {then:?} ({:?})",
                cost(first),
                cost(then)
            );
        }
        assert!(PRICE_ORDER, "the cheapest first");
        assert!(black::ALL_SOLD, "every game's stall sells all eight");
        // Two rows each as wide as its one row of four was, and the window
        // ends a tenth of the screen over where the item shop's three rows
        // do (the screen's height its short side, a phone held sideways:
        // the same on 16:9, 19.5:9 and 4:3), clear of the buttons on the
        // right as the item shop's widest row is.
        let tall = |top: f32, rows: usize, card: f32| top + 2.0 * PAD + HEADER + rows as f32 * (card + GAP);
        assert!(tall(TOP_BLACK, 2, CARD_HEIGHT) < tall(TOP_ITEMS, 3, CARD_HEIGHT) - 9.0, "{}", tall(TOP_BLACK, 2, CARD_HEIGHT));
        assert!(row_width(BLACK_ROW) <= row_width(6) && row_width(BLACK_ROW) < row_width(5) + 0.6 * CARD_WIDTH);
        let second_button = 1600.0 / 9.0 * (0.5 - 0.06) - 32.5;
        assert!(row_width(BLACK_ROW) * 0.5 - PAD < second_button);
        // Rows of four at the most, as few as that leaves, as even as they
        // come; as many cards as it sells, none twice.
        let lengths = |count: usize| rows((0..count).collect::<Vec<_>>(), BLACK_ROW).iter().map(Vec::len).collect::<Vec<_>>();
        assert_eq!(lengths(8), [4, 4]);
        assert_eq!(lengths(4), [4]);
        assert_eq!(lengths(7), [4, 3]);
        assert_eq!(lengths(5), [3, 2]);
        assert_eq!(lengths(9), [3, 3, 3]);
        assert_eq!(lengths(1), [1]);
        assert!(lengths(0).is_empty());
        assert_eq!(rows((0..8).collect::<Vec<_>>(), BLACK_ROW).concat(), (0..8).collect::<Vec<_>>());
        // And four, as a game's stall sold until then (and does with
        // `black::ALL_SOLD` off), one row of them, the cheapest first (at
        // the skulls' prices the Sleep Dart, the Ground Slam and the Lucky
        // Box, the Knight), each the thing's own picture, name and line,
        // priced in what the stall is paid in.
        let four = [Utility::Dart, Utility::Slam, Utility::LuckyBox, Utility::Knight];
        let stall = black_stall(&Stock::of(&four), &bare, &rich);
        assert_eq!(stall.shelves.len(), 1);
        assert_eq!(stall.shelves[0].len(), black::THROWN);
        let shown: Vec<Utility> = stall.shelves[0].iter().map(|card| kind_of(card.pick)).collect();
        if black::skulls::SKULLS {
            assert_eq!(shown, four);
        }
        for (card, utility) in stall.shelves[0].iter().zip(shown) {
            assert_eq!(card.pick, Pick::Ware(Ware::Utility(utility)));
            assert_eq!(card.picture, look_of(utility).0);
            assert_eq!(card.name, black_name(utility));
            assert!(!card.name.is_empty() && !card.stat.is_empty(), "{utility:?}: {card:?}");
            let State::Buy { item, cost, able } = card.state else {
                panic!("{utility:?}: {:?}", card.state);
            };
            assert_eq!(item, paid_in);
            assert_eq!(Some((item, cost)), price(Ware::Utility(utility), &bare.kit, &bare.team));
            assert!(able, "{utility:?}");
        }
        // Red, not to be had, with too little of it: with skulls, all the
        // amethyst there is buys nothing there, and a half short is short.
        let mut poor = [99; 5];
        poor[paid_in.index()] = 0;
        let poor = black_stall(&every, &bare, &poor);
        assert!(poor.shelves.iter().flatten().all(|card| matches!(card.state, State::Buy { able: false, .. })));
        // The order is the things' own, whatever is held or can be paid.
        let order_of = |stall: &Stall| stall.shelves.iter().flatten().map(|card| kind_of(card.pick)).collect::<Vec<_>>();
        assert_eq!(order_of(&poor), order);
        if paid_in == Item::Skull {
            let one_and_a_half = black_stall(&every, &bare, &[0, 0, 0, 0, 3]);
            for card in one_and_a_half.shelves.iter().flatten() {
                let State::Buy { cost, able, .. } = card.state else {
                    panic!("{card:?}");
                };
                assert_eq!(able, cost <= 3, "{card:?}");
            }
            assert_eq!(Item::Skull.shown(3), "1.5");
        }
        // Holding the most of one, its card says so, as the others' do;
        // a Lucky Box, a button each, only once every button is taken.
        let mut outfit = Outfit::default();
        outfit.kit = outfit.kit.holding(Utility::Knight, 1);
        assert_eq!(offer(Ware::Utility(Utility::Knight), &outfit, &rich).state, State::Max);
        // A Knight that guards alive, its button empty (since later on
        // 2026-12-15): the most there is, greyed, every button free.
        if black::knight::GUARDS {
            let guarded = Outfit {
                kit: roundtown_net::Kit { knight_until: black::knight::GUARDING, ..roundtown_net::Kit::default() },
                ..Outfit::default()
            };
            assert_eq!(offer(Ware::Utility(Utility::Knight), &guarded, &rich).state, State::Max);
            let card = black_stall(&every, &guarded, &rich);
            let knight = card.shelves.iter().flatten().find(|card| card.pick == Pick::Ware(Ware::Utility(Utility::Knight))).expect("on the stall");
            assert_eq!(knight.state, State::Max);
            assert_eq!(order_of(&card), order, "the Knight's card where it was, its price not shown");
            assert_eq!(knight.stat, ui().black.knight.guards);
        }
        outfit.kit = outfit.kit.holding(Utility::LuckyBox, 1);
        assert!(matches!(offer(Ware::Utility(Utility::LuckyBox), &outfit, &rich).state, State::Buy { .. }));
        for _ in 0..3 {
            outfit.kit = outfit.kit.holding(Utility::LuckyBox, 1);
        }
        assert_eq!(offer(Ware::Utility(Utility::LuckyBox), &outfit, &rich).state, State::Taken);
        // On Bridge Wars' map, the Black Market's window is what this game
        // sells; with nothing said, or nothing sold, there is nothing to
        // show; and nowhere else is there one.
        let town = Venue::Arena(ArenaMap::Town);
        let stalls = Stalls::default();
        assert_eq!(stall_of(town, Shop::BlackMarket, &bare, &[0; 5], &stalls, Some(every)), black_stall(&every, &bare, &[0; 5]));
        assert!(stall_of(town, Shop::BlackMarket, &bare, &[0; 5], &stalls, None).shelves.iter().all(Vec::is_empty));
        assert!(stall_of(town, Shop::BlackMarket, &bare, &[0; 5], &stalls, Some(Stock::default())).shelves.iter().all(Vec::is_empty));
        assert!(stall_of(Venue::LastStand, Shop::BlackMarket, &bare, &[0; 5], &stalls, Some(every)).shelves.is_empty());
        // Every one of the nine has its picture, its name and its line,
        // short and plain enough for a card, as the other shops' are.
        for utility in Utility::BLACK {
            let card = offer(Ware::Utility(utility), &bare, &rich);
            let drawn = |words: &str| words.chars().all(roundtown_net::text::allowed);
            assert!(!card.name.is_empty() && !card.stat.is_empty() && drawn(&card.name) && drawn(&card.stat), "{utility:?}");
            assert!(!card.name.contains('{') && !card.stat.contains('{'), "{utility:?}: {} / {}", card.name, card.stat);
            assert!(card.stat.len() <= 16, "{utility:?}: {:?} is a long line for a card", card.stat);
            assert!(card.name.split(' ').all(|word| word.len() <= 10), "{utility:?}: {:?} will not fit a card", card.name);
        }
    }

    #[test]
    fn an_outline_with_no_red_roof_at_it_is_no_shop() {
        let outline = |x: f32| {
            vec![
                Vec3::new(x - 0.75, 0.27, -1.25),
                Vec3::new(x + 0.75, 0.27, -1.25),
                Vec3::new(x + 0.75, 0.27, 1.25),
                Vec3::new(x - 0.75, 0.27, 1.25),
            ]
        };
        let mut outlines = outline(5.0);
        outlines.extend(outline(-5.0));
        let roof = vec![Vec2::new(4.7, -1.4), Vec2::new(5.9, 1.4)];
        let zones = shop_zones(&outlines, &roof);
        // (On the ground it marks, two centimetres under it.)
        assert_eq!(zones, vec![Zone {
            low: Vec2::new(4.25, -1.25),
            high: Vec2::new(5.75, 1.25),
            floor: 0.25,
            turn: Vec2::X,
        }]);
        assert!(shop_zones(&outlines, &[]).is_empty());
        assert!(shop_zones(&[], &roof).is_empty());
        // One turned 45°, as Mars's are, its corners cut: a box turned with
        // it, its own size, holding what is in the outline and not what is
        // in the corner of a box square to the world round it.
        let turn = Vec2::from_angle(45f32.to_radians());
        let middle = Vec2::new(40.0, 40.0);
        let mut turned = Vec::new();
        for (u, v) in [(-0.75, -1.1), (-0.6, -1.25), (0.6, -1.25), (0.75, -1.1), (0.75, 1.1), (0.6, 1.25), (-0.6, 1.25), (-0.75, 1.1)] {
            let at = middle + turn * u + turn.perp() * v;
            turned.push(Vec3::new(at.x, 0.27, at.y));
        }
        let zones = shop_zones(&turned, &[middle + turn * 1.0, middle + turn * 1.6]);
        assert_eq!(zones.len(), 1, "{zones:?}");
        let zone = zones[0];
        assert!(zone.turn.distance(turn) < 1e-4 || zone.turn.distance(-turn.perp()) < 1e-4, "{}", zone.turn);
        let size = zone.high - zone.low;
        assert!((size.min_element() - 1.5).abs() < 1e-3 && (size.max_element() - 2.5).abs() < 1e-3, "{size}");
        assert!(zone.middle().distance(middle) < 1e-3, "{}", zone.middle());
        assert!(zone.holds(Vec3::new(middle.x, 0.25, middle.y)));
        let inside = middle + turn * 0.7 + turn.perp() * 1.0;
        assert!(zone.holds(Vec3::new(inside.x, 0.25, inside.y)));
        let cornered = middle + Vec2::new(1.25, 0.0);
        assert!(!zone.holds(Vec3::new(cornered.x, 0.25, cornered.y)), "a corner of a box square to the world");
    }

    #[test]
    fn every_card_says_how_it_stands_in_a_word_or_a_price() {
        use roundtown_net::{Kit, Upgrades};
        let bare = Outfit::default();
        // Every ware of both shops is on a shelf once, the item shop's in
        // three rows and the upgrade shop's in two (one of six until the
        // anchor's two came, 2026-11-30), no row longer than six cards: a
        // row of six is of narrower cards, so that it is no more than a
        // card's width wider than a row of five was, and ends short of
        // the second button on a screen of sixteen by nine. Nine things
        // go on the buttons: the Bridge Builder stands beside the bridge,
        // six are a row, and the Trap (since 2026-12-06) is the fifth of
        // the row between, beside the Tracker, and the Sentry (since
        // 2026-12-12) the sixth: a seventh in the row of six would reach
        // under the buttons.
        let (items, upgrades) = (shelves(Shop::Items), shelves(Shop::Upgrades));
        assert_eq!((items.len(), upgrades.len()), (3, 2));
        assert_eq!(items.iter().map(Vec::len).collect::<Vec<_>>(), [5, 6, 6]);
        assert_eq!(upgrades.iter().map(Vec::len).collect::<Vec<_>>(), [4, 3]);
        assert!(upgrades.iter().flatten().any(|sold| *sold == Ware::AnchorLaser), "the anchor's laser is not sold");
        assert_eq!(rules::sold_at(Ware::AnchorLaser), Shop::Upgrades);
        // Fortify Anchor, not since 2026-12-11 (`rules::FORTIFY_SOLD`).
        assert!(!rules::FORTIFY_SOLD && !upgrades.iter().flatten().any(|sold| *sold == Ware::FortifyAnchor));
        // Every one of the nine of before on a shelf of the item shop's, and
        // none of the Black Market's (since 2026-12-13), sold at its own
        // stall alone, what its game sells ([`black_stall`]).
        for utility in Utility::ALL {
            let shelved = items.iter().flatten().any(|ware| *ware == Ware::Utility(utility));
            assert_eq!(shelved, !utility.black(), "{utility:?}");
        }
        assert!(shelves(Shop::BlackMarket).is_empty());
        assert_eq!(items[0][..2], [Ware::Bridge, Ware::Utility(Utility::Builder)]);
        for (shop, rows) in [(Shop::Items, &items), (Shop::Upgrades, &upgrades)] {
            for ware in rows.iter().flatten() {
                assert_eq!(rules::sold_at(*ware), shop, "{ware:?}");
                assert!(rows.iter().flatten().filter(|other| *other == ware).count() == 1);
            }
            assert!(rows.iter().all(|row| row.len() <= 6));
            let widest = rows.iter().map(|row| row_width(row.len())).fold(0.0, f32::max);
            assert!(widest < row_width(5) + 0.6 * CARD_WIDTH, "{widest}");
            // (The second button's left edge there, from the middle of the
            // screen, where the window is: half the screen's width, less
            // the jump button's margin, 6% of it, and the second button's
            // own place and width in the box round the jump button, 18.5
            // and 14, `hud::ARENA_SLOT`.)
            let second_button = 1600.0 / 9.0 * (0.5 - 0.06) - 32.5;
            assert!(widest * 0.5 - PAD < second_button, "{widest} against {second_button}");
        }
        // A stick of dynamite, the last of the things for the buttons: 1
        // amethyst (again since the night of 2026-11-15; 2 for the day
        // before it, from when it began to take the whole bridge down),
        // three to a button, and not to be had with five other kinds on
        // the five buttons.
        assert!(items[2].contains(&Ware::Utility(Utility::Dynamite)));
        let stick = offer(Ware::Utility(Utility::Dynamite), &bare, &[0, 0, 0, 1, 0]);
        assert_eq!((stick.name.as_str(), stick.picture), ("Dynamite", Picture::Dynamite));
        assert_eq!(stick.state, State::Buy { item: Item::Amethyst, cost: 1, able: true });
        let short = offer(Ware::Utility(Utility::Dynamite), &bare, &[0, 0, 0, 0, 0]);
        assert_eq!(short.state, State::Buy { item: Item::Amethyst, cost: 1, able: false });
        let three = Outfit {
            kit: Kit::default().holding(Utility::Dynamite, 3),
            ..bare
        };
        let full = offer(Ware::Utility(Utility::Dynamite), &three, &[0, 0, 0, 9, 0]);
        assert_eq!((full.state, full.held), (State::Max, 3));
        let five = Outfit {
            kit: Kit::default()
                .holding(Utility::Fireball, 1)
                .holding(Utility::Builder, 1)
                .holding(Utility::Speed, 1)
                .holding(Utility::Invisibility, 1)
                .holding(Utility::Healing, 1),
            ..bare
        };
        assert_eq!(offer(Ware::Utility(Utility::Dynamite), &five, &[0, 0, 0, 9, 0]).state, State::Taken);
        // With nothing, everything has a price, which you cannot pay; a
        // name and a line that are short and plain; and nothing filled in
        // is left with its braces.
        for ware in items.iter().chain(&upgrades).flatten() {
            let card = offer(*ware, &bare, &[0; 5]);
            assert!(matches!(card.state, State::Buy { able: false, .. }), "{ware:?}: {:?}", card.state);
            let drawn = |words: &str| words.chars().all(roundtown_net::text::allowed);
            assert!(!card.name.is_empty() && drawn(&card.name) && drawn(&card.stat));
            assert!(!card.name.contains('{') && !card.stat.contains('{'), "{ware:?}: {} / {}", card.name, card.stat);
            assert!(card.stat.len() <= 16, "{ware:?}: {:?} is a long line for a card", card.stat);
            assert!(card.name.split(' ').all(|word| word.len() <= 10), "{ware:?}: {:?} will not fit a card", card.name);
        }
        // The numbers are the rules': 25 m of bridge for 4 silver, a sword
        // of +5 for 10.
        let bridge = offer(Ware::Bridge, &bare, &[4, 0, 0, 0, 0]);
        assert_eq!((bridge.stat.as_str(), bridge.state), ("+25m", State::Buy { item: Item::Silver, cost: 4, able: true }));
        assert_eq!(offer(Ware::Sword(1), &bare, &[9, 0, 0, 0, 0]).stat, "+5 dmg");
        assert_eq!(offer(Ware::Shield(3), &bare, &[0; 5]).stat, "-22% dmg");
        assert_eq!(offer(Ware::Utility(Utility::Speed), &bare, &[0; 5]).stat, "+40% 45s");
        // The trap, the fifth of that row (Hajun's sheet: "the 5th card of
        // the item shop's second row"): 1 amethyst since 2026-12-06
        // (Hajun: "make the cost 1 amethyst"), three to a button as a stick of
        // dynamite is, and its card says how long it holds whoever steps
        // on it.
        assert_eq!(items[1][4], Ware::Utility(Utility::Snare));
        let trap = offer(Ware::Utility(Utility::Snare), &bare, &[0, 0, 0, 2, 0]);
        assert_eq!((trap.name.as_str(), trap.picture, trap.stat.as_str()), ("Trap", Picture::Snare, "Holds 10s"));
        assert_eq!(trap.state, State::Buy { item: Item::Amethyst, cost: 1, able: true });
        assert_eq!(offer(Ware::Utility(Utility::Snare), &bare, &[0, 0, 0, 0, 0]).state, State::Buy { item: Item::Amethyst, cost: 1, able: false });
        assert_eq!(offer(Ware::Utility(Utility::Snare), &bare, &[0, 0, 0, 1, 0]).state, State::Buy { item: Item::Amethyst, cost: 1, able: true });
        let laden = Outfit {
            kit: Kit::default().holding(Utility::Snare, 3),
            ..bare
        };
        assert_eq!(offer(Ware::Utility(Utility::Snare), &laden, &[0, 0, 0, 9, 0]).state, State::Max);
        // The sentry, the last of that row (since 2026-12-12; Hajun:
        // "Sentry: 6 Gold ... every 1.5s, 8 dmg ... can stack up to 3
        // times"): its card says what a shot takes and how often.
        assert_eq!(items[1].last(), Some(&Ware::Utility(Utility::Sentry)));
        let sentry = offer(Ware::Utility(Utility::Sentry), &bare, &[0, 6, 0, 0, 0]);
        assert_eq!((sentry.name.as_str(), sentry.picture, sentry.stat.as_str()), ("Sentry", Picture::Sentry, "8 dmg / 1.5s"));
        assert_eq!(sentry.state, State::Buy { item: Item::Gold, cost: 6, able: true });
        assert_eq!(offer(Ware::Utility(Utility::Sentry), &bare, &[0, 5, 0, 0, 0]).state, State::Buy { item: Item::Gold, cost: 6, able: false });
        let guarded = Outfit {
            kit: Kit::default().holding(Utility::Sentry, 3),
            ..bare
        };
        assert_eq!(offer(Ware::Utility(Utility::Sentry), &guarded, &[0, 30, 0, 0, 0]).state, State::Max);
        // The compass, beside the shields: 2 amethyst, and yours until you
        // die, with nothing more of it to buy.
        assert!(items[1].contains(&Ware::Compass));
        let compass = offer(Ware::Compass, &bare, &[0, 0, 0, 2, 0]);
        assert_eq!(compass.state, State::Buy { item: Item::Amethyst, cost: 2, able: true });
        let tracking = Outfit {
            kit: Kit { compass: true, ..Kit::default() },
            ..bare
        };
        assert_eq!(offer(Ware::Compass, &tracking, &[0, 0, 0, 9, 0]).state, State::Owned);
        // With the silver sword, the basic and the silver are yours and
        // the aura is still to buy; with fireballs on a button, a potion
        // is to be had beside them, on the next, and the fireball's card
        // counts them, up to the three a button holds.
        let armed = Outfit {
            kit: Kit {
                sword: 2,
                ..Kit::default()
            }
            .holding(Utility::Fireball, 2),
            team: Upgrades {
                forge: 4,
                shields: 2,
                traps: 3,
                swords: true,
                heal_pool: false,
                build_speed: 1,
                laser: 3,
                fortify: 1,
            },
        };
        let rich: Purse = [99; 5];
        assert_eq!(offer(Ware::Sword(1), &armed, &rich).state, State::Owned);
        assert_eq!(offer(Ware::Sword(2), &armed, &rich).state, State::Owned);
        assert!(matches!(offer(Ware::Sword(3), &armed, &rich).state, State::Buy { able: true, .. }));
        let speed = offer(Ware::Utility(Utility::Speed), &armed, &rich);
        assert!(matches!(speed.state, State::Buy { able: true, .. }) && speed.held == 0);
        let fireball = offer(Ware::Utility(Utility::Fireball), &armed, &rich);
        assert!(matches!(fireball.state, State::Buy { able: true, .. }) && fireball.held == 2);
        let full = Outfit {
            kit: armed.kit.holding(Utility::Fireball, 3),
            ..armed
        };
        let fireball = offer(Ware::Utility(Utility::Fireball), &full, &rich);
        assert_eq!((fireball.state, fireball.held), (State::Max, 3));
        // With every button taken by another kind, there is nowhere for
        // one more kind to go.
        let crowded = Outfit {
            kit: Kit {
                slots: [Some(roundtown_net::Stack { utility: Utility::Fireball, count: 1 }); roundtown_net::UTILITY_SLOTS],
                ..Kit::default()
            },
            ..armed
        };
        assert_eq!(offer(Ware::Utility(Utility::Speed), &crowded, &rich).state, State::Taken);
        // An upgrade taken to its last step has no more to sell, and
        // shows every pip lit; one part way shows the next step's price.
        let forge = offer(Ware::Forge, &armed, &rich);
        assert_eq!((forge.state, forge.pips), (State::Max, Some((4, 4))));
        assert_eq!(forge.name, ui().words.market.forge[3]);
        let shields = offer(Ware::BetterShields, &armed, &rich);
        assert_eq!((shields.state, shields.pips), (State::Buy { item: Item::Sapphire, cost: 4, able: true }, Some((2, 4))));
        assert_eq!(offer(Ware::Trap, &armed, &rich).state, State::Max);
        assert_eq!(offer(Ware::StrongerSwords, &armed, &rich).state, State::Owned);
        assert!(matches!(offer(Ware::HealPool, &armed, &rich).state, State::Buy { cost: 1, .. }));
        assert_eq!(offer(Ware::Forge, &bare, &rich).name, ui().words.market.forge[0]);
        // The anchor's laser (since 2026-11-30), step by step: here at its
        // last step, each card named for the step it sells. (Its
        // fortifying, a card of its own until 2026-12-11, is not to be had:
        // `rules::FORTIFY_SOLD`.)
        let laser = offer(Ware::AnchorLaser, &armed, &rich);
        assert_eq!((laser.state, laser.pips, laser.picture), (State::Max, Some((3, 3)), Picture::Beam));
        assert_eq!(laser.name, ui().words.market.anchor_laser[2]);
        assert_eq!(rules::price(Ware::FortifyAnchor, &armed.kit, &armed.team), None);
        assert_eq!(rules::price(Ware::FortifyAnchor, &bare.kit, &bare.team), None);
        let first = offer(Ware::AnchorLaser, &bare, &rich);
        let cost = rules::LASER_PRICES[0];
        assert_eq!((first.name.as_str(), first.state), (ui().words.market.anchor_laser[0].as_str(), State::Buy { item: Item::Sapphire, cost, able: true }));
        // The leap potion, 1 amethyst, five times as high for 45 s; and
        // the team's building, three steps for 3, 6 and 10 sapphire (4, 8
        // and 16 until 2026-12-11), each card saying how fast the team
        // builds once it has it.
        let leap = offer(Ware::Utility(Utility::Leap), &bare, &[0, 0, 0, 1, 0]);
        assert_eq!((leap.name.as_str(), leap.stat.as_str(), leap.picture), ("Leap", "x5 jump 45s", Picture::Flask));
        assert_eq!(leap.state, State::Buy { item: Item::Amethyst, cost: 1, able: true });
        let first = offer(Ware::BuildSpeed, &bare, &rich);
        assert_eq!((first.name.as_str(), first.stat.as_str()), ("Advanced Builder", "75% speed"));
        assert_eq!((first.state, first.pips), (State::Buy { item: Item::Sapphire, cost: 3, able: true }, Some((0, 3))));
        let second = offer(Ware::BuildSpeed, &armed, &rich);
        assert_eq!((second.name.as_str(), second.stat.as_str()), ("Master Builder", "100% speed"));
        assert_eq!(second.state, State::Buy { item: Item::Sapphire, cost: 6, able: true });
        let done = Outfit {
            team: Upgrades { build_speed: 3, ..armed.team },
            ..armed
        };
        let last = offer(Ware::BuildSpeed, &done, &rich);
        assert_eq!((last.name.as_str(), last.stat.as_str(), last.state), ("Grand Builder", "125% speed", State::Max));
    }

    #[test]
    fn last_stand_s_map_has_an_item_shop_at_its_red_stand_and_an_upgrade_shop_at_its_blue_one() {
        use roundtown_net::last_stand::{self, ANCHOR};
        // Read as the game reads it, stood a quarter of a metre up
        // (`island::lift`): one outline at each of its two stands, the
        // red one's an item shop and the blue one's an upgrade shop, each
        // lying on the stone's top as Bridge Wars' lie on its islands'.
        let parts = island::glb::read_venue(Venue::LastStand);
        let outlines = corners_up(&parts, ACTIVATION_MATERIAL);
        let (red, blue) = (corners_of(&parts, RED_ROOF_MATERIAL), corners_of(&parts, BLUE_ROOF_MATERIAL));
        let (items, upgrades) = (shop_zones(&outlines, &red), shop_zones(&outlines, &blue));
        assert_eq!((items.len(), upgrades.len()), (1, 1), "{items:?} {upgrades:?}");
        let land: Vec<[Vec3; 3]> = parts
            .iter()
            .filter(|part| !part.skinned)
            .flat_map(|part| part.triangles.iter().copied())
            .collect();
        let map = island::Island::new(&land);
        let mut shops = Shops::default();
        shops.set(
            Venue::LastStand,
            Stands {
                items: items.clone(),
                upgrades: upgrades.clone(),
                black: Vec::new(),
                roofs: Vec::new(),
            },
        );
        for (zone, shop) in [(items[0], Shop::Items), (upgrades[0], Shop::Upgrades)] {
            let size = zone.high - zone.low;
            assert!((size.min_element() - 1.5).abs() < 0.1 && (size.max_element() - 2.49).abs() < 0.1, "{shop:?}: {size}");
            assert!((zone.floor - last_stand::LIFT).abs() < 1e-4, "{shop:?}'s outline marks ground {} up", zone.floor);
            assert!(zone.middle().distance(ANCHOR) < 6.0, "{shop:?} at {}", zone.middle());
            // Standing in its nearer half, toward the anchor, on the ground
            // there, which the stand leaves clear, is standing in the shop;
            // jumping over it is not; and the shop is Last Stand's alone.
            let nearer = zone.middle() + (ANCHOR - zone.middle()).normalize() * 0.45;
            let ground = map.floor(nearer, 1.0).expect("ground in the outline");
            assert!((ground - last_stand::LIFT).abs() < 0.05, "{shop:?}: ground at {ground}");
            let body = [(crate::PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT)];
            assert!(map.walls_round(nearer, &body).is_empty(), "{shop:?}: the stand fills its own outline");
            let feet = Vec3::new(nearer.x, ground, nearer.y);
            assert_eq!(shops.at(Venue::LastStand, feet), Some(shop));
            assert_eq!(shops.at(Venue::LastStand, feet + Vec3::Y * 1.5), None, "jumping over it");
            assert_eq!(shops.at(Venue::Arena(roundtown_net::ArenaMap::Town), feet), None);
        }
        // Either side of the anchor; and nobody arrives in either.
        assert!((items[0].middle() - ANCHOR).dot(upgrades[0].middle() - ANCHOR) < 0.0);
        for seat in 0..last_stand::SHAPE.most {
            let (at, _) = last_stand::arrival(seat);
            assert_eq!(shops.at(Venue::LastStand, at), None, "seat {seat} arrives in a shop");
        }
    }

    #[test]
    fn a_shop_opens_on_the_fight_s_venue_where_its_game_hands_it_something_to_sell() {
        // An item shop and an upgrade shop, made up, on Last Stand's map
        // and on Bridge Wars'.
        let zone = |x: f32| Zone {
            low: Vec2::new(x - 0.75, -1.25),
            high: Vec2::new(x + 0.75, 1.25),
            floor: 0.27,
            turn: Vec2::X,
        };
        let mut shops = Shops::default();
        for venue in [Venue::LastStand, Venue::Arena(roundtown_net::ArenaMap::Town)] {
            shops.set(
                venue,
                Stands {
                    items: vec![zone(5.0)],
                    upgrades: vec![zone(-5.0)],
                    black: Vec::new(),
                    roofs: Vec::new(),
                },
            );
        }
        let fight = |venue: Venue| Fighting {
            playing: true,
            venue: Some(venue),
            ..default()
        };
        let (items_at, upgrades_at) = (Vec3::new(5.0, 0.25, 0.0), Vec3::new(-5.0, 0.25, 0.0));
        let on = |at: Vec3, venue: Venue| Some((at, venue, false));
        let bare = Outfit::default();
        // Its game hands over nothing to sell: no shop opens, as at Bridge
        // Race's stands.
        let nothing = Stalls::default();
        let last_stand = fight(Venue::LastStand);
        assert_eq!(shop_open(&last_stand, false, on(items_at, Venue::LastStand), &shops, &nothing), None);
        // It hands over its item shop's cards: that opens, showing them, and
        // its upgrade shop, with none, does not, until it has some too.
        let card = offer(Ware::Sword(1), &bare, &[20; 5]);
        let stalls = Stalls {
            venue: Some(Venue::LastStand),
            items: Stall {
                title: "Items".into(),
                shelves: vec![vec![card.clone(), card]],
            },
            upgrades: Stall::default(),
        };
        let open = |fighting: &Fighting, dialog: bool, you, stalls: &Stalls| shop_open(fighting, dialog, you, &shops, stalls);
        assert_eq!(open(&last_stand, false, on(items_at, Venue::LastStand), &stalls), Some((Venue::LastStand, Shop::Items)));
        assert_eq!(stall_of(Venue::LastStand, Shop::Items, &bare, &[0; 5], &stalls, None), stalls.items);
        assert_eq!(open(&last_stand, false, on(upgrades_at, Venue::LastStand), &stalls), None);
        let both = Stalls {
            upgrades: stalls.items.clone(),
            ..stalls.clone()
        };
        assert_eq!(open(&last_stand, false, on(upgrades_at, Venue::LastStand), &both), Some((Venue::LastStand, Shop::Upgrades)));
        // Not where the fight is not, nor dead, nor with a dialog up, nor
        // watched, nor before or after the fight; nor for another venue's
        // game.
        assert_eq!(open(&fight(Venue::Arena(roundtown_net::ArenaMap::Town)), false, on(items_at, Venue::LastStand), &stalls), None);
        assert_eq!(open(&Fighting::default(), false, on(items_at, Venue::LastStand), &stalls), None);
        assert_eq!(open(&last_stand, false, Some((items_at, Venue::LastStand, true)), &stalls), None);
        assert_eq!(open(&last_stand, true, on(items_at, Venue::LastStand), &stalls), None);
        let watched = Fighting {
            watched: true,
            ..fight(Venue::LastStand)
        };
        assert_eq!(open(&watched, false, on(items_at, Venue::LastStand), &stalls), None);
        let elsewhere = Stalls {
            venue: Some(Venue::BridgeRace),
            ..stalls.clone()
        };
        assert_eq!(open(&last_stand, false, on(items_at, Venue::LastStand), &elsewhere), None);
        // On Bridge Wars' map, Bridge Wars' own shop, whatever another
        // game handed over: its own title, and every card as `offer` makes
        // it, shelf by shelf, as they were before there were stalls.
        let arena = fight(Venue::Arena(roundtown_net::ArenaMap::Town));
        assert_eq!(open(&arena, false, on(items_at, Venue::Arena(roundtown_net::ArenaMap::Town)), &nothing), Some((Venue::Arena(roundtown_net::ArenaMap::Town), Shop::Items)));
        for shop in [Shop::Items, Shop::Upgrades] {
            let held = [3, 2, 1, 0, 0];
            let own = stall_of(Venue::Arena(roundtown_net::ArenaMap::Town), shop, &bare, &held, &stalls, None);
            assert_eq!(own, bridge_wars_stall(shop, &bare, &held));
            let words = &ui().words.market;
            assert_eq!(&own.title, if shop == Shop::Items { &words.items } else { &words.upgrades });
            let wares = shelves(shop);
            assert_eq!(own.shelves.iter().map(Vec::len).collect::<Vec<_>>(), wares.iter().map(Vec::len).collect::<Vec<_>>());
            for (row, wares) in own.shelves.iter().zip(wares) {
                for (card, ware) in row.iter().zip(wares) {
                    assert_eq!(*card, offer(ware, &bare, &held));
                }
            }
        }
    }

    #[test]
    fn bridge_wars_shops_open_for_feet_exactly_as_high_as_they_always_did() {
        ArenaMap::ALL.into_iter().for_each(bridge_wars_shops_open_for_feet_exactly_as_high_as_they_always_did_on);
    }

    fn bridge_wars_shops_open_for_feet_exactly_as_high_as_they_always_did_on(arena: ArenaMap) {
        // Until 2026-11-18 every outline was taken to lie on the islands'
        // top, 0.25 m, and a shop opened for feet within 0.6 m of it. Read
        // off each outline since, Bridge Wars' come to that same ground:
        // drawn at 0.27, two centimetres over it.
        let parts = island::glb::read_venue(Venue::Arena(arena));
        let outlines = corners_up(&parts, ACTIVATION_MATERIAL);
        // (The city's on its roofs, half a metre under the rest's land
        // from 2026-12-18 to 2026-12-19, at it since.)
        let floor = arena.layout().floor();
        assert!(outlines.iter().all(|corner| (corner.y - (floor + OUTLINE_OVER)).abs() < 1e-5));
        let mut zones = shop_zones(&outlines, &corners_of(&parts, RED_ROOF_MATERIAL));
        zones.extend(shop_zones(&outlines, &corners_of(&parts, BLUE_ROOF_MATERIAL)));
        assert_eq!(zones.len(), 2 * ARENA_TEAMS);
        for zone in zones {
            assert!((zone.floor - floor).abs() < 1e-6, "{zone:?}");
            // Feet from a metre under it to well over it, in its middle,
            // stand in it exactly when they did: each height three
            // millimetres clear of the edges, where the two rules can part
            // by no more than a float's rounding.
            let middle = zone.middle();
            for step in -100..=150 {
                let y = floor - island::LAND_TOP_OF_THE_ISLANDS + step as f32 * 0.01 + 0.003;
                let was = (y - floor).abs() <= ON_THE_GROUND;
                assert_eq!(zone.holds(Vec3::new(middle.x, y, middle.y)), was, "feet {y} up in {zone:?}");
            }
        }
    }

    #[test]
    fn a_card_asks_for_one_of_bridge_wars_wares_as_ever_and_for_another_game_s_by_its_number() {
        let fight = |venue: Venue| Fighting {
            playing: true,
            venue: Some(venue),
            ..default()
        };
        let sword = Card {
            pick: Pick::Ware(Ware::Sword(2)),
            shop: Shop::Items,
        };
        // Bridge Wars' own: what it sells, wherever it is pressed while the
        // fight is on, as every card asked until 2026-11-18.
        assert_eq!(asked(&sword, &fight(Venue::Arena(roundtown_net::ArenaMap::Town))), (Some(Want(Ware::Sword(2))), None));
        assert_eq!(asked(&sword, &fight(Venue::LastStand)), (Some(Want(Ware::Sword(2))), None));
        // Another game's own, Last Stand's fifth upgrade, say: its number,
        // on its venue, at its shop, for it to make its own ware of again;
        // nothing of Bridge Wars' asked.
        let beam = Card {
            pick: Pick::Own(5),
            shop: Shop::Upgrades,
        };
        assert_eq!(
            asked(&beam, &fight(Venue::LastStand)),
            (None, Some(Picked { venue: Venue::LastStand, shop: Shop::Upgrades, pick: 5 }))
        );
        // Nothing out of a fight, nor before or after it.
        for card in [&sword, &beam] {
            assert_eq!(asked(card, &Fighting::default()), (None, None));
            assert_eq!(asked(card, &Fighting { playing: false, ..fight(Venue::LastStand) }), (None, None));
        }
        // Bridge Wars' cards are its wares, every one.
        let bare = Outfit::default();
        for ware in shelves(Shop::Items).into_iter().chain(shelves(Shop::Upgrades)).flatten() {
            assert_eq!(offer(ware, &bare, &[0; 5]).pick, Pick::Ware(ware));
        }
    }
}
