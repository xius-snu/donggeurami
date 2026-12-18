//! House Builder: the game the House Builder asks you to play, from the door
//! of their house in the town, called [`NAME`] on the screen.
//!
//! Talk to them as to anyone in the town (`talk`), and they ask whether you
//! want to play, for [`ENTRY`] coins ([`pitch`]): Play, and you pay and are
//! taken to the lobby (`lobbymap.glb`) to wait for the game to fill, with the
//! count of players at the top of the screen; or Later. Offline nobody else
//! ever comes: over [`QUEUE_FILL`] seconds the computer takes every seat
//! still empty, one at a time, each of its players paying its way in like
//! anybody else.
//!
//! With all eight there, each builder goes to a plot of their own — a copy of
//! `homemap.glb` each, [`Venue::Plot`] — is given a theme, and has
//! [`BUILD_SECS`] to build a house to it.
//!
//! **Since 2026-11-29 it is built as your plot of the town is** (Hajun: "i
//! want the housebuilder minigame to use all the assets same as when ur
//! editing a house in the lobby, as well as the painting feature/house edit
//! feature - all same, and maybe each round start with random coin amount
//! between $100k~$150k ... the camera should be similar camera mechanic as
//! lobby too ... and also the interactables all same too. and make the ai
//! bots also make some kinds of various houses"): with the game's purse,
//! drawn for each game ([`roundtown_net::builder::budget`]), the same for
//! everyone in it; out of the bag's window, its shop selling every
//! building there is; on a plot of the town's size in the middle of your
//! island, changed in edit mode, painted, sat on and switched on as in the
//! town (`build::stand`, `customize`, `bag`, [`YourPlot`]). Your own bag is
//! put aside meanwhile ([`keep_the_game_s_bag`]). The camera stays in a
//! house with you, as in the town (`indoors`), and nothing is see-through
//! (`see_through`). The hammer and its shop of everything free are turned
//! off (`shop::HAMMER_SHOP`). **The computer's players build a house each**, of
//! the game's theme, as building begins ([`build_for_bots`]), and rate each
//! house by what they see there ([`tally`], `roundtown_net::builder::quality`):
//! until then they built nothing and rated at random.
//!
//! Then everyone visits every plot in turn, seat by seat, [`VISIT_SECS`] at
//! each, and gives the house there one to five stars. Nobody rates their own. The houses are placed by their
//! stars, most first, a tie being settled by lot (`roundtown_net::standings`),
//! and every place is paid its prize ([`prize`], by how many build), the computer's players'
//! too. Everyone goes to the winner's plot, where the results come up down
//! the right of the screen — everyone's place, stars and prize — with the
//! choice of playing again or going back to the town. They are not a dialog:
//! you can walk round the winner's house and jump meanwhile. Whoever has not
//! chosen within [`RESULTS_SECS`] is sent back to the town.
//!
//! Tapping the timer at the top of the screen ends the wait early. That is for
//! trying the game out, and not meant to stay.
//!
//! Building and visiting are seen as the town is: from behind you, or, zoomed
//! all the way in, through your own eyes (`follow_camera`).
//!
//! Everything a game puts in the world or on the screen carries [`InGame`] and
//! goes when the game does. Your own body is the only thing that comes back.
//!
//! Every button here says what it is for with [`AsksFor`], and a click on one
//! becomes an [`Ask`], the same as a key: [`answer`] deals with coming and
//! going, and [`play`] with the game itself.

use bevy::asset::RenderAssetUsages;
use bevy::gltf::GltfMaterialName;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use bevy::world_serialization::WorldInstanceReady;

use bevy_replicon::prelude::Remote;
use roundtown_net::builder as house_builder;
// What a game costs, how long each part of it lasts, the most stars a house
// can have and what each place pays: the rules the server plays by online,
// kept with it.
use roundtown_net::rules::{
    BUILD_SECS, ENTRY, FULL_HOLD, MOST_STARS, QUEUE_FILL, RESULTS_SECS, VISIT_SECS, prize,
};
use roundtown_net::{Built, Round, Seats, Tell, left_it, placings, standings};

use crate::bag::{self as bags, Bag, Stashed};
use crate::build::Coated;
use crate::build::stand::Mine;

use crate::hud::{self, DialogUp, TakesPress};
use crate::island::{self, Islands, Venue};
use crate::lobby::{self, Balance, Lobby, Member, SEATS, STARTING_BALANCE, Seat, Whereabouts};
use crate::net::Online;
use crate::sky::Water;
use crate::tags::HidesNames;
use crate::talk::Speaker;
use crate::ui::{fill, ui};
use crate::{
    Collider, ColliderShape, LAND_TOP, OrbitCamera, PLAYER_HEIGHT, PLAYER_RADIUS, Player, WalkCycle,
};

/// How long the theme stays across the screen when building begins.
const THEME_SECS: f32 = 4.5;
/// How long what everyone has to build with is said across the screen
/// after it (mine).
const PURSE_SECS: f32 = 3.5;
/// Your seat in a game played offline: you are always the first into the
/// room. Online the server seats you.
const YOU: usize = 0;
/// How long an online game waits for the connection to come back after it
/// has gone, in seconds, before it is given up and you are back in the town.
const RECONNECT_WAIT: f32 = 15.0;

/// What the House Builder is called in the town's model. What the game is
/// called on the screen, and every other word of it, is `assets/ui.ron`'s
/// (`ui`), as its colours are.
const NPC: &str = "House Builder NPC";
/// What the House Builder wears over the body everyone has: a black top,
/// as the old town's model had them (`circlemap1.glb`'s `body`, 2026-10-03).
/// `playercharacter.glb` (since 2026-11-01, `lobby::MODEL`) has no such
/// material, one `skin` over the whole body, so they are drawn as everyone
/// is until a model has a top to blacken.
const NPC_TOP: Color = Color::BLACK;
/// The material of the top a body's model wears, which [`NPC_TOP`] is in
/// place of.
const TOP: &str = "body";

/// What a house can be asked to be. The built-in font is plain ASCII, so these
/// are too.
const THEMES: &[Theme] = &[
    Theme::WhoLivesThere("A Grandma and Grandpa"),
    Theme::WhoLivesThere("A Young Girl"),
    Theme::WhoLivesThere("An Adult Man"),
    Theme::WhoLivesThere("A Family"),
    Theme::WhoLivesThere("A Restaurant Chef"),
    Theme::Is("Cafe"),
    Theme::Is("Bakery"),
    Theme::Is("Library"),
    Theme::Is("Art Gallery"),
    Theme::Is("Movie Night"),
    Theme::Is("Birthday Party"),
    Theme::Is("Haunted House"),
    Theme::Is("Minimalist"),
    Theme::Is("Summer"),
    Theme::Is("Winter"),
    Theme::Is("My Dream House"),
];

/// How many themes there are: as many as `roundtown_net::builder::THEMES`
/// says, by which the computer's players' houses are laid out
/// (`build::designs`).
#[cfg(test)]
pub(crate) fn themes() -> usize {
    THEMES.len()
}

/// A theme: who is to live in the house, or what it is to be. Each is worded
/// to suit where it is written.
#[derive(Clone, Copy)]
enum Theme {
    WhoLivesThere(&'static str),
    Is(&'static str),
}

impl Theme {
    /// The theme as it is written: "Who Lives There: A Family", "Cafe".
    fn name(self) -> String {
        match self {
            Theme::WhoLivesThere(who) => fill(&ui().words.house_builder.who_lives_there, &[("who", who)]),
            Theme::Is(what) => what.into(),
        }
    }

    /// Across the screen as building begins: a line over it, the theme, and
    /// how big the theme is written. Who lives there says what it is already.
    fn headline(self) -> (String, String, f32) {
        let ui = ui();
        let words = &ui.words.house_builder;
        match self {
            Theme::WhoLivesThere(_) => (words.build_a_house.clone(), self.name(), WHO_TEXT),
            Theme::Is(_) => (words.theme_is.clone(), self.name(), hud::HEADLINE),
        }
    }

    /// Under the time, for as long as the building lasts, and how big.
    fn caption(self) -> (String, f32) {
        match self {
            Theme::WhoLivesThere(_) => (self.name(), WHO_CAPTION),
            Theme::Is(what) => (fill(&ui().words.house_builder.theme, &[("what", what)]), CAPTION),
        }
    }
}

/// Sizes, as shares of the short side of the screen, like everything else
/// over the world.
const BOARD_TEXT: f32 = 7.0;
const CAPTION: f32 = 4.2;
/// Who lives there is written smaller than other themes, being longer: across
/// the screen as building begins, small enough for the longest to fit a 4:3
/// iPad on one line, and under the time.
const WHO_TEXT: f32 = 5.0;
const WHO_CAPTION: f32 = 3.6;
const STAR: f32 = 11.0;
const STAR_GAP: f32 = 2.2;
/// How far up from the bottom of the screen the stars sit: below the stick
/// and the jump button on a phone, and clear of both sideways.
const STARS_UP: f32 = 5.0;
/// Dialogs are over everything else on the screen.
pub(crate) const DIALOG_LAYER: i32 = 10;
/// The results, down the right of the screen: wide enough for a name of
/// eleven letters on a row, and at about 62 tall, short enough to stay above
/// a phone's jump button, whose top is 29 up from the bottom.
const RESULTS_WIDTH: f32 = 52.0;
const RESULTS_PAD: f32 = 2.2;
const RESULTS_GAP: f32 = 1.0;
const RESULTS_TITLE: f32 = 4.6;
/// A row for each player, and what is in it: their place, their name, their
/// stars and their prize.
const ROW: f32 = 4.3;
const ROW_GAP: f32 = 0.35;
const ROW_TEXT: f32 = 3.0;
const ROW_ICON: f32 = 2.8;
const MEDAL: f32 = 3.9;
const MEDAL_TEXT: f32 = 3.1;
/// How far to the side a medal's number is drawn a second time, which makes
/// it bold: the built-in font comes in one weight.
const BOLDEN: f32 = 0.12;
/// The columns the stars and the prizes stand in, wide enough for "35" and
/// "+500" with a picture after each.
const STARS_COLUMN: f32 = 7.2;
const PRIZE_COLUMN: f32 = 10.8;
const COUNTDOWN_TEXT: f32 = 3.0;
const EXIT_WIDTH: f32 = 17.0;
const AGAIN_WIDTH: f32 = 26.0;
const RESULTS_BUTTON: f32 = 8.4;
const RESULTS_BUTTON_TEXT: f32 = 3.4;
const AGAIN_PRICE_TEXT: f32 = 2.6;
/// How long the results take to slide in from the edge of the screen, in
/// seconds.
const SLIDE_SECS: f32 = 0.35;

// Every colour is `assets/ui.ron`'s (`ui`): the dark over the world behind
// a dialog, and the dialog itself; the quiet, gold and greyed-out buttons;
// a star given (gold) and one not; the results, a little more see-through
// than a dialog, with the world going on behind them, their rows and yours;
// the medals of the second and third places (the first's is gold); and a
// prize of nothing, with its coin.

/// Something asked of House Builder, by a tap, a click or a key.
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Ask {
    /// Pay, and join a game: Play, said to the House Builder (`talk`), or
    /// after one game for another.
    Join,
    /// End the wait early, for trying the game out.
    Skip,
    /// Give the house being visited this many stars.
    Rate(u8),
    /// Go back to the town: after a game, from its results; or, since
    /// 2026-12-06, in the middle of one, "Leave the match?" answered Leave
    /// (`back`).
    Leave,
}

/// What a button asks for when it is clicked or tapped.
#[derive(Component, Clone, Copy)]
struct AsksFor(Ask);

/// The House Builder, standing at the door of their house in the town: where
/// their model puts them, and where their feet are once the town's shape can
/// say.
#[derive(Component)]
struct HouseBuilder {
    at: Vec3,
    feet: Option<Vec3>,
}

/// The results down the right of the screen at the end of a game, sliding in
/// from the edge for as long as this says they have been.
#[derive(Component)]
struct SlideIn(f32);

/// The line on the results saying how long until you are back in the town.
#[derive(Component)]
struct Countdown;

/// Play again, on the results, and whether it shows that you can pay for it:
/// online, your prize comes in after them.
#[derive(Component)]
struct PlayAgain(bool);

/// The line on Play again under its name: what it costs, or that you have not
/// got that.
#[derive(Component)]
struct AgainPrice;

/// Everything a game has put in the world or on the screen, to go with it.
#[derive(Component)]
pub(crate) struct InGame;

/// The plot you are building on, while the time to build runs; otherwise
/// nothing.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct Building(pub Option<u8>);

/// The theme, across the screen as building begins. When the time is cut
/// short it goes with the building rather than staying up over the rating.
#[derive(Component)]
struct ThemeHeadline;

/// The board top centre — the count of players, then the time left — the
/// words on it, and the line under it saying what they count.
#[derive(Component)]
struct Board;
#[derive(Component)]
struct BoardText;
#[derive(Component)]
struct BoardCaption;

/// The stars along the bottom while a house is visited, the line over them,
/// the row they are in, and each of them.
#[derive(Component)]
struct Rating;
#[derive(Component)]
struct RatingCaption;
#[derive(Component)]
struct StarRow;
#[derive(Component)]
struct StarButton(u8);

/// The star the rating buttons are made of; since 2026-11-27 a house's
/// rating's too (`rating`, `friends`).
#[derive(Resource)]
pub(crate) struct StarImage(pub(crate) Handle<Image>);

/// A button's colour at rest, and lit up while it is under the pointer or
/// held.
#[derive(Component, Clone, Copy)]
pub(crate) struct Fill {
    pub idle: Color,
    pub lit: Color,
}

/// A game of House Builder, from joining it to leaving it.
#[derive(Resource)]
pub(crate) struct Game {
    /// Everyone in it, in seat order: offline you first, then whoever came
    /// after. A builder's plot is their seat.
    seats: Vec<Member>,
    /// Their bodies, in the same order, offline. Online only yours is here:
    /// the server moves everyone else.
    bodies: Vec<Entity>,
    /// Your seat, and so your plot.
    me: usize,
    /// The server is running it ([`follow_round`]), rather than this device.
    online: bool,
    /// Online, how long the connection has been gone, if it has.
    cut_off: Option<f32>,
    stage: Stage,
    /// What every house is to be, this game.
    theme: Theme,
    /// What its ties are settled by (`standings`): drawn as it starts
    /// offline, and online the server's. Its low half is the theme, and its
    /// high half the purse (`roundtown_net::builder::budget`).
    lot: u8,
    /// The house each of the computer's players is building, offline, of
    /// `roundtown_net::builder::designs`, by seat.
    designs: [Option<usize>; SEATS],
    /// The stars each house has been given so far, by plot.
    stars: [u32; SEATS],
    /// The stars you have given the house being visited, if any yet.
    mine: Option<u8>,
    /// When what everyone has to build with was said ([`say_the_purse`]),
    /// by this device's clock of frames (`Time::elapsed_secs`).
    purse_said: Option<f32>,
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Stage {
    /// In the lobby, waiting for the room to fill.
    Queue { waited: f32 },
    /// Full, and about to go.
    Full { left: f32 },
    /// Everyone on their own plot, building.
    Build { left: f32 },
    /// Everyone at the house on `plot`, rating it.
    Visit { plot: usize, left: f32 },
    /// Done: the results are up, with every plot in the order it came, first
    /// to last, for `left` more seconds; the game's own first, as many as it
    /// had builders. `quit`, one bit a seat, whoever left it before its end
    /// (since 2026-12-06, `roundtown_net::Stage::Over`).
    Over { order: [usize; SEATS], quit: u8, left: f32 },
}

impl Game {
    /// The game is over, and its results are up: what is paid you then is
    /// its prize (`coins`).
    pub(crate) fn over(&self) -> bool {
        matches!(self.stage, Stage::Over { .. })
    }

    /// The words that open the time to build have been said and are gone
    /// from across the screen, `now` by this device's clock of frames: the
    /// theme, and then the purse, said as the theme goes and up for
    /// [`PURSE_SECS`] ([`say_the_purse`]). The window your house is chosen
    /// in waits for them (`build::house`, since 2026-12-06), to be under
    /// none of it. By when the purse was said here, not by the time left,
    /// which online is the server's in whole seconds rounded up and would
    /// bring the window up half a second before the purse had gone.
    pub(crate) fn opened(&self, now: f32) -> bool {
        matches!(self.stage, Stage::Build { .. }) && self.purse_said.is_some_and(|said| now - said >= PURSE_SECS)
    }

    /// Its time to build has begun: building, visiting, or at the results,
    /// with what was built still standing.
    fn built_on(&self) -> bool {
        matches!(self.stage, Stage::Build { .. } | Stage::Visit { .. } | Stage::Over { .. })
    }

    /// A house is being visited that you may rate: anyone's but yours.
    fn rating(&self) -> bool {
        matches!(self.stage, Stage::Visit { plot, .. } if plot != self.me)
    }

    /// The game's theme by its place in [`THEMES`]: its lot's low half.
    fn theme_of_houses(&self) -> u8 {
        self.lot % house_builder::THEMES
    }

    /// Whose house `plot` is, as it is written on the screen.
    fn whose(&self, plot: usize) -> String {
        let ui = ui();
        let words = &ui.words.house_builder;
        if plot == self.me {
            words.your_house.clone()
        } else {
            self.seats.get(plot).map_or_else(
                || words.a_house.clone(),
                |seat| fill(&words.whose_house, &[("name", &seat.name)]),
            )
        }
    }
}

/// Your plot in a game of House Builder played online, for as long as the
/// game lasts: what is put down on it goes to the server (`build`), and what
/// the server says is down on everyone else's is built there too.
#[derive(Resource, Default, PartialEq)]
pub(crate) struct OnlinePlot(pub Option<u8>);

/// A game of House Builder is being played offline: nothing goes online in
/// the middle of it (`net`).
#[derive(Resource, Default, PartialEq)]
pub(crate) struct OfflineGame(pub bool);

/// Your plot in a game of House Builder, from the time to build on until the
/// game is over (since 2026-11-29): what is put down on it is out of the
/// game's bag, as on your plot of the town (`build::stand::Home`).
#[derive(Resource, Default, PartialEq)]
pub(crate) struct YourPlot(pub Option<u8>);

/// A piece of a house someone of the computer's builds in a game played
/// offline ([`build_for_bots`]): built as anyone's online is, from what
/// it says (`build::raise_shadows`).
#[derive(Component)]
pub(crate) struct BotBuilt;

/// House Builder's reading of taps, clicks and keys, and the game they drive.
/// Ahead of your own walking, so that a key it takes is not also a jump, and
/// of the islands being shown, so that wherever it sends you is drawn the
/// same frame.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct GameSystems;

pub(crate) fn plugin(app: &mut App) {
    app.add_message::<Ask>()
        .init_resource::<Building>()
        .init_resource::<OnlinePlot>()
        .init_resource::<OfflineGame>()
        .init_resource::<YourPlot>()
        .add_observer(find_house_builder)
        .add_observer(ask)
        .add_systems(Startup, draw_star)
        .add_systems(
            Update,
            (
                settle_house_builder,
                (
                    keys,
                    leave_by_the_box,
                    answer,
                    join_online,
                    follow_round,
                    cut_off,
                    play,
                    publish_building,
                    keep_the_game_s_bag,
                    say_the_purse,
                )
                    .chain()
                    .in_set(GameSystems)
                    .before(crate::read_player_input)
                    .before(island::show_where_i_am),
                (
                    show_board,
                    show_rating,
                    show_results,
                    slide_in,
                    light_buttons,
                )
                    .after(GameSystems),
            ),
        );
}

// ------------------------------------------------------- the House Builder

/// Finds the House Builder in the town's model once it has spawned, by name,
/// wherever in the town they have been put. They are built on the same
/// skeleton as everyone else, and stand the way everyone else stands still,
/// with their arms at their sides rather than out as the model has them.
fn find_house_builder(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    parts: Query<(Option<&Name>, &Transform)>,
    placement: TransformHelper,
    mut commands: Commands,
) {
    let npcs: Vec<Entity> = children
        .iter_descendants(ready.entity)
        .filter(|&entity| {
            parts
                .get(entity)
                .is_ok_and(|(name, _)| name.is_some_and(|name| name.as_str() == NPC))
        })
        .collect();
    for npc in npcs {
        let Ok(place) = placement.compute_global_transform(npc) else {
            continue;
        };
        commands.entity(npc).insert((
            HouseBuilder {
                at: place.translation(),
                feet: None,
            },
            Speaker::HouseBuilder,
            WalkCycle::default(),
        ));
        crate::bind_limbs(npc, &children, &parts, &mut commands);
    }
}

/// Stands the House Builder at `at` in the town, facing the way it does.
/// Until 2026-10-30 they were in the town's own model, at the door of their
/// house; Hajun's new town, `roundtownmap.glb`, has nobody in it, so they
/// are put at the door of one of its houses (`build::town`): the body
/// everyone has, in the black top they wore.
pub(crate) fn stand_house_builder(commands: &mut Commands, assets: &AssetServer, at: Transform) {
    commands
        .spawn((
            Name::new(NPC),
            lobby::dressed_as(assets, lobby::default_look()),
            at,
            Venue::Town,
            Visibility::Hidden,
        ))
        .observe(dress_house_builder);
}

/// The House Builder put at the door of a house, once their model has
/// spawned: their top black, and standing as everyone stands still.
#[allow(clippy::too_many_arguments)]
fn dress_house_builder(
    ready: On<WorldInstanceReady>,
    children: Query<&Children>,
    parts: Query<(Option<&Name>, &Transform)>,
    tops: Query<(Entity, &GltfMaterialName, &MeshMaterial3d<StandardMaterial>)>,
    placement: TransformHelper,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut commands: Commands,
) {
    let npc = ready.entity;
    let Ok(place) = placement.compute_global_transform(npc) else {
        return;
    };
    let mut black = None;
    for part in children.iter_descendants(npc) {
        let Ok((part, name, worn)) = tops.get(part) else {
            continue;
        };
        if name.0 != TOP {
            continue;
        }
        let black = black
            .get_or_insert_with(|| {
                let mut look = materials.get(&worn.0).cloned().unwrap_or_default();
                look.base_color = NPC_TOP;
                materials.add(look)
            })
            .clone();
        commands.entity(part).insert(MeshMaterial3d(black));
    }
    commands.entity(npc).insert((
        HouseBuilder {
            at: place.translation(),
            feet: None,
        },
        Speaker::HouseBuilder,
        WalkCycle::default(),
    ));
    crate::bind_limbs(npc, &children, &parts, &mut commands);
}

/// Stands the House Builder on the town's ground once there is a shape to read
/// it off, and makes them solid: someone to walk up to, not through. The model
/// is only drawn, the island's shape leaving bodies out (`island::read_island`).
fn settle_house_builder(
    islands: Res<Islands>,
    mut builders: Query<&mut HouseBuilder>,
    mut commands: Commands,
) {
    let Some(town) = islands.get(Venue::Town) else {
        return;
    };
    for mut builder in &mut builders {
        if builder.feet.is_some() {
            continue;
        }
        let ground = town
            .floor(builder.at.xz(), builder.at.y)
            .unwrap_or(LAND_TOP);
        let feet = builder.at.with_y(ground);
        builder.feet = Some(feet);
        commands.spawn((
            Transform::from_translation(feet),
            Collider {
                shape: ColliderShape::Cylinder {
                    radius: PLAYER_RADIUS,
                    height: PLAYER_HEIGHT,
                },
            },
            Venue::Town,
        ));
    }
}

/// What the House Builder says when you talk to them (`talk`): what the game
/// is, and, when you cannot pay for it, that you cannot.
pub(crate) fn pitch(affordable: bool) -> String {
    let ui = ui();
    let words = &ui.words.house_builder;
    let mut pitch = fill(&words.pitch, &[("name", &words.name), ("rules", &words.rules)]);
    if !affordable {
        pitch.push(' ');
        pitch.push_str(&fill(&words.cannot_pay, &[("coins", &ENTRY.to_string())]));
    }
    pitch
}

// ---------------------------------------------------------------- answers

/// Whatever was clicked or tapped, if it asks for something. Only what the
/// press landed on, not what the click passed up through on its way out, so
/// that a tap on a dialog is not also a tap on the dark round it.
fn ask(click: On<Pointer<Click>>, buttons: Query<&AsksFor>, mut asks: MessageWriter<Ask>) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if let Ok(button) = buttons.get(click.entity) {
        asks.write(button.0);
    }
}

/// Keys, for desktop: 1 to 5 for the stars to give the house being visited,
/// and Enter to play again from the results. Escape does not leave them: they
/// are not a dialog, and there it frees the cursor for clicking their
/// buttons, as it does anywhere else. Talking to the House Builder has its
/// keys in `talk`.
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    up: Res<DialogUp>,
    game: Option<Res<Game>>,
    mut asks: MessageWriter<Ask>,
) {
    let Some(game) = game else {
        return;
    };
    if game.over() && !up.0 && keyboard.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        asks.write(Ask::Join);
    }
    if game.rating() {
        const STAR_KEYS: [[KeyCode; 2]; MOST_STARS as usize] = [
            [KeyCode::Digit1, KeyCode::Numpad1],
            [KeyCode::Digit2, KeyCode::Numpad2],
            [KeyCode::Digit3, KeyCode::Numpad3],
            [KeyCode::Digit4, KeyCode::Numpad4],
            [KeyCode::Digit5, KeyCode::Numpad5],
        ];
        for (stars, keys) in (1..).zip(STAR_KEYS) {
            if keyboard.any_just_pressed(keys) {
                asks.write(Ask::Rate(stars));
            }
        }
    }
}

/// "Leave the match?" answered Leave (`back`, since 2026-12-06): asked of
/// the game of House Builder you are in, if you are in one ([`Ask::Leave`]).
fn leave_by_the_box(mut leaving: MessageReader<crate::back::Leaving>, game: Option<Res<Game>>, mut asks: MessageWriter<Ask>) {
    if leaving.read().count() > 0 && game.is_some() {
        asks.write(Ask::Leave);
    }
}

/// Takes you into a game and out of it again: from the House Builder's
/// Play (`talk`), or from the results of the last for another. Online it is
/// the server that takes the fee and seats you ([`join_online`]), and sends
/// you back to the town after. **Out of it at any time** (since 2026-12-06;
/// Hajun, of the phone's back button: every game, at any time, and leaving
/// while you still play counts as quitting): until then only its results
/// could be left.
#[allow(clippy::too_many_arguments)]
fn answer(
    mut asks: MessageReader<Ask>,
    game: Option<Res<Game>>,
    online: Res<Online>,
    lobby: Res<Lobby>,
    mut requests: MessageWriter<roundtown_net::Ask>,
    in_game: Query<Entity, With<InGame>>,
    mut me: Query<(Entity, &Seat, &mut Balance), With<Player>>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    assets: Res<AssetServer>,
    water: Res<Water>,
    star: Res<StarImage>,
    mut commands: Commands,
) {
    let Ok((you, seat, mut balance)) = me.single_mut() else {
        asks.clear();
        return;
    };
    // A game's results are up, to play again from or leave: until either is
    // done. Or there is no game, until one is joined.
    let mut over = game.as_ref().is_some_and(|game| game.over());
    let mut free = game.is_none();
    let mut here = game.is_some();
    for &ask in asks.read() {
        match ask {
            // Offline only with the computer to play it with (since
            // 2026-12-06 it is off, `roundtown_net::builder::COMPUTER`,
            // and the card says "Online only").
            Ask::Join if (free || over) && balance.0 >= ENTRY && (online.is() || house_builder::COMPUTER) => {
                // The last game, if this is the next.
                clear_away(&in_game, &mut commands);
                over = false;
                free = false;
                if online.is() {
                    commands.remove_resource::<Game>();
                    requests.write(roundtown_net::Ask::Play);
                    continue;
                }
                balance.0 -= ENTRY;
                let game = start(&mut commands, &assets, &water, &star, you, YOU, vec![lobby.mine()]);
                commands.insert_resource(game);
                lobby::send(&mut bodies, &mut orbit, you, Venue::Lobby, YOU);
            }
            Ask::Leave if here => {
                here = false;
                let ended = std::mem::take(&mut over);
                if game.as_ref().is_some_and(|game| game.online) && online.is() {
                    // With its results up the game is done with here and
                    // now, as ever. In the middle of it, it goes as the
                    // server sends you to the town ([`join_online`]): a
                    // server that does not, one from before 2026-12-06,
                    // leaves you in the game with all of it still there.
                    if ended {
                        clear_away(&in_game, &mut commands);
                        commands.remove_resource::<Game>();
                    } else {
                        info!("House Builder: asking the server to leave, in the middle of the game");
                    }
                    requests.write(roundtown_net::Ask::Leave);
                } else {
                    back_to_town(&mut commands, &in_game, &mut bodies, &mut orbit, you, seat.0);
                }
            }
            _ => {}
        }
    }
}

/// The server has seated you in a game of House Builder: its plots, the board
/// and the stars, to follow it with ([`follow_round`]). Seated again in the
/// game you were in when the connection went, that game goes on. Turned
/// away, from the end of the last game, you are sent back to the town.
///
/// Sent back to the town or home by the server with a game still up, that
/// game is over for you: the server has closed it, its results having been up
/// their while, or let it go while the connection was gone.
#[allow(clippy::too_many_arguments)]
fn join_online(
    mut tells: MessageReader<Tell>,
    game: Option<ResMut<Game>>,
    me: Query<(Entity, &Venue), With<Player>>,
    in_game: Query<Entity, With<InGame>>,
    assets: Res<AssetServer>,
    water: Res<Water>,
    star: Res<StarImage>,
    mut requests: MessageWriter<roundtown_net::Ask>,
    mut commands: Commands,
) {
    let mut game = game;
    for tell in tells.read() {
        let Ok((you, &here)) = me.single() else {
            continue;
        };
        match tell {
            Tell::Arrive {
                venue: Venue::Town | Venue::Home,
                ..
            } if game.as_ref().is_some_and(|game| game.online) => {
                clear_away(&in_game, &mut commands);
                commands.remove_resource::<Game>();
                game = None;
            }
            Tell::Joined { seat } => {
                let seat = usize::from(*seat);
                if let Some(game) = game.as_mut()
                    && game.online
                    && game.me == seat
                    && game.cut_off.is_some()
                {
                    game.cut_off = None;
                    // Told again of all that is painted, some of it maybe
                    // while the connection was gone.
                    requests.write(roundtown_net::Ask::HouseBuilder(house_builder::Ask::Watch));
                    continue;
                }
                clear_away(&in_game, &mut commands);
                let game = start(&mut commands, &assets, &water, &star, you, seat, Vec::new());
                commands.insert_resource(game);
                // What is painted in it, from here on (since 2026-11-29).
                requests.write(roundtown_net::Ask::HouseBuilder(house_builder::Ask::Watch));
            }
            Tell::Refused(refusal) => {
                info!("the server turned that down: {refusal:?}");
                if game.is_none() && matches!(here, Venue::Lobby | Venue::Plot(_)) {
                    requests.write(roundtown_net::Ask::Leave);
                }
            }
            _ => {}
        }
    }
}

/// Online, the game is the server's: whatever it says the round is, this
/// shows — the stage and the time left, who is in it, the theme — and as it
/// moves on, what goes with that here: the theme across the screen as
/// building begins, and the results at the end, in the places the server paid
/// out on.
#[allow(clippy::too_many_arguments)]
fn follow_round(
    game: Option<ResMut<Game>>,
    rounds: Query<(&Round, &Seats), With<Remote>>,
    themes: Query<Entity, With<ThemeHeadline>>,
    me: Query<&Balance, With<Player>>,
    windows: Query<&Window>,
    assets: Res<AssetServer>,
    star: Res<StarImage>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.online {
        return;
    }
    let Ok((round, seats)) = rounds.single() else {
        return;
    };
    if game.seats != seats.0 {
        game.seats.clone_from(&seats.0);
    }
    game.theme = THEMES[usize::from(round.theme) % THEMES.len()];
    game.lot = round.theme;
    let left = f32::from(round.left);
    let stage = match round.stage {
        roundtown_net::Stage::Queue => Stage::Queue { waited: 0.0 },
        roundtown_net::Stage::Full => Stage::Full { left },
        roundtown_net::Stage::Build => Stage::Build { left },
        roundtown_net::Stage::Visit(plot) => Stage::Visit {
            plot: usize::from(plot),
            left,
        },
        roundtown_net::Stage::Over { winner, stars, left: quit } => Stage::Over {
            order: placed(&stars, round.theme, winner, game.seats.len(), quit),
            quit,
            left,
        },
    };
    let was = game.stage;
    game.stage = stage;
    let building = |stage: Stage| matches!(stage, Stage::Build { .. });
    if building(stage) && matches!(was, Stage::Queue { .. } | Stage::Full { .. }) {
        let (caption, theme, size) = game.theme.headline();
        hud::announce(&mut commands, Some(&caption), &theme, size, THEME_SECS)
            .insert((InGame, ThemeHeadline));
    }
    if building(was) && !building(stage) {
        for theme in &themes {
            commands.entity(theme).try_despawn();
        }
    }
    if let Stage::Visit { plot, .. } = stage
        && !matches!(was, Stage::Visit { plot: before, .. } if before == plot)
    {
        game.mine = None;
    }
    if let (Stage::Over { order, .. }, roundtown_net::Stage::Over { stars, .. }) =
        (stage, round.stage)
        && !matches!(was, Stage::Over { .. })
    {
        game.stars = stars;
        // Your prize comes after this, and Play again lights up once it has
        // ([`show_results`]).
        let affordable = me.single().is_ok_and(|balance| balance.0 >= ENTRY);
        spawn_results(&mut commands, &assets, &star, &game, &order, affordable, vmin(&windows));
    }
}

/// Every plot in the order it came, first to last, as the server placed them:
/// worked out from the stars as it works them out, among the `seats` the game
/// had, whoever left it before its end (`quit`) after everyone who stayed
/// (`roundtown_net::placings`, since 2026-12-06), with `winner`, whose plot
/// everyone stands on, first whatever the lot. A server that settled its ties
/// some other way would otherwise have the results crown someone else.
fn placed(stars: &[u32; SEATS], lot: u8, winner: u8, seats: usize, quit: u8) -> [usize; SEATS] {
    let mut order = placings(stars, lot, seats, quit);
    if let Some(at) = order.iter().position(|&plot| plot == winner) {
        order[..=at].rotate_right(1);
    }
    order.map(usize::from)
}

/// Online, the connection gone in the middle of a game: it waits a moment
/// for it to come back, and then gives the game up, back to the town as it is
/// offline.
#[allow(clippy::too_many_arguments)]
fn cut_off(
    time: Res<Time>,
    online: Res<Online>,
    game: Option<ResMut<Game>>,
    me: Query<(Entity, &Seat), With<Player>>,
    in_game: Query<Entity, With<InGame>>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        return;
    };
    if !game.online || online.is() {
        return;
    }
    let gone = match game.cut_off {
        Some(gone) => gone + time.delta_secs(),
        None => {
            hud::announce(&mut commands, None, &ui().words.house_builder.reconnecting, hud::CAPTION, 3.0)
                .insert(InGame);
            0.0
        }
    };
    game.cut_off = Some(gone);
    if gone < RECONNECT_WAIT {
        return;
    }
    let Ok((you, seat)) = me.single() else {
        return;
    };
    back_to_town(&mut commands, &in_game, &mut bodies, &mut orbit, you, seat.0);
    hud::announce(&mut commands, None, &ui().words.house_builder.lost_connection, hud::CAPTION, 3.0);
}

/// Back to the town after a game, where `seat` arrives there, with
/// everything the game put up taken away, and the game with it.
fn back_to_town(
    commands: &mut Commands,
    in_game: &Query<Entity, With<InGame>>,
    bodies: &mut Whereabouts,
    orbit: &mut OrbitCamera,
    you: Entity,
    seat: usize,
) {
    clear_away(in_game, commands);
    commands.remove_resource::<Game>();
    lobby::send(bodies, orbit, you, Venue::Town, seat);
}

/// Everything a game put in the world or on the screen. Quietly, as the theme
/// may be fading out of its own accord this same frame.
fn clear_away(in_game: &Query<Entity, With<InGame>>, commands: &mut Commands) {
    for thing in in_game {
        commands.entity(thing).try_despawn();
    }
}

// ---------------------------------------------------------------- the game

/// A new game, with you in `seat` — offline the first, with the other seven
/// still to come — a plot for each builder, and the board and the stars on the
/// screen. `seats` is who is in it so far: offline you, as the town's room
/// has you; online nobody, as who is in it comes from the server.
#[allow(clippy::too_many_arguments)]
fn start(
    commands: &mut Commands,
    assets: &AssetServer,
    water: &Water,
    star: &StarImage,
    you: Entity,
    seat: usize,
    seats: Vec<Member>,
) -> Game {
    let online = seats.is_empty();
    for plot in 0..SEATS {
        for part in island::spawn_island(commands, assets, water, Venue::Plot(plot as u8)) {
            commands.entity(part).insert(InGame);
        }
    }
    spawn_board(commands);
    spawn_rating(commands, star);
    // What was painted in the last game is nothing of this one's.
    commands.insert_resource(Coated::default());
    // Offline the lot is drawn here, and says the theme as the server's
    // does online (its low half), and the purse (its high half).
    let lot = fastrand::u8(..);
    Game {
        seats,
        bodies: vec![you],
        me: seat,
        online,
        cut_off: None,
        stage: Stage::Queue { waited: 0.0 },
        theme: THEMES[usize::from(lot) % THEMES.len()],
        lot,
        designs: [None; SEATS],
        stars: [0; SEATS],
        mine: None,
        purse_said: None,
    }
}

/// Moves the game on: fills the room, sends everyone to their plots, round the
/// houses, and to the winner's, pays out, and once the results have been up
/// their while, sends you back to the town; and takes the stars you give.
/// Online all of that is the server's, and the stars you give, and a tap on
/// the time, go to it.
#[allow(clippy::too_many_arguments)]
fn play(
    time: Res<Time>,
    mut asks: MessageReader<Ask>,
    game: Option<ResMut<Game>>,
    lobby: Res<Lobby>,
    me: Query<(Entity, &Seat), With<Player>>,
    mut balances: Query<&mut Balance>,
    themes: Query<Entity, With<ThemeHeadline>>,
    in_game: Query<Entity, With<InGame>>,
    mut bodies: Whereabouts,
    mut orbit: ResMut<OrbitCamera>,
    windows: Query<&Window>,
    assets: Res<AssetServer>,
    star: Res<StarImage>,
    (bag, mut coated): (Res<Bag>, ResMut<Coated>),
    mut requests: MessageWriter<roundtown_net::Ask>,
    mut commands: Commands,
) {
    let Some(mut game) = game else {
        asks.clear();
        return;
    };
    let game = &mut *game;
    if game.online {
        for &ask in asks.read() {
            match ask {
                Ask::Skip => {
                    requests.write(roundtown_net::Ask::Skip);
                }
                Ask::Rate(stars) if game.rating() => {
                    let stars = stars.clamp(1, MOST_STARS);
                    game.mine = Some(stars);
                    if let Stage::Visit { plot, .. } = game.stage {
                        requests.write(roundtown_net::Ask::Rate {
                            plot: plot as u8,
                            stars,
                        });
                    }
                }
                _ => {}
            }
        }
        return;
    }
    let mut skip = false;
    for &ask in asks.read() {
        match ask {
            Ask::Skip => skip = true,
            Ask::Rate(stars) if game.rating() => game.mine = Some(stars.clamp(1, MOST_STARS)),
            _ => {}
        }
    }

    let dt = time.delta_secs();
    match game.stage {
        Stage::Queue { waited } => {
            // Nobody else is coming. The computer takes the seats left one at
            // a time, the last as the wait runs out, and pays its way in like
            // anyone.
            let waited = waited + dt;
            let every = QUEUE_FILL / (SEATS - 1) as f32;
            while game.bodies.len() < SEATS && waited >= game.bodies.len() as f32 * every {
                lobby::seat_ai(&mut game.seats, &lobby.seats);
                let seat = game.bodies.len();
                let body = lobby::spawn_player(
                    &mut commands,
                    &assets,
                    &game.seats[seat],
                    seat,
                    Venue::Lobby,
                    false,
                );
                commands
                    .entity(body)
                    .insert((InGame, Balance(STARTING_BALANCE - ENTRY)));
                game.bodies.push(body);
            }
            game.stage = if game.bodies.len() < SEATS {
                Stage::Queue { waited }
            } else {
                Stage::Full { left: FULL_HOLD }
            };
        }
        Stage::Full { left } if left > dt => game.stage = Stage::Full { left: left - dt },
        Stage::Full { .. } => {
            for (seat, &body) in game.bodies.iter().enumerate() {
                lobby::send(&mut bodies, &mut orbit, body, Venue::Plot(seat as u8), seat);
            }
            let (caption, theme, size) = game.theme.headline();
            hud::announce(&mut commands, Some(&caption), &theme, size, THEME_SECS)
                .insert((InGame, ThemeHeadline));
            game.stage = Stage::Build { left: BUILD_SECS };
            build_for_bots(&mut commands, game, &mut coated);
        }
        Stage::Build { left } if left > dt && !skip => {
            game.stage = Stage::Build { left: left - dt };
        }
        Stage::Build { .. } => {
            // Quietly: it may be fading out of its own accord this frame.
            for theme in &themes {
                commands.entity(theme).try_despawn();
            }
            visit(game, 0, &mut bodies, &mut orbit);
        }
        Stage::Visit { plot, left } if left > dt && !skip => {
            game.stage = Stage::Visit {
                plot,
                left: left - dt,
            };
        }
        Stage::Visit { plot, .. } => {
            tally(game, plot, &bag);
            if plot + 1 < game.bodies.len() {
                visit(game, plot + 1, &mut bodies, &mut orbit);
            } else {
                let order = standings(&game.stars, game.lot).map(usize::from);
                let winner = Venue::Plot(order[0] as u8);
                for (seat, &body) in game.bodies.iter().enumerate() {
                    lobby::send(&mut bodies, &mut orbit, body, winner, seat);
                }
                for (place, &plot) in order.iter().enumerate() {
                    if let Some(mut balance) = game
                        .bodies
                        .get(plot)
                        .and_then(|&body| balances.get_mut(body).ok())
                    {
                        // Last place less than nothing, never below it
                        // (since 2026-12-06).
                        balance.0 = roundtown_net::table::after(balance.0, prize(place, game.bodies.len()));
                    }
                }
                game.stage = Stage::Over {
                    order,
                    quit: 0,
                    left: RESULTS_SECS,
                };
                let you = game.bodies[game.me];
                let affordable = balances.get(you).is_ok_and(|balance| balance.0 >= ENTRY);
                spawn_results(&mut commands, &assets, &star, game, &order, affordable, vmin(&windows));
            }
        }
        Stage::Over { order, quit, left } if left > dt => {
            game.stage = Stage::Over {
                order,
                quit,
                left: left - dt,
            };
        }
        // Nothing chosen: back to the town.
        Stage::Over { .. } => {
            if let Ok((you, seat)) = me.single() {
                back_to_town(&mut commands, &in_game, &mut bodies, &mut orbit, you, seat.0);
            }
        }
    }
}

/// Says whether you are building, and on which plot, for the shop and for
/// putting pieces down.
fn publish_building(
    game: Option<Res<Game>>,
    mut building: ResMut<Building>,
    (mut online_plot, mut your_plot): (ResMut<OnlinePlot>, ResMut<YourPlot>),
    mut offline: ResMut<OfflineGame>,
) {
    let plot = game
        .as_ref()
        .filter(|game| matches!(game.stage, Stage::Build { .. }))
        .map(|game| game.me as u8);
    building.set_if_neq(Building(plot));
    your_plot.set_if_neq(YourPlot(
        game.as_ref()
            .filter(|game| game.built_on())
            .map(|game| game.me as u8),
    ));
    // While the connection is gone, what is put down waits for it.
    online_plot.set_if_neq(OnlinePlot(
        game.as_ref()
            .filter(|game| game.online && game.cut_off.is_none())
            .map(|game| game.me as u8),
    ));
    offline.set_if_neq(OfflineGame(game.is_some_and(|game| !game.online)));
}

/// The bag is the game's from the time to build on, with the game's purse
/// (`bag::begin_game`), until the game is over and nothing of yours on its
/// plot is left in the world (`bag::end_game`: whatever stood there would
/// otherwise be stood again as your own bag has it, by its number). And
/// what is painted of everyone else's pieces is forgotten with the game.
fn keep_the_game_s_bag(
    game: Option<Res<Game>>,
    (mut bag, mut stashed): (ResMut<Bag>, ResMut<Stashed>),
    left: Query<(), (With<Mine>, With<InGame>)>,
    mut coated: ResMut<Coated>,
) {
    let purse = game
        .as_ref()
        .filter(|game| game.built_on())
        .map(|game| house_builder::budget(game.lot));
    match purse {
        Some(purse) if bag.speaks() => bags::begin_game(&mut bag, &mut stashed, purse),
        None if !bag.speaks() && left.is_empty() => bags::end_game(&mut bag, &mut stashed),
        _ => {}
    }
    if game.is_none() && !coated.0.is_empty() {
        coated.0.clear();
    }
}

/// Says across the screen what everyone has to build with, once the theme
/// has gone from it (since 2026-11-29): the game's purse, which the bar at
/// the top left shows from then on as it is spent (`hud`, `bag::Bag::purse`).
fn say_the_purse(game: Option<ResMut<Game>>, time: Res<Time>, mut commands: Commands) {
    let Some(mut game) = game else {
        return;
    };
    let Stage::Build { left } = game.stage else {
        return;
    };
    if game.purse_said.is_some() || left > BUILD_SECS - THEME_SECS {
        return;
    }
    game.purse_said = Some(time.elapsed_secs());
    let coins = hud::money(house_builder::budget(game.lot));
    hud::announce(&mut commands, None, &fill(&ui().words.house_builder.purse, &[("coins", &coins)]), hud::CAPTION, PURSE_SECS).insert(InGame);
}

/// The computer's players build, offline, as building begins: each a house
/// laid out for the game's theme that costs no more than the purse, one
/// nobody else in the game is building while any is left
/// (`roundtown_net::builder::pick`), all of it down at once and painted as
/// it was laid out. Each piece is said as the server says anyone's online
/// ([`BotBuilt`]), to be built the same way (`build::raise_shadows`), and
/// goes with the game.
fn build_for_bots(commands: &mut Commands, game: &mut Game, coated: &mut Coated) {
    let (theme, purse) = (game.theme_of_houses(), house_builder::budget(game.lot));
    let mut taken: Vec<usize> = Vec::new();
    for seat in 0..game.seats.len().min(SEATS) {
        if seat == game.me || !game.seats[seat].ai {
            continue;
        }
        let Some(picked) = house_builder::pick(theme, purse, fastrand::u64(..), &taken) else {
            continue;
        };
        taken.push(picked);
        game.designs[seat] = Some(picked);
        let design = &house_builder::designs()[picked];
        let plot = seat as u8;
        for (place, &(kind, at)) in design.things.iter().enumerate() {
            commands.spawn((
                Built {
                    plot,
                    kind: kind.to_string(),
                    at,
                },
                BotBuilt,
                InGame,
            ));
            coated.set(plot, kind, &at, design.coats_of(place));
        }
    }
}

/// How the house on `plot` looks to the computer's players
/// (`roundtown_net::builder::quality`): yours, by what stands on it out of
/// the game's bag and what of it is painted; one of theirs, by what they
/// laid out; anyone else's, offline, there being nobody else, as a plot
/// with nothing on it.
fn quality_of(game: &Game, plot: usize, bag: &Bag) -> f32 {
    if plot == game.me {
        let kinds: Vec<&str> = bag.has.stands.iter().map(|stood| stood.kind.as_str()).collect();
        return house_builder::quality(&kinds, bag.paints.0.len());
    }
    match game.designs.get(plot).copied().flatten() {
        Some(picked) => {
            let design = &house_builder::designs()[picked];
            let kinds: Vec<&str> = design.things.iter().map(|(kind, _)| *kind).collect();
            house_builder::quality(&kinds, design.coats.len())
        }
        None => house_builder::quality(&[], 0),
    }
}

/// Everyone to the house on `plot`, to rate it.
fn visit(game: &mut Game, plot: usize, bodies: &mut Whereabouts, orbit: &mut OrbitCamera) {
    for (seat, &body) in game.bodies.iter().enumerate() {
        lobby::send(bodies, orbit, body, Venue::Plot(plot as u8), seat);
    }
    game.mine = None;
    game.stage = Stage::Visit {
        plot,
        left: VISIT_SECS,
    };
}

/// Adds up the stars the house on `plot` was given: yours, if you gave any,
/// and the computer's players', each by what it sees there ([`quality_of`]),
/// thrown afresh for each of them (`roundtown_net::builder::stars`; at
/// random until 2026-11-29). Nobody rates their own house.
fn tally(game: &mut Game, plot: usize, bag: &Bag) {
    let mine = game.mine.take();
    let quality = quality_of(game, plot, bag);
    for (seat, member) in game.seats.iter().enumerate() {
        let stars = if seat == plot {
            0
        } else if seat == game.me {
            mine.unwrap_or(0)
        } else if member.ai {
            house_builder::stars(quality, fastrand::f32())
        } else {
            0
        };
        game.stars[plot] += u32::from(stars);
    }
}

// ------------------------------------------------------ the board, the stars

/// The board top centre: how many are in the room, then how long is left,
/// with a line under it saying what for.
fn spawn_board(commands: &mut Commands) {
    commands
        .spawn((
            InGame,
            Board,
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(hud::EDGE),
                left: Val::ZERO,
                right: Val::ZERO,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::VMin(1.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|board| {
            let colours = ui().colours;
            // Tapping the time left ends the wait, for trying the game out.
            board.spawn((
                AsksFor(Ask::Skip),
                TakesPress,
                Button,
                Node {
                    padding: UiRect::axes(Val::VMin(3.5), Val::VMin(0.8)),
                    border_radius: BorderRadius::all(Val::VMin(3.0)),
                    ..default()
                },
                BackgroundColor(colours.panel),
                Fill {
                    idle: colours.panel,
                    lit: colours.panel_lit,
                },
                children![(BoardText, hud::words("", BOARD_TEXT, colours.text))],
            ));
            board.spawn((BoardCaption, hud::words("", CAPTION, colours.text)));
        });
}

/// Writes the count or the time on the board, and what it is for.
fn show_board(
    game: Option<Res<Game>>,
    mut boards: Query<&mut Visibility, With<Board>>,
    mut texts: Query<&mut Text, With<BoardText>>,
    mut captions: Query<(&mut Text, &mut TextFont), (With<BoardCaption>, Without<BoardText>)>,
) {
    let Some(game) = game else {
        return;
    };
    let ui = ui();
    let words = &ui.words.house_builder;
    let players = |count: usize| {
        fill(&words.players, &[("count", &count.to_string()), ("seats", &SEATS.to_string())])
    };
    let (big, small, size) = match game.stage {
        Stage::Queue { .. } => (players(game.seats.len()), words.waiting.clone(), CAPTION),
        // Found, every seat it will have taken: as many as there are (since
        // 2026-12-06, a game of two to eight people).
        Stage::Full { .. } => (
            fill(&words.players, &[("count", &game.seats.len().to_string()), ("seats", &game.seats.len().to_string())]),
            words.match_found.clone(),
            CAPTION,
        ),
        Stage::Build { left } => {
            let (theme, size) = game.theme.caption();
            (clock(left), theme, size)
        }
        Stage::Visit { plot, left } => (
            clock(left),
            format!(
                "{}, {} of {}",
                game.whose(plot),
                plot + 1,
                game.seats.len()
            ),
            CAPTION,
        ),
        // The results are up, over everything.
        Stage::Over { .. } => {
            for mut shown in &mut boards {
                shown.set_if_neq(Visibility::Hidden);
            }
            return;
        }
    };
    for mut shown in &mut boards {
        shown.set_if_neq(Visibility::Inherited);
    }
    for mut text in &mut texts {
        if text.0 != big {
            text.0.clone_from(&big);
        }
    }
    let size = FontSize::VMin(size);
    for (mut text, mut font) in &mut captions {
        if text.0 != small {
            text.0.clone_from(&small);
        }
        if font.font_size != size {
            font.font_size = size;
        }
    }
}

/// `4:59`: seconds left, rounded up, so that the last second reads `0:01`.
fn clock(left: f32) -> String {
    let seconds = left.max(0.0).ceil() as u32;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

/// The stars along the bottom of the screen, for rating the house being
/// visited.
fn spawn_rating(commands: &mut Commands, star: &StarImage) {
    commands
        .spawn((
            InGame,
            Rating,
            Node {
                position_type: PositionType::Absolute,
                bottom: Val::VMin(STARS_UP),
                left: Val::ZERO,
                right: Val::ZERO,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::VMin(1.2),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
        ))
        .with_children(|rating| {
            let colours = ui().colours;
            rating.spawn((RatingCaption, hud::words("", CAPTION, colours.text)));
            rating
                .spawn((
                    StarRow,
                    Node {
                        column_gap: Val::VMin(STAR_GAP),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|row| {
                    for stars in 1..=MOST_STARS {
                        row.spawn((
                            StarButton(stars),
                            AsksFor(Ask::Rate(stars)),
                            TakesPress,
                            Button,
                            Node {
                                width: Val::VMin(STAR),
                                height: Val::VMin(STAR),
                                ..default()
                            },
                            ImageNode::new(star.0.clone()).with_color(colours.house_builder.star_off),
                        ));
                    }
                });
        });
}

/// Shows the stars while a house is visited, lit up to the number you gave
/// it. At your own house there is nothing for you to give.
fn show_rating(
    game: Option<Res<Game>>,
    mut ratings: Query<&mut Visibility, (With<Rating>, Without<StarRow>)>,
    mut rows: Query<&mut Visibility, (With<StarRow>, Without<Rating>)>,
    mut captions: Query<&mut Text, With<RatingCaption>>,
    mut stars: Query<(&StarButton, &mut ImageNode)>,
) {
    let Some(game) = game else {
        return;
    };
    let visiting = match game.stage {
        Stage::Visit { plot, .. } => Some(plot),
        _ => None,
    };
    for mut shown in &mut ratings {
        shown.set_if_neq(if visiting.is_some() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    let Some(plot) = visiting else {
        return;
    };
    let yours = plot == game.me;
    for mut shown in &mut rows {
        shown.set_if_neq(if yours {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
    }
    let ui = ui();
    let caption = if yours {
        &ui.words.house_builder.being_rated
    } else {
        &ui.words.house_builder.rate
    };
    for mut text in &mut captions {
        if &text.0 != caption {
            text.0.clone_from(caption);
        }
    }
    let given = game.mine.unwrap_or(0);
    for (star, mut image) in &mut stars {
        let colour = if star.0 <= given {
            ui.colours.gold
        } else {
            ui.colours.house_builder.star_off
        };
        if image.color != colour {
            image.color = colour;
        }
    }
}

/// Lights a button up while it is under the pointer or held.
fn light_buttons(
    mut buttons: Query<(&Interaction, &Fill, &mut BackgroundColor), Changed<Interaction>>,
) {
    for (interaction, fill, mut colour) in &mut buttons {
        colour.set_if_neq(BackgroundColor(match interaction {
            Interaction::None => fill.idle,
            Interaction::Hovered | Interaction::Pressed => fill.lit,
        }));
    }
}

// ------------------------------------------------------------- the results

/// How far out past the right edge of the screen the results start, to slide
/// in from: their width, and the gap they keep from the edge.
const SLIDE_FROM: f32 = RESULTS_WIDTH + hud::EDGE;

/// The results, down the right of the screen once the game is over: how you
/// came, everyone in the order they came with their stars and what their
/// place paid, how long until you are back in the town, and Exit or Play
/// again. Not a dialog: the world goes on round them, you walk and jump as
/// ever, and only a press on them is theirs. They slide in from the edge of
/// the screen ([`slide_in`]), and go with the game.
fn spawn_results(
    commands: &mut Commands,
    assets: &AssetServer,
    star: &StarImage,
    game: &Game,
    order: &[usize; SEATS],
    affordable: bool,
    vmin: f32,
) {
    let ui = ui();
    let (colours, words) = (ui.colours, &ui.words.house_builder);
    // The game's own builders, two to eight of them (since 2026-12-06).
    let seats = game.seats.len().clamp(1, SEATS);
    let quit = match game.stage {
        Stage::Over { quit, .. } => quit,
        _ => 0,
    };
    let order = &order[..seats];
    let place = order.iter().position(|&plot| plot == game.me).unwrap_or(0);
    let title = match place {
        0 => words.you_won.clone(),
        _ => fill(&words.you_came, &[("place", &ordinal(place + 1))]),
    };
    let left = match game.stage {
        Stage::Over { left, .. } => left,
        _ => RESULTS_SECS,
    };
    let coin = assets.load(hud::COIN_ICON);
    commands
        .spawn((
            InGame,
            SlideIn(0.0),
            TakesPress,
            HidesNames,
            // Moved in from the right where a camera's hole or an iPhone's
            // island is there, as the bar across the top is (since
            // 2026-12-18: they reach down past half way, where an island
            // lies, and whose place paid what is on their right).
            crate::safe::KeepsClear,
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(hud::EDGE),
                right: Val::VMin(hud::EDGE),
                width: Val::VMin(RESULTS_WIDTH),
                flex_direction: FlexDirection::Column,
                row_gap: Val::VMin(RESULTS_GAP),
                padding: UiRect::all(Val::VMin(RESULTS_PAD)),
                border_radius: BorderRadius::all(Val::VMin(3.5)),
                ..default()
            },
            BackgroundColor(colours.house_builder.results),
            UiTransform::from_translation(Val2::new(Val::VMin(SLIDE_FROM), Val::ZERO)),
        ))
        .with_children(|panel| {
            panel.spawn(hud::words(title, RESULTS_TITLE, colours.gold));
            panel
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: Val::VMin(ROW_GAP),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|rows| {
                    for (place, &plot) in order.iter().enumerate() {
                        let yours = plot == game.me;
                        let name = match game.seats.get(plot) {
                            _ if yours => words.you.as_str(),
                            Some(seat) => seat.name.as_str(),
                            None => "",
                        };
                        let stars = game.stars[plot];
                        let paid = if left_it(quit, plot) { roundtown_net::table::LAST } else { prize(place, seats) };
                        standing(rows, place, name, stars, paid, yours, star, &coin, vmin);
                    }
                });
            panel.spawn((Countdown, label(back_in(left), COUNTDOWN_TEXT, colours.text_soft)));
            panel
                .spawn((
                    Node {
                        justify_content: JustifyContent::Center,
                        column_gap: Val::VMin(3.0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|choices| {
                    choices.spawn(exit_button());
                    choices.spawn(again_button(affordable));
                });
        });
}

/// One row of the results: the `place`, 0 for first, who came there, their
/// stars and what they were paid (`prize`: what the place pays in a game of
/// as many builders, or to whoever left before the end what last place
/// loses, since later on 2026-12-06, when nothing is paid to join and last
/// place loses 100; nothing earlier that day). The first three places are
/// on medals, gold, silver and bronze, in bold. Yours is lit up.
#[allow(clippy::too_many_arguments)]
fn standing(
    rows: &mut ChildSpawnerCommands,
    place: usize,
    name: &str,
    stars: u32,
    prize: i32,
    yours: bool,
    star: &StarImage,
    coin: &Handle<Image>,
    vmin: f32,
) {
    let colours = ui().colours;
    let medal = match place {
        0 => Some(colours.gold),
        1 => Some(colours.house_builder.silver),
        2 => Some(colours.house_builder.bronze),
        _ => None,
    };
    rows.spawn((
        Node {
            height: Val::VMin(ROW),
            align_items: AlignItems::Center,
            column_gap: Val::VMin(1.2),
            padding: UiRect::horizontal(Val::VMin(1.0)),
            border_radius: BorderRadius::all(Val::VMin(ROW * 0.5)),
            ..default()
        },
        BackgroundColor(if yours {
            colours.house_builder.your_row
        } else {
            colours.house_builder.row
        }),
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        row.spawn((
            Node {
                width: Val::VMin(MEDAL),
                height: Val::VMin(MEDAL),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::Percent(50.0)),
                ..default()
            },
            BackgroundColor(medal.unwrap_or(Color::NONE)),
            Pickable::IGNORE,
        ))
        .with_children(|disc| {
            let number = (place + 1).to_string();
            if medal.is_some() {
                // Drawn again a hair to the side, which thickens every
                // stroke: the built-in font has no bold of its own.
                disc.spawn((
                    cell(number, MEDAL_TEXT, colours.on_gold),
                    TextShadow {
                        offset: Vec2::new(BOLDEN * vmin, 0.0),
                        color: colours.on_gold,
                    },
                ));
            } else {
                disc.spawn(cell(number, ROW_TEXT, colours.text_soft));
            }
        });
        // A name too long for its room is cut off at the edge of it.
        row.spawn((
            Node {
                flex_grow: 1.0,
                min_width: Val::ZERO,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child(cell(name, ROW_TEXT, colours.text));
        row.spawn(column(STARS_COLUMN)).with_children(|column| {
            column.spawn(cell(stars.to_string(), ROW_TEXT, colours.text));
            column.spawn(icon(star.0.clone(), colours.gold));
        });
        let (ink, tint) = if prize > 0 {
            (colours.gold, colours.text)
        } else {
            (colours.house_builder.no_prize, colours.house_builder.no_prize)
        };
        row.spawn(column(PRIZE_COLUMN)).with_children(|column| {
            column.spawn(cell(hud::gained(prize), ROW_TEXT, ink));
            column.spawn(icon(coin.clone(), tint));
        });
    });
}

/// One of the columns a row of the results ends in, `width` wide: a number
/// and its picture, against the right of it, so that the numbers in every row
/// end in line.
fn column(width: f32) -> impl Bundle {
    (
        Node {
            width: Val::VMin(width),
            flex_shrink: 0.0,
            justify_content: JustifyContent::FlexEnd,
            align_items: AlignItems::Center,
            column_gap: Val::VMin(0.5),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// A star or a coin after a number in a row of the results.
fn icon(image: Handle<Image>, tint: Color) -> impl Bundle {
    (
        ImageNode::new(image).with_color(tint),
        Node {
            width: Val::VMin(ROW_ICON),
            height: Val::VMin(ROW_ICON),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// Words in a row of the results, on one line.
fn cell(text: impl Into<String>, size_vmin: f32, colour: Color) -> impl Bundle {
    (
        Text::new(text),
        crate::font::sized(size_vmin),
        TextColor(colour),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    )
}

/// `Back to the town in 0:12`.
fn back_in(left: f32) -> String {
    fill(&ui().words.house_builder.back_in, &[("time", &clock(left))])
}

/// Exit, on the results: back to the town now, rather than once they are
/// over.
fn exit_button() -> impl Bundle {
    let ui = ui();
    let colours = ui.colours;
    (
        AsksFor(Ask::Leave),
        TakesPress,
        Button,
        Node {
            width: Val::VMin(EXIT_WIDTH),
            height: Val::VMin(RESULTS_BUTTON),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(RESULTS_BUTTON * 0.5)),
            ..default()
        },
        BackgroundColor(colours.quiet),
        Fill {
            idle: colours.quiet,
            lit: colours.quiet_lit,
        },
        children![label(ui.words.house_builder.exit.clone(), RESULTS_BUTTON_TEXT, colours.text)],
    )
}

/// Play again, on the results, with what it costs under its name. It shows
/// whether you can pay for it ([`again_look`]), and goes on showing it as
/// that changes ([`show_results`]).
fn again_button(able: bool) -> impl Bundle {
    let (fill, ink, price_ink, price) = again_look(able);
    (
        PlayAgain(able),
        AsksFor(Ask::Join),
        TakesPress,
        Button,
        Node {
            width: Val::VMin(AGAIN_WIDTH),
            height: Val::VMin(RESULTS_BUTTON),
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(RESULTS_BUTTON * 0.5)),
            ..default()
        },
        BackgroundColor(fill.idle),
        fill,
        children![
            label(ui().words.house_builder.play_again.clone(), RESULTS_BUTTON_TEXT, ink),
            (AgainPrice, label(price, AGAIN_PRICE_TEXT, price_ink)),
        ],
    )
}

/// How Play again looks — its fill, its name's colour, and the line under it,
/// in its colour — when you can pay for it, gold, and when you cannot, greyed
/// out, saying what it needs in the colour of a warning. Free, it says so
/// (since 2026-12-06, when no game costs anything to join: `words.games.free`).
fn again_look(able: bool) -> (Fill, Color, Color, String) {
    let ui = ui();
    let (colours, words) = (ui.colours, &ui.words.house_builder);
    let coins = hud::money(ENTRY);
    if able {
        let button = Fill {
            idle: colours.gold,
            lit: colours.gold_lit,
        };
        let price = if ENTRY == 0 { ui.words.games.free.clone() } else { fill(&words.price, &[("coins", &coins)]) };
        (button, colours.on_gold, colours.on_gold, price)
    } else {
        let button = Fill {
            idle: colours.off,
            lit: colours.off,
        };
        let price = fill(&words.need_coins, &[("coins", &coins)]);
        (button, colours.off_text, colours.warn, price)
    }
}

/// Counts the results down, and lights Play again up once you can pay for it,
/// or greys it out once you cannot.
fn show_results(
    game: Option<Res<Game>>,
    me: Query<&Balance, With<Player>>,
    mut countdowns: Query<&mut Text, With<Countdown>>,
    mut agains: Query<(&mut PlayAgain, &mut Fill, &mut BackgroundColor, &Children)>,
    mut lines: Query<(&mut Text, &mut TextColor, Has<AgainPrice>), Without<Countdown>>,
) {
    let Some(Stage::Over { left, .. }) = game.map(|game| game.stage) else {
        return;
    };
    let line = back_in(left);
    for mut text in &mut countdowns {
        if text.0 != line {
            text.0.clone_from(&line);
        }
    }
    let able = me.single().is_ok_and(|balance| balance.0 >= ENTRY);
    for (mut again, mut fill, mut colour, children) in &mut agains {
        if again.0 == able {
            continue;
        }
        again.0 = able;
        let (look, ink, price_ink, price) = again_look(able);
        *fill = look;
        colour.0 = look.idle;
        let mut words = lines.iter_many_mut(children);
        while let Some((mut text, mut text_colour, is_price)) = words.fetch_next() {
            if is_price {
                text.0.clone_from(&price);
                text_colour.0 = price_ink;
            } else {
                text_colour.0 = ink;
            }
        }
    }
}

/// Slides the results in from the right edge of the screen as they come up,
/// slowing as they arrive. Once in, they are left alone.
fn slide_in(
    time: Res<Time>,
    mut panels: Query<(Entity, &mut SlideIn, &mut UiTransform)>,
    mut commands: Commands,
) {
    for (panel, mut slide, mut place) in &mut panels {
        slide.0 += time.delta_secs();
        let done = (slide.0 / SLIDE_SECS).min(1.0);
        let out = SLIDE_FROM * (1.0 - done).powi(3);
        place.set_if_neq(UiTransform::from_translation(Val2::new(
            Val::VMin(out),
            Val::ZERO,
        )));
        if done >= 1.0 {
            commands.entity(panel).remove::<SlideIn>();
        }
    }
}

/// A hundredth of the short side of the window, in logical pixels: what a
/// size in `Val::VMin` comes to.
fn vmin(windows: &Query<&Window>) -> f32 {
    windows
        .single()
        .map_or(7.2, |window| window.width().min(window.height()) / 100.0)
}

// ---------------------------------------------------------------- dialogs

// (Until 2026-11-14 every dialog in the game was made here, `dimmed`: a
// black box in the middle of the dimmed screen, with `choices` for the row
// of buttons at its foot. The last of them, the settings' two and the game
// selector, are windows now, drawn as the friends' panel is: `window`.)

/// Plain words, for a button or a dialog, which have a colour of their own
/// behind them and need no shadow to read.
pub(crate) fn label(text: impl Into<String>, size_vmin: f32, colour: Color) -> impl Bundle {
    (
        Text::new(text),
        crate::font::sized(size_vmin),
        TextColor(colour),
        TextLayout::justify(Justify::Center),
        Pickable::IGNORE,
    )
}

/// `1st`, `2nd`, `3rd`, `4th`: only ever up to eighth.
fn ordinal(place: usize) -> String {
    let suffix = match place {
        1 => "st",
        2 => "nd",
        3 => "rd",
        _ => "th",
    };
    format!("{place}{suffix}")
}

// ---------------------------------------------------------------- the star

fn draw_star(mut images: ResMut<Assets<Image>>, mut commands: Commands) {
    commands.insert_resource(StarImage(images.add(star_image())));
}

/// A five-pointed star, white on clear, for the rating buttons to tint: gold
/// for the stars given, pale for the rest. Drawn here because the built-in
/// font has no star in it, and edged by how far each pixel is from it, so that
/// it is smooth at whatever size a screen shows it.
fn star_image() -> Image {
    const SIZE: u32 = 192;
    /// How far the points reach from the middle, as a share of half the image.
    const REACH: f32 = 0.96;
    /// How far in the notches between the points come, as a share of the
    /// points' reach: fuller than a drawn star's 0.38, to suit the round town.
    const NOTCH: f32 = 0.5;
    /// How much every corner is rounded off, as a share of the reach.
    const ROUND: f32 = 0.1;
    let half = SIZE as f32 * 0.5;
    let reach = half * REACH;
    let round = reach * ROUND;
    // The points below reach less far down than the one on top reaches up, so
    // the star is lowered by half the difference to sit in the middle.
    let lower = reach * (1.0 - 36f32.to_radians().cos()) * 0.5;
    let mut data = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for row in 0..SIZE {
        for column in 0..SIZE {
            // From the middle, in pixels, with y up.
            let at = Vec2::new(
                column as f32 + 0.5 - half,
                half - (row as f32 + 0.5) + lower,
            );
            let outside = star_distance(at, reach - round, NOTCH) - round;
            let cover = (0.5 - outside).clamp(0.0, 1.0);
            data.extend_from_slice(&[255, 255, 255, (cover * 255.0).round() as u8]);
        }
    }
    Image::new(
        Extent3d {
            width: SIZE,
            height: SIZE,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        data,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

/// How far `at` is from the edge of a five-pointed star round the origin, one
/// point straight up, whose points reach `reach` out and whose notches come
/// `notch` of the way in: less than nothing inside it. Inigo Quilez's
/// `sdStar5`.
fn star_distance(at: Vec2, reach: f32, notch: f32) -> f32 {
    const K1: Vec2 = Vec2::new(0.809_017, -0.587_785);
    const K2: Vec2 = Vec2::new(-0.809_017, -0.587_785);
    let mut p = Vec2::new(at.x.abs(), at.y);
    p -= 2.0 * K1.dot(p).max(0.0) * K1;
    p -= 2.0 * K2.dot(p).max(0.0) * K2;
    p.x = p.x.abs();
    p.y -= reach;
    let edge = notch * Vec2::new(-K1.y, K1.x) - Vec2::Y;
    let along = (p.dot(edge) / edge.dot(edge)).clamp(0.0, reach);
    (p - edge * along).length() * (p.y * edge.x - p.x * edge.y).signum()
}
