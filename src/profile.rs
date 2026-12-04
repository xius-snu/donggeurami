//! Your profile (since 2026-11-30; Hajun: "make the profile tab according to
//! the profiletabdesign1~3.png. this panel should popup when u just tap your
//! name in the top left corner. everyone should have the Newcomer title by
//! default"): a window, drawn as the friends' panel is (`window`), that a tap
//! on your name on its plate top left brings up in the town.
//!
//! **As Hajun drew it**: the window of the friends' panel's size, the bare
//! white cross in its corner; down its middle the disc with your picture and
//! the dot that says you are online, your name with its tag under it, and
//! under that **your title** on a plate of the title's own colour, with a
//! pencil beside it; and from the left under those, "Balance:" and your
//! coins.
//!
//! **Under your coins is your house** (since 2026-12-04; Hajun: "move the
//! social->home->personal my house info page from there to under the
//! balance in your profile page"): "My House:", written as "Balance:" is;
//! its six stats, a card each in a row (what stands on it is worth, how
//! many things that is, its visitors ever and in the past week, how many
//! ratings and their stars on average); and under them "Ratings (n)" and
//! its ratings, the newest first, in a list that is flicked (`flick`). It
//! is the page the friends' panel's third tab had until then, drawn with
//! the same pieces (`friends::house`), that tab being the houses' board
//! alone since. All of it is the server's: asked for each time the window
//! opens ([`ask_house`], `house::Ask::Stats`), drawn as it comes
//! ([`MyHouse`]), what was last said standing there meanwhile; offline, a
//! line in its place.
//!
//! **Titles**: everyone wears Newcomer, on a grey plate, until they choose
//! another. The pencil brings up "Choose your title" under it (Hajun's
//! second picture): every title you have, one to a row with a round button
//! beside it, the one you wear filled; a tap on another wears it, on its
//! own plate (his third picture: "S1 Bridge Wars Top 25" on a dark red),
//! and the box goes; its cross takes it away too. The seasons' titles are
//! the server's to give (`assets/ranks/ranksystem.txt`).
//!
//! **Your rank in each game is a title too** (since 2026-12-03; Hajun:
//! "make it so u automatically have player titles of the minigame's ranks
//! after you atleast play 1 game of that like "Bronze Bridge Wars" or
//! "Grandmaster Bridge Wars". and for each rank title, the color of that
//! box should be similar to the rank, so "Gold Bridge Wars" should be white
//! text but box color Gold. its like in a minecraft server, how the premium
//! rank title looks kind of vibe"): one for each rated game you have played
//! a game of this season, **at the tier you are at now**, going up and down
//! with it (mine: one that moves, not one kept for each tier reached), on a
//! plate of the main colour of that tier's badge (`colours.rank`).
//!
//! **What you wear is seen by everyone in your channel of the town, under
//! your name over your head** (`tags`; Hajun: "in the main lobby, make it
//! so your in-map nametag, right below it has the same box color as the
//! title box in your profile page, with the selected title that is visible
//! to other players"). Which title you chose is kept on this device
//! ([`FILE`]; mine: nothing new is kept by the server), said to the server
//! as the device comes online and as you choose another ([`say`],
//! `rank::Ask::Wear`), which tells everyone in your channel whose app asks
//! ([`Wearers`], `rank::Tell::Wears`); whoever says nothing wears Newcomer.
//!
//! While it is up it is a dialog ([`DialogUp`]): you stand still, and
//! presses are its own. Its cross, a tap anywhere off it, or on desktop
//! `Escape`, shuts it. Its words and colours are `assets/ui.ron`'s
//! (`words.profile`, `colours.profile`, and the windows' own); its sizes
//! are here, as shares of the short side of the screen, off Hajun's
//! pictures (874 by 402, so a share is four of their pixels).

use std::collections::HashMap;

use bevy::prelude::*;
use roundtown_net::house::{Ask as HouseAsk, Stats, Tell as HouseTell};
use roundtown_net::rank::Worn;
use roundtown_net::{Ask, Tell};

use crate::Player;
use crate::builder::{DIALOG_LAYER, StarImage};
use crate::flick;
use crate::friends::house as page;
use crate::hud::{self, DialogUp, TakesPress, YourName, YourTag};
use crate::lobby::Balance;
use crate::net::Online;
use crate::rank::{self, Ranked};
use crate::ui::{UiChanged, fill, ui};
use crate::window;

/// Where the title you chose is kept, beside the profile.
const FILE: &str = "title.json";

/// Sizes, as shares of the short side of the screen, off Hajun's pictures:
/// the room over the disc with your picture, the disc; the gap under it and
/// your name's words; the gap under that, the title's plate (at the least as
/// wide as Newcomer's, and the room round its word), its word, and the
/// pencil and its gap from the plate; the gap under the plate, the room in
/// from the left of the balance's row, its words and the coin's picture,
/// and the gaps either side of the coin.
const TOP: f32 = 1.1;
const AVATAR: f32 = 8.0;
const NAME_GAP: f32 = 1.5;
const NAME: f32 = 2.85;
const TITLE_GAP: f32 = 0.75;
const PLATE_WIDTH: f32 = 18.0;
const PLATE_HEIGHT: f32 = 4.0;
const PLATE_PAD: f32 = 2.4;
const PLATE_ROUNDED: f32 = 0.5;
const TITLE: f32 = 2.4;
const PENCIL: f32 = 3.8;
const PENCIL_GAP: f32 = 1.2;
/// How full the pencil is, in shares of half its picture (the settings'
/// is 0.17): Hajun drew a solid one.
const PENCIL_SHAFT: f32 = 0.27;
const BALANCE_GAP: f32 = 0.5;
const BALANCE_IN: f32 = 1.1;
const BALANCE: f32 = 2.7;
const COIN: f32 = 2.5;
const COIN_BEFORE: f32 = 2.4;
const COIN_AFTER: f32 = 1.4;
/// Your house, under your coins (mine, to go with what Hajun drew over
/// it): the gap over "My House:", which is written as "Balance:" is and as
/// far in; the gap between it and its cards (`friends::house`'s, as tall
/// as they are there); the gap over the list of its ratings; how tall the
/// line of "Ratings (n)" at the list's top is; and the gap over the line
/// that stands for all of it offline or until the server has said, and
/// that line's words.
const HOUSE_GAP: f32 = 1.0;
const CARDS_GAP: f32 = 0.9;
const RATINGS_GAP: f32 = 0.8;
const RATINGS_LINE: f32 = 4.6;
const HOUSE_NOTE_GAP: f32 = 1.2;
const HOUSE_NOTE: f32 = 2.5;
/// The box that chooses a title: how far down the window its top is (just
/// over the bottom of the title's plate, as Hajun drew it), how wide it is,
/// the room inside it, its heading's words, its cross, a row and its round
/// button and the dot in it, the row's words, and how far in the rows are
/// from the heading.
const CHOOSE_DOWN: f32 = 21.0;
const CHOOSE_WIDTH: f32 = 41.0;
const CHOOSE_PAD: f32 = 2.0;
const CHOOSE_HEADING: f32 = 2.45;
/// The box's cross, as big as Hajun drew it, and how far its middle is in
/// from the box's right edge and down from its top.
const CHOOSE_CROSS: f32 = 7.0;
const CROSS_IN: f32 = 3.9;
const CROSS_DOWN: f32 = 3.4;
const CHOOSE_ROW: f32 = 4.5;
const RADIO: f32 = 2.5;
const RADIO_DOT: f32 = 1.2;
const RADIO_RING: f32 = 0.3;
const CHOOSE_WORDS: f32 = 2.4;
const CHOOSE_INDENT: f32 = 1.5;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Profile>()
        .insert_resource(Titles {
            worn: load().unwrap_or_default(),
            ..default()
        })
        .init_resource::<Wearers>()
        .init_resource::<MyHouse>()
        .add_observer(choose)
        .add_systems(Update, (gather, hook, keys, hear_house, redraw).chain())
        .add_systems(Update, (keep, say, hear, ask_house, remember_scroll));
}

/// A title worn under your name, on your profile and over your head in the
/// town (`roundtown_net::rank::Worn`, the same thing both sides know it
/// as). Everyone has Newcomer from the start (Hajun, 2026-11-30); a
/// season's for each game placed in that season, by the best tier reached
/// in it or a Top 100 place at its end, the server's to give as the season
/// closes (`rank`, since 2026-11-30): "S1 Bridge Wars Gold", "S1 Bridge
/// Wars Top 25"; and your rank in each rated game as it is now, once you
/// have played a game of it this season (since 2026-12-03): "Gold Bridge
/// Wars".
pub(crate) type Title = Worn;

/// What `title` says, as the file has it.
pub(crate) fn words(title: Title) -> String {
    let ui = ui();
    match title {
        Title::Newcomer => ui.words.profile.newcomer.clone(),
        Title::Season(title) => {
            let (season, game) = (title.season.to_string(), crate::games::name_of(title.game));
            match title.top {
                Some(top) => fill(&ui.words.rank.title_top, &[("season", season.as_str()), ("game", game.as_str()), ("top", top.to_string().as_str())]),
                None => fill(
                    &ui.words.rank.title_tier,
                    &[("season", season.as_str()), ("game", game.as_str()), ("tier", rank::tier_name(title.tier).as_str())],
                ),
            }
        }
        Title::Rank { game, tier } => fill(
            &ui.words.rank.title_rank,
            &[("tier", rank::tier_name(tier).as_str()), ("game", crate::games::name_of(game).as_str())],
        ),
    }
}

/// The colour of `title`'s plate: Newcomer's grey; a tier's, the main
/// colour of its badge (Hajun, 2026-12-03: "Gold Bridge Wars should be
/// white text but box color Gold ... match with the rank image's main
/// color"); a Top 100's dark red.
pub(crate) fn colour(title: Title) -> Color {
    match title {
        Title::Newcomer => ui().colours.profile.newcomer,
        Title::Season(title) => rank::plate_colour(title.tier, title.top.is_some()),
        Title::Rank { tier, .. } => rank::plate_colour(tier, false),
    }
}

/// Whether two titles are one to wear: your rank in a game is, whatever
/// tier each has it at, since it is worn at the tier you are at.
fn same(a: Title, b: Title) -> bool {
    match (a, b) {
        (Title::Rank { game: a, .. }, Title::Rank { game: b, .. }) => a == b,
        _ => a == b,
    }
}

/// The titles there are to wear of where someone stands, in the order the
/// box that chooses one has them: Newcomer; their rank in each rated game
/// they have played a game of this season, at the tier they are at
/// (`rank::rank_title`), in the selector's order; and the seasons', the
/// newest first.
fn owned(standings: &roundtown_net::rank::Standings) -> Vec<Title> {
    let ranks = standings.games.iter().filter_map(|standing| roundtown_net::rank::rank_title(standing.game, standing.sr, standing.games));
    let mut seasons: Vec<_> = standings.titles.clone();
    seasons.sort_by(|a, b| b.season.cmp(&a.season).then(roundtown_net::rank::number(a.game).cmp(&roundtown_net::rank::number(b.game))));
    std::iter::once(Title::Newcomer).chain(ranks).chain(seasons.into_iter().map(Title::Season)).collect()
}

/// The titles you have, as the server says where you stand (`rank`,
/// [`owned`]). Offline what you had is kept.
fn gather(ranked: Res<Ranked>, mut titles: ResMut<Titles>) {
    if !ranked.is_changed() {
        return;
    }
    let Some(standings) = &ranked.standings else {
        return;
    };
    let owned = owned(standings);
    if titles.owned != owned {
        titles.owned = owned;
    }
}

/// The titles you have, and the one you chose to wear, which is kept on
/// this device ([`FILE`]) and may be one you have not now (your rank in a
/// game before your first game of a new season, or before the server has
/// said where you stand): what you are seen in is [`Titles::wearing`].
#[derive(Resource)]
pub(crate) struct Titles {
    pub(crate) owned: Vec<Title>,
    pub(crate) worn: Title,
}

impl Default for Titles {
    fn default() -> Self {
        Self {
            owned: vec![Title::Newcomer],
            worn: Title::Newcomer,
        }
    }
}

impl Titles {
    /// The title you are seen in: the one you chose as you have it now,
    /// your rank in a game at the tier you are at; Newcomer if you have it
    /// no longer, or not yet.
    pub(crate) fn wearing(&self) -> Title {
        self.owned.iter().copied().find(|&owned| same(owned, self.worn)).unwrap_or_default()
    }
}

/// The title chosen on this device, as the file has it, if there is one
/// that reads.
fn load() -> Option<Title> {
    let path = crate::map::data_file(FILE)?;
    let text = std::fs::read_to_string(&path).ok()?;
    match serde_json::from_str::<Title>(&text) {
        Ok(title) => Some(title),
        Err(error) => {
            warn!("{} does not read ({error}): Newcomer", path.display());
            None
        }
    }
}

/// Keeps the title you chose for the next run, as you choose another:
/// written beside the file and renamed over it, as what you chose to hear
/// is (`sound`).
fn keep(titles: Res<Titles>, mut kept: Local<Option<Title>>) {
    if *kept == Some(titles.worn) {
        return;
    }
    // (As the app opens it is what the file had, or nothing chosen.)
    if kept.replace(titles.worn).is_none() {
        return;
    }
    let Some(path) = crate::map::data_file(FILE) else {
        return;
    };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_string(&titles.worn).map_err(std::io::Error::other))
        .and_then(|text| {
            let partial = path.with_extension("json.new");
            std::fs::write(&partial, text)?;
            std::fs::rename(&partial, &path)
        });
    if let Err(error) = written {
        warn!("could not keep {}: {error}", path.display());
    }
}

/// Says the title you chose to the server, as the device comes online and
/// as you choose another (`rank::Ask::Wear`): for everyone in your channel
/// of the town to see under your name, and to be told what they wear
/// ([`Wearers`]). Whether it is yours to wear, and at which tier your rank
/// in a game is worn, is the server's to say. A server from before drops
/// it.
fn say(online: Res<Online>, titles: Res<Titles>, mut said: Local<Option<Title>>, mut asks: MessageWriter<Ask>) {
    if !online.is() {
        if said.is_some() {
            *said = None;
        }
        return;
    }
    if *said != Some(titles.worn) {
        *said = Some(titles.worn);
        asks.write(Ask::Rank(roundtown_net::rank::Ask::Wear(titles.worn)));
    }
}

/// The title each of the people in your channel of the town wears under
/// their name, by their account, as the server last said
/// (`rank::Tell::Wears`): whoever is not in it wears Newcomer. Nobody's,
/// offline.
#[derive(Resource, Default)]
pub(crate) struct Wearers(HashMap<u64, Title>);

impl Wearers {
    /// What the person whose account is `who` wears.
    pub(crate) fn of(&self, who: u64) -> Title {
        self.0.get(&who).copied().unwrap_or_default()
    }
}

/// What the server says everyone in your channel wears: the whole channel
/// each time.
fn hear(mut tells: MessageReader<Tell>, online: Res<Online>, mut wearers: ResMut<Wearers>) {
    for tell in tells.read() {
        let Tell::Rank(roundtown_net::rank::Tell::Wears(wears)) = tell else {
            continue;
        };
        let now: HashMap<u64, Title> = wears.iter().map(|wearing| (wearing.who, wearing.title)).collect();
        if wearers.0 != now {
            wearers.0 = now;
        }
    }
    if !online.is() && !wearers.0.is_empty() {
        wearers.0.clear();
    }
}

/// Whether the window is up, whether the box that chooses a title is up over
/// it, and whether it is to be drawn again ([`redraw`]); the pencil, drawn
/// once; and how far the list of your house's ratings is scrolled, to draw
/// it there again.
#[derive(Resource, Default)]
struct Profile {
    open: bool,
    choosing: bool,
    dirty: bool,
    pencil: Handle<Image>,
    scrolled: f32,
}

/// The root of the window, over the whole screen.
#[derive(Component)]
struct ProfileDialog;

/// The list of your house's ratings, which scrolls.
#[derive(Component)]
struct Ratings;

/// Your house's stats and ratings, as the server last said them
/// (`house::Tell::Stats`, to [`ask_house`]'s asking, or to the friends'
/// panel's of your own row on the houses' board): none offline, nor until
/// it has said.
#[derive(Resource, Default)]
struct MyHouse(Option<Stats>);

/// Asks the server for your house's stats each time the window opens, and
/// should the connection come while it is up: it says them to whoever asks
/// and to nobody else, so what stands on the window is as old as its
/// opening.
fn ask_house(profile: Res<Profile>, online: Res<Online>, mut showing: Local<bool>, mut asks: MessageWriter<Ask>) {
    let shows = profile.open && online.is();
    if std::mem::replace(&mut *showing, shows) || !shows {
        return;
    }
    asks.write(Ask::House(HouseAsk::Stats(None)));
}

/// Keeps what the server says of your own house, written only as it
/// differs from what is kept, so that the window is drawn again for news
/// alone; and lets go of it offline, where nothing of it is known.
fn hear_house(mut tells: MessageReader<Tell>, online: Res<Online>, mut house: ResMut<MyHouse>) {
    let me = online.me().map(|me| me.id);
    for tell in tells.read() {
        if let Tell::House(HouseTell::Stats(stats)) = tell
            && Some(stats.who) == me
            && house.0.as_ref() != Some(stats)
        {
            house.0 = Some(stats.clone());
        }
    }
    if me.is_none() && house.0.is_some() {
        house.0 = None;
    }
}

/// Remembers how far the list of your house's ratings is scrolled, for
/// when the window is drawn again with it up (a title chosen, your coins
/// changed).
fn remember_scroll(lists: Query<&ScrollPosition, (With<Ratings>, Changed<ScrollPosition>)>, mut profile: ResMut<Profile>) {
    for at in &lists {
        if profile.scrolled != at.y {
            profile.scrolled = at.y;
        }
    }
}

/// What a press on one of the profile's buttons does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Choice {
    /// Your name, top left: open the window.
    Open,
    /// Its cross, or anywhere off it: shut it.
    Close,
    /// The pencil: choose a title.
    Titles,
    /// The box's cross: back to the window.
    Back,
    /// Wear this title.
    Wear(Title),
}

/// Your name's plate top left, as the town's bar puts it up (`hud`, afresh
/// as it is restyled): pressed, it opens your profile.
fn hook(plates: Query<Entity, Added<YourName>>, mut commands: Commands) {
    for plate in &plates {
        commands.entity(plate).insert((Choice::Open, TakesPress, Button, Pickable::default()));
    }
}

/// Everything the window is drawn from.
struct View<'a> {
    name: &'a str,
    tag: Option<u16>,
    online: bool,
    balance: u32,
    titles: &'a Titles,
    choosing: bool,
    pencil: Handle<Image>,
    /// Your house, as the server last said it, the star its ratings are
    /// drawn with, and how far their list was scrolled.
    house: Option<&'a Stats>,
    star: Option<Handle<Image>>,
    scrolled: f32,
}

/// Opens the window from your name, and goes on from there as its buttons
/// are pressed, for [`redraw`] to draw. Only what the press landed on, not
/// what the click passed up through on its way out, so that a tap on a row
/// is not also a tap off the window, which shuts it.
fn choose(
    click: On<Pointer<Click>>,
    choices: Query<&Choice>,
    mut titles: ResMut<Titles>,
    mut profile: ResMut<Profile>,
    mut up: ResMut<DialogUp>,
    dialogs: Query<Entity, With<ProfileDialog>>,
    mut commands: Commands,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    let Ok(&choice) = choices.get(click.entity) else {
        return;
    };
    match choice {
        Choice::Open => {
            // Only with nothing else up.
            if up.0 || profile.open {
                return;
            }
            up.0 = true;
            profile.open = true;
            profile.choosing = false;
            profile.scrolled = 0.0;
        }
        Choice::Close => {
            close(&mut commands, &mut profile, &mut up, &dialogs);
            return;
        }
        Choice::Titles => profile.choosing = true,
        Choice::Back => profile.choosing = false,
        Choice::Wear(title) => {
            if titles.owned.contains(&title) && !same(titles.worn, title) {
                titles.worn = title;
            }
            profile.choosing = false;
        }
    }
    profile.dirty = true;
}

/// On desktop, `Escape` takes the box down, and then the window.
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut profile: ResMut<Profile>,
    mut up: ResMut<DialogUp>,
    dialogs: Query<Entity, With<ProfileDialog>>,
    mut commands: Commands,
) {
    if !profile.open || !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }
    if profile.choosing {
        profile.choosing = false;
        profile.dirty = true;
        return;
    }
    close(&mut commands, &mut profile, &mut up, &dialogs);
}

/// Draws the window, as it is opened and as anything on it changes: what is
/// pressed on it, and while it is up, your balance, your tag, the
/// connection, what the server says of your house, and on desktop the
/// file's colours and words.
#[allow(clippy::too_many_arguments)]
fn redraw(
    changed: Res<UiChanged>,
    me: Query<(&Name, Ref<Balance>), With<Player>>,
    (tag, online, assets): (Res<YourTag>, Res<Online>, Res<AssetServer>),
    (house, star): (Res<MyHouse>, Option<Res<StarImage>>),
    mut images: ResMut<Assets<Image>>,
    titles: Res<Titles>,
    mut profile: ResMut<Profile>,
    dialogs: Query<Entity, With<ProfileDialog>>,
    mut commands: Commands,
) {
    if !profile.open {
        return;
    }
    let Ok((name, balance)) = me.single() else {
        return;
    };
    let stale = (changed.is_changed() && !changed.is_added())
        || balance.is_changed()
        || tag.is_changed()
        || online.is_changed()
        || titles.is_changed()
        || house.is_changed();
    if !profile.dirty && !stale {
        return;
    }
    profile.dirty = false;
    if profile.pencil == Handle::default() {
        profile.pencil = images.add(hud::pencil_of(PENCIL_SHAFT));
    }
    let view = View {
        name: name.as_str(),
        tag: tag.0,
        online: online.is(),
        balance: balance.0,
        titles: &titles,
        choosing: profile.choosing,
        pencil: profile.pencil.clone(),
        house: house.0.as_ref(),
        star: star.map(|star| star.0.clone()),
        scrolled: profile.scrolled,
    };
    take_down(&mut commands, &dialogs);
    window(&mut commands, &assets, &view);
}

/// Takes the window down, and the dialog with it.
fn close(commands: &mut Commands, profile: &mut Profile, up: &mut DialogUp, dialogs: &Query<Entity, With<ProfileDialog>>) {
    take_down(commands, dialogs);
    profile.open = false;
    profile.choosing = false;
    profile.dirty = false;
    profile.scrolled = 0.0;
    if up.0 {
        up.0 = false;
    }
}

fn take_down(commands: &mut Commands, dialogs: &Query<Entity, With<ProfileDialog>>) {
    for dialog in dialogs {
        commands.entity(dialog).despawn();
    }
}

/// The window as Hajun drew it, and the box that chooses a title over it if
/// it is up; its root over the whole screen, which shows nothing and shuts
/// the window at a tap.
fn window(commands: &mut Commands, assets: &AssetServer, view: &View) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.profile);
    let root = commands
        .spawn((
            ProfileDialog,
            Choice::Close,
            TakesPress,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(DIALOG_LAYER),
        ))
        .id();
    let panel = commands
        .spawn((
            ChildOf(root),
            window::pane(Node {
                width: Val::VMin(window::WIDTH),
                height: Val::VMin(window::HEIGHT),
                padding: UiRect::all(Val::VMin(window::PAD)),
                ..default()
            }),
        ))
        .id();
    commands.spawn((ChildOf(panel), window::cross(assets.load("icons/close.png"), Choice::Close)));
    // Down its middle: your picture, your name, your title.
    let middle = commands
        .spawn((
            ChildOf(panel),
            Node {
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                margin: UiRect::top(Val::VMin(TOP)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((ChildOf(middle), window::avatar(assets.load("icons/person.png"), AVATAR, view.online)));
    commands.spawn((
        ChildOf(middle),
        window::words(hud::on_the_plate(view.name, view.tag), NAME, colours.name),
        Node {
            margin: UiRect::top(Val::VMin(NAME_GAP)),
            ..default()
        },
    ));
    let worn = view.titles.wearing();
    let plate = commands
        .spawn((
            ChildOf(middle),
            Node {
                min_width: Val::VMin(PLATE_WIDTH),
                height: Val::VMin(PLATE_HEIGHT),
                padding: UiRect::horizontal(Val::VMin(PLATE_PAD)),
                margin: UiRect::top(Val::VMin(TITLE_GAP)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::VMin(PLATE_ROUNDED)),
                ..default()
            },
            BackgroundColor(colour(worn)),
            Pickable::IGNORE,
            children![window::words(words(worn), TITLE, ui.colours.profile.title_words)],
        ))
        .id();
    // The pencil, beside the plate, which stays in the middle.
    commands.spawn((
        ChildOf(plate),
        Choice::Titles,
        TakesPress,
        Button,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Percent(100.0),
            margin: UiRect::left(Val::VMin(PENCIL_GAP)),
            width: Val::VMin(PENCIL),
            height: Val::VMin(PENCIL),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            ..default()
        },
        BackgroundColor(Color::NONE),
        children![window::picture(view.pencil.clone(), Val::Percent(72.0), ui.colours.profile.pencil)],
    ));
    // From the left under those: your coins.
    commands.spawn((
        ChildOf(panel),
        Node {
            align_items: AlignItems::Center,
            margin: UiRect::new(Val::VMin(BALANCE_IN), Val::ZERO, Val::VMin(BALANCE_GAP), Val::ZERO),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![
            window::words(said.balance.clone(), BALANCE, colours.name),
            (
                ImageNode::new(assets.load(hud::COIN_ICON)),
                Node {
                    width: Val::VMin(COIN),
                    height: Val::VMin(COIN),
                    margin: UiRect::new(Val::VMin(COIN_BEFORE), Val::VMin(COIN_AFTER), Val::ZERO, Val::ZERO),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ),
            window::words(hud::money(view.balance), BALANCE, colours.name),
        ],
    ));
    my_house(commands, assets, panel, view);
    if view.choosing {
        chooser(commands, assets, panel, view.titles);
    }
}

/// Your house, under your coins (Hajun, 2026-12-04, moving it here from the
/// friends' panel): "My House:", written as "Balance:" over it is and as
/// far in; its six stats, a card each (`friends::house::cards`); and what
/// is left of the window a list of its ratings under "Ratings (n)", the
/// newest first, flicked as the bag's lists are. Offline, where nothing of
/// it is known, and until the server has said, a line in their place.
fn my_house(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.house);
    commands.spawn((
        ChildOf(panel),
        window::words(said.my_house.clone(), BALANCE, colours.name),
        Node {
            margin: UiRect::new(Val::VMin(BALANCE_IN), Val::ZERO, Val::VMin(HOUSE_GAP), Val::ZERO),
            flex_shrink: 0.0,
            ..default()
        },
    ));
    let Some(stats) = view.house else {
        let line = if view.online { said.waiting.clone() } else { ui.words.profile.house_offline.clone() };
        commands.spawn((
            ChildOf(panel),
            window::words(line, HOUSE_NOTE, colours.status),
            Node {
                margin: UiRect::new(Val::VMin(BALANCE_IN), Val::ZERO, Val::VMin(HOUSE_NOTE_GAP), Val::ZERO),
                flex_shrink: 0.0,
                ..default()
            },
        ));
        return;
    };
    page::cards(commands, assets, panel, view.star.as_ref(), stats, CARDS_GAP);
    let list = commands
        .spawn((
            ChildOf(panel),
            Ratings,
            Node {
                flex_grow: 1.0,
                flex_basis: Val::ZERO,
                min_height: Val::ZERO,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                margin: UiRect::top(Val::VMin(RATINGS_GAP)),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, view.scrolled)),
        ))
        .id();
    flick::flicked(&mut commands.entity(list));
    commands.spawn((
        ChildOf(list),
        Node {
            height: Val::VMin(RATINGS_LINE),
            align_items: AlignItems::Center,
            padding: UiRect::left(Val::VMin(BALANCE_IN)),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![window::words(page::ratings_heading(stats), BALANCE, colours.name)],
    ));
    page::rating_rows(commands, assets, list, view.star.as_ref(), stats);
}

/// How far down the window the box that chooses a title comes with `rows`
/// titles in it, and how many of them it shows: where Hajun drew it
/// ([`CHOOSE_DOWN`]) with as many as stand in the window from there, seven;
/// higher with more, so that its foot stays in the window; and no more
/// than stand in the window at all, eleven (the rest are not to be had
/// until the box is one that scrolls: nobody has so many before the third
/// season is over).
fn chooser_fit(rows: usize) -> (f32, usize) {
    let fixed = CHOOSE_PAD * 2.4 + CHOOSE_HEADING * 1.2 + 0.6;
    let room = window::HEIGHT - 2.0 * window::PAD - fixed;
    let shown = rows.min((room / CHOOSE_ROW) as usize);
    let tall = fixed + shown as f32 * CHOOSE_ROW;
    (CHOOSE_DOWN.min(window::HEIGHT - window::PAD - tall).max(window::PAD), shown)
}

/// The box that chooses a title (Hajun's second picture): "Choose your
/// title" and its cross along its top, and a row for each title you have,
/// a round button beside its words, filled for the one you wear. Under the
/// title's plate, over the window, which is not darkened round it.
fn chooser(commands: &mut Commands, assets: &AssetServer, panel: Entity, titles: &Titles) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.profile);
    let (down, shown) = chooser_fit(titles.owned.len());
    let wearing = titles.wearing();
    let row = commands
        .spawn((
            ChildOf(panel),
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(down),
                left: Val::ZERO,
                right: Val::ZERO,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let within = commands
        .spawn((
            ChildOf(row),
            TakesPress,
            Node {
                width: Val::VMin(CHOOSE_WIDTH),
                flex_direction: FlexDirection::Column,
                padding: UiRect::new(Val::VMin(CHOOSE_PAD), Val::VMin(CHOOSE_PAD), Val::VMin(CHOOSE_PAD), Val::VMin(CHOOSE_PAD * 1.4)),
                border_radius: BorderRadius::all(Val::VMin(window::ROUNDED * 0.5)),
                ..default()
            },
            BackgroundColor(colours.popup),
        ))
        .id();
    commands.spawn((
        ChildOf(within),
        window::words(said.choose_title.clone(), CHOOSE_HEADING, colours.name),
        Node {
            margin: UiRect::bottom(Val::VMin(0.6)),
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(within),
        window::cross_at(assets.load("icons/close.png"), Choice::Back, CHOOSE_CROSS, CROSS_IN, CROSS_DOWN),
    ));
    let radio = ui.colours.profile.radio;
    for &title in titles.owned.iter().take(shown) {
        let worn = title == wearing;
        commands.spawn((
            ChildOf(within),
            Choice::Wear(title),
            TakesPress,
            Button,
            Node {
                height: Val::VMin(CHOOSE_ROW),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.5),
                padding: UiRect::left(Val::VMin(CHOOSE_INDENT)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            children![
                (
                    Node {
                        width: Val::VMin(RADIO),
                        height: Val::VMin(RADIO),
                        border: UiRect::all(Val::VMin(RADIO_RING)),
                        border_radius: BorderRadius::all(Val::Percent(50.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        flex_shrink: 0.0,
                        ..default()
                    },
                    BorderColor::all(radio),
                    Pickable::IGNORE,
                    children![(
                        Node {
                            width: Val::VMin(RADIO_DOT),
                            height: Val::VMin(RADIO_DOT),
                            border_radius: BorderRadius::all(Val::Percent(50.0)),
                            ..default()
                        },
                        BackgroundColor(if worn { ui.colours.profile.radio_dot } else { Color::NONE }),
                        Pickable::IGNORE,
                    )],
                ),
                window::words(words(title), CHOOSE_WORDS, colours.name),
            ],
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everyone_wears_newcomer_to_begin_with_and_has_no_other_title_yet() {
        let titles = Titles::default();
        assert_eq!((titles.owned.as_slice(), titles.worn), (&[Title::Newcomer][..], Title::Newcomer));
        assert_eq!(titles.wearing(), Title::Newcomer);
        assert_eq!(words(Title::Newcomer), "Newcomer");
        // Nobody the server has said nothing of wears anything else.
        assert_eq!(Wearers::default().of(7), Title::Newcomer);
    }

    #[test]
    fn your_rank_in_a_game_is_a_title_from_its_first_game_at_the_tier_you_are_at_on_its_badge_s_colour() {
        use roundtown_net::Minigame;
        use roundtown_net::rank::{Standing, Standings, Tier, season_at};
        let standing = |game, sr, games| Standing {
            game,
            sr,
            placing: 0,
            games,
            top: None,
            group: None,
        };
        let season = roundtown_net::rank::Title {
            season: 1,
            game: Minigame::BridgeWars,
            tier: Tier::Diamond,
            top: Some(25),
        };
        let mut standings = Standings {
            season: season_at(1_796_040_000),
            games: vec![
                standing(Minigame::BridgeWars, Some(1120), 14),
                standing(Minigame::KnockOff, None, 0),
                standing(Minigame::HouseBuilder, Some(630), 1),
                standing(Minigame::BlendIn, None, 0),
            ],
            titles: vec![season],
        };
        // Hajun's: "after you atleast play 1 game of that like "Bronze
        // Bridge Wars"". Newcomer, then the ranks in the selector's order,
        // then the seasons'; none of a game never played.
        let gold = Title::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Gold,
        };
        let bronze = Title::Rank {
            game: Minigame::HouseBuilder,
            tier: Tier::Bronze,
        };
        assert_eq!(owned(&standings), [Title::Newcomer, gold, bronze, Title::Season(season)]);
        let (wars, homes) = (crate::games::name_of(Minigame::BridgeWars), crate::games::name_of(Minigame::HouseBuilder));
        assert_eq!((words(gold), words(bronze)), (format!("Gold {wars}"), format!("Bronze {homes}")));
        assert_eq!(words(Title::Season(season)), format!("S1 {wars} Top 25"));
        // Each on its tier's colour, white words on it; a season's the
        // same tier's, a Top 100's Hajun's dark red; and no two tiers'
        // alike, nor any Newcomer's grey.
        let colours = ui().colours;
        assert_eq!((colour(gold), colour(bronze)), (colours.rank.gold, colours.rank.bronze));
        assert_eq!(colour(Title::Season(season)), colours.rank.top);
        assert_eq!(colours.profile.title_words.to_srgba(), Srgba::WHITE);
        let tiers: Vec<Color> = Tier::ALL.iter().map(|&tier| rank::plate_colour(tier, false)).collect();
        for (at, one) in tiers.iter().enumerate() {
            assert_ne!(*one, colours.profile.newcomer);
            assert!(tiers.iter().skip(at + 1).all(|other| other != one), "{one:?}");
        }
        // What you chose is worn at the tier you are at: chosen at Gold,
        // and up to Platinum, it is Platinum's.
        let mut titles = Titles {
            owned: owned(&standings),
            worn: gold,
        };
        assert_eq!(titles.wearing(), gold);
        standings.games[0].sr = Some(1260);
        titles.owned = owned(&standings);
        let platinum = Title::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Platinum,
        };
        assert_eq!((titles.worn, titles.wearing()), (gold, platinum));
        assert_eq!(words(titles.wearing()), format!("Platinum {wars}"));
        // A new season, no game of it played yet: Newcomer until there is,
        // the choice kept.
        standings.games[0] = standing(Minigame::BridgeWars, None, 0);
        titles.owned = owned(&standings);
        assert_eq!((titles.worn, titles.wearing()), (gold, Title::Newcomer));
        standings.games[0] = standing(Minigame::BridgeWars, Some(630), 1);
        titles.owned = owned(&standings);
        assert_eq!(words(titles.wearing()), format!("Bronze {wars}"));
        // What is kept of the choice reads back as it was written.
        let kept = serde_json::to_string(&gold).unwrap();
        assert_eq!(serde_json::from_str::<Title>(&kept).unwrap(), gold);
    }

    #[test]
    fn the_box_that_chooses_a_title_stays_in_the_window_however_many_there_are() {
        let foot = |rows: usize| {
            let (down, shown) = chooser_fit(rows);
            (down, shown, down + CHOOSE_PAD * 2.4 + CHOOSE_HEADING * 1.2 + 0.6 + shown as f32 * CHOOSE_ROW)
        };
        // Where Hajun drew it with Newcomer and a rank in each of the four
        // rated games, and two more.
        for rows in 1..=7 {
            let (down, shown, foot) = foot(rows);
            assert_eq!((down, shown), (CHOOSE_DOWN, rows));
            assert!(foot <= window::HEIGHT - window::PAD + 1e-3, "{rows}: {foot}");
        }
        // Higher with more, and never more than stand in the window.
        for rows in 8..=40 {
            let (down, shown, foot) = foot(rows);
            assert!(down < CHOOSE_DOWN && down >= window::PAD, "{rows}: {down}");
            assert!(shown == rows.min(11) && foot <= window::HEIGHT - window::PAD + 1e-3, "{rows}: {shown}, {foot}");
        }
    }

    #[test]
    fn what_is_down_the_window_s_middle_and_the_box_over_it_fit_the_window() {
        // The middle, from the window's top: its room, the disc, your name
        // (its line a fifth again as tall as its words), the title's plate,
        // and the balance's row under them; then the box that chooses a
        // title with two titles in it, from where it comes down.
        let middle = window::PAD + TOP + AVATAR + NAME_GAP + NAME * 1.2 + TITLE_GAP + PLATE_HEIGHT;
        assert!((middle - 22.2).abs() < 0.5, "the plate's foot {middle}, Hajun's 22.1");
        assert!(middle + BALANCE_GAP + BALANCE * 1.2 < window::HEIGHT - window::PAD);
        let chooser = CHOOSE_DOWN + CHOOSE_PAD * 2.4 + CHOOSE_HEADING * 1.2 + 2.0 * CHOOSE_ROW;
        assert!(chooser < window::HEIGHT - window::PAD, "{chooser}");
        assert!(CHOOSE_DOWN < middle, "over the plate's foot, as Hajun drew it");
        // The pencil beside the plate stays in the window, whatever the title.
        assert!(PLATE_WIDTH * 0.5 + PENCIL_GAP + PENCIL < window::WIDTH * 0.5 - window::PAD);
    }

    #[test]
    fn your_house_stands_under_your_coins_with_room_for_a_rating_and_more() {
        // Down the window: the middle and your coins, as Hajun drew them;
        // then "My House:", its cards, and the list of its ratings in what
        // is left, which holds its heading, a whole rating and most of the
        // next, to be seen to go on.
        let coins = window::PAD + TOP + AVATAR + NAME_GAP + NAME * 1.2 + TITLE_GAP + PLATE_HEIGHT + BALANCE_GAP + BALANCE * 1.2;
        let cards = coins + HOUSE_GAP + BALANCE * 1.2 + CARDS_GAP + page::CARD_HIGH;
        let list = window::HEIGHT - window::PAD - (cards + RATINGS_GAP);
        assert!(list >= RATINGS_LINE + page::ROW_HIGH * 1.75, "{list} of the window left for the ratings");
        // The line that stands for it all offline is inside the window too.
        assert!(coins + HOUSE_GAP + BALANCE * 1.2 + HOUSE_NOTE_GAP + HOUSE_NOTE * 1.2 < window::HEIGHT - window::PAD);
        // The box that chooses a title comes down over it, on a ground of
        // its own that all but nothing shows through.
        assert!(CHOOSE_DOWN < cards);
        assert!(ui().colours.window.popup.alpha() > 0.9, "the cards would show through the box");
    }

    #[test]
    fn your_house_is_asked_for_as_the_window_opens_and_kept_as_the_server_says_it() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::Member;
        let me = Member {
            id: 7,
            name: "Hajooon".into(),
            look: "boy".into(),
            ai: false,
        };
        let stats = |who: u64, count: u32| Stats {
            who,
            name: "Hajooon".into(),
            tag: 5571,
            worth: 28_200,
            things: 12,
            visits: 40,
            visits_week: 9,
            count,
            sum: count * 8,
            ratings: Vec::new(),
        };
        let mut world = World::new();
        world.init_resource::<Profile>();
        world.init_resource::<MyHouse>();
        world.init_resource::<Messages<Ask>>();
        world.init_resource::<Messages<Tell>>();
        world.insert_resource(Online::default());
        // (Kept between its runs, as it is in the game: it asks as the
        // window comes to be shown, which it remembers.)
        let asking = world.register_system(ask_house);
        let asked = |world: &mut World| -> usize {
            world.run_system(asking).expect("asked");
            world
                .resource_mut::<Messages<Ask>>()
                .drain()
                .filter(|ask| matches!(ask, Ask::House(HouseAsk::Stats(None))))
                .count()
        };
        // Shut, nothing is asked; nor opened offline.
        assert_eq!(asked(&mut world), 0);
        world.resource_mut::<Profile>().open = true;
        assert_eq!(asked(&mut world), 0);
        // The connection comes with it up: asked once, and not again while
        // it stays up.
        world.insert_resource(Online::for_tests(me));
        assert_eq!(asked(&mut world), 1);
        assert_eq!(asked(&mut world), 0);
        // What the server says of your own house is kept; of someone
        // else's, looked at on the houses' board, not.
        let told = |world: &mut World, stats: Stats| {
            world.resource_mut::<Messages<Tell>>().write(Tell::House(HouseTell::Stats(stats)));
            world.run_system_once(hear_house).expect("heard");
            world.resource_mut::<Messages<Tell>>().clear();
        };
        told(&mut world, stats(9, 3));
        assert!(world.resource::<MyHouse>().0.is_none());
        told(&mut world, stats(7, 3));
        assert_eq!(world.resource::<MyHouse>().0.as_ref().map(|stats| stats.count), Some(3));
        // Shut and opened again, it is asked for again, what was said
        // standing there meanwhile.
        world.resource_mut::<Profile>().open = false;
        assert_eq!(asked(&mut world), 0);
        world.resource_mut::<Profile>().open = true;
        assert_eq!(asked(&mut world), 1);
        assert!(world.resource::<MyHouse>().0.is_some());
        told(&mut world, stats(7, 4));
        assert_eq!(world.resource::<MyHouse>().0.as_ref().map(|stats| stats.count), Some(4));
        // Offline nothing of it is known.
        world.insert_resource(Online::default());
        world.run_system_once(hear_house).expect("heard");
        assert!(world.resource::<MyHouse>().0.is_none());
    }
}
