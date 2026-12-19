//! The minimap top right in a game of Bridge Wars (since 2026-11-09,
//! Hajun: "put a minimap that only shows the current player's location as
//! a red dot and your teammate as a green dot, and the full map in top
//! down view including the live bridges but not show the other players"):
//! a picture of the map from above ([`Minimap::image`]), the land in the
//! file's `colours.arena.map_land`, clear round it for the node's own
//! background to show, `map_back` (the picture was filled with `map_back`
//! as well until late on 2026-11-11, so that a see-through one was laid on twice
//! and came out more solid than the file said), drawn once from the
//! map's own triangles as they are read ([`draw_land`]). **No bridges are
//! on it since 2026-11-29** (Hajun: "for bridge wars minigame, i dont want
//! the minimap to show the bridges."; [`BRIDGES`], off): they were drawn
//! over the land again whenever they changed ([`draw_bridges`], in the
//! planks' colour). Over the picture two kinds of dot, you in `map_me`
//! and your teammate in `map_mate` ([`place_dots`]), placed as you move.
//! Nobody else is shown. Under the dots, where each sapphire and each
//! amethyst generator is, the picture of what it makes, small
//! ([`mark_generators`], since 2026-11-12; Hajun: "in the minimap, add a
//! smaller sapphire and amethyst logo onto the minimap where the
//! generators are. so the icon need to be smaller so it fits inside the
//! smaller sapphire island in the minimap"). `hud` puts the picture on the screen
//! ([`MinimapNode`]); the top of it is north, as the top of the screen is
//! under the camera fixed over you.
//!
//! **Round each team's island there is a thin line in its team's colour**
//! ([`outline_islands`], the file's `colours.arena.team_red` and the
//! rest; since 2026-11-15, Hajun: "also in the minimap. put a small color
//! outline around each island to indicate which color that island is"),
//! drawn into the picture with the land, just outside the island's edge,
//! so that none of the island is covered. The four smaller islands and
//! the middle are no team's and have none (mine). With [`BRIDGES`] on, a
//! bridge built off an island is drawn over its line where it leaves.
//!
//! **The island in the void is drawn as big as a smaller island**
//! ([`CORE_DRAWN`], since later on 2026-12-11; Hajun: "on the minimap the
//! 5th amethyst purple dot, it seems like its floating in the air but
//! there is an isalnd so also put the small island on the minimap for the
//! 5th ameythst"): it is 12 m across and its amethyst's mark 16.5, which
//! covered it whole, so that the mark looked to hang over the void.
//!
//! **Each of the two maps has a picture of its own** (since later on
//! 2026-12-11, Hajun's second map, Mars, a game being played on either):
//! each drawn once as it is read, at a scale of its own ([`half`]: Mars
//! is a little over half as wide, and drawn nearly twice as big), with
//! its own islands lined and its own generators marked; the one up is the
//! map you are on ([`draw_land`]). Whatever land a map has is drawn as
//! its model has it: Mars's landings with a rock on each, of Hajun's
//! export of 2026-12-12, came onto its picture with the export; and so
//! did the town's map as he changed it on 2026-12-13, its teams' islands
//! 5 m nearer the middle and the path round the void four arcs with the
//! void between them on the diagonals, drawn a little bigger for its
//! islands' being nearer ([`half`]); and the four stone steps round the
//! island in the void of his last export that night, on the diagonals,
//! with the void between them and the island drawn as wide as it is, the
//! island being drawn bigger than it is ([`CORE_VOID`]).

use bevy::asset::RenderAssetUsages;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use roundtown_net::bridge_wars::{GENERATORS, generator, steady};
use roundtown_net::{ArenaMap, MIDDLE_PAD, UnitSeen};

use crate::arena::Fighting;
use crate::bridge::Bridges;
use crate::hud;
use crate::island::{Islands, Venue};
use crate::ui::{UiChanged, ui};
use crate::{Dead, Player, Team, WalkCycle};

/// How many pixels across the picture is.
const SIZE: u32 = 256;
/// How far from the middle of `map` its picture reaches, in metres, each
/// way: on the town's, the islands' far edges are 135.4 m out (since
/// Hajun's export of 2026-12-13; 140.4 until then, and 150 m drawn); on
/// Mars, the smaller islands' 77.1 and the teams' 76.6 (since Hajun's
/// export of 2026-12-12, 67.1 and 66.6 until then, and 72 m drawn), and
/// each picture has as much room round them as the town's had (mine); on
/// the volcano (since later on 2026-12-14), the teams' islands' 104.4; on
/// the atoll (since 2026-12-17), the teams' islands' 104.1 and the islets
/// past the sandbars' 105.8, drawn as the volcano is; on the city (since
/// 2026-12-18), the roofs with a sapphire pad and the bare roofs beside
/// them 80 m, with 5 m round them (mine).
fn half(map: ArenaMap) -> f32 {
    match map {
        ArenaMap::Town => 145.0,
        ArenaMap::Mars => 82.0,
        ArenaMap::Volcano | ArenaMap::Atoll => 112.0,
        ArenaMap::City => 85.0,
    }
}
/// How high over the ground a triangle may be and still be drawn as land,
/// in metres: the islands' tops are 0.25 m up, the barrels on them 1.43
/// (their desks 1.15, until the map of 2026-11-11); the market stands'
/// roofs, the trees' leaves, the lamps' heads and the waiting room, over
/// that, are not drawn.
const LAND_TOP: f32 = 2.0;
/// How big a dot is, as a share of the picture.
const DOT: f32 = 6.0;
/// How big the picture of what a generator makes is, over its pad on the
/// map, as a share of the picture: the smaller islands, where the
/// sapphire ones are, are 24 m across, 8 of the picture's 100, so that
/// each sits inside its island with the island showing round it. Under
/// two shares of the short side of the screen, the map being 26: a
/// five- and a six-sided dot of the item's colour, the stone its count
/// has top left, drawn for this size (`hud::item_mark`).
const MARK: f32 = 5.5;
/// [`MARK`] on `map`: on the volcano (since later on 2026-12-14), whose
/// smaller islands are 11 m across, 5 of its picture's 100, and the
/// island in its lava 12.5, a mark of 3.5, so that each still sits
/// inside its island with the island showing round it (Hajun, of a mark
/// that covered the town's island in the void, 2026-12-11: "it seems
/// like its floating in the air but there is an isalnd"). Mine: the
/// islands are drawn as big as they are, and the marks smaller. On the
/// atoll (since 2026-12-17), whose islands with an amethyst pad are 16 m
/// across, 7 of its picture's 100, and its smaller islands 19, a mark
/// of 4.5 (mine, as the volcano's). On the city (since 2026-12-18), whose
/// roofs are 20 m across, 12 of its picture's 100, the town's.
fn mark(map: ArenaMap) -> f32 {
    match map {
        ArenaMap::Town | ArenaMap::Mars | ArenaMap::City => MARK,
        ArenaMap::Volcano => 3.5,
        ArenaMap::Atoll => 4.5,
    }
}
/// How low a triangle may reach and still be drawn as land on `map`, in
/// metres over the sea's level: on the volcano, a metre under the
/// islands' tops. The eight pieces of land round its crater, the pillars
/// in it and the island in the lava all widen downward, their sides
/// facing up as land does: drawn with those sides the pieces reached 15
/// to 37 m out where their tops are 17.5 to 30, the channels of lava
/// between them were all but closed and the pillars ran into the island
/// (looked at in pictures drawn as this draws them, with and without).
/// From their tops alone they show as they are, the lava between them
/// clear as the void is, which is what it is to whoever goes into it
/// (the lava itself is no land and is not among what is drawn:
/// `island::LAVA_MATERIAL`). The other maps are drawn as they were,
/// from everything low that faces up: the atoll's islands (since
/// 2026-12-17) are as wide at the foot as at the top, and drawn so they
/// show as they are (looked at in a picture drawn as this draws them).
/// The city's (since 2026-12-18) from a metre under the land's top: its
/// roofs (and their rims, until Hajun's export of 2026-12-19), not the
/// sills of the windows down the sides of its buildings, 30 m tall, each
/// set in under its roof.
fn land_from(map: ArenaMap) -> f32 {
    match map {
        ArenaMap::Town | ArenaMap::Mars | ArenaMap::Atoll => f32::NEG_INFINITY,
        ArenaMap::Volcano => -0.75,
        ArenaMap::City => -0.75,
    }
}
/// How thick the line round each team's island is, outward from the
/// island's edge, in pixels of the picture ([`outline_islands`]): a pixel
/// of the picture is a little over a pixel of a screen 1,080 high, and an
/// island is 18 of them across. Mine ("a small color outline"): of 2.5,
/// 3, 3.5 and 4, looked at as a phone draws them, at three quarters size,
/// the thinnest whose yellow still reads against the land's sand.
const OUTLINE: f32 = 3.5;
/// How far past its island's own reach (`Layout::island_radius`) land is
/// still that island's, in metres: its edge is where the map has it.
const ISLAND_SLACK: f32 = 4.0;
/// How far out from the middle of the map the island in the void is drawn,
/// in metres, as a disc in the land's colour over whatever of it the map
/// has ([`land_picture`]; since later on 2026-12-11): as far as a smaller
/// island reaches, so that its amethyst's mark ([`MARK`]) sits on land
/// with as much of it showing round the mark as a sapphire mark has round
/// it. Drawn as it is, 6 m out, it was all under the mark. Mine: as big as
/// a smaller island, where it is half as big; the void round it, out to
/// the path 27.5 m out, still shows. The town's map's alone: Mars's middle
/// island is bigger than its mark already. 9.5 m since Hajun's last export
/// of 2026-12-13, which has the island 7.2 m out and four stone steps round
/// it from 9.3 m out, which a disc 12 m out covered: the mark is 8 m
/// out, and a metre and a half of the island shows past it (mine).
const CORE_DRAWN: f32 = 9.5;
/// How wide the void round the island in the void is drawn, past
/// [`CORE_DRAWN`], in metres: as wide as it is between the island and
/// each stone step round it, 2.05 m at the least, the step's inner end
/// left out of the picture for it, as much of it as the island is drawn
/// bigger than it is (since 2026-12-14; mine: drawn over, the island and
/// the steps were one piece, where a jump is to be made).
const CORE_VOID: f32 = 2.0;
/// How far from the island in the void's middle land of the map is that
/// island's, in metres, for drawing it bigger only where a map has it: it
/// reaches 7.2 m out, and the stone steps round it begin 9.3 m out.
const CORE_REACH: f32 = 9.0;
/// Whether the bridges are drawn on the map, in the planks' colour, over
/// the land ([`draw_bridges`]). They were from 2026-11-09 (Hajun: "the
/// full map in top down view including the live bridges") until
/// 2026-11-29 (Hajun: "for bridge wars minigame, i dont want the minimap
/// to show the bridges."). Off, the map is the land, the teams' lines and
/// the generators' marks, under the dots, whatever is built; Bridge
/// Race's own map (`bridge_race::map`) still draws its bridges.
const BRIDGES: bool = false;

/// The picture, and what it was drawn from.
#[derive(Resource)]
pub(crate) struct Minimap {
    pub(crate) image: Handle<Image>,
    /// Each map's land alone, by map (`ArenaMap::index`), to put up as you
    /// go onto it and to draw the bridges over again.
    lands: [Option<Vec<u8>>; ArenaMap::ALL.len()],
    /// Which map's is up, if any has been.
    shown: Option<ArenaMap>,
    /// Which bridges were last drawn (`Bridges::version`).
    drawn: u32,
}

/// The node the picture is on, which the dots are put over.
#[derive(Component)]
pub(crate) struct MinimapNode;

/// One dot over the picture: whose body it follows.
#[derive(Component)]
struct Dot {
    of: Entity,
}

/// The picture of what a generator makes, over its pad on the map.
#[derive(Component)]
struct GeneratorMark;

pub(crate) fn plugin(app: &mut App) {
    // The picture is there from the start, clear, for `hud` to put on the
    // screen as the app opens; it is drawn once the map has been read.
    let image = Image::new_fill(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0, 0, 0, 0],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    let handle = app.world_mut().resource_mut::<Assets<Image>>().add(image);
    app.insert_resource(Minimap {
        image: handle,
        lands: Default::default(),
        shown: None,
        drawn: u32::MAX,
    })
    .add_systems(
        Update,
        (draw_land, draw_bridges, mark_generators, place_dots).chain().after(crate::follow_camera),
    );
}

/// Where a point `at` on the ground of `map` is in its picture, in pixels
/// from its top left, which is the map's north-west: the picture's top is
/// north, the game's -Z.
fn pixel(map: ArenaMap, at: Vec2) -> Vec2 {
    (at + Vec2::splat(half(map))) / (2.0 * half(map)) * SIZE as f32
}

/// The same, as a share of the picture, for a node over it.
fn share(map: ArenaMap, at: Vec2) -> Vec2 {
    (at + Vec2::splat(half(map))) / (2.0 * half(map)) * 100.0
}

/// Which map the picture is of: the one you are on, `here`, in a game of
/// Bridge Wars; and otherwise the one it was of, `was` (the town's at
/// first).
fn map_of(here: Option<&Venue>, was: Option<ArenaMap>) -> ArenaMap {
    match here {
        Some(Venue::Arena(map)) => *map,
        _ => was.unwrap_or_default(),
    }
}

/// A colour as the picture's bytes.
fn bytes(colour: Color) -> [u8; 4] {
    colour.to_srgba().to_u8_array()
}

/// Fills the convex polygon `corners`, in pixels, with `colour`.
fn fill(data: &mut [u8], corners: &[Vec2], colour: [u8; 4]) {
    let (low, high) = corners.iter().fold((Vec2::INFINITY, Vec2::NEG_INFINITY), |(low, high), c| (low.min(*c), high.max(*c)));
    let (x0, y0) = (low.x.floor().max(0.0) as u32, low.y.floor().max(0.0) as u32);
    let (x1, y1) = (high.x.ceil().min(SIZE as f32 - 1.0) as u32, high.y.ceil().min(SIZE as f32 - 1.0) as u32);
    if x0 > x1 || y0 > y1 {
        return;
    }
    // Which way round the polygon goes.
    let turning: f32 = (0..corners.len()).map(|i| corners[i].perp_dot(corners[(i + 1) % corners.len()])).sum();
    let hand = if turning >= 0.0 { 1.0 } else { -1.0 };
    for y in y0..=y1 {
        for x in x0..=x1 {
            let at = Vec2::new(x as f32 + 0.5, y as f32 + 0.5);
            let inside = (0..corners.len()).all(|i| {
                let (a, b) = (corners[i], corners[(i + 1) % corners.len()]);
                (b - a).perp_dot(at - a) * hand >= -0.5
            });
            if inside {
                let k = ((y * SIZE + x) * 4) as usize;
                data[k..k + 4].copy_from_slice(&colour);
            }
        }
    }
}

/// The picture of the land of `map`, from every triangle of it, `corners`:
/// each that faces up and lies low filled in `land`, the rest left clear
/// for the background behind the picture (`hud`); and round each team's
/// island a line in its team's colour (`team`, [`outline_islands`]).
fn land_picture(map: ArenaMap, corners: &[[Vec3; 3]], land: [u8; 4], team: impl Fn(usize) -> [u8; 4]) -> Vec<u8> {
    // Clear, in the land's own colour, so that the land's edge, drawn
    // between a pixel of it and a clear one, shades to nothing rather
    // than to black.
    let mut data = [land[0], land[1], land[2], 0].repeat((SIZE * SIZE) as usize);
    for [a, b, c] in corners {
        let normal = (*b - *a).cross(*c - *a);
        if normal.y <= 0.0 || a.y.max(b.y).max(c.y) > LAND_TOP || a.y.min(b.y).min(c.y) < land_from(map) {
            continue;
        }
        fill(&mut data, &[pixel(map, a.xz()), pixel(map, b.xz()), pixel(map, c.xz())], land);
    }
    if map == ArenaMap::Town {
        grow_the_core(&mut data, land);
    }
    outline_islands(map, &mut data, OUTLINE, team);
    data
}

/// Draws the island in the void of the town's map bigger than it is
/// ([`CORE_DRAWN`]), over a picture of its land, if the map has land
/// there ([`CORE_REACH`]): as it is, its amethyst's mark covered it. And
/// the void round it as wide as it is ([`CORE_VOID`]), through the inner
/// ends of the stone steps round it.
fn grow_the_core(data: &mut [u8], land: [u8; 4]) {
    let map = ArenaMap::Town;
    let core = map.layout().amethyst_pads[MIDDLE_PAD];
    let (middle, reach) = (pixel(map, core), CORE_REACH / (2.0 * half(map)) * SIZE as f32);
    let there = data.chunks_exact(4).enumerate().any(|(k, colour)| {
        let at = Vec2::new((k as u32 % SIZE) as f32 + 0.5, (k as u32 / SIZE) as f32 + 0.5);
        colour[3] != 0 && at.distance(middle) <= reach
    });
    if !there {
        return;
    }
    let metres = 2.0 * half(map) / SIZE as f32;
    for (k, colour) in data.chunks_exact_mut(4).enumerate() {
        let at = Vec2::new((k as u32 % SIZE) as f32 + 0.5, (k as u32 / SIZE) as f32 + 0.5);
        let out = at.distance(middle) * metres;
        if out > CORE_DRAWN && out < CORE_DRAWN + CORE_VOID {
            colour[3] = 0;
        }
    }
    let round: Vec<Vec2> = (0..64)
        .map(|k| pixel(map, core + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 64.0) * CORE_DRAWN))
        .collect();
    fill(data, &round, land);
}

/// Draws a line round each team's island in its team's colour (`team`, by
/// the team's number), over a picture of the land: every clear pixel
/// outside the land that is within `thick` pixels ([`OUTLINE`]) of a pixel
/// of that island's land. Outside the land is what can be come to from the
/// picture's edge without crossing any, so that a gap in an island, under
/// something tall that is not drawn as land, is left as it is; and an
/// island's land is what lies within its reach of its middle, on `map`
/// (`Layout::islands`, `Layout::island_radius`, and [`ISLAND_SLACK`]).
fn outline_islands(map: ArenaMap, data: &mut [u8], thick: f32, team: impl Fn(usize) -> [u8; 4]) {
    let layout = map.layout();
    let size = SIZE as i32;
    let at = |x: i32, y: i32| (y * size + x) as usize;
    let land: Vec<bool> = data.chunks_exact(4).map(|pixel| pixel[3] != 0).collect();
    let mut outside = vec![false; land.len()];
    let mut edge: Vec<(i32, i32)> = (0..size).flat_map(|k| [(k, 0), (k, size - 1), (0, k), (size - 1, k)]).collect();
    while let Some((x, y)) = edge.pop() {
        if x < 0 || y < 0 || x >= size || y >= size || land[at(x, y)] || outside[at(x, y)] {
            continue;
        }
        outside[at(x, y)] = true;
        edge.extend([(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]);
    }
    let reach = thick.ceil() as i32;
    // (All of them found before any is drawn: a line is not land.)
    let mut lines = Vec::new();
    for (number, middle) in layout.islands.iter().enumerate() {
        let middle = pixel(map, *middle);
        let far = (layout.island_radius + ISLAND_SLACK) / (2.0 * half(map)) * SIZE as f32;
        let its = |x: i32, y: i32| {
            x >= 0
                && y >= 0
                && x < size
                && y < size
                && land[at(x, y)]
                && Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(middle) <= far
        };
        let span = (far + thick).ceil() as i32 + 1;
        let (across, down) = (middle.x as i32, middle.y as i32);
        for y in (down - span).max(0)..=(down + span).min(size - 1) {
            for x in (across - span).max(0)..=(across + span).min(size - 1) {
                if !outside[at(x, y)] {
                    continue;
                }
                let near = (-reach..=reach).any(|dy| {
                    (-reach..=reach).any(|dx| ((dx * dx + dy * dy) as f32) <= thick * thick && its(x + dx, y + dy))
                });
                if near {
                    lines.push((at(x, y), number));
                }
            }
        }
    }
    for (k, number) in lines {
        data[k * 4..k * 4 + 4].copy_from_slice(&team(number));
    }
}

/// Draws each map's land once it has been read ([`land_picture`]), and
/// puts up the picture of the one you are on ([`map_of`]) as you go onto
/// it.
fn draw_land(
    islands: Res<Islands>,
    me: Query<&Venue, With<Player>>,
    mut minimap: ResMut<Minimap>,
    mut images: ResMut<Assets<Image>>,
) {
    for map in ArenaMap::ALL {
        if minimap.lands[map.index()].is_some() {
            continue;
        }
        let Some(corners) = islands.corners(Venue::Arena(map)) else {
            continue;
        };
        let colours = ui().colours.arena;
        minimap.lands[map.index()] = Some(land_picture(map, corners, bytes(colours.map_land), |team| {
            bytes(colours.team(team as u8))
        }));
        info!("the minimap of {map:?} is drawn from {} triangles", corners.len());
    }
    let map = map_of(me.single().ok(), minimap.shown);
    if minimap.shown == Some(map) {
        return;
    }
    let Some(data) = minimap.lands[map.index()].clone() else {
        return;
    };
    if let Some(mut image) = images.get_mut(&minimap.image) {
        image.data = Some(data);
    }
    minimap.shown = Some(map);
    minimap.drawn = u32::MAX;
}

/// Draws the bridges over the land again whenever they change, or the
/// file's colours do, while [`BRIDGES`] is on; with it off, only has the
/// land drawn again as the colours change.
fn draw_bridges(
    bridges: Res<Bridges>,
    changed: Res<UiChanged>,
    mut minimap: ResMut<Minimap>,
    mut images: ResMut<Assets<Image>>,
) {
    if changed.is_changed() && !changed.is_added() {
        minimap.lands = Default::default();
        minimap.shown = None;
        return;
    }
    if !BRIDGES || minimap.drawn == bridges.version {
        return;
    }
    let Some((map, Some(land))) = minimap.shown.map(|map| (map, minimap.lands[map.index()].clone())) else {
        return;
    };
    let mut data = land;
    let plank = bytes(ui().colours.arena.plank);
    for quad in bridges.quads() {
        fill(&mut data, &quad.map(|corner| pixel(map, corner)), plank);
    }
    if let Some(mut image) = images.get_mut(&minimap.image) {
        image.data = Some(data);
    }
    minimap.drawn = bridges.version;
}

/// Marks each sapphire and each amethyst generator on the map as the map
/// is put on the screen (`hud` puts it up afresh with the bar, as the
/// file's colours change too), and again as the picture is of another map
/// ([`Minimap::shown`]): the picture of what it makes, in the item's
/// colour, small enough to sit inside the smaller islands ([`MARK`]), with
/// its middle on the generator's pad.
fn mark_generators(
    minimap: Res<Minimap>,
    nodes: Query<Entity, With<MinimapNode>>,
    added: Query<(), Added<MinimapNode>>,
    marks: Query<Entity, With<GeneratorMark>>,
    mut marked: Local<Option<ArenaMap>>,
    mut images: ResMut<Assets<Image>>,
    mut commands: Commands,
) {
    let map = minimap.shown.unwrap_or_default();
    if added.is_empty() && *marked == Some(map) {
        return;
    }
    *marked = Some(map);
    for mark in &marks {
        commands.entity(mark).despawn();
    }
    let colours = ui().colours.arena;
    for node in &nodes {
        // One picture to an item, shared by its four generators.
        let mut pictures = Vec::new();
        for index in 0..GENERATORS {
            let (item, pad) = generator(map.layout(), index);
            if !steady(item) {
                continue;
            }
            let picture = match pictures.iter().find(|(of, _)| *of == item) {
                Some((_, picture)) => Handle::clone(picture),
                None => {
                    let picture = images.add(hud::item_mark(item));
                    pictures.push((item, picture.clone()));
                    picture
                }
            };
            let place = share(map, pad);
            let mark = mark(map);
            commands.entity(node).with_child((
                GeneratorMark,
                ImageNode::new(picture).with_color(colours.item(item)),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Percent(place.x - mark * 0.5),
                    top: Val::Percent(place.y - mark * 0.5),
                    width: Val::Percent(mark),
                    height: Val::Percent(mark),
                    ..default()
                },
                Pickable::IGNORE,
            ));
        }
    }
}

/// Who of the bodies but yours may be a teammate's dot: none that is a
/// unit (`UnitSeen`: your Knight, your Graveyard's ghouls), which is
/// nobody's seat and no teammate (since 2026-12-14; until then each of
/// yours was drawn as one).
type Mates = (With<WalkCycle>, Without<Player>, Without<UnitSeen>);

/// Puts a dot over the picture for you and for each teammate, where each
/// stands, and takes it away with its body; the dead are not shown. A dot
/// is over whatever else is on the map, the generators' marks among it.
/// Your teammate has none until the fight begins and the teams are out
/// (`Fighting::teams_out`, since 2026-11-16): in the waiting room it said
/// who was with you.
fn place_dots(
    fighting: Res<Fighting>,
    minimap: Res<Minimap>,
    me: Query<(Entity, &Transform, &Venue, Option<&Team>, Has<Dead>), With<Player>>,
    others: Query<(Entity, &Transform, &Team, Has<Dead>), Mates>,
    nodes: Query<Entity, With<MinimapNode>>,
    mut dots: Query<(Entity, &Dot, &mut Node, &mut Visibility)>,
    mut commands: Commands,
) {
    let Ok(node) = nodes.single() else {
        return;
    };
    let Ok((you, at, &here, team, dead)) = me.single() else {
        return;
    };
    let in_arena = here.is_arena();
    let map = map_of(Some(&here), minimap.shown);
    // Everyone a dot is for, and where they stand.
    let mut bodies: Vec<(Entity, Vec2, bool, bool)> = vec![(you, at.translation.xz(), true, dead || !in_arena)];
    if in_arena && fighting.teams_out && let Some(mine) = team {
        bodies.extend(
            others
                .iter()
                .filter(|(_, _, theirs, _)| *theirs == mine)
                .map(|(body, at, _, dead)| (body, at.translation.xz(), false, dead)),
        );
    }
    let colours = ui().colours.arena;
    for &(body, at, mine, hidden) in &bodies {
        let place = share(map, at);
        let shown = if hidden { Visibility::Hidden } else { Visibility::Inherited };
        match dots.iter_mut().find(|(_, dot, ..)| dot.of == body) {
            Some((_, _, mut node, mut visibility)) => {
                let (left, top) = (Val::Percent(place.x - DOT * 0.5), Val::Percent(place.y - DOT * 0.5));
                if node.left != left || node.top != top {
                    node.left = left;
                    node.top = top;
                }
                visibility.set_if_neq(shown);
            }
            None => {
                commands.entity(node).with_child((
                    Dot { of: body },
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(place.x - DOT * 0.5),
                        top: Val::Percent(place.y - DOT * 0.5),
                        width: Val::Percent(DOT),
                        height: Val::Percent(DOT),
                        border_radius: BorderRadius::all(Val::Percent(50.0)),
                        ..default()
                    },
                    BackgroundColor(if mine { colours.map_me } else { colours.map_mate }),
                    ZIndex(1),
                    shown,
                    Pickable::IGNORE,
                ));
            }
        }
    }
    for (dot, of, ..) in &dots {
        if !bodies.iter().any(|(body, ..)| *body == of.of) {
            commands.entity(dot).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::Layout;

    use super::*;

    #[test]
    fn a_unit_of_your_team_is_no_teammate_on_the_map() {
        let mut world = World::new();
        let mate = world.spawn((WalkCycle::default(), Team(0), Transform::default())).id();
        let knight = UnitSeen {
            id: 1,
            kind: roundtown_net::bridge_wars::units::UnitKind::Knight,
            owner: 0,
            health: 80.0,
            full: 80.0,
            down: None,
            unseen: false,
            giant: false,
            ends: None,
        };
        world.spawn((WalkCycle::default(), Team(0), Transform::default(), knight));
        world.spawn((WalkCycle::default(), Team(0), Transform::default(), Player));
        let mut mates = world.query_filtered::<Entity, Mates>();
        assert_eq!(mates.iter(&world).collect::<Vec<_>>(), vec![mate]);
    }

    #[test]
    fn the_picture_has_north_at_the_top_and_the_islands_on_it() {
        // The island at the game's -Z, the north one, is near the top of
        // the picture; the one at +X at its right.
        let north = pixel(ArenaMap::Town, Layout::TOWN.islands[2]);
        assert!(north.y < SIZE as f32 * 0.1 && (north.x - SIZE as f32 * 0.5).abs() < 1.0, "{north}");
        let east = pixel(ArenaMap::Town, Layout::TOWN.islands[3]);
        assert!(east.x > SIZE as f32 * 0.9, "{east}");
        // Mars's, a little over half as wide, nearly twice as big: its
        // island to the north-west in the top left quarter, toward the
        // corner.
        let north_west = pixel(ArenaMap::Mars, Layout::MARS.islands[0]);
        assert!(north_west.max_element() < SIZE as f32 * 0.15, "{north_west}");
        for map in ArenaMap::ALL {
            let middle = share(map, Vec2::ZERO);
            assert!((middle - Vec2::splat(50.0)).length() < 1e-4);
        }
        // A triangle fills the pixels inside it and no others.
        let mut data = vec![0u8; (SIZE * SIZE * 4) as usize];
        fill(&mut data, &[Vec2::new(10.0, 10.0), Vec2::new(30.0, 10.0), Vec2::new(10.0, 30.0)], [255, 255, 255, 255]);
        let at = |x: u32, y: u32| data[((y * SIZE + x) * 4 + 3) as usize];
        assert_eq!(at(12, 12), 255);
        assert_eq!(at(28, 28), 0);
        assert_eq!(at(5, 5), 0);
        // Wound the other way round too.
        let mut other = vec![0u8; (SIZE * SIZE * 4) as usize];
        fill(&mut other, &[Vec2::new(10.0, 30.0), Vec2::new(30.0, 10.0), Vec2::new(10.0, 10.0)], [255, 255, 255, 255]);
        assert_eq!(other[((12 * SIZE + 12) * 4 + 3) as usize], 255);
    }

    #[test]
    fn each_team_s_island_has_a_thin_line_round_it_in_its_team_s_colour() {
        ArenaMap::ALL.into_iter().for_each(each_team_s_island_has_a_thin_line_round_it_in_its_team_s_colour_on);
    }

    fn each_team_s_island_has_a_thin_line_round_it_in_its_team_s_colour_on(arena: ArenaMap) {
        // The map as it is, drawn as the game draws it, the land white
        // and each team's line a colour of its own.
        let parts = crate::island::glb::read_venue(Venue::Arena(arena));
        let layout = arena.layout();
        let corners: Vec<[Vec3; 3]> = parts.iter().filter(|part| !part.skinned).flat_map(|part| part.triangles.iter().copied()).collect();
        let (land, lines) = ([255u8, 255, 255, 255], [[255u8, 0, 0, 255], [0, 0, 255, 255], [0, 255, 0, 255], [255, 255, 0, 255]]);
        let data = land_picture(arena, &corners, land, |team| lines[team]);
        let pixels: Vec<[u8; 4]> = data.chunks_exact(4).map(|pixel| [pixel[0], pixel[1], pixel[2], pixel[3]]).collect();
        let middle_of = |k: usize| Vec2::new((k as u32 % SIZE) as f32 + 0.5, (k as u32 / SIZE) as f32 + 0.5);
        let metres = 2.0 * half(arena) / SIZE as f32;
        for (team, line) in lines.iter().enumerate() {
            let island = pixel(arena, layout.islands[team]);
            let drawn: Vec<Vec2> = (0..pixels.len()).filter(|&k| pixels[k] == *line).map(middle_of).collect();
            // A ring of it: about as many pixels as a line that thick
            // round a disc that big comes to, all of them just outside
            // the island's edge, and all the way round it.
            let round = std::f32::consts::TAU * (layout.island_radius / metres + OUTLINE * 0.5) * OUTLINE;
            assert!((drawn.len() as f32) > round * 0.6 && (drawn.len() as f32) < round * 1.6, "team {team}: {} pixels, about {round} looked for", drawn.len());
            for at in &drawn {
                let out = at.distance(island) * metres;
                assert!(out > layout.island_radius - 2.5 && out < layout.island_radius + ISLAND_SLACK + (OUTLINE + 1.0) * metres, "team {team}: a pixel of its line {out} m from its middle");
            }
            for eighth in 0..8 {
                let way = Vec2::from_angle(eighth as f32 * std::f32::consts::FRAC_PI_4);
                assert!(drawn.iter().any(|at| (*at - island).normalize().dot(way) > 0.95), "team {team}: no line toward {way}");
            }
            // The island itself is still land, under none of it.
            let k = (island.y as u32 * SIZE + island.x as u32) as usize;
            assert_eq!(pixels[k], land, "team {team}: the middle of its island");
        }
        // Nothing else has a line: every pixel is land, clear, or one of
        // the four lines', and the four smaller islands and the middle
        // have none near them.
        for (k, pixel_) in pixels.iter().enumerate() {
            assert!(*pixel_ == land || pixel_[3] == 0 || lines.contains(pixel_), "{pixel_:?}");
            if lines.contains(pixel_) {
                let at = (middle_of(k) / SIZE as f32 - Vec2::splat(0.5)) * 2.0 * half(arena);
                assert!(layout.islands.iter().any(|island| island.distance(at) < layout.island_radius + ISLAND_SLACK + 6.0), "a line at {at}");
            }
        }
        // A gap inside an island is not lined, only its outside.
        let mut data = [255u8, 255, 255, 0].repeat((SIZE * SIZE) as usize);
        let island = pixel(arena, layout.islands[0]);
        for y in 0..SIZE {
            for x in 0..SIZE {
                let from = Vec2::new(x as f32 + 0.5, y as f32 + 0.5).distance(island);
                if from < 8.0 && from > 2.0 {
                    data[((y * SIZE + x) * 4 + 3) as usize] = 255;
                }
            }
        }
        outline_islands(arena, &mut data, OUTLINE, |team| lines[team]);
        let k = ((island.y as u32 * SIZE + island.x as u32) * 4) as usize;
        assert_eq!(data[k + 3], 0, "the gap in the middle is still clear");
        let lined = data.chunks_exact(4).filter(|pixel| *pixel == lines[0].as_slice()).count();
        assert!(lined > 80, "{lined}");
    }

    #[test]
    fn a_generator_s_mark_sits_inside_the_island_its_pad_is_on() {
        ArenaMap::ALL.into_iter().for_each(a_generator_s_mark_sits_inside_the_island_its_pad_is_on_on);
    }

    fn a_generator_s_mark_sits_inside_the_island_its_pad_is_on_on(arena: ArenaMap) {
        use roundtown_net::Item;
        let layout = arena.layout();
        // Nine marks: the four sapphire generators and the five amethyst
        // ones, each on the map, the sapphire ones out on the diagonals
        // and the amethyst ones round the middle and, since Hajun's map
        // of 2026-12-11, in it, on the island in the void (eight until
        // then).
        let marked: Vec<(Item, Vec2)> = (0..GENERATORS).map(|index| generator(layout, index)).filter(|(item, _)| steady(*item)).collect();
        assert_eq!(marked.len(), 9);
        for (item, pad) in &marked {
            assert!(matches!(item, Item::Sapphire | Item::Amethyst));
            let place = share(arena, *pad);
            assert!(place.min_element() > MARK && place.max_element() < 100.0 - MARK, "{item:?} at {place}");
        }
        let mark = mark(arena);
        assert!(layout.sapphire_pads.iter().chain(&layout.amethyst_pads).all(|pad| marked.iter().any(|(_, at)| at == pad)));
        // A mark is smaller than the smaller islands are on the map, with
        // some of the island showing all round it, and no bigger than a
        // player's dot.
        let island = 2.0 * layout.sapphire_radius / (2.0 * half(arena)) * 100.0;
        assert!(mark < island * 0.75 && mark > island * 0.5, "a mark {mark} on an island {island} across");
        assert!(mark <= DOT && mark <= MARK);
        // The amethyst generators' marks stand clear of each other.
        for (k, a) in layout.amethyst_pads.iter().enumerate() {
            for b in &layout.amethyst_pads[k + 1..] {
                assert!(share(arena, *a).distance(share(arena, *b)) > 2.0 * mark);
            }
        }
    }

    #[test]
    fn the_island_in_the_void_shows_round_its_mark_as_a_smaller_island_does() {
        // The town's map's: Mars's middle island is bigger than its mark.
        let (map, layout) = (ArenaMap::Town, &Layout::TOWN);
        // The map as it is, drawn as the game draws it.
        let parts = crate::island::glb::read("pvptownmap.glb");
        let corners: Vec<[Vec3; 3]> = parts.iter().filter(|part| !part.skinned).flat_map(|part| part.triangles.iter().copied()).collect();
        let land = [255u8, 255, 255, 255];
        let data = land_picture(map, &corners, land, |_| [255, 0, 0, 255]);
        let at = |point: Vec2| {
            let place = pixel(map, point);
            let k = ((place.y as u32 * SIZE + place.x as u32) * 4) as usize;
            [data[k], data[k + 1], data[k + 2], data[k + 3]]
        };
        // Just past the edge of its mark, all the way round it, land, as
        // round each sapphire generator's (Hajun, 2026-12-11: "it seems
        // like its floating in the air but there is an isalnd"). (The four
        // amethyst pads on the path are by its inner edge, their marks to
        // it, and the void past it.)
        let past = (MARK * 0.5 + 0.4) / 100.0 * 2.0 * half(map);
        let core = layout.amethyst_pads[MIDDLE_PAD];
        for pad in layout.sapphire_pads.iter().chain([&core]) {
            for k in 0..32 {
                let point = *pad + Vec2::from_angle(k as f32 * std::f32::consts::TAU / 32.0) * past;
                assert_eq!(at(point), land, "the mark at {pad}: no land {past} m out toward {k}/32");
            }
        }
        // And it stands in the void: nothing between it and the path, all
        // the way round, but the four stone steps round it on the
        // diagonals (Hajun's last export of 2026-12-13), the void between
        // them and it drawn too.
        for k in 0..16 {
            let way = Vec2::from_angle(k as f32 * std::f32::consts::TAU / 16.0);
            assert_eq!(at(core + way * (CORE_DRAWN - 1.0)), land, "the island toward {k}/16");
            assert_eq!(at(core + way * (CORE_DRAWN + 0.5 * CORE_VOID))[3], 0, "the void round the island toward {k}/16");
            let steps: &[f32] = if k % 4 == 2 { &[] } else { &[12.5, 13.5] };
            for out in steps.iter().chain(&[16.0, 20.0, 25.0]) {
                assert_eq!(at(core + way * *out)[3], 0, "{out} m out toward {k}/16");
            }
            if k % 4 == 2 {
                for out in [12.5, 13.5] {
                    assert_eq!(at(core + way * out), land, "the step {out} m out toward {k}/16");
                }
            }
        }
        // On a map with no island there, none is drawn.
        let mut bare = [255u8, 255, 255, 0].repeat((SIZE * SIZE) as usize);
        grow_the_core(&mut bare, land);
        assert!(bare.chunks_exact(4).all(|colour| colour[3] == 0));
        // The path round the void is four arcs, one toward each team's
        // island, with the void between them on the diagonals as far out
        // as the road (Hajun's export of 2026-12-13: "putting a gap between
        // the inner amethyst semicircles"): clear there, from its rim to
        // the road, and land on either side of it; and the road all the
        // way round, the islands 125 m out.
        for eighth in [1, 3, 5, 7] {
            let angle = eighth as f32 * std::f32::consts::FRAC_PI_4;
            for out in [29.0, 33.0, 37.0, 41.0] {
                let diagonal = Vec2::from_angle(angle) * out;
                assert_eq!(at(diagonal)[3], 0, "land in the gap {out} m out on the diagonal {eighth}/8");
                for aside in [-1.0, 1.0] {
                    let beside = Vec2::from_angle(angle + aside * 0.25) * out;
                    assert_eq!(at(beside), land, "no path {out} m out beside the gap on the diagonal {eighth}/8");
                }
            }
            assert_eq!(at(Vec2::from_angle(angle) * 50.0), land, "no road on the diagonal {eighth}/8");
        }
        for island in layout.islands {
            assert_eq!(at(island), land);
        }
    }
}
