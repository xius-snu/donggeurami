//! The islands, and what the players stand on and bump into there.
//!
//! Each is a Blender model with the sea drawn round it: the town, Hajun's
//! `assets/roundtownmapv2.glb` (since 2026-12-16, [`TOWN_V2`];
//! `roundtownmap.glb` from 2026-10-30, `circlemap1.glb` before; their
//! `pvptownmap.glb` for 2026-11-07), round a pond with three water slides
//! in it (a fountain until then), where everyone is; your home, `assets/testhomemap.glb`, where only
//! you go, for now with a room and a tall wall in it to try the camera
//! against; House Builder's lobby, `assets/lobbymap.glb`, where a game's
//! players wait for it to fill; and Bridge Wars' map, `pvptownmap.glb`
//! (`arena`), the town's middle in the sky with four islands at the ends of
//! its bridges, which stands over the void rather than the sea
//! ([`bottomless`]). Since 2026-11-18 there are the maps of the four games
//! Hajun asked for that day too: Knock Off's island of ice in the sea,
//! `iceisland.glb`; Bridge Race's two islands and its golden one,
//! `bridgeracemap.glb`, and Last Stand's stone and sand round its anchor,
//! `laststandmap.glb`, both over the void and both stood a quarter of a
//! metre up as they load ([`lift`]); and Blend In's, which is the town's own
//! ([`scenery`]). Those seven are loaded once, when the app opens. A game
//! of House Builder also has a plot for each of its builders, a copy of the
//! plain home, `assets/homemap.glb`, each, which come and go with the game
//! ([`spawn_island`]).
//!
//! Every island stands at the origin, in the same place. What keeps them
//! apart is [`Venue`]: everything that moves or collides carries one saying
//! which island it is on, bodies only meet what shares theirs, and only the
//! island you are on is drawn ([`show_where_i_am`]). Standing in one place
//! means the sky is the same over all of them, and arriving on another island
//! is a change of venue, not a journey.
//!
//! A model is the whole of its land. Once its scene has spawned, every
//! triangle in it is read back out into an [`Island`], so reshaping the land in
//! Blender and re-exporting it is all it takes to move a shore, raise the
//! bridge or put up a fence: nothing in the code knows where the land is.
//! Wherever the model has nothing underfoot is sea, at [`WATER_Y`]. Water
//! modelled into it, like the town's fountain, has the material
//! [`WATER_MATERIAL`] ([`is_material`]): it is drawn like the sea and stood
//! in, not on. Someone
//! modelled standing on it, like the House Builder at their door, is a body,
//! not land: see [`read_island`].
//!
//! Every question a body asks is asked along a vertical line: which surfaces
//! of the model does it cross, at what height, and does each one face up or
//! down. The highest one within a step of your feet that faces up, and gently
//! enough to stand on, is the floor; anything filling the band your body takes
//! up is a wall. Which way a face points comes from its winding, so the model's
//! normals have to point out of the land (Blender: Mesh > Normals > Recalculate
//! Outside). A top turned inside out reads as an underside, and the player
//! drops straight through it.
//!
//! Your eyes, which the camera is in zoomed all the way in, ask along a line
//! straight up: how far a ball can travel up it before it touches the model
//! ([`Island::sweep`]), so that under a ceiling lower than them they stop
//! short of it. For that every face counts, walls and all, from either side.
//! Otherwise the camera asks nothing of the island: it stands where you
//! turned and zoomed it, and whatever is in the way of you hides you, but
//! in a house in House Builder, where it is drawn see-through
//! (`see_through`).
//!
//! [`WATER_Y`]: crate::WATER_Y

use bevy::gltf::GltfMaterialName;
use bevy::light::NotShadowCaster;
use bevy::mesh::skinning::SkinnedMesh;
use bevy::mesh::{PrimitiveTopology, VertexAttributeValues};
use bevy::prelude::*;
use bevy::world_serialization::WorldInstanceReady;

use crate::{Dead, LAND_TOP, Player, sky};

/// Triangles are filed under the squares of a grid this many metres across,
/// so that a query only tests the ones overhead.
const BUCKET: f32 = 2.0;
/// How finely a body is tested against the island, in metres. Anything
/// thinner can slip between two samples; the fences, at 0.5 m, cannot.
pub(crate) const LATTICE: f32 = 0.25;
/// Slack in the point-in-triangle test, in metres out from each edge, so that
/// a line down the seam between two triangles meets both rather than neither.
/// The same distance for every triangle, so that two sharing an edge agree on
/// which side of it a line is. Until 2026-10-30 it was a share of the
/// triangle (1e-5), and the road under the town, made a slab by a Solidify,
/// its top and bottom cut into triangles each its own way: a line half a
/// millimetre outside its edge met a broad triangle of its bottom and missed
/// a sliver of its top, and was taken for being inside the road.
const EDGE: f32 = 1e-4;
/// Two crossings this close together and facing the same way are one surface,
/// met twice on the seam between two of its triangles.
const SEAM: f32 = 1e-3;
/// How far into an edge or a corner a ball has to go for it to count as
/// meeting it, in metres. One that only grazes it, passing at the length of
/// its radius, goes by.
const GRAZE: f32 = 1e-3;
/// The cosine of the steepest slope that is still ground underfoot: 50°. The
/// flank of a leaning trunk faces up too, but it is something to walk into,
/// not onto. The bridge, the steepest ground there is, climbs at 15°.
const STEEPEST_FLOOR: f32 = 0.643;
/// Over the void, how high up a column of a map is looked at for its land
/// ([`Island::over_the_void`]), in metres: a metre, the height the
/// computer's grid is read from (`nav_bake`), over the land's top and its
/// pads, and far under a waiting room.
pub(crate) const LAND_UNDER: f32 = 1.0;
/// What a map's water is called in Blender. A part with this material is
/// drawn with the sea's material, whatever it looked like in Blender, and is
/// left out of what players stand on and bump into.
pub(crate) const WATER_MATERIAL: &str = "water";
/// What a map's lava is called in Blender (since 2026-12-14, Hajun's third
/// map of Bridge Wars, `pvptownmap3.glb`, whose crater has it). A part with
/// this material is drawn as lava (since 2026-12-15, `lava`; as he made
/// it, a dark red, until then) and is left out of what players stand on
/// and bump into, as water is: whoever goes into it is dead
/// (`roundtown_net::bridge_wars::lava_under`), and a floor of it 5.5 m
/// down a pit with sheer walls would be somewhere to stand, and to be
/// thrown things onto, with no way out. Mine, he having said nothing of
/// what it does.
pub(crate) const LAVA_MATERIAL: &str = "lava";

/// Whether a material called `name` is the one called `wanted`, or a copy of
/// it, as Blender names one brought in from another file that has its own:
/// `water.001` is water. In Hajun's new town (2026-10-30) the pond is `water`
/// and the fountain's bowls, brought over from the old town, `water.001`.
pub(crate) fn is_material(name: &str, wanted: &str) -> bool {
    name.strip_prefix(wanted).is_some_and(|rest| {
        rest.is_empty()
            || rest
                .strip_prefix('.')
                .is_some_and(|copy| !copy.is_empty() && copy.bytes().all(|digit| digit.is_ascii_digit()))
    })
}

/// Which island something is on: the town, your home, House Builder's lobby,
/// or one builder's plot in a game of it, by their seat. It is the same type
/// the server sends, so that where it says someone is, is where they are drawn.
pub(crate) use roundtown_net::Venue;
use roundtown_net::ArenaMap;
use roundtown_net::nav::FLOOR_BASE;

/// The islands there from the moment the app opens. A game's plots come and
/// go with it. Not Blend In's, which is the town's own model, loaded once
/// for the town, and is drawn with the town's own scenery ([`scenery`]).
/// Both of Bridge Wars' maps (since later on 2026-12-11, [`ArenaMap`]), each
/// game on one, kept apart as every island is, by its venue; all three
/// since later on 2026-12-14, all four since 2026-12-17, and all five
/// since 2026-12-18.
pub(crate) const LOADED: [Venue; 11] = [
    Venue::Town,
    Venue::Home,
    Venue::Lobby,
    Venue::Arena(ArenaMap::Town),
    Venue::Arena(ArenaMap::Mars),
    Venue::Arena(ArenaMap::Volcano),
    Venue::Arena(ArenaMap::Atoll),
    Venue::Arena(ArenaMap::City),
    Venue::KnockOff,
    Venue::BridgeRace,
    Venue::LastStand,
];

/// Whether the town is Hajun's second, `roundtownmapv2.glb` (since
/// 2026-12-16; Hajun: "use the new roundtownmapv2 as the default lobby
/// map"): the first as it was, its 48 plots where they were to the
/// millimetre, but for its pond, where three water slides stand in the
/// fountain's place, each from a platform of its own, 10, 20 and 30 m up,
/// with small pads to jump up from one to the next (`slide`). Off, the town
/// is `roundtownmap.glb` as it was until then, its fountain running
/// (`fountain`), and nothing of `slide`'s finds anything to ride.
pub(crate) const TOWN_V2: bool = true;

/// The town's model, under `assets/`, as [`TOWN_V2`] says.
pub(crate) const TOWN_MODEL: &str = if TOWN_V2 { "roundtownmapv2.glb" } else { "roundtownmap.glb" };

/// The model of `venue`, under `assets/`: the town ([`TOWN_MODEL`]), `testhomemap.glb` for your
/// home — the plain home with a room and a tall wall in it, to try the camera
/// against — for every plot a copy of the plain home, without the room
/// yours has, Bridge Wars' maps (`arena`; Hajun's second,
/// `pvptownmap2.glb`, Mars, since later on 2026-12-11; his third,
/// `pvptownmap3.glb`, the volcano, since later on 2026-12-14; his fourth,
/// `pvptownmap4.glb`, the atoll, since 2026-12-17; his fifth,
/// `pvptownmap5.glb`, the city, since 2026-12-18), and each of the four
/// games' of 2026-11-18. Blend In's is the town's: [`Islands`] keeps the
/// shape of each model, so that Blend In's is the town's, with nothing more
/// to it.
pub(crate) fn model(venue: Venue) -> &'static str {
    match venue {
        Venue::Town | Venue::BlendIn => TOWN_MODEL,
        Venue::Home => "testhomemap.glb",
        Venue::Plot(_) => "homemap.glb",
        Venue::Lobby => "lobbymap.glb",
        Venue::Arena(ArenaMap::Town) => "pvptownmap.glb",
        Venue::Arena(ArenaMap::Mars) => "pvptownmap2.glb",
        Venue::Arena(ArenaMap::Volcano) => "pvptownmap3.glb",
        Venue::Arena(ArenaMap::Atoll) => "pvptownmap4.glb",
        Venue::Arena(ArenaMap::City) => "pvptownmap5.glb",
        Venue::KnockOff => "iceisland.glb",
        Venue::BridgeRace => "bridgeracemap.glb",
        Venue::LastStand => "laststandmap.glb",
    }
}

/// How high the tops of Bridge Wars' islands are, in metres: Hajun's
/// `pvptownmap.glb` stands its islands, its town and its paths 0.25 m up
/// (`arena`, `bridge`).
pub(crate) const LAND_TOP_OF_THE_ISLANDS: f32 = 0.25;

/// Whether there is nothing under `venue` but the void: no sea for a body
/// off its land to wade in, so that it falls for good, and is put back
/// where it arrived once it is `VOID_Y` down (`lobby::respawn_the_fallen`).
/// Bridge Wars' map (Hajun, 2026-11-07: "remove the ocean and it will be a
/// void that if you step over, u fall and then u 'die' and respawn back at
/// your spawn"): Hajun's `pvptownmap.glb`, a town with four islands at the
/// ends of its bridges, in the sky. And since 2026-11-18 Bridge Race's map,
/// three islands in the sky. Every other island has the sea round it: Last
/// Stand's since the evening of 2026-11-18 (Hajun: "in last stand map, it
/// shouldnt be void, but ocean with a tight invisible circular boundary
/// border so u can still go in the ocean but not too far"; over the void
/// for its first day), its ring the game's (`last_stand`).
pub(crate) fn bottomless(venue: Venue) -> bool {
    matches!(venue, Venue::Arena(_) | Venue::BridgeRace)
}

/// How far up `venue`'s model is stood as it loads, in metres (Bridge Race's and Last
/// Stand's `LIFT`; 0 elsewhere): Hajun made their land at 0 where Bridge Wars' map has it
/// at [`LAND_TOP_OF_THE_ISLANDS`], and every rule written for Bridge Wars' heights goes by
/// that (a plank's top, a pad's, how far a body falls before it is dead), so they are stood
/// as high, model and shape alike ([`spawn_island`]). A sea is the sky's to raise and
/// lower (`sky::sea`), and stays where it is: Last Stand's sand stands 0.55 m out of it.
/// So too Hajun's second map of Bridge Wars, Mars (since later on 2026-12-11), whose
/// land is at 0 ([`ArenaMap::lift`]).
pub(crate) fn lift(venue: Venue) -> f32 {
    match venue {
        Venue::BridgeRace => roundtown_net::bridge_race::LIFT,
        Venue::LastStand => roundtown_net::last_stand::LIFT,
        Venue::Arena(map) => map.lift(),
        Venue::Town | Venue::Home | Venue::Lobby | Venue::Plot(_) | Venue::BlendIn | Venue::KnockOff => 0.0,
    }
}

/// Whether `venue` is played as Bridge Wars is: overhead camera, running, the punch's
/// range drawn, the fight's buttons (Arena, BridgeRace, LastStand). The games of
/// 2026-11-18 on them were asked for so (Hajun: "similar controls and cam with bridge
/// wars", "similar cam and controls with bridgewars").
pub(crate) fn fights(venue: Venue) -> bool {
    matches!(venue, Venue::Arena(_) | Venue::BridgeRace | Venue::LastStand)
}

/// Whether bridges are built by walking on `venue` (Arena, BridgeRace): Bridge Wars, and
/// Bridge Race, which builds them as Bridge Wars does (Hajun: "Like King of the Ladder but
/// with bridge building").
pub(crate) fn bridged(venue: Venue) -> bool {
    matches!(venue, Venue::Arena(_) | Venue::BridgeRace)
}

/// Whose scenery is drawn on `venue`: the town's on BlendIn; its own elsewhere. A game of
/// Blend In is played in the town as it stands (Hajun: "Map = roundtownmap"), its houses,
/// lamps and fountain, but none of the town's people, who are on [`Venue::Town`].
pub(crate) fn scenery(venue: Venue) -> Venue {
    match venue {
        Venue::BlendIn => Venue::Town,
        _ => venue,
    }
}

/// What of an island is its scenery, drawn on any venue whose scenery it
/// is ([`scenery`]) as well as on its own ([`show_where_i_am`], since
/// 2026-11-18): every island's land and its sea ([`spawn_island`]), and
/// the town's fountain's running water (`fountain`) and each of its houses
/// (`build::town`). Never a body, a bus, the House Builder, nor anything of
/// the town save's (`map`), which is each device's own, so that on Blend
/// In's venue the town stands as it is with nobody of its own in it.
#[derive(Component)]
pub(crate) struct Scenery;

/// Where the player in `seat` stands on arriving on `venue`: on Bridge
/// Wars' map, on the island their seat says, facing the middle down its
/// bridge; elsewhere on a ring round the middle, facing in, in the town on
/// the path round its pond. The first eight seats are each an eighth of
/// the turn on from the one before, and a town channel online, which holds
/// sixteen, sits the rest between them (`roundtown_net::arrival`, which the
/// server works arrivals out with too).
pub(crate) fn arrival(venue: Venue, seat: usize) -> Transform {
    let (spot, turn) = roundtown_net::arrival(venue, seat);
    Transform::from_translation(spot.with_y(LAND_TOP - floor_sunk(venue))).with_rotation(turn)
}

/// How far under the land's top of every other map the floor of
/// `venue`'s islands is ([`roundtown_net::Layout::sunk`]): nothing, on
/// every map since Hajun's export of Bridge Wars' city of 2026-12-19,
/// whose roofs were sunk half a metre inside their rims from 2026-12-18
/// until then. Whoever arrives is put as far under it as on every other
/// map.
pub(crate) fn floor_sunk(venue: Venue) -> f32 {
    match venue {
        Venue::Arena(map) => map.layout().sunk,
        _ => 0.0,
    }
}

/// Where you stand on arriving on `venue` in `seat`, you or anyone who is a
/// person: in the town, in front of your own plot, two metres out from the
/// middle of its front edge, facing it (`roundtown_net::land::arrival`,
/// since 2026-12-06; Hajun: "i want it to spawn outside ur plot, small
/// margin from the front edge of ur plot in the center, with ur camera
/// facing toward ur land"; in its middle, facing the fountain, from
/// 2026-11-20 until then), as the server has it too; anywhere else, where
/// [`arrival`] has the seat. The town's AIs, which have no plot, arrive
/// round the pond as ever ([`arrival`]).
pub(crate) fn arrival_of_a_person(venue: Venue, seat: usize) -> Transform {
    let (spot, turn) = roundtown_net::arrival_of_a_person(venue, seat);
    Transform::from_translation(spot.with_y(LAND_TOP - floor_sunk(venue))).with_rotation(turn)
}

/// The shape of each island, once its model has loaded, kept by model: every
/// copy of one — every plot — has the same shape, read once, until something is
/// built on it (`build_on`). Until then nobody on it moves: there is nothing
/// yet to stand on.
#[derive(Resource, Default)]
pub(crate) struct Islands {
    shapes: Vec<(&'static str, Island)>,
    /// Every triangle each model was read from, to build on.
    grounds: Vec<(&'static str, Vec<[Vec3; 3]>)>,
    /// And those of its sheets, which are no part of the above: shells
    /// that nothing is buried inside ([`Island::with_sheets`]), the town's
    /// water slides' troughs. Whatever makes a model's shape again makes
    /// it with them.
    sheets: Vec<(&'static str, Vec<[Vec3; 3]>)>,
    /// Islands with something built on them: their model and all of that.
    built: Vec<(Venue, Island)>,
    /// Something laid over an island whose model has not loaded yet
    /// ([`Islands::lay_over`]), to lay over it when it has: its parts.
    pending_overlay: Vec<(Venue, Vec<Vec<[Vec3; 3]>>)>,
    /// What is laid over each island, layer by layer, each by its name
    /// ([`Islands::lay_layer`]): the town has two, the signs on its plots
    /// and what people have stood on them, which come and go apart.
    layers: Vec<(Venue, &'static str, Vec<Vec<[Vec3; 3]>>)>,
}

impl Islands {
    pub(crate) fn get(&self, venue: Venue) -> Option<&Island> {
        if let Some((_, island)) = self.built.iter().find(|(on, _)| *on == venue) {
            return Some(island);
        }
        self.of_model(model(venue))
    }

    /// `venue` as its model has it, leaving out whatever is built on it.
    pub(crate) fn ground(&self, venue: Venue) -> Option<&Island> {
        self.of_model(model(venue))
    }

    /// Every triangle of `venue` as its model has it, once it has been read.
    pub(crate) fn corners(&self, venue: Venue) -> Option<&[[Vec3; 3]]> {
        self.grounds
            .iter()
            .find(|(read, _)| *read == model(venue))
            .map(|(_, corners)| corners.as_slice())
    }

    fn of_model(&self, model: &str) -> Option<&Island> {
        self.shapes
            .iter()
            .find(|(read, _)| *read == model)
            .map(|(_, island)| island)
    }

    fn set(&mut self, venue: Venue, corners: Vec<[Vec3; 3]>, sheets: Vec<[Vec3; 3]>) {
        let model = model(venue);
        self.shapes.retain(|(read, _)| *read != model);
        let mut island = Island::of_venue(venue, &[&corners], &[&sheets]);
        self.sheets.retain(|(read, _)| *read != model);
        if !sheets.is_empty() {
            self.sheets.push((model, sheets));
        }
        if let Some(at) = self.pending_overlay.iter().position(|(venue, _)| self::model(*venue) == model) {
            let parts = self.pending_overlay.swap_remove(at).1;
            let slices: Vec<&[[Vec3; 3]]> = parts.iter().map(Vec::as_slice).collect();
            island.lay_over(Some(Island::of_parts(&slices)));
        }
        self.shapes.push((model, island));
        self.grounds.retain(|(read, _)| *read != model);
        self.grounds.push((model, corners));
    }

    /// `venue` as its model has it, with the triangles of everything built on
    /// it, `on_top`, standing there too, one list to each piece; or as its
    /// model has it again, with nothing. Until the model has loaded there is
    /// nothing to build on.
    pub(crate) fn build_on(&mut self, venue: Venue, on_top: &[Vec<[Vec3; 3]>]) {
        self.built.retain(|(on, _)| *on != venue);
        if on_top.is_empty() {
            return;
        }
        let Some((_, ground)) = self.grounds.iter().find(|(read, _)| *read == model(venue))
        else {
            return;
        };
        let parts: Vec<&[[Vec3; 3]]> = std::iter::once(ground.as_slice())
            .chain(on_top.iter().map(Vec::as_slice))
            .collect();
        let sheets: Vec<&[[Vec3; 3]]> =
            self.sheets.iter().filter(|(read, _)| *read == model(venue)).map(|(_, sheets)| sheets.as_slice()).collect();
        self.built.push((venue, Island::of_venue(venue, &parts, &sheets)));
    }

    /// Every island something is built on.
    pub(crate) fn built_on(&self) -> Vec<Venue> {
        self.built.iter().map(|(on, _)| *on).collect()
    }

    /// `venue` as its model has it now: the town, once its houses' walls have
    /// been made again round holes for their doors and windows (`build::town`),
    /// its own triangles, `corners`, counted whole, and each of `solids`, a
    /// wall or a window's pane, counted on its own ([`Island::blocked`]), so
    /// that each, closed, is solid whatever of the town meets it.
    pub(crate) fn reshape(&mut self, venue: Venue, corners: Vec<[Vec3; 3]>, solids: &[Vec<[Vec3; 3]>]) {
        let model = model(venue);
        let parts: Vec<&[[Vec3; 3]]> = std::iter::once(corners.as_slice())
            .chain(solids.iter().map(Vec::as_slice))
            .collect();
        let sheets: Vec<&[[Vec3; 3]]> =
            self.sheets.iter().filter(|(read, _)| *read == model).map(|(_, sheets)| sheets.as_slice()).collect();
        let mut island = Island::of_venue(venue, &parts, &sheets);
        // Whatever was laid over it stays laid over it.
        if let Some(at) = self.shapes.iter().position(|(read, _)| *read == model) {
            island.overlay = self.shapes.swap_remove(at).1.overlay;
        }
        let mut all = corners;
        all.extend(solids.iter().flatten().copied());
        self.shapes.push((model, island));
        self.grounds.retain(|(read, _)| *read != model);
        self.grounds.push((model, all));
    }

    /// Lays the shape of `parts`, each told apart from the rest as a part
    /// of its own ([`Island::of_parts`]), over `venue`, as its model and
    /// anything built on it have it, in place of whatever was laid over it
    /// before: the planks of the bridges built in a game of Bridge Wars
    /// (`bridge`), or nothing once the game is over. Until the model has
    /// loaded there is nothing to lay it over, and it is kept for when there
    /// is.
    pub(crate) fn lay_over(&mut self, venue: Venue, parts: Option<Vec<Vec<[Vec3; 3]>>>) {
        self.lay_layer(venue, "", parts);
    }

    /// The same, for one of several things laid over `venue` that come and
    /// go apart, each a layer by its own name: `parts` in place of whatever
    /// that layer was, the others left as they are, and all of them laid
    /// over the island together. [`Islands::lay_over`] is the layer with no
    /// name.
    pub(crate) fn lay_layer(&mut self, venue: Venue, layer: &'static str, parts: Option<Vec<Vec<[Vec3; 3]>>>) {
        self.layers.retain(|(on, name, _)| !(*on == venue && *name == layer));
        if let Some(parts) = parts.filter(|parts| !parts.is_empty()) {
            self.layers.push((venue, layer, parts));
        }
        let all: Vec<Vec<[Vec3; 3]>> = self
            .layers
            .iter()
            .filter(|(on, ..)| *on == venue)
            .flat_map(|(_, _, parts)| parts.iter().cloned())
            .collect();
        let parts = (!all.is_empty()).then_some(all);
        let model = model(venue);
        let overlay = |parts: &Option<Vec<Vec<[Vec3; 3]>>>| {
            parts.as_ref().map(|parts| {
                let slices: Vec<&[[Vec3; 3]]> = parts.iter().map(Vec::as_slice).collect();
                Island::of_parts(&slices)
            })
        };
        let mut laid = false;
        for (read, island) in &mut self.shapes {
            if *read == model {
                island.lay_over(overlay(&parts));
                laid = true;
            }
        }
        for (on, island) in &mut self.built {
            if *on == venue {
                island.lay_over(overlay(&parts));
            }
        }
        if !laid {
            self.pending_overlay.retain(|(on, _)| *on != venue);
            if let Some(parts) = parts {
                self.pending_overlay.push((venue, parts));
            }
        }
    }
}

/// An island's own model, as against everything else on it.
#[derive(Component)]
pub(crate) struct Land;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Islands>()
        .add_systems(Startup, spawn_islands)
        .add_systems(Update, show_where_i_am);
}

pub(crate) fn spawn_islands(mut commands: Commands, assets: Res<AssetServer>, water: Res<sky::Water>) {
    for venue in LOADED {
        spawn_island(&mut commands, &assets, &water, venue);
    }
}

/// An island on `venue`: its model, and the sea round it, unless it stands
/// over the void ([`bottomless`]), both hidden until `show_where_i_am` has
/// seen who is there. Returns them, for whoever is to take them away again.
///
/// The model stands as far up as its venue has it ([`lift`]): its meshes
/// are its children, so that where the scene puts them, which is what
/// [`read_island`] reads its shape from, is lifted with it. The model and
/// its sea are the island's [`Scenery`].
pub(crate) fn spawn_island(
    commands: &mut Commands,
    assets: &AssetServer,
    water: &sky::Water,
    venue: Venue,
) -> Vec<Entity> {
    let land = commands
        .spawn((
            venue,
            Land,
            Scenery,
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(model(venue)))),
            Transform::from_xyz(0.0, lift(venue), 0.0),
            Visibility::Hidden,
        ))
        .observe(read_island)
        .id();
    if bottomless(venue) {
        return vec![land];
    }
    // Each island has its own sea, which goes with it. Its own entity rather
    // than a child of the model, so that reading the island back out of the
    // model does not take the sea for a floor.
    let sea = commands
        .spawn((venue, Scenery, sky::sea(water), Visibility::Hidden))
        .id();
    vec![land, sea]
}

/// Draws the island you are on, and everything and everyone on it, and hides
/// the others, and the dead (`arena`), and anyone in their own car, which
/// is drawn in their place (`drive::InCar`), or riding in someone else's
/// (`passenger::Aboard`). You yourself are always where
/// you are, and drawn unless the camera is inside you, or you are dead
/// (`follow_camera`). On a venue whose scenery is another's, Blend In's,
/// that one's [`Scenery`] is drawn too: the town's, its people not.
#[allow(clippy::type_complexity)]
pub(crate) fn show_where_i_am(
    me: Query<(&Venue, Option<&crate::Team>), With<Player>>,
    town: Option<Res<crate::clock::TownClock>>,
    mut things: Query<
        (
            &Venue,
            &mut Visibility,
            Has<Dead>,
            Option<&crate::arena::Wears>,
            Option<&crate::Team>,
            Has<Scenery>,
            (Has<crate::drive::InCar>, Has<crate::passenger::Aboard>),
            Option<&roundtown_net::UnitSeen>,
        ),
        Without<Player>,
    >,
) {
    let (here, mine) = me.single().map_or((None, None), |(venue, team)| (Some(*venue), team));
    let borrowed = here.map(scenery).filter(|seen| Some(*seen) != here);
    let now = town.map(|town| town.now());
    for (venue, mut visibility, dead, wears, team, setting, (driving, riding), unit) in &mut things {
        let in_car = driving || riding;
        // Nor anyone who has drunk Bridge Wars' invisibility potion, but
        // one of your own team, whom you see see-through (`gear`); nor
        // anyone in their own car, which is drawn where they are (`drive`).
        let unseen = wears.is_some_and(|wears| wears.unseen) && !(mine.is_some() && team == mine) || in_car;
        let on_it = Some(*venue) == here || (setting && Some(*venue) == borrowed);
        // Nor a Graveyard's zombie in the moments of its flicker as it is
        // about to go (since 2026-12-15, `black::graveyard::drawn`).
        let flickered = unit.zip(now).is_some_and(|(unit, now)| !crate::black::graveyard::drawn(unit, now));
        visibility.set_if_neq(if on_it && !dead && !unseen && !flickered {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

/// Reads an island's shape back out of its meshes, once the scene has put
/// them where they stand. Everyone on it waits where they are until this has
/// run, so there is never a frame with nothing to stand on. A copy of a model
/// already read, like every plot after the first, is only given its water.
///
/// Water in the model — the town's fountain — is not part of the shape: it is
/// drawn like the sea, and whoever steps into it goes through to the bottom.
///
/// Nor is anyone modelled standing there, like the House Builder at their
/// door in the town: a body is not land. A skinned mesh is drawn where its
/// skeleton puts it rather than where its own transform does, so read as land
/// it would stand somewhere else entirely — the House Builder read that way
/// was an invisible wall 23 m out from the fountain, on the way to them.
fn read_island(
    ready: On<WorldInstanceReady>,
    venues: Query<&Venue>,
    children: Query<&Children>,
    parts: Query<(&Mesh3d, Option<&GltfMaterialName>, Has<SkinnedMesh>)>,
    placement: TransformHelper,
    meshes: Res<Assets<Mesh>>,
    water: Res<sky::Water>,
    mut islands: ResMut<Islands>,
    mut commands: Commands,
) {
    let Ok(&venue) = venues.get(ready.entity) else {
        return;
    };
    let model = model(venue);
    let known = islands.of_model(model).is_some();
    let mut corners = Vec::new();
    let mut sheets = Vec::new();
    let mut ponds = Vec::new();
    for entity in children.iter_descendants(ready.entity) {
        let Ok((part, material, skinned)) = parts.get(entity) else {
            continue;
        };
        if material.is_some_and(|name| is_material(&name.0, WATER_MATERIAL)) {
            commands
                .entity(entity)
                .insert((MeshMaterial3d(water.material.clone()), NotShadowCaster, sky::DrawnFirst));
            // A pond, water of the map's own over the sea: no sea under it.
            let mut sheet = Vec::new();
            if let Some((mesh, place)) = meshes.get(&part.0).zip(placement.compute_global_transform(entity).ok())
                && add_mesh(&mut sheet, mesh, &place)
                && let Some(pond) = sky::pond(&sheet)
            {
                ponds.push(pond);
            }
            continue;
        }
        // (Lava is nothing to stand on, [`LAVA_MATERIAL`]; how it is
        // drawn is `lava`'s.)
        if known || skinned || material.is_some_and(|name| is_material(&name.0, LAVA_MATERIAL)) {
            continue;
        }
        let mut own = Vec::new();
        let read = meshes
            .get(&part.0)
            .zip(placement.compute_global_transform(entity).ok())
            .is_some_and(|(mesh, place)| add_mesh(&mut own, mesh, &place));
        if !read {
            warn!("{model}: could not read one of its meshes, so the player will pass through it");
        }
        // (Lying wholly out of reach under the sea, it is no part of the
        // shape: [`sunk`]. And a water slide's trough is a sheet of it, a
        // shell nothing is buried inside: [`Island::with_sheets`].)
        if sunk(venue, &own) {
            continue;
        }
        if material.is_some_and(|name| crate::slide::trough(&name.0)) {
            sheets.append(&mut own);
        } else {
            corners.append(&mut own);
        }
    }
    if !ponds.is_empty() {
        sky::no_sea_under(&mut commands, venue, ponds);
    }
    if known {
        return;
    }
    if corners.is_empty() {
        warn!("{model}: no triangles to stand on, so the whole island is sea");
    }
    let (low, high) = corners
        .iter()
        .flatten()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), corner| (low.min(corner.y), high.max(corner.y)));
    debug!("{model}: read, {} triangles from {low:.2} m to {high:.2} m up", corners.len());
    islands.set(venue, corners, sheets);
}

/// How far under the sea's height the whole of a mesh lies to be no part of
/// its map's shape ([`sunk`]), in metres.
const SUNK: f32 = 2.0;

/// Whether a mesh of `venue`'s map, whose triangles are `corners`, lies
/// wholly out of reach under the sea, more than [`SUNK`] under its height,
/// on a map that has a sea: no part of the map's shape then (Hajun,
/// 2026-12-18, of the town's pond: "in the middle of the pond, there is a
/// invisible, immovable collision thing."). Nobody gets down there and
/// nothing down there is seen, but a body is kept out of the inside of
/// things by counting the surfaces over and under it ([`Island::buried`]),
/// and a map is one part: three pieces of the water slides he keeps hidden
/// in Blender, exported eight metres under the pond's floor with faces of
/// theirs that have no other side, counted from under the pond as the
/// inside of something, an unseen wall a metre and a half wide up through
/// its middle.
pub(crate) fn sunk(venue: Venue, corners: &[[Vec3; 3]]) -> bool {
    !bottomless(venue) && !corners.is_empty() && corners.iter().flatten().all(|corner| corner.y < crate::WATER_Y - SUNK)
}

/// Adds the corners of every triangle of `mesh`, placed in the world. `false`
/// if the mesh holds nothing that can be read as triangles.
pub(crate) fn add_mesh(
    corners: &mut Vec<[Vec3; 3]>,
    mesh: &Mesh,
    place: &GlobalTransform,
) -> bool {
    if mesh.primitive_topology() != PrimitiveTopology::TriangleList {
        return false;
    }
    let Ok(VertexAttributeValues::Float32x3(positions)) =
        mesh.try_attribute(Mesh::ATTRIBUTE_POSITION)
    else {
        return false;
    };
    let points: Vec<Vec3> = positions
        .iter()
        .map(|&corner| place.transform_point(Vec3::from(corner)))
        .collect();
    let order: Vec<usize> = match mesh.try_indices_option() {
        Ok(Some(indices)) => indices.iter().collect(),
        Ok(None) => (0..points.len()).collect(),
        Err(_) => return false,
    };
    corners.extend(order.chunks_exact(3).filter_map(|tri| {
        Some([
            *points.get(tri[0])?,
            *points.get(tri[1])?,
            *points.get(tri[2])?,
        ])
    }));
    true
}

/// The shape of one island, read out of its model.
pub(crate) struct Island {
    tris: Vec<Tri>,
    /// The lowest and highest point of each part it was made of, walls and
    /// all: the model, and each piece built on it.
    heights: Vec<(f32, f32)>,
    /// For each square of the grid, the triangles whose shadow touches it.
    buckets: Vec<Vec<u32>>,
    /// The corner of the grid with the lowest x and z.
    corner: Vec2,
    columns: usize,
    rows: usize,
    /// Every triangle again, walls included, for your eyes to rise against.
    faces: Faces,
    /// Something laid over the island that comes and goes too often to be
    /// read into it again each time: the planks of the bridges built in a
    /// game of Bridge Wars (`bridge`, since 2026-11-08), a shape of their
    /// own, which every question asked of the island is asked of as well.
    /// Reading 50,000 triangles into a shape takes milliseconds; a few
    /// planks take none.
    overlay: Option<Box<Island>>,
    /// On a map over the void ([`Island::over_the_void`]), what
    /// [`Island::hollow`] looks at in each square of the grid. Nothing on
    /// any other map, where every column is what its surfaces make it.
    lows: Lows,
}

/// What [`Island::hollow`] looks at, on a map over the void
/// ([`Island::over_the_void`]): of each square of the grid that has a floor
/// lower than [`FLOOR_BASE`], the triangles that may cross a column of it
/// between that and [`LAND_UNDER`], and those floors. A few of its own on
/// the city's roofs, where a square holds over a hundred, its buildings'
/// storeys going on down into the void and every square of a roof having
/// such floors under it: so a body on them is looked at no slower than it
/// was.
#[derive(Default)]
struct Lows {
    /// For each square, where its triangles are in `of`: those that may
    /// cross a column between [`FLOOR_BASE`] and [`LAND_UNDER`] from the
    /// first to the second, and its floors lower than [`FLOOR_BASE`] from
    /// the second to the third; none for a square with no such floor.
    squares: Vec<[u32; 3]>,
    of: Vec<u32>,
}

impl Island {
    pub(crate) fn new(corners: &[[Vec3; 3]]) -> Self {
        Self::of_parts(&[corners])
    }

    /// Lays `overlay` over the island, in place of whatever was laid over
    /// it, or nothing.
    pub(crate) fn lay_over(&mut self, overlay: Option<Island>) {
        self.overlay = overlay.map(Box::new);
    }

    /// The highest ground of the island itself at `at` no higher than
    /// `reach`, leaving out whatever is laid over it: where the land ends
    /// and the void begins, planks or no planks.
    pub(crate) fn floor_base(&self, at: Vec2, reach: f32) -> Option<f32> {
        self.crossings(at)
            .filter(|&(y, tri)| tri.floor && y <= reach)
            .map(|(y, _)| y)
            .reduce(f32::max)
    }

    /// The island of `parts`, each one told apart from the rest in asking
    /// whether a body is buried inside something ([`Island::blocked`]).
    pub(crate) fn of_parts(parts: &[&[[Vec3; 3]]]) -> Self {
        Self::with_sheets(parts, &[])
    }

    /// The island of `parts`, and of `sheets`: **a sheet is a floor and a
    /// wall where its surfaces are, as anything is, and nothing is ever
    /// buried inside one** ([`Island::buried`]). A water slide's trough is
    /// one ([`Islands::set`]): a shell a hand thick, which nobody is inside,
    /// and Hajun's have faces lying over each other where their lengths
    /// meet. Counted as a solid's, one face too many facing up made
    /// everything under it the inside of something, down to the ground:
    /// his bug of 2026-12-18, "in the middle of the pond, there is a
    /// invisible, immovable collision thing", five patches of the pond's
    /// floor under the slides that nothing stood on and nobody could walk
    /// into.
    pub(crate) fn with_sheets(parts: &[&[[Vec3; 3]]], sheets: &[&[[Vec3; 3]]]) -> Self {
        let solid = parts.len();
        let parts: Vec<&[[Vec3; 3]]> = parts.iter().chain(sheets).copied().collect();
        let tris: Vec<Tri> = parts
            .iter()
            .zip(0..)
            .flat_map(|(corners, part)| {
                corners.iter().filter_map(move |&[a, b, c]| Tri::new(a, b, c, part))
            })
            .collect();
        // (A sheet reaches no heights at all: no band is ever inside it.)
        let heights = parts
            .iter()
            .enumerate()
            .map(|(part, corners)| {
                corners
                    .iter()
                    .flatten()
                    .filter(|_| part < solid)
                    .fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), corner| {
                        (low.min(corner.y), high.max(corner.y))
                    })
            })
            .collect();
        let (low, high) = tris
            .iter()
            .map(Tri::shadow)
            .reduce(|(low, high), (a, b)| (low.min(a), high.max(b)))
            .unwrap_or_default();
        let squares = ((high - low) / BUCKET).floor().as_uvec2() + 1;
        let (columns, rows) = (squares.x as usize, squares.y as usize);

        let mut buckets = vec![Vec::new(); columns * rows];
        for (index, tri) in tris.iter().enumerate() {
            let (a, b) = tri.shadow();
            let first = ((a - low) / BUCKET).floor().as_uvec2();
            let last = ((b - low) / BUCKET).floor().as_uvec2().min(squares - 1);
            for row in first.y as usize..=last.y as usize {
                for column in first.x as usize..=last.x as usize {
                    buckets[row * columns + column].push(index as u32);
                }
            }
        }
        Self {
            tris,
            heights,
            buckets,
            corner: low,
            columns,
            rows,
            faces: Faces::of(parts.iter().copied().flatten()),
            overlay: None,
            lows: Lows::default(),
        }
    }

    /// The island of `parts` and `sheets` ([`Island::with_sheets`]) as
    /// `venue` has it: over the void ([`bottomless`]), as a map over the
    /// void has it ([`Island::over_the_void`]).
    pub(crate) fn of_venue(venue: Venue, parts: &[&[[Vec3; 3]]], sheets: &[&[[Vec3; 3]]]) -> Self {
        let island = Self::with_sheets(parts, sheets);
        if bottomless(venue) { island.over_the_void() } else { island }
    }

    /// The island as a map over the void has it ([`bottomless`]): **a
    /// column of it with nothing in it from [`FLOOR_BASE`], three quarters
    /// of a metre under the land's top, up to a metre ([`LAND_UNDER`]), and
    /// a floor lower down, is nothing up to that metre**: no floor, no
    /// wall, nothing anyone is inside of, as it is nothing to the
    /// computer's players, whose grid keeps no floor that low and is read
    /// from a metre up (`nav_bake`; [`Island::hollow`]). What is higher,
    /// the waiting room 200 m over the middle of a map, is as it was.
    ///
    /// Hajun, 2026-12-19, of the four ledges of the city's middle building
    /// past its roof's cut corners, two metres under the roof, which caught
    /// whoever came off a corner with no way back up but a Leap Potion, a
    /// Ground Slam or the Lifeline, and which the computer's players went
    /// past as off any edge: "ye just fix it in code". They are drawn as
    /// they were, and a body goes down through them. Of every map over the
    /// void that day, those four ledges were all that this made nothing
    /// (a test of this file's says so of each, and stops a map exported
    /// with another such column until it has been looked at); without the
    /// floor wanted lower down it would have made nothing of the rock
    /// round the volcano's lava too, and of some of the town's map's.
    pub(crate) fn over_the_void(mut self) -> Self {
        // A triangle crosses a column within the heights of its corners,
        // but for the hair's breadth past its edges that a line down a seam
        // is let meet it by ([`EDGE`]), where a steep one's crossing may be
        // a little past them: taken as reaching a tenth of a metre further,
        // which only looks at a few more.
        const SLACK: f32 = 0.1;
        let mut lows = Lows::default();
        for square in &self.buckets {
            let low_floor = |&&index: &&u32| {
                let tri = &self.tris[index as usize];
                tri.floor && tri.lowest() < FLOOR_BASE
            };
            let first = lows.of.len() as u32;
            if square.iter().any(|index| low_floor(&index)) {
                lows.of.extend(square.iter().filter(|&&index| {
                    let tri = &self.tris[index as usize];
                    tri.lowest() < LAND_UNDER + SLACK && tri.highest() >= FLOOR_BASE - SLACK
                }));
                let second = lows.of.len() as u32;
                lows.of.extend(square.iter().filter(low_floor));
                lows.squares.push([first, second, lows.of.len() as u32]);
            } else {
                lows.squares.push([first; 3]);
            }
        }
        self.lows = lows;
        self
    }

    /// Whether the column through `at` is nothing up to [`LAND_UNDER`], on
    /// a map over the void ([`Island::over_the_void`]): every surface in it
    /// under that is lower than [`FLOOR_BASE`], and one of them is a floor.
    fn hollow(&self, at: Vec2) -> bool {
        let Some(&[first, second, third]) = self.square(at).and_then(|square| self.lows.squares.get(square)) else {
            return false;
        };
        let crossing = |index: &u32| self.tris[*index as usize].crossing(at);
        let of = &self.lows.of;
        second < third
            && !of[first as usize..second as usize].iter().filter_map(crossing).any(|y| (FLOOR_BASE..LAND_UNDER).contains(&y))
            && of[second as usize..third as usize].iter().filter_map(crossing).any(|y| y < FLOOR_BASE)
    }

    /// The highest ground at `at` that is no higher than `reach`, or `None`
    /// over open water: the island's own, or whatever is laid over it.
    pub(crate) fn floor(&self, at: Vec2, reach: f32) -> Option<f32> {
        let base = self.floor_base(at, reach);
        match &self.overlay {
            Some(over) => base.into_iter().chain(over.floor(at, reach)).reduce(f32::max),
            None => base,
        }
    }

    /// The lowest underside over `at` higher than `above`: a ceiling, the top
    /// of a doorway, a roof overhead. `None` under open sky.
    pub(crate) fn ceiling(&self, at: Vec2, above: f32) -> Option<f32> {
        let own = self
            .crossings(at)
            .filter(|&(y, tri)| !tri.faces_up() && y > above)
            .map(|(y, _)| y)
            .reduce(f32::min);
        match &self.overlay {
            Some(over) => own.into_iter().chain(over.ceiling(at, above)).reduce(f32::min),
            None => own,
        }
    }

    /// The squares of a fine lattice under a circle at `centre` that something
    /// on the island fills somewhere between the heights `low` and `high`, as
    /// their lowest and highest corners. A body kept out of all of them is
    /// clear of the island.
    pub(crate) fn walls(
        &self,
        centre: Vec2,
        radius: f32,
        low: f32,
        high: f32,
    ) -> impl Iterator<Item = (Vec2, Vec2)> + '_ {
        let first = ((centre - radius) / LATTICE).floor().as_ivec2();
        let last = ((centre + radius) / LATTICE).floor().as_ivec2();
        (first.y..=last.y)
            .flat_map(move |row| (first.x..=last.x).map(move |column| IVec2::new(column, row)))
            .map(|square| square.as_vec2() * LATTICE)
            .filter(move |&corner| self.blocked(corner + LATTICE * 0.5, low, high))
            .map(|corner| (corner, corner + LATTICE))
    }

    /// The squares of the lattice round a body at `centre` that something on
    /// the island fills where the body is, as their lowest and highest
    /// corners and how far out from its middle the body reaches there.
    /// `shape` is the body, up from its feet: a radius over each band of
    /// heights, in the world. A square filled in more than one band comes
    /// once, with the widest of them; one no band reaches is not looked at.
    /// A body kept that far out of each square is clear of the island.
    ///
    /// Each square is looked down through once, whatever the bands: beside
    /// the fountain's tower that is a couple of thousand triangles a look.
    pub(crate) fn walls_round(
        &self,
        centre: Vec2,
        shape: &[(f32, f32, f32)],
    ) -> Vec<(Vec2, Vec2, f32)> {
        let widest = shape.iter().map(|&(radius, ..)| radius).fold(0.0, f32::max);
        let first = ((centre - widest) / LATTICE).floor().as_ivec2();
        let last = ((centre + widest) / LATTICE).floor().as_ivec2();
        let mut walls = match &self.overlay {
            Some(over) => over.walls_round(centre, shape),
            None => Vec::new(),
        };
        let mut column = Vec::new();
        for row in first.y..=last.y {
            for across in first.x..=last.x {
                let low = IVec2::new(across, row).as_vec2() * LATTICE;
                let high = low + LATTICE;
                // How near the body comes to the square: a band no wider than
                // that never meets it.
                let near = centre.distance(centre.clamp(low, high));
                if near >= widest {
                    continue;
                }
                column.clear();
                column.extend(
                    self.crossings(low + LATTICE * 0.5)
                        .map(|(y, tri)| (tri.part, y, tri.faces_up())),
                );
                tidy(&mut column);
                let reach = shape
                    .iter()
                    .filter(|&&(radius, bottom, top)| {
                        radius > near
                            && (column.iter().any(|&(_, y, _)| y > bottom && y < top)
                                || self.buried(&column, bottom, top))
                    })
                    .map(|&(radius, ..)| radius)
                    .reduce(f32::max);
                if let Some(radius) = reach {
                    walls.push((low, high, radius));
                }
            }
        }
        walls
    }

    /// Whether something at `at` fills any of the heights between `low` and
    /// `high`.
    pub(crate) fn blocked(&self, at: Vec2, low: f32, high: f32) -> bool {
        if self.overlay.as_ref().is_some_and(|over| over.blocked(at, low, high)) {
            return true;
        }
        let mut crossings = Vec::new();
        for (y, tri) in self.crossings(at) {
            if y > low && y < high {
                return true;
            }
            crossings.push((tri.part, y, tri.faces_up()));
        }
        tidy(&mut crossings);
        self.buried(&crossings, low, high)
    }

    /// Whether the band between `low` and `high`, which none of the surfaces
    /// a vertical line crosses (`crossings`, tidied) passes through, is buried
    /// inside something all the same, like the middle of a trunk.
    fn buried(&self, crossings: &[(u32, f32, bool)], low: f32, high: f32) -> bool {
        // Count the surfaces on either side of it: from above a top is a way
        // in and a bottom a way out, and from below the other way round. For a
        // closed shape the two agree; a shape left open at one end, like a
        // trunk with no lid where it meets its branches, still shows up from
        // the other.
        //
        // Each part is counted on its own, and only if it reaches the band's
        // heights. A part that is not closed, like a blanket that is only a
        // sheet, would otherwise throw out the count for all that stands over
        // or under it: a bed upstairs filled the room under it, and a chair
        // downstairs the floor over it, with invisible walls.
        let middle = (low + high) * 0.5;
        crossings
            .chunk_by(|a, b| a.0 == b.0)
            .filter(|part| {
                let (bottom, top) = self.heights[part[0].0 as usize];
                bottom < high && top > low
            })
            .any(|part| {
                let (mut from_above, mut from_below) = (0, 0);
                for &(_, y, up) in part {
                    let way_in = if up { 1 } else { -1 };
                    if y > middle {
                        from_above += way_in;
                    } else {
                        from_below -= way_in;
                    }
                }
                from_above > 0 || from_below > 0
            })
    }

    /// Every surface a vertical line through `at` crosses, and the height it
    /// crosses it at: but, over the void, none under [`LAND_UNDER`] where
    /// the column is nothing up to there ([`Island::hollow`]).
    fn crossings(&self, at: Vec2) -> impl Iterator<Item = (f32, &Tri)> + '_ {
        let hollow = self.hollow(at);
        self.overhead(at).iter().filter_map(move |&index| {
            let tri = &self.tris[index as usize];
            tri.crossing(at).filter(|&y| !hollow || y >= LAND_UNDER).map(|y| (y, tri))
        })
    }

    /// The triangles that might be over `at`.
    fn overhead(&self, at: Vec2) -> &[u32] {
        match self.square(at) {
            Some(square) => &self.buckets[square],
            None => &[],
        }
    }

    /// Which square of the grid `at` is in, if any.
    fn square(&self, at: Vec2) -> Option<usize> {
        let square = ((at - self.corner) / BUCKET).floor();
        let outside = square.x < 0.0
            || square.y < 0.0
            || square.x >= self.columns as f32
            || square.y >= self.rows as f32;
        (!outside).then(|| square.y as usize * self.columns + square.x as usize)
    }

    /// How far a ball of `radius` gets from `from` toward `to` before it
    /// touches the island, or `None` if it gets all the way. A face it starts
    /// off touching only stops it going further in.
    pub(crate) fn sweep(&self, from: Vec3, to: Vec3, radius: f32) -> Option<f32> {
        let own = self.faces.sweep(from, to, radius);
        match &self.overlay {
            Some(over) => own.into_iter().chain(over.sweep(from, to, radius)).reduce(f32::min),
            None => own,
        }
    }
}

/// Puts what a vertical line crosses in order, part by part and up each part,
/// with a surface met twice, on the seam between two of its triangles, kept
/// once.
fn tidy(crossings: &mut Vec<(u32, f32, bool)>) {
    crossings.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.total_cmp(&b.1)));
    crossings.dedup_by(|next, kept| next.0 == kept.0 && next.2 == kept.2 && next.1 - kept.1 < SEAM);
}

/// How many faces are left in a box before it is split no further.
const FEW_FACES: usize = 4;

/// Every triangle of a shape, walls included, in boxes inside boxes, so that
/// a ball or a line is only tried against the few triangles near its path:
/// an island's, which the fountain alone has thousands of, or one mesh's, to
/// ask whether it hides you from the camera (`see_through`).
pub(crate) struct Faces {
    faces: Vec<Face>,
    /// The first holds every face, and each of the rest half of the faces in
    /// the box it sits in.
    boxes: Vec<Bounds>,
}

/// A box round some of the faces.
struct Bounds {
    low: Vec3,
    high: Vec3,
    /// With `count` 0, the second of the two boxes inside it; the first comes
    /// straight after this one. Otherwise the first of its `count` faces.
    first: u32,
    count: u32,
}

impl Faces {
    /// The faces of the triangles with these corners.
    pub(crate) fn of<'a>(corners: impl IntoIterator<Item = &'a [Vec3; 3]>) -> Self {
        let mut faces: Vec<Face> = corners
            .into_iter()
            .filter_map(|&[a, b, c]| Face::new(a, b, c))
            .collect();
        let mut boxes = Vec::with_capacity(2 * faces.len() / FEW_FACES + 1);
        if !faces.is_empty() {
            fill(&mut boxes, &mut faces, 0);
        }
        Self { faces, boxes }
    }

    /// Whether the straight line from `from` to `to` goes through any face.
    pub(crate) fn crosses(&self, from: Vec3, to: Vec3) -> bool {
        from.distance_squared(to) > 1e-12 && self.sweep(from, to, 0.0).is_some()
    }

    /// How far a ball of `radius` gets from `from` toward `to` before it
    /// touches any face, or `None` if it gets all the way. A face it starts
    /// off touching only stops it going further in.
    pub(crate) fn sweep(&self, from: Vec3, to: Vec3, radius: f32) -> Option<f32> {
        let (way, length) = (to - from).normalize_and_length();
        // Along the line, one over how far it goes each way per metre: huge,
        // rather than infinite, where it does not go that way at all.
        let per = Vec3::select(way.abs().cmplt(Vec3::splat(1e-9)), Vec3::splat(1e9), way.recip());
        // How far along the line it enters a box grown by the ball, if it
        // does before `reach`.
        let enters = |low: Vec3, high: Vec3, reach: f32| {
            let a = (low - radius - from) * per;
            let b = (high + radius - from) * per;
            let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
            (near <= far && far >= 0.0 && near <= reach).then_some(near)
        };
        let mut first: Option<f32> = None;
        // The boxes still to be looked in, the last one first. Looking in a
        // box puts the two inside it in its place, and they halve its faces,
        // so there are never more waiting than the boxes are deep, plus one:
        // 31 at most, for all the faces a `u32` can count. Kept here rather
        // than in a `Vec`, which cost an allocation every time a line was
        // tried, up to 73 of them a frame for each part near the camera
        // (`see_through`).
        let mut next = [0usize; 64];
        let mut waiting = usize::from(!self.boxes.is_empty());
        while waiting > 0 {
            waiting -= 1;
            let at = next[waiting];
            let bounds: &Bounds = &self.boxes[at];
            let reach = first.unwrap_or(length);
            if enters(bounds.low, bounds.high, reach).is_none() {
                continue;
            }
            if bounds.count == 0 {
                // The nearer box last, to be looked in first: whatever it
                // meets there can save looking in the other at all.
                let (one, other) = (at + 1, bounds.first as usize);
                let far = |index: usize| {
                    let inner = &self.boxes[index];
                    enters(inner.low, inner.high, reach).unwrap_or(f32::INFINITY)
                };
                let (later, sooner) = if far(one) < far(other) {
                    (other, one)
                } else {
                    (one, other)
                };
                next[waiting] = later;
                next[waiting + 1] = sooner;
                waiting += 2;
                continue;
            }
            let start = bounds.first as usize;
            for face in &self.faces[start..start + bounds.count as usize] {
                let reach = first.unwrap_or(length);
                if enters(face.low, face.high, reach).is_none() {
                    continue;
                }
                if let Some(met) = face.meets(from, way, reach, radius) {
                    first = Some(met);
                }
            }
        }
        first
    }
}

/// Puts a box round `faces`, which begin `offset` into all of them, and two
/// boxes inside it round each half of them, and so on down to a few faces a
/// box. The faces are put in the order the boxes hold them.
fn fill(boxes: &mut Vec<Bounds>, faces: &mut [Face], offset: usize) {
    let (low, high) = faces
        .iter()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), face| {
            (low.min(face.low), high.max(face.high))
        });
    let at = boxes.len();
    boxes.push(Bounds {
        low,
        high,
        first: offset as u32,
        count: faces.len() as u32,
    });
    if faces.len() <= FEW_FACES {
        return;
    }
    // Halved across the way their middles are most spread out.
    let (least, most) = faces
        .iter()
        .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(least, most), face| {
            (least.min(face.middle()), most.max(face.middle()))
        });
    let across = (most - least).max_position();
    let half = faces.len() / 2;
    faces.select_nth_unstable_by(half, |a, b| a.middle()[across].total_cmp(&b.middle()[across]));
    let (first_half, second_half) = faces.split_at_mut(half);
    fill(boxes, first_half, offset);
    let second = boxes.len() as u32;
    fill(boxes, second_half, offset + half);
    boxes[at].first = second;
    boxes[at].count = 0;
}

/// One triangle of a shape, walls included, as a ball or a line meets it.
struct Face {
    a: Vec3,
    b: Vec3,
    c: Vec3,
    /// Which way it faces, a metre long. Either side stops a ball.
    normal: Vec3,
    /// The lowest and highest corners of the box it fits in.
    low: Vec3,
    high: Vec3,
}

impl Face {
    fn new(a: Vec3, b: Vec3, c: Vec3) -> Option<Self> {
        let normal = (b - a).cross(c - a).try_normalize()?;
        Some(Self {
            a,
            b,
            c,
            normal,
            low: a.min(b).min(c),
            high: a.max(b).max(c),
        })
    }

    /// How far a ball of `radius` gets from `from` along `way`, one metre
    /// long, before it touches this face, if it does within `reach`. Touching
    /// at the start counts only if the ball is heading further in.
    fn meets(&self, from: Vec3, way: Vec3, reach: f32, radius: f32) -> Option<f32> {
        // Measured from whichever side the ball starts on.
        let mut normal = self.normal;
        let mut height = normal.dot(from - self.a);
        if height < 0.0 {
            normal = -normal;
            height = -height;
        }
        let closing = -normal.dot(way);
        if height >= radius {
            // Nothing touches before the flat of the face does, and a ball
            // not heading for the flat never touches any of it.
            if closing <= 1e-6 {
                return None;
            }
            let met = (height - radius) / closing;
            if met > reach {
                return None;
            }
            if self.holds(from + way * met - normal * radius) {
                return Some(met);
            }
        } else if self.holds(from - normal * height) {
            return (closing > 0.0).then_some(0.0);
        }
        // It passes the flat beside the face, so if it touches, it touches an
        // edge or a corner first.
        [(self.a, self.b), (self.b, self.c), (self.c, self.a)]
            .into_iter()
            .filter_map(|(start, end)| meets_edge(from, way, reach, radius, start, end))
            .chain(
                [self.a, self.b, self.c]
                    .into_iter()
                    .filter_map(|corner| meets_corner(from, way, reach, radius, corner)),
            )
            .reduce(f32::min)
    }

    /// The middle of it.
    fn middle(&self) -> Vec3 {
        (self.a + self.b + self.c) / 3.0
    }

    /// Whether `at`, a point in the face's flat, is inside it.
    fn holds(&self, at: Vec3) -> bool {
        let inside =
            |start: Vec3, end: Vec3| (end - start).cross(at - start).dot(self.normal) >= 0.0;
        inside(self.a, self.b) && inside(self.b, self.c) && inside(self.c, self.a)
    }
}

/// How far a ball gets from `from` along `way` before it touches the edge from
/// `start` to `end`, if it does within `reach`: where its middle first comes
/// within `radius` of the line through them, between them.
fn meets_edge(
    from: Vec3,
    way: Vec3,
    reach: f32,
    radius: f32,
    start: Vec3,
    end: Vec3,
) -> Option<f32> {
    let edge = end - start;
    let long = edge.length_squared();
    if long <= 1e-12 {
        return None;
    }
    // Everything seen end on, down the edge.
    let offset = from - start;
    let apart = offset - edge * (offset.dot(edge) / long);
    let across = way - edge * (way.dot(edge) / long);
    let a = across.length_squared();
    let b = apart.dot(across);
    let c = apart.length_squared() - radius * radius;
    // Heading straight down the edge, a corner is met first.
    if a <= 1e-12 || b >= 0.0 {
        return None;
    }
    // Nearest the line it passes, it has to be inside the ball.
    if apart.length_squared() - b * b / a > (radius - GRAZE).powi(2) {
        return None;
    }
    let met = if c <= 0.0 {
        0.0
    } else {
        let d = b * b - a * c;
        if d < 0.0 {
            return None;
        }
        (-b - d.sqrt()) / a
    };
    let along = (offset + way * met).dot(edge) / long;
    (met <= reach && (0.0..=1.0).contains(&along)).then_some(met)
}

/// How far a ball gets from `from` along `way` before it touches `corner`, if
/// it does within `reach`.
fn meets_corner(from: Vec3, way: Vec3, reach: f32, radius: f32, corner: Vec3) -> Option<f32> {
    let offset = from - corner;
    let b = offset.dot(way);
    let c = offset.length_squared() - radius * radius;
    if b >= 0.0 || offset.length_squared() - b * b > (radius - GRAZE).powi(2) {
        return None;
    }
    let met = if c <= 0.0 {
        0.0
    } else {
        let d = b * b - c;
        if d < 0.0 {
            return None;
        }
        -b - d.sqrt()
    };
    (met <= reach).then_some(met)
}

/// One triangle of the island that is not a wall, laid out for a line dropped
/// straight down through it.
struct Tri {
    a: Vec3,
    ab: Vec3,
    ac: Vec3,
    /// One over twice the signed area of its shadow on the ground, which comes
    /// out negative exactly when the triangle faces up.
    inv: f32,
    /// [`EDGE`] as a share of it, across `ac`, `ab` and the third edge.
    slack: Vec3,
    /// Faces up, and gently enough to stand on.
    floor: bool,
    /// Which part of the island it belongs to (`Island::heights`).
    part: u32,
}

impl Tri {
    fn new(a: Vec3, b: Vec3, c: Vec3, part: u32) -> Option<Self> {
        let (ab, ac) = (b - a, c - a);
        let normal = ab.cross(ac);
        // A wall is crossed by no vertical line, or by one along its whole
        // height at once. Either way it says nothing that the faces above and
        // below it do not.
        if normal.y.abs() <= normal.length() * 1e-3 {
            return None;
        }
        let area = ab.xz().perp_dot(ac.xz());
        let share = |edge: Vec3| EDGE * edge.xz().length() / area.abs();
        Some(Self {
            a,
            ab,
            ac,
            inv: 1.0 / area,
            slack: Vec3::new(share(ac), share(ab), share(ac - ab)),
            floor: normal.y >= normal.length() * STEEPEST_FLOOR,
            part,
        })
    }

    /// It faces the sky rather than the sea bed.
    fn faces_up(&self) -> bool {
        self.inv < 0.0
    }

    /// The height at which a vertical line through `at` crosses it, if it does.
    fn crossing(&self, at: Vec2) -> Option<f32> {
        let p = at - self.a.xz();
        let u = p.perp_dot(self.ac.xz()) * self.inv;
        let v = self.ab.xz().perp_dot(p) * self.inv;
        (u >= -self.slack.x && v >= -self.slack.y && u + v <= 1.0 + self.slack.z)
            .then(|| self.a.y + u * self.ab.y + v * self.ac.y)
    }

    /// The height of its lowest corner.
    fn lowest(&self) -> f32 {
        self.a.y + self.ab.y.min(self.ac.y).min(0.0)
    }

    /// The height of its highest corner.
    fn highest(&self) -> f32 {
        self.a.y + self.ab.y.max(self.ac.y).max(0.0)
    }

    /// The corners of the box its shadow on the ground fits in.
    fn shadow(&self) -> (Vec2, Vec2) {
        let (a, b, c) = (self.a.xz(), (self.a + self.ab).xz(), (self.a + self.ac).xz());
        (a.min(b).min(c), a.max(b).max(c))
    }
}

#[cfg(test)]
mod model_tests {
    use super::*;

    /// Every island loaded as the app opens, and a plot's, goes into the APK
    /// (`mobile/android/app/assets-left-out.txt` names what stays out). The
    /// town went back to `roundtownmap.glb` on the night of 2026-11-07, which the list
    /// had left out since 2026-11-07.
    #[test]
    fn every_island_s_model_is_in_the_apk() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let list = std::fs::read_to_string(root.join("mobile/android/app/assets-left-out.txt"))
            .expect("the APK's list of what it leaves out");
        let patterns: Vec<&str> = list
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .map(|line| line.trim_start_matches("<dir>").trim_start_matches("<file>"))
            .collect();
        for venue in LOADED.iter().copied().chain([Venue::Plot(0)]) {
            let name = model(venue);
            assert!(root.join("assets").join(name).is_file(), "{name} is not in assets/");
            let left_out = patterns.iter().find(|pattern| {
                let pattern: &str = pattern;
                if let Some(end) = pattern.strip_prefix('*') {
                    name.ends_with(end)
                } else if let Some(start) = pattern.strip_suffix('*') {
                    name.starts_with(start)
                } else {
                    pattern == name
                }
            });
            assert!(left_out.is_none(), "{name} is left out of the APK by `{}`", left_out.unwrap());
        }
    }
}

/// The maps of the four games of 2026-11-18, as the game stands them, against what
/// `roundtown_net` says of them, which the server goes by, having no maps.
#[cfg(test)]
mod venue_tests {
    use std::f32::consts::TAU;

    use roundtown_net::{Minigame, bridge_race, knock_off, last_stand};

    use super::*;

    /// `venue`'s map as the game stands it ([`lift`]): its land, every mesh but the bodies',
    /// the water, the lava and what lies sunk out of reach ([`sunk`]), and its water alone.
    fn map(venue: Venue) -> (Island, Island) {
        map_with(venue, false)
    }

    /// [`map`], with what lies sunk out of reach read into the land too, or not.
    fn map_with(venue: Venue, with_the_sunk: bool) -> (Island, Island) {
        let parts = glb::read_venue(venue);
        let wet = |part: &glb::Part| part.material.as_deref().is_some_and(|name| is_material(name, WATER_MATERIAL));
        let molten = |part: &glb::Part| part.material.as_deref().is_some_and(|name| is_material(name, LAVA_MATERIAL));
        let trough = |part: &glb::Part| part.material.as_deref().is_some_and(crate::slide::trough);
        let of = |wanted: bool, sheet: bool| -> Vec<[Vec3; 3]> {
            parts
                .iter()
                .filter(|part| !part.skinned && !molten(part) && wet(part) == wanted && trough(part) == sheet)
                .filter(|part| with_the_sunk || !sunk(venue, &part.triangles))
                .flat_map(|part| part.triangles.iter().copied())
                .collect()
        };
        (Island::of_venue(venue, &[&of(false, false)], &[&of(false, true)]), Island::new(&of(true, false)))
    }

    /// Hajun, 2026-12-19, of the ledges of the city's middle building past its roof's cut
    /// corners, two metres under the roof, which caught whoever came off a corner with no way
    /// back up: "ye just fix it in code" ([`Island::over_the_void`]). Over the void, a column with
    /// nothing in it from the computer's grid's lowest floor up to a metre, and a floor lower
    /// down, is nothing to anyone: on every map over the void, the four ledges and nothing else
    /// (a map exported with another is to be looked at before this is let be); a body over one
    /// falls on past it, as off any edge, with nothing in its way; and the roof by them and the
    /// waiting room over them are as they were.
    #[test]
    fn over_the_void_nothing_lower_than_the_computer_s_grid_holds_a_body() {
        let corners = [Vec2::new(1.0, 1.0), Vec2::new(1.0, -1.0), Vec2::new(-1.0, 1.0), Vec2::new(-1.0, -1.0)];
        for venue in [
            Venue::Arena(ArenaMap::Town),
            Venue::Arena(ArenaMap::Mars),
            Venue::Arena(ArenaMap::Volcano),
            Venue::Arena(ArenaMap::Atoll),
            Venue::Arena(ArenaMap::City),
            Venue::BridgeRace,
        ] {
            let (land, _) = map(venue);
            let first = (land.corner / LATTICE).floor().as_ivec2();
            let last = ((land.corner + Vec2::new(land.columns as f32, land.rows as f32) * BUCKET) / LATTICE).ceil().as_ivec2();
            let nothing: Vec<Vec2> = (first.y..=last.y)
                .flat_map(|row| (first.x..=last.x).map(move |column| IVec2::new(column, row).as_vec2() * LATTICE + LATTICE * 0.5))
                .filter(|&at| land.hollow(at))
                .collect();
            if venue != Venue::Arena(ArenaMap::City) {
                assert!(
                    nothing.is_empty(),
                    "{venue:?}: nothing up to a metre at {} squares of the lattice, the first at {:?}: look at them before letting this be",
                    nothing.len(),
                    nothing.first()
                );
                continue;
            }
            // The four ledges, each past a cut corner of the middle roof, where |x| + |z| = 17.
            for &at in &nothing {
                let (x, z) = (at.x.abs(), at.y.abs());
                let ledge = x > 7.0 && x < 10.5 && z > 7.0 && z < 10.5 && x + z > 17.0 && x + z < 18.1;
                assert!(ledge, "the city: nothing up to a metre at {at}, which is no ledge of its middle's");
            }
            for corner in corners {
                let of_it = nothing.iter().filter(|at| at.signum() == corner).count();
                assert!(of_it >= 30, "the city: {of_it} squares of the ledge past the corner {corner}");
            }
        }
        // The city's ledges, read as one solid with the rest, and as a map over the void.
        let solid = {
            let parts = glb::read_venue(Venue::Arena(ArenaMap::City));
            let wet_or_molten = |name: &str| is_material(name, WATER_MATERIAL) || is_material(name, LAVA_MATERIAL);
            let corners: Vec<[Vec3; 3]> = parts
                .iter()
                .filter(|part| !part.skinned && !part.material.as_deref().is_some_and(wet_or_molten))
                .flat_map(|part| part.triangles.iter().copied())
                .collect();
            Island::new(&corners)
        };
        let (city, _) = map(Venue::Arena(ArenaMap::City));
        for corner in corners {
            let ledge = corner * 8.75;
            let on_it = solid.floor(ledge, LAND_UNDER).expect("a ledge past the corner");
            assert!((on_it + 1.75).abs() < 0.01, "the ledge at {ledge} is {on_it} m up");
            assert_eq!(city.floor(ledge, LAND_UNDER), None, "the ledge at {ledge} holds a body");
            assert!(!city.blocked(ledge, -29.0, LAND_UNDER - 0.01), "something walls a body falling past the ledge at {ledge}");
            let roof = corner * 8.25;
            let top = city.floor(roof, LAND_UNDER);
            assert!(top.is_some_and(|top| (top - LAND_TOP_OF_THE_ISLANDS).abs() < 0.01), "the roof by the ledge at {roof}: {top:?}");
            let overhead = city.floor(ledge, 300.0);
            assert!(
                overhead.is_some_and(|room| room > 100.0) && overhead == solid.floor(ledge, 300.0),
                "the waiting room over the ledge at {ledge}: {overhead:?}"
            );
        }
    }

    /// Hajun's bug of 2026-12-18: "in the middle of the pond, there is a invisible, immovable
    /// collision thing." A body wades the pond's floor through its middle with nothing in its
    /// way, whatever lies under the ground there; and a mesh is only ever left out of a map's
    /// shape far under a sea.
    #[test]
    fn nothing_under_the_town_s_pond_walls_a_body_wading_across_it() {
        let across = |land: &Island| -> Vec<Vec2> {
            (0..=60)
                .map(|step| Vec2::new(-9.0 + 0.1 * step as f32, 0.0))
                .filter(|&at| {
                    let ground = land.floor(at, crate::WATER_Y + 0.3).expect("the pond has a floor");
                    assert!((ground - crate::WATER_Y).abs() < 0.05, "the pond's floor at {at}: {ground}");
                    !room_at(land, at, ground)
                })
                .collect()
        };
        let (land, _) = map(Venue::Town);
        assert_eq!(across(&land), Vec::<Vec2>::new(), "walled, wading the pond's floor through its middle");
        // What is left out is under the ground, and only on a map with a sea.
        let town = glb::read_venue(Venue::Town);
        for part in town.iter().filter(|part| sunk(Venue::Town, &part.triangles)) {
            let top = part.triangles.iter().flatten().map(|corner| corner.y).fold(f32::NEG_INFINITY, f32::max);
            assert!(top < crate::WATER_Y - SUNK, "{}: {top}", part.node);
        }
        let floor = [[Vec3::new(0.0, -40.0, 0.0), Vec3::new(1.0, -40.0, 0.0), Vec3::new(0.0, -40.0, 1.0)]];
        assert!(sunk(Venue::Town, &floor));
        assert!(!sunk(Venue::Arena(ArenaMap::Mars), &floor) && !sunk(Venue::BridgeRace, &floor), "over the void, nothing is sunk");
        assert!(!sunk(Venue::Town, &[]));
        if std::env::var("RT_SUNK_SHOW").is_ok() {
            let (with, _) = map_with(Venue::Town, true);
            let names: Vec<&str> = town.iter().filter(|part| sunk(Venue::Town, &part.triangles)).map(|part| part.node.as_str()).collect();
            eprintln!("sunk: {names:?}; walled with them read in: {:?}", across(&with));
        }
    }

    /// Hajun's bug of 2026-12-18 again, the rest of it: wherever on the town's ground a body
    /// has no room, something of the map is there to be seen in its way. (Five patches of the
    /// pond's floor had nothing: his slides' troughs have faces lying over each other where
    /// their lengths meet, and counted as a solid's those made everything under them the
    /// inside of something: [`Island::with_sheets`].) Looked at every quarter of a metre
    /// within 30 m of the pond's middle, which is all the slides go over.
    #[test]
    fn nothing_unseen_walls_a_body_under_the_town_s_slides() {
        if !TOWN_V2 {
            return;
        }
        let venue = Venue::Town;
        let (land, _) = map(venue);
        let parts: Vec<glb::Part> = glb::read_venue(venue)
            .into_iter()
            .filter(|part| !part.skinned && !sunk(venue, &part.triangles))
            .filter(|part| !part.material.as_deref().is_some_and(|name| is_material(name, WATER_MATERIAL)))
            .collect();
        // Every triangle, by the square of a grid its box touches.
        const SQUARE: f32 = 2.0;
        let mut near: std::collections::HashMap<(i32, i32), Vec<[Vec3; 3]>> = std::collections::HashMap::new();
        for corners in parts.iter().flat_map(|part| &part.triangles) {
            let [a, b, c] = *corners;
            let (least, most) = (a.min(b).min(c), a.max(b).max(c));
            for row in (least.z / SQUARE).floor() as i32..=(most.z / SQUARE).floor() as i32 {
                for column in (least.x / SQUARE).floor() as i32..=(most.x / SQUARE).floor() as i32 {
                    near.entry((column, row)).or_default().push(*corners);
                }
            }
        }
        // Whether any of the map is within a body's reach at its heights.
        let reach = crate::PLAYER_RADIUS + 0.35;
        let seen = |at: Vec2, ground: f32| {
            let (low, high) = (ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT);
            let squares = |value: f32| ((value - reach) / SQUARE).floor() as i32..=((value + reach) / SQUARE).floor() as i32;
            squares(at.y).flat_map(|row| squares(at.x).map(move |column| (column, row))).any(|square| {
                near.get(&square).is_some_and(|corners| {
                    corners.iter().any(|&[a, b, c]| {
                        let (least, most) = (a.min(b).min(c), a.max(b).max(c));
                        if most.x < at.x - reach || least.x > at.x + reach || most.z < at.y - reach || least.z > at.y + reach {
                            return false;
                        }
                        if most.y < low || least.y > high {
                            return false;
                        }
                        // Looked at every tenth of a metre of it, or so.
                        let steps = (((b - a).length().max((c - a).length()) / 0.1).ceil() as usize).clamp(1, 400);
                        (0..=steps).any(|i| {
                            (0..=steps - i).any(|j| {
                                let point = a + (b - a) * (i as f32 / steps as f32) + (c - a) * (j as f32 / steps as f32);
                                point.xz().distance(at) <= reach && point.y >= low && point.y <= high
                            })
                        })
                    })
                })
            })
        };
        let mut unseen = Vec::new();
        for row in -120..=120 {
            for column in -120..=120 {
                let at = Vec2::new(column as f32, row as f32) * 0.25;
                let Some(ground) = land.floor(at, 1.0) else {
                    continue;
                };
                if !room_at(&land, at, ground) && !seen(at, ground) {
                    unseen.push(at);
                }
            }
        }
        assert!(unseen.is_empty(), "{} spots walled by nothing to be seen: {:?}", unseen.len(), &unseen[..unseen.len().min(12)]);
    }

    /// The middle of the box round `triangles`, and its lowest and highest corners.
    fn bounds(triangles: &[[Vec3; 3]]) -> (Vec3, Vec3, Vec3) {
        let (low, high) = triangles
            .iter()
            .flatten()
            .fold((Vec3::INFINITY, Vec3::NEG_INFINITY), |(low, high), corner| (low.min(*corner), high.max(*corner)));
        ((low + high) * 0.5, low, high)
    }

    /// Whether nothing of `map` is in the way of a body standing on `ground` at `at`.
    fn room_at(map: &Island, at: Vec2, ground: f32) -> bool {
        let body = [(crate::PLAYER_RADIUS, ground + crate::LAND_STEP_UP, ground + crate::PLAYER_HEIGHT)];
        map.walls_round(at, &body).is_empty()
    }

    #[test]
    fn the_four_games_venues_are_where_and_how_they_are_played() {
        // Blend In is the town's own model, shape and all, which the town
        // has loaded already, and its scenery the town's.
        assert_eq!(model(Venue::BlendIn), model(Venue::Town));
        assert!(!LOADED.contains(&Venue::BlendIn));
        assert_eq!(scenery(Venue::BlendIn), Venue::Town);
        let mut islands = Islands::default();
        islands.set(Venue::Town, vec![[Vec3::ZERO, Vec3::Z, Vec3::X]], Vec::new());
        assert!(islands.get(Venue::BlendIn).is_some(), "Blend In has the town's shape");
        // Each of the four is drawn on a map loaded as the app opens: the
        // other three each on its own.
        for game in Minigame::TABLES {
            let venue = game.venue();
            assert!(LOADED.contains(&scenery(venue)), "{game:?}");
            if venue != Venue::BlendIn {
                assert_eq!(scenery(venue), venue);
                assert_ne!(model(venue), model(Venue::Town), "{game:?}");
            }
        }
        // Over the void, lifted, fought and bridged as each is.
        let every = LOADED.iter().copied().chain([Venue::Plot(0), Venue::BlendIn]);
        for venue in every {
            let lifted = lift(venue) != 0.0;
            // A sea is not lifted (`sky::bob_sea` keeps it where it is):
            // only a fight's map, to Bridge Wars' heights, is.
            assert!(!lifted || fights(venue), "{venue:?} is lifted, and no fight's");
            assert!(!bridged(venue) || fights(venue), "{venue:?}: bridges are built in a fight");
            assert_eq!(
                (bottomless(venue), lifted, fights(venue), bridged(venue)),
                match venue {
                    Venue::Arena(ArenaMap::Town) => (true, false, true, true),
                    // Mars, lifted as Bridge Race's is (since later on
                    // 2026-12-11).
                    Venue::Arena(ArenaMap::Mars) => (true, true, true, true),
                    // And the volcano (since later on 2026-12-14), the
                    // atoll (since 2026-12-17) and the city (since
                    // 2026-12-18).
                    Venue::Arena(ArenaMap::Volcano) => (true, true, true, true),
                    Venue::Arena(ArenaMap::Atoll) => (true, true, true, true),
                    Venue::Arena(ArenaMap::City) => (true, true, true, true),
                    Venue::BridgeRace => (true, true, true, true),
                    // In the sea since the evening of 2026-11-18.
                    Venue::LastStand => (false, true, true, false),
                    _ => (false, false, false, false),
                },
                "{venue:?}"
            );
        }
        assert_eq!(lift(Venue::BridgeRace), bridge_race::LIFT);
        assert_eq!(lift(Venue::LastStand), last_stand::LIFT);
        // Lifted to where Bridge Wars' islands are.
        assert_eq!(bridge_race::LIFT, LAND_TOP_OF_THE_ISLANDS);
        assert_eq!(last_stand::LIFT, LAND_TOP_OF_THE_ISLANDS);
        assert_eq!(lift(Venue::Arena(ArenaMap::Mars)), LAND_TOP_OF_THE_ISLANDS);
        assert_eq!(lift(Venue::Arena(ArenaMap::Volcano)), LAND_TOP_OF_THE_ISLANDS);
        assert_eq!(lift(Venue::Arena(ArenaMap::Atoll)), LAND_TOP_OF_THE_ISLANDS);
        assert_eq!(lift(Venue::Arena(ArenaMap::City)), LAND_TOP_OF_THE_ISLANDS);
    }

    #[test]
    fn on_blend_in_the_town_stands_with_nobody_of_its_own_in_it() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        let you = world.spawn((crate::Player, Venue::BlendIn)).id();
        // The town's land and a house of it, a body of the town's, a bus,
        // someone at the game, and another island's land.
        let land = world.spawn((Venue::Town, Scenery, Visibility::Hidden)).id();
        let house = world.spawn((Venue::Town, Scenery, Visibility::Hidden)).id();
        let townsfolk = world.spawn((Venue::Town, Visibility::Inherited)).id();
        let bus = world.spawn((Venue::Town, Visibility::Inherited)).id();
        let player = world.spawn((Venue::BlendIn, Visibility::Hidden)).id();
        let elsewhere = world.spawn((Venue::Arena(ArenaMap::Town), Scenery, Visibility::Inherited)).id();
        let shown = |world: &mut World| -> Vec<bool> {
            world.run_system_once(show_where_i_am).expect("it runs");
            [land, house, townsfolk, bus, player, elsewhere]
                .map(|thing| world.get::<Visibility>(thing) == Some(&Visibility::Inherited))
                .to_vec()
        };
        assert_eq!(shown(&mut world), [true, true, false, false, true, false]);
        // Back in the town, the town is its own, its people and all; the
        // game's are not there.
        world.entity_mut(you).insert(Venue::Town);
        assert_eq!(shown(&mut world), [true, true, true, true, false, false]);
        // And anywhere else, nothing of the town's.
        world.entity_mut(you).insert(Venue::KnockOff);
        assert_eq!(shown(&mut world), [false, false, false, false, false, false]);
    }

    #[test]
    fn everyone_arrives_on_dry_land_at_each_of_the_four_games() {
        // Blend In's on the town's path round its pond, Knock Off's on the
        // ice, Bridge Race's on the teams' islands and Last Stand's round
        // its anchor, those two a quarter of a metre up as the game stands
        // their maps (`lift`): where the server says each stands, on
        // ground within a step of where the game puts a body arriving, out
        // of the water, with nothing in the way.
        for venue in [Venue::BlendIn, Venue::KnockOff, Venue::BridgeRace, Venue::LastStand] {
            let (land, water) = map(venue);
            for seat in 0..4 {
                let (said, _) = roundtown_net::arrival(venue, seat);
                let at = arrival(venue, seat).translation;
                assert_eq!(at.xz(), said.xz(), "{venue:?}, seat {seat}");
                let ground = land
                    .floor(at.xz(), at.y + crate::LAND_STEP_UP)
                    .unwrap_or_else(|| panic!("{venue:?}, seat {seat}: no ground within a step of {at}"));
                let wet = water.floor(at.xz(), ground + 3.0);
                assert!(wet.is_none_or(|wet| wet < ground), "{venue:?}, seat {seat}: in the water at {at}");
                assert!(room_at(&land, at.xz(), ground), "{venue:?}, seat {seat}: something in the way at {at}");
                match venue {
                    // As the town has it, wherever its path is.
                    Venue::BlendIn => assert_eq!(said, roundtown_net::arrival(Venue::Town, seat).0),
                    // The ice's top, and Bridge Race's islands' and Last
                    // Stand's stone's, lifted: or a shop's outline, painted
                    // on Bridge Race's islands 2 cm over them.
                    _ => assert!((ground - said.y).abs() < 0.03, "{venue:?}, seat {seat}: ground at {ground}, said {}", said.y),
                }
            }
        }
    }

    #[test]
    fn knock_off_s_ice_reaches_as_far_as_the_rules_say() {
        let (ice, _) = map(Venue::KnockOff);
        for step in 0..64 {
            let way = Vec2::from_angle(step as f32 * TAU / 64.0);
            let inside = ice.floor(way * (knock_off::RADIUS - 0.1), 1.0);
            assert!(inside.is_some_and(|top| top.abs() < 0.01), "{way}: {inside:?} inside the edge");
            assert_eq!(ice.floor(way * (knock_off::RADIUS + 0.1), 1.0), None, "{way}: ice past the edge");
        }
    }

    #[test]
    fn bridge_race_s_islands_are_where_the_map_has_them_and_its_waiting_room_too() {
        use bridge_race::{GOLDEN, ISLAND_RADIUS, ISLANDS, LIFT, WAITING_FLOOR, WAITING_ROOM};
        let (map, _) = map(Venue::BridgeRace);
        // Each of the three a disc of land, lifted, as wide as the rules
        // say round where they say, to within 0.1 m all the way round; and
        // nothing but the void between them.
        for middle in [ISLANDS[0], ISLANDS[1], GOLDEN] {
            assert!(map.floor(middle, LIFT + 1.0).is_some_and(|top| top >= LIFT - 0.01), "{middle}");
            for step in 0..64 {
                let way = Vec2::from_angle(step as f32 * TAU / 64.0);
                let inside = map.floor(middle + way * (ISLAND_RADIUS - 0.1), LIFT + 1.0);
                assert!(inside.is_some_and(|top| (top - LIFT).abs() < 0.03), "{middle}, {way}: {inside:?} inside the edge");
                assert_eq!(map.floor(middle + way * (ISLAND_RADIUS + 0.1), 3.0), None, "{middle}, {way}: land past the edge");
            }
        }
        for between in [(ISLANDS[0] + ISLANDS[1]) * 0.5, (ISLANDS[0] + GOLDEN) * 0.5, (ISLANDS[1] + GOLDEN) * 0.5] {
            assert_eq!(map.floor(between, 3.0), None, "land at {between}");
        }
        // The waiting room's floor, where the rules have everyone wait.
        let floor = map.floor(WAITING_ROOM, WAITING_FLOOR + 1.0).expect("a floor in the waiting room");
        assert!((floor - WAITING_FLOOR).abs() < 0.01, "floor at {floor}, the rules say {WAITING_FLOOR}");
        for seat in 0..4 {
            let at = bridge_race::waiting_spot(seat);
            let ground = map.floor(at.xz(), at.y + 1.0).unwrap_or_else(|| panic!("seat {seat}: no floor at {at}"));
            assert!((ground - at.y).abs() < 0.01, "seat {seat} waits at {at}, the floor at {ground}");
            assert!(room_at(&map, at.xz(), ground), "seat {seat}: something in the way at {at}");
        }
    }

    #[test]
    fn last_stand_s_anchor_is_where_the_map_s_pillar_is_and_its_waiting_room_too() {
        use last_stand::{ANCHOR, LIFT, WAITING_FLOOR, WAITING_ROOM};
        let parts = glb::read_venue(Venue::LastStand);
        let pillars: Vec<(Vec3, Vec3, Vec3)> = parts
            .iter()
            .filter(|part| part.material.as_deref().is_some_and(|name| is_material(name, crate::arena::SPAWN_MATERIAL)))
            .map(|part| bounds(&part.triangles))
            .collect();
        assert_eq!(pillars.len(), 1, "{pillars:?}");
        let (middle, low, high) = pillars[0];
        assert!(middle.xz().distance(ANCHOR) < 0.1, "the pillar is at {middle}, the rules say {ANCHOR}");
        // Standing on its slab over the stone, lifted with the rest; as
        // wide as Bridge Wars' anchors.
        assert!(low.y > LIFT && high.y > LIFT + 3.0, "{low} to {high}");
        assert!(((high - low).x * 0.5 - 0.71).abs() < 0.05, "{low} to {high}");
        let (map, _) = map(Venue::LastStand);
        let stone = map.floor(ANCHOR + Vec2::new(3.0, 0.0), LIFT + 1.0).expect("stone round the anchor");
        assert!((stone - LIFT).abs() < 0.01, "the stone at {stone}");
        // The waiting room's floor, where the rules have everyone wait.
        let floor = map.floor(WAITING_ROOM, WAITING_FLOOR + 1.0).expect("a floor in the waiting room");
        assert!((floor - WAITING_FLOOR).abs() < 0.01, "floor at {floor}, the rules say {WAITING_FLOOR}");
        for seat in 0..4 {
            let at = last_stand::waiting_spot(seat);
            let ground = map.floor(at.xz(), at.y + 1.0).unwrap_or_else(|| panic!("seat {seat}: no floor at {at}"));
            assert!((ground - at.y).abs() < 0.01, "seat {seat} waits at {at}, the floor at {ground}");
            assert!(room_at(&map, at.xz(), ground), "seat {seat}: something in the way at {at}");
        }
    }
}

#[cfg(test)]
impl Island {
    pub(crate) fn new_for_tests(corners: &[[Vec3; 3]]) -> Self {
        Self::new(corners)
    }

    pub(crate) fn of_parts_for_tests(parts: &[&[[Vec3; 3]]]) -> Self {
        Self::of_parts(parts)
    }
}

#[cfg(test)]
impl Islands {
    /// `venue`'s model as loaded, a triangle of it, for tests that ask only
    /// whether it has.
    pub(crate) fn set_for_tests(&mut self, venue: Venue) {
        self.set(venue, vec![[Vec3::ZERO, Vec3::Z, Vec3::X]], Vec::new());
    }
}

/// A model read straight out of its file, for tests that want the real thing:
/// every triangle of every mesh in it, placed as the game places them.
#[cfg(test)]
pub(crate) mod glb {
    use bevy::prelude::*;
    use serde_json::Value;

    /// One mesh of a model, of one material: the object in Blender it is a
    /// mesh of, the material, whether it is skinned, and its triangles.
    pub(crate) struct Part {
        pub(crate) node: String,
        pub(crate) material: Option<String>,
        pub(crate) skinned: bool,
        pub(crate) triangles: Vec<[Vec3; 3]>,
    }

    /// The triangles of each object in `parts`, all its materials together.
    pub(crate) fn objects(parts: &[Part]) -> Vec<Vec<[Vec3; 3]>> {
        let mut objects: Vec<(&str, Vec<[Vec3; 3]>)> = Vec::new();
        for part in parts {
            match objects.iter_mut().find(|(node, _)| *node == part.node) {
                Some((_, triangles)) => triangles.extend_from_slice(&part.triangles),
                None => objects.push((&part.node, part.triangles.clone())),
            }
        }
        objects.into_iter().map(|(_, triangles)| triangles).collect()
    }

    /// Every node of `path`, under `assets/`, by name, with how it lies at
    /// rest in the model's own space as the game has it: the turns of every
    /// node down to it, after the half turn round the loader gives the
    /// model (`GltfConvertCoordinates`, as `read` places meshes). A bone's
    /// own axis is its y.
    pub(crate) fn frames(path: &str) -> Vec<(String, Quat)> {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(path);
        let data = std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(word(0), 0x4654_6C67, "{path} is not a glb");
        let json: Value = serde_json::from_slice(&data[20..20 + word(12)]).unwrap();
        let nodes = json["nodes"].as_array().cloned().unwrap_or_default();
        let number = |value: &Value| value.as_u64().unwrap() as usize;
        let turn = |node: &Value| {
            node["rotation"].as_array().map_or(Quat::IDENTITY, |q| {
                Quat::from_xyzw(
                    q[0].as_f64().unwrap() as f32,
                    q[1].as_f64().unwrap() as f32,
                    q[2].as_f64().unwrap() as f32,
                    q[3].as_f64().unwrap() as f32,
                )
            })
        };
        let half_round = Quat::from_xyzw(0.0, 1.0, 0.0, 0.0);
        let mut frames = Vec::new();
        let mut waiting: Vec<(usize, Quat)> = json["scenes"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|root| (number(root), half_round))
            .collect();
        while let Some((index, above)) = waiting.pop() {
            let node = &nodes[index];
            let frame = above * turn(node);
            frames.push((node["name"].as_str().unwrap_or_default().to_owned(), frame));
            for child in node["children"].as_array().cloned().unwrap_or_default() {
                waiting.push((number(&child), frame));
            }
        }
        frames
    }

    /// Every mesh of `path`, under `assets/`, placed where the game places
    /// it: the glTF loader turns every model half round about the upright
    /// (`GltfConvertCoordinates`), so that x and z come out the other way.
    pub(crate) fn read(path: &str) -> Vec<Part> {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(path);
        let data = std::fs::read(&file).unwrap_or_else(|error| panic!("{}: {error}", file.display()));
        let word = |at: usize| u32::from_le_bytes(data[at..at + 4].try_into().unwrap()) as usize;
        assert_eq!(word(0), 0x4654_6C67, "{path} is not a glb");
        let json_length = word(12);
        let json: Value = serde_json::from_slice(&data[20..20 + json_length]).unwrap();
        let bin_at = 20 + json_length;
        let bin = &data[bin_at + 8..bin_at + 8 + word(bin_at)];
        let list = |name: &str| json[name].as_array().cloned().unwrap_or_default();
        let (nodes, meshes, materials) = (list("nodes"), list("meshes"), list("materials"));
        let (accessors, views) = (list("accessors"), list("bufferViews"));
        let number = |value: &Value| value.as_u64().unwrap() as usize;
        // The values of accessor `index`, each as up to three numbers.
        let read = |index: usize| -> Vec<[f32; 3]> {
            let accessor = &accessors[index];
            let view = &views[number(&accessor["bufferView"])];
            let start = view["byteOffset"].as_u64().unwrap_or(0) as usize
                + accessor["byteOffset"].as_u64().unwrap_or(0) as usize;
            let width = match accessor["type"].as_str().unwrap() {
                "SCALAR" => 1,
                "VEC3" => 3,
                other => panic!("{other} accessor"),
            };
            let (size, kind) = match accessor["componentType"].as_u64().unwrap() {
                5121 => (1, 'b'),
                5123 => (2, 's'),
                5125 => (4, 'i'),
                5126 => (4, 'f'),
                other => panic!("component type {other}"),
            };
            let stride = view["byteStride"].as_u64().map_or(size * width, |stride| stride as usize);
            (0..number(&accessor["count"]))
                .map(|n| {
                    let mut value = [0.0; 3];
                    for (k, slot) in value.iter_mut().enumerate().take(width) {
                        let at = start + n * stride + k * size;
                        let bytes = &bin[at..at + size];
                        *slot = match kind {
                            'b' => f32::from(bytes[0]),
                            's' => f32::from(u16::from_le_bytes(bytes.try_into().unwrap())),
                            'i' => u32::from_le_bytes(bytes.try_into().unwrap()) as f32,
                            _ => f32::from_le_bytes(bytes.try_into().unwrap()),
                        };
                    }
                    value
                })
                .collect()
        };
        let three = |value: &Value, default: [f32; 3]| -> Vec3 {
            value.as_array().map_or(Vec3::from(default), |v| {
                Vec3::new(v[0].as_f64().unwrap() as f32, v[1].as_f64().unwrap() as f32, v[2].as_f64().unwrap() as f32)
            })
        };
        let local = |node: &Value| -> Mat4 {
            if let Some(matrix) = node["matrix"].as_array() {
                let cells: Vec<f32> = matrix.iter().map(|cell| cell.as_f64().unwrap() as f32).collect();
                return Mat4::from_cols_slice(&cells);
            }
            let turn = node["rotation"].as_array().map_or(Quat::IDENTITY, |q| {
                Quat::from_xyzw(
                    q[0].as_f64().unwrap() as f32,
                    q[1].as_f64().unwrap() as f32,
                    q[2].as_f64().unwrap() as f32,
                    q[3].as_f64().unwrap() as f32,
                )
            });
            Mat4::from_scale_rotation_translation(three(&node["scale"], [1.0; 3]), turn, three(&node["translation"], [0.0; 3]))
        };
        let half_round = Mat4::from_quat(Quat::from_xyzw(0.0, 1.0, 0.0, 0.0));
        let mut parts = Vec::new();
        let mut waiting: Vec<(usize, Mat4)> = json["scenes"][0]["nodes"]
            .as_array()
            .unwrap()
            .iter()
            .map(|root| (number(root), half_round))
            .collect();
        while let Some((index, above)) = waiting.pop() {
            let node = &nodes[index];
            let place = above * local(node);
            for child in node["children"].as_array().cloned().unwrap_or_default() {
                waiting.push((number(&child), place));
            }
            let Some(mesh) = node["mesh"].as_u64() else {
                continue;
            };
            for primitive in meshes[mesh as usize]["primitives"].as_array().unwrap() {
                let corners: Vec<Vec3> = read(number(&primitive["attributes"]["POSITION"]))
                    .into_iter()
                    .map(|corner| place.transform_point3(Vec3::from(corner)))
                    .collect();
                let order: Vec<usize> = match primitive["indices"].as_u64() {
                    Some(indices) => read(indices as usize).into_iter().map(|index| index[0] as usize).collect(),
                    None => (0..corners.len()).collect(),
                };
                parts.push(Part {
                    node: node["name"].as_str().unwrap_or_default().to_owned(),
                    material: primitive["material"]
                        .as_u64()
                        .and_then(|material| materials[material as usize]["name"].as_str())
                        .map(str::to_owned),
                    skinned: node.get("skin").is_some(),
                    triangles: order
                        .chunks_exact(3)
                        .map(|tri| [corners[tri[0]], corners[tri[1]], corners[tri[2]]])
                        .collect(),
                });
            }
        }
        parts
    }

    /// Every mesh of `venue`'s model, placed where the game places it, as
    /// [`read`] places it, and stood as far up as the game stands it
    /// ([`lift`](super::lift)): for tests of the maps that are lifted, Bridge
    /// Race's and Last Stand's, and of the rest alike.
    pub(crate) fn read_venue(venue: super::Venue) -> Vec<Part> {
        let up = Vec3::Y * super::lift(venue);
        let mut parts = read(super::model(venue));
        for corner in parts.iter_mut().flat_map(|part| part.triangles.iter_mut().flatten()) {
            *corner += up;
        }
        parts
    }
}

#[cfg(test)]
mod sweep_tests {
    use super::*;

    fn close(a: Option<f32>, b: f32) -> bool {
        a.is_some_and(|a| (a - b).abs() < 1e-4)
    }

    fn floor() -> Face {
        let v = Vec3::new;
        Face::new(v(-10.0, 0.0, -10.0), v(10.0, 0.0, -10.0), v(0.0, 0.0, 10.0)).unwrap()
    }

    /// The plane x = 1, from y 0 to 3 and z -2 to 2, as one triangle's worth.
    fn wall() -> Face {
        let v = Vec3::new;
        Face::new(v(1.0, 0.0, -2.0), v(1.0, 0.0, 2.0), v(1.0, 3.0, 2.0)).unwrap()
    }

    #[test]
    fn falls_onto_a_floor() {
        assert!(close(floor().meets(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y, 5.0, 0.3), 1.7));
        assert!(floor().meets(Vec3::new(0.0, 1.0, 0.0), Vec3::X, 5.0, 0.3).is_none());
        assert!(floor().meets(Vec3::new(0.0, 2.0, 0.0), Vec3::NEG_Y, 1.0, 0.3).is_none());
    }

    #[test]
    fn walls_stop_it_from_either_side() {
        assert!(close(wall().meets(Vec3::new(0.0, 1.0, 1.0), Vec3::X, 5.0, 0.3), 0.7));
        assert!(close(wall().meets(Vec3::new(2.0, 1.0, 1.0), Vec3::NEG_X, 5.0, 0.3), 0.7));
    }

    #[test]
    fn grazes_an_edge() {
        // Beside the wall's vertical edge at z = 2: its middle comes 0.3 from
        // the edge at x = 1 - sqrt(0.05).
        let met = wall().meets(Vec3::new(0.0, 1.0, 2.2), Vec3::X, 5.0, 0.3);
        assert!(close(met, 1.0 - 0.05f32.sqrt()), "{met:?}");
        // Wide of it altogether.
        assert!(wall().meets(Vec3::new(0.0, 1.0, 2.4), Vec3::X, 5.0, 0.3).is_none());
    }

    #[test]
    fn meets_a_corner() {
        // Straight at the top corner (1, 3, 2), from beyond it.
        let met = wall().meets(Vec3::new(1.0, 3.0, 4.0), Vec3::NEG_Z, 5.0, 0.3);
        assert!(close(met, 1.7), "{met:?}");
    }

    #[test]
    fn starting_against_it() {
        let from = Vec3::new(0.9, 1.0, 0.0);
        assert!(wall().meets(from, Vec3::NEG_X, 5.0, 0.3).is_none());
        assert!(close(wall().meets(from, Vec3::X, 5.0, 0.3), 0.0));
    }

    /// A closed box from (-1, 0, -1) to (1, 2, 1), wound facing out.
    fn cube() -> Vec<[Vec3; 3]> {
        let p = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        let quads = [
            [p(-1., 0., -1.), p(1., 0., -1.), p(1., 0., 1.), p(-1., 0., 1.)],
            [p(-1., 2., -1.), p(-1., 2., 1.), p(1., 2., 1.), p(1., 2., -1.)],
            [p(-1., 0., -1.), p(-1., 0., 1.), p(-1., 2., 1.), p(-1., 2., -1.)],
            [p(1., 0., -1.), p(1., 2., -1.), p(1., 2., 1.), p(1., 0., 1.)],
            [p(-1., 0., -1.), p(-1., 2., -1.), p(1., 2., -1.), p(1., 0., -1.)],
            [p(-1., 0., 1.), p(1., 0., 1.), p(1., 2., 1.), p(-1., 2., 1.)],
        ];
        quads
            .iter()
            .flat_map(|q| [[q[0], q[1], q[2]], [q[0], q[2], q[3]]])
            .collect()
    }

    #[test]
    fn the_boxes_miss_nothing() {
        // A scatter of blocks, and lines through them every which way: the
        // boxes have to find the same first face as trying every face does.
        let mut seed = 7u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 16_777_216.0
        };
        let mut corners = Vec::new();
        for _ in 0..150 {
            let low = Vec3::new(next() * 40.0 - 20.0, next() * 6.0, next() * 40.0 - 20.0);
            let size = Vec3::new(next(), next(), next()) * 3.0 + 0.05;
            for tri in cube() {
                corners.push(tri.map(|corner| low + (corner + 1.0) * 0.5 * size));
            }
        }
        let island = Island::new(&corners);
        let every: Vec<Face> = corners.iter().filter_map(|&[a, b, c]| Face::new(a, b, c)).collect();
        for _ in 0..600 {
            let from = Vec3::new(next() * 50.0 - 25.0, next() * 8.0, next() * 50.0 - 25.0);
            let to = Vec3::new(next() * 50.0 - 25.0, next() * 8.0, next() * 50.0 - 25.0);
            let (way, length) = (to - from).normalize_and_length();
            let slow = every
                .iter()
                .filter_map(|face| face.meets(from, way, length, 0.3))
                .reduce(f32::min);
            let fast = island.sweep(from, to, 0.3);
            match (slow, fast) {
                (Some(slow), Some(fast)) => assert!((slow - fast).abs() < 1e-4, "{slow} {fast}"),
                (None, None) => {}
                _ => panic!("from {from} to {to}: every face says {slow:?}, the boxes {fast:?}"),
            }
        }
    }

    #[test]
    fn sweep_finds_the_box() {
        let island = Island::new(&cube());
        let hit = island.sweep(Vec3::new(5.0, 1.0, 0.0), Vec3::new(-5.0, 1.0, 0.0), 0.3);
        assert!(close(hit, 3.7), "{hit:?}");
        // Over the top of it, with room to spare.
        assert!(island.sweep(Vec3::new(5.0, 2.5, 0.0), Vec3::new(-5.0, 2.5, 0.0), 0.3).is_none());
        // Low enough to catch its top edge.
        let hit = island.sweep(Vec3::new(5.0, 2.2, 0.0), Vec3::new(-5.0, 2.2, 0.0), 0.3);
        assert!(close(hit, 4.0 - 0.05f32.sqrt()), "{hit:?}");
        // Passing the length of its radius over the edge, it only grazes it.
        assert!(island.sweep(Vec3::new(5.0, 2.3, 0.0), Vec3::new(-5.0, 2.3, 0.0), 0.3).is_none());
        // A line well off to one side meets nothing.
        assert!(island.sweep(Vec3::new(5.0, 1.0, 9.0), Vec3::new(-5.0, 1.0, 9.0), 0.3).is_none());
        // And the vertical questions still see the top and the walls.
        assert_eq!(island.floor(Vec2::ZERO, 3.0), Some(2.0));
        assert!(island.walls(Vec2::new(1.2, 0.0), 0.45, 0.75, 1.6).next().is_some());
    }

    /// A sheet is a floor and a wall where its surfaces are, and nothing is
    /// buried inside one: a face too many facing up, ten metres overhead,
    /// fills nothing under it, as it does counted as a solid's.
    #[test]
    fn nothing_is_buried_inside_a_sheet() {
        let ground: Vec<[Vec3; 3]> = cube().into_iter().map(|tri| tri.map(|corner| corner * Vec3::new(20.0, 0.5, 20.0) - Vec3::Y * 0.5)).collect();
        // A trough's floor, a slab a hand thick, and a second face lying a
        // millimetre and a half over its top, as where two lengths of one meet.
        let slab: Vec<[Vec3; 3]> = cube().into_iter().map(|tri| tri.map(|corner| corner * Vec3::new(1.0, 0.05, 1.0) + Vec3::Y * 10.0)).collect();
        let over = 10.1 + 0.0016;
        let lap = [
            [Vec3::new(-1.0, over, -1.0), Vec3::new(-1.0, over, 1.0), Vec3::new(1.0, over, 1.0)],
            [Vec3::new(-1.0, over, -1.0), Vec3::new(1.0, over, 1.0), Vec3::new(1.0, over, -1.0)],
        ];
        let trough: Vec<[Vec3; 3]> = slab.iter().copied().chain(lap).collect();
        let whole: Vec<[Vec3; 3]> = ground.iter().copied().chain(trough.iter().copied()).collect();
        let (at, low, high) = (Vec2::new(0.3, 0.2), 0.5, 1.6);
        // Read as one solid with the ground, as a map was: the ground under it is filled.
        assert!(Island::new(&whole).blocked(at, low, high));
        // A sheet: nothing under it is, nor over it; and it is a floor and in the way where it is.
        let island = Island::with_sheets(&[&ground], &[&trough]);
        assert!(!island.blocked(at, low, high));
        assert!(!island.blocked(at, 11.0, 12.0));
        assert!(island.blocked(at, 9.5, 10.5));
        let top = island.floor(at, 11.0).expect("a floor");
        assert!((top - over).abs() < 1e-3, "{top}");
        // And what is solid is, sheet or no sheet: inside the ground.
        assert!(island.blocked(at, -0.3, 0.3));
    }

    #[test]
    fn walls_round_a_body_are_the_walls_of_each_of_its_bands() {
        // A scatter of blocks, and a body of three widths at three heights
        // stood about among them: each square comes with the widest band it
        // fills that reaches it, exactly the squares each band's own `walls`
        // has there.
        let mut seed = 11u32;
        let mut next = move || {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            (seed >> 8) as f32 / 16_777_216.0
        };
        let mut corners = Vec::new();
        for _ in 0..60 {
            let low = Vec3::new(next() * 20.0 - 10.0, next() * 2.0, next() * 20.0 - 10.0);
            let size = Vec3::new(next(), next(), next()) * 2.0 + 0.1;
            for tri in cube() {
                corners.push(tri.map(|corner| low + (corner + 1.0) * 0.5 * size));
            }
        }
        let island = Island::new(&corners);
        for _ in 0..300 {
            let centre = Vec2::new(next() * 20.0 - 10.0, next() * 20.0 - 10.0);
            let feet = next() * 2.0;
            let shape = [
                (0.21, feet + 0.495, feet + 0.65),
                (0.33, feet + 0.65, feet + 0.8),
                (0.45, feet + 0.8, feet + 1.6),
            ];
            let round = island.walls_round(centre, &shape);
            for &(radius, low, high) in &shape {
                let reaching = |square: (Vec2, Vec2)| {
                    centre.distance(centre.clamp(square.0, square.1)) < radius
                };
                let each: Vec<(Vec2, Vec2)> =
                    island.walls(centre, radius, low, high).filter(|&s| reaching(s)).collect();
                for square in &each {
                    assert!(
                        round.iter().any(|&(a, b, r)| (a, b) == *square && r >= radius),
                        "{square:?} of the band {low}..{high} is not in {round:?}"
                    );
                }
            }
            for &(a, b, radius) in &round {
                let (_, low, high) = *shape.iter().find(|band| band.0 == radius).unwrap();
                assert!(island.walls(centre, radius, low, high).any(|s| s == (a, b)), "{a} {b}");
            }
        }
    }

    #[test]
    fn a_line_through_a_box_crosses_it() {
        let faces = Faces::of(&cube());
        // Through it, into it, and out of it from inside.
        assert!(faces.crosses(Vec3::new(5.0, 1.0, 0.0), Vec3::new(-5.0, 1.0, 0.0)));
        assert!(faces.crosses(Vec3::new(5.0, 1.0, 0.0), Vec3::new(0.0, 1.0, 0.0)));
        assert!(faces.crosses(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 9.0, 0.0)));
        // Short of it, over it, and wide of it.
        assert!(!faces.crosses(Vec3::new(5.0, 1.0, 0.0), Vec3::new(1.5, 1.0, 0.0)));
        assert!(!faces.crosses(Vec3::new(5.0, 2.5, 0.0), Vec3::new(-5.0, 2.5, 0.0)));
        assert!(!faces.crosses(Vec3::new(5.0, 1.0, 3.0), Vec3::new(-5.0, 1.0, 3.0)));
        // Nowhere at all.
        assert!(!faces.crosses(Vec3::new(5.0, 1.0, 0.0), Vec3::new(5.0, 1.0, 0.0)));
    }
}
