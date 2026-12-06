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
//! **Your name has a pencil beside it too** (since 2026-12-06; Hajun,
//! 2026-12-05: "in the profile panel, next to ur username, put a pencil
//! icon too, and that should bring up the change username popup - rn that
//! option is in settings -> accounts. remove it from there and put it in ur
//! profile page"): it, or a tap on the name itself (mine, as his title's
//! plate is), brings up "Edit name" over the window, the box the Accounts
//! tab had (`settings::rename_box`; its row there turned off,
//! `settings::EDIT_NAME`), and Save makes the name yours everywhere as it
//! did (`settings::rename`): the rules of a name as they are, 2 to 16
//! widths, no swear word ("Pick another name.", Save grey).
//!
//! **Under your coins is your house** (since 2026-12-04; Hajun: "move the
//! social->home->personal my house info page from there to under the
//! balance in your profile page"): "My House:", written as "Balance:" is;
//! its stats, a card each in a row (what stands on it is worth, its
//! visitors ever and in the past week, its ratings' stars on average and
//! its Popularity, since 2026-12-06, where how many things stand on it and
//! how many ratings it has had were, `friends::house::COUNT_CARDS`); and
//! under them "Ratings (n)" and
//! its ratings, the newest first, in a list that is flicked (`flick`). It
//! is the page the friends' panel's third tab had until then, drawn with
//! the same pieces (`friends::house`), that tab being the houses' board
//! alone since. All of it is the server's: asked for each time the window
//! opens ([`ask_house`], `house::Ask::Stats`), drawn as it comes
//! ([`MyHouse`]), what was last said standing there meanwhile; offline, a
//! line in its place.
//!
//! **Titles**: everyone wears Newcomer, on a grey plate, until they choose
//! another. The pencil, or a tap on the plate itself (since 2026-12-06;
//! Hajun: "make it so tapping ur title also brings up the edit title popup,
//! not just pressing the edit button"), brings up "Choose your title" under
//! it (Hajun's second picture): every title you have, one to a row with a
//! round button beside it, the one you wear filled; a tap on another wears
//! it, on its own plate, and the box goes; its cross takes it away too.
//!
//! **The titles there are, beside Newcomer, are the seasons'** (since
//! 2026-12-06; Hajun, 2026-12-05: "at end of season, the top 100
//! leaderboard ppl get "S1 Top 2 Bridge Wars" and other ppl get sth like
//! "S1 Grandmaster Bridge Wars" sth like that. so remove the current title
//! thing where the title is based on the current rank - it should instead
//! only be given out at the end of season, as the rank that u finished
//! that season with for each minigame that u atleast played 1 game"): one
//! for each rated game you played a game of in a season, given by the
//! server as the season closes, every three days, and kept for good; on a
//! plate of the main colour of its tier's badge, or the Top 100's
//! (`colours.rank`; Hajun, 2026-12-03: ""Gold Bridge Wars" should be white
//! text but box color Gold. its like in a minecraft server, how the
//! premium rank title looks kind of vibe"). So the box that chooses one
//! **lists the newest season's first and is a list that scrolls**, flicked
//! as the bag's lists are (`flick`), a tap on a row choosing it and a drag
//! along them choosing nothing.
//!
//! **Your rank in a game as it is now was a title too**, from 2026-12-03
//! until then ("Gold Bridge Wars", going up and down with your rank):
//! turned off (`roundtown_net::rank::RANK_TITLES`), its words and its
//! plate kept behind the switch. Whoever chose one is seen in Newcomer
//! until they choose again, here and by the server.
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
use crate::builder::{DIALOG_LAYER, Fill, StarImage};
use crate::flick;
use crate::friends::house as page;
use crate::hud::{self, DialogUp, TakesPress, YourName, YourTag};
use crate::lobby::{Balance, Lobby};
use crate::net::Online;
use crate::rank::{self, Ranked};
use crate::settings;
use crate::signup::{self, NameBox, Save};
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
        .add_systems(Update, (gather, hook, keys, rename, hear_house, redraw, light_save).chain())
        .add_systems(Update, (keep, say, hear, ask_house, remember_scroll));
}

/// A title worn under your name, on your profile and over your head in the
/// town (`roundtown_net::rank::Worn`, the same thing both sides know it
/// as). Everyone has Newcomer from the start (Hajun, 2026-11-30); a
/// season's for each game played in that season, by the tier of the SR it
/// was ended on or the place in the Top 100 at its end, the server's to
/// give as the season closes (`rank`; as Hajun has them since 2026-12-06):
/// "S1 Grandmaster Bridge Wars", "S1 Top 2 Bridge Wars"; and, turned off
/// since that day (`rank::RANK_TITLES`), your rank in each rated game as
/// it is now: "Gold Bridge Wars".
pub(crate) type Title = Worn;

/// What `title` says, as the file has it: a season's by the selector's own
/// name for its game (`games::name_of`).
pub(crate) fn words(title: Title) -> String {
    let ui = ui();
    match title {
        Title::Newcomer => ui.words.profile.newcomer.clone(),
        Title::Season(title) => {
            let (season, game) = (title.season.to_string(), crate::games::name_of(title.game));
            match title.top {
                Some(place) => fill(&ui.words.rank.title_top, &[("season", season.as_str()), ("game", game.as_str()), ("place", place.to_string().as_str())]),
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

/// The colour of `title`'s plate: Newcomer's grey; a season's, the main
/// colour of its tier's badge (Hajun, 2026-12-03: "Gold Bridge Wars should
/// be white text but box color Gold ... match with the rank image's main
/// color"), or of the Top 100's badge for a place in it, a dark red.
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
/// box that chooses one has them: Newcomer; and the seasons', **the newest
/// season's first**, a season's in the selector's order of its games.
/// (Between them, while those are titles, `rank::RANK_TITLES`, off: their
/// rank in each rated game they have played a game of this season, at the
/// tier they are at.)
fn owned(standings: &roundtown_net::rank::Standings) -> Vec<Title> {
    let ranks = standings.games.iter().filter_map(|standing| roundtown_net::rank::rank_title(standing.game, standing.sr, standing.games));
    let place = |game| roundtown_net::rank::GAMES.iter().position(|&rated| rated == game);
    let mut seasons: Vec<_> = standings.titles.clone();
    seasons.sort_by(|a, b| b.season.cmp(&a.season).then(place(a.game).cmp(&place(b.game))));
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
/// this device ([`FILE`]) and may be one you have not now (before the
/// server has said where you stand; or your rank in a game, chosen while
/// that was a title): what you are seen in is [`Titles::wearing`].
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
    /// The title you are seen in: the one you chose, as you have it now;
    /// Newcomer if you have it no longer, or not yet.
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

/// Says the title you chose to the server, as the device comes online, as
/// you choose another, and **as the one you chose comes to be yours, or
/// stops being** (`rank::Ask::Wear`): for everyone in your channel of the
/// town to see under your name, and to be told what they wear
/// ([`Wearers`]). Whether it is yours to wear is the server's to say, as it
/// is asked: a title kept here that the server had not given you then (it
/// gives it at a season's end, and gave it again after its tables were
/// emptied, as in a run on this PC, 2026-12-06), said once and never again,
/// had you seen in it on your own profile and in Newcomer by everyone
/// else. A server from before drops it.
fn say(online: Res<Online>, titles: Res<Titles>, mut said: Local<Option<(Title, Title)>>, mut asks: MessageWriter<Ask>) {
    if !online.is() {
        if said.is_some() {
            *said = None;
        }
        return;
    }
    let now = (titles.worn, titles.wearing());
    if *said != Some(now) {
        *said = Some(now);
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
    /// What the person whose account is `who` wears, as it may be seen
    /// (`Worn::allowed`: nobody's rank in a game, while that is no title).
    pub(crate) fn of(&self, who: u64) -> Title {
        self.0.get(&who).copied().unwrap_or_default().allowed()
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
/// once; how far the list of your house's ratings is scrolled, and the
/// titles in the box, to draw each there again; and how far the press now
/// down in that box has gone from where it went down, at the most
/// ([`TAP_SLOP`]).
#[derive(Resource, Default)]
struct Profile {
    open: bool,
    choosing: bool,
    /// The box that changes your name is up over the window.
    renaming: bool,
    /// A press on one of the buttons to do with your name, to be acted on
    /// ([`rename`]).
    pressed: Option<Choice>,
    dirty: bool,
    pencil: Handle<Image>,
    scrolled: f32,
    picking: f32,
    dragged: f32,
}

/// The root of the window, over the whole screen.
#[derive(Component)]
struct ProfileDialog;

/// The list of your house's ratings, which scrolls.
#[derive(Component)]
struct Ratings;

/// The list of titles in the box that chooses one, which scrolls.
#[derive(Component)]
struct Choices;

/// How far a press on a title's row may go and still be a tap that chooses
/// it, in logical pixels: further, and it was a drag of the list, which
/// chooses nothing (the phone's own slop, `flick::SLOP`).
const TAP_SLOP: f32 = flick::SLOP;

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

/// Remembers how far the list of your house's ratings is scrolled, and the
/// titles in the box that chooses one, for when the window is drawn again
/// with them up (a title chosen, your coins changed).
#[allow(clippy::type_complexity)]
fn remember_scroll(
    lists: Query<(&ScrollPosition, Has<Choices>), (Or<(With<Ratings>, With<Choices>)>, Changed<ScrollPosition>)>,
    mut profile: ResMut<Profile>,
) {
    for (at, choices) in &lists {
        let kept = if choices { &mut profile.picking } else { &mut profile.scrolled };
        if *kept != at.y {
            *kept = at.y;
        }
    }
}

/// A press goes down in the box that chooses a title: it has gone nowhere
/// yet.
fn pressed(_: On<Pointer<Press>>, mut profile: ResMut<Profile>) {
    if profile.dragged != 0.0 {
        profile.dragged = 0.0;
    }
}

/// The press moves: how far it has been from where it went down, at the
/// most, for telling a tap on a row from a drag of the list ([`choose`]).
fn dragged(drag: On<Pointer<Drag>>, mut profile: ResMut<Profile>) {
    let gone = drag.distance.length();
    if gone > profile.dragged {
        profile.dragged = gone;
    }
}

/// What a press on one of the profile's buttons does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Choice {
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
    /// Your name, or the pencil beside it: change it.
    Rename,
    /// Make the name typed your name.
    SaveName,
    /// Keep the name you had: back to the window.
    CancelRename,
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
    /// How far the titles in the box that chooses one were scrolled.
    picking: f32,
    /// The box that changes your name is up, with what is typed in it so
    /// far, and whether that can be saved.
    renaming: bool,
    typed: &'a str,
    saves: bool,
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
    mut name_box: ResMut<NameBox>,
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
            profile.renaming = false;
            profile.scrolled = 0.0;
        }
        Choice::Close => {
            close(&mut commands, &mut profile, &mut name_box, &mut up, &dialogs);
            return;
        }
        // Done with your name's own things, with the keyboard's
        // ([`rename`]).
        Choice::Rename | Choice::SaveName | Choice::CancelRename => {
            profile.pressed = Some(choice);
            return;
        }
        Choice::Titles => {
            profile.choosing = true;
            profile.picking = 0.0;
            profile.dragged = 0.0;
        }
        Choice::Back => profile.choosing = false,
        Choice::Wear(title) => {
            // The list was dragged, and the press came up on the row it
            // went down on, which had gone along under it: no tap.
            if profile.dragged > TAP_SLOP {
                return;
            }
            if titles.owned.contains(&title) && !same(titles.worn, title) {
                titles.worn = title;
            }
            profile.choosing = false;
        }
    }
    profile.dirty = true;
}

/// On desktop, `Escape` takes the box down, the name kept as it was, and
/// then the window.
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut profile: ResMut<Profile>,
    mut name_box: ResMut<NameBox>,
    mut up: ResMut<DialogUp>,
    dialogs: Query<Entity, With<ProfileDialog>>,
    mut commands: Commands,
) {
    if !profile.open || !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }
    if profile.renaming {
        profile.pressed = Some(Choice::CancelRename);
        return;
    }
    if profile.choosing {
        profile.choosing = false;
        profile.dirty = true;
        return;
    }
    close(&mut commands, &mut profile, &mut name_box, &mut up, &dialogs);
}

/// The pencil by your name, or the name, Save and Cancel, and Enter in the
/// box: the box that changes your name up over the window, with your name
/// in it to go on from, and back to the window with the name changed
/// (`settings::rename`: everywhere, and the server told) or not. The
/// Accounts tab's own way with it, done here for the profile.
#[allow(clippy::too_many_arguments)]
fn rename(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut profile: ResMut<Profile>,
    mut name_box: ResMut<NameBox>,
    mut you: ResMut<signup::Profile>,
    mut lobby: ResMut<Lobby>,
    mut me: Query<(&mut Name, &mut WorldAssetRoot), With<Player>>,
    assets: Res<AssetServer>,
) {
    let mut choice = if profile.pressed.is_some() { profile.pressed.take() } else { None };
    if choice.is_none()
        && profile.renaming
        && (keyboard.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) || name_box.entered())
    {
        choice = Some(Choice::SaveName);
    }
    match choice {
        // (With the box that chooses a title up, which leaves the rest of
        // the window to be pressed: that box goes, and this comes up.)
        Some(Choice::Rename) if profile.open && !profile.renaming => {
            profile.choosing = false;
            profile.renaming = true;
            name_box.open(&you.name);
        }
        Some(Choice::SaveName) if profile.renaming => {
            if !settings::rename(&mut name_box, &mut you, &mut lobby, &mut me, &assets) {
                return;
            }
            profile.renaming = false;
        }
        Some(Choice::CancelRename) if profile.renaming => {
            name_box.close();
            profile.renaming = false;
        }
        _ => return,
    }
    profile.dirty = true;
}

/// Save in the box that changes your name green while what is typed is a
/// name, and grey while it is not (`settings::light_rename_save`).
fn light_save(
    profile: Res<Profile>,
    name_box: Res<NameBox>,
    mut saves: Query<(&mut Fill, &mut BackgroundColor, &Children), With<Save>>,
    mut labels: Query<&mut TextColor>,
) {
    if profile.renaming {
        settings::light_rename_save(&name_box, &mut saves, &mut labels);
    }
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
    (house, star, name_box): (Res<MyHouse>, Option<Res<StarImage>>, Res<NameBox>),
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
        picking: profile.picking,
        renaming: profile.renaming,
        typed: if profile.renaming && name_box.up() { name_box.text() } else { "" },
        saves: profile.renaming && name_box.name().is_some(),
    };
    take_down(&mut commands, &dialogs);
    window(&mut commands, &assets, &view);
}

/// Takes the window down, and the dialog with it, and the box that changes
/// your name if it was up, with what was being typed in it.
fn close(
    commands: &mut Commands,
    profile: &mut Profile,
    name_box: &mut NameBox,
    up: &mut DialogUp,
    dialogs: &Query<Entity, With<ProfileDialog>>,
) {
    take_down(commands, dialogs);
    if profile.renaming {
        name_box.close();
    }
    profile.open = false;
    profile.choosing = false;
    profile.renaming = false;
    profile.pressed = None;
    profile.dirty = false;
    profile.scrolled = 0.0;
    profile.picking = 0.0;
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
    // Your name, and the pencil beside it, a press on either of which
    // brings up the box that changes it (since 2026-12-06).
    let name = commands
        .spawn((
            ChildOf(middle),
            Choice::Rename,
            TakesPress,
            Button,
            Node {
                margin: UiRect::top(Val::VMin(NAME_GAP)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            children![window::words(hud::on_the_plate(view.name, view.tag), NAME, colours.name)],
        ))
        .id();
    pencil_beside(commands, name, Choice::Rename, view.pencil.clone());
    // Your title, and the pencil beside it, a press on either of which
    // brings up the box that chooses one (the plate since 2026-12-06).
    let worn = view.titles.wearing();
    let plate = commands
        .spawn((
            ChildOf(middle),
            Choice::Titles,
            TakesPress,
            Button,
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
            children![window::words(words(worn), TITLE, ui.colours.profile.title_words)],
        ))
        .id();
    pencil_beside(commands, plate, Choice::Titles, view.pencil.clone());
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
        chooser(commands, assets, panel, view);
    }
    if view.renaming {
        settings::rename_box(commands, panel, view.typed, view.saves, Choice::CancelRename, Choice::SaveName);
    }
}

/// The pencil beside `of` (your name, your title's plate), which stays in
/// the middle of the window as it was without it: a press on it is
/// `choice`, as a press on `of` is.
fn pencil_beside(commands: &mut Commands, of: Entity, choice: Choice, pencil: Handle<Image>) {
    commands.spawn((
        ChildOf(of),
        choice,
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
        children![window::picture(pencil, Val::Percent(72.0), ui().colours.profile.pencil)],
    ));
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
    // (Still while a box is up over it, the one that chooses a title or
    // the one that changes your name: the wheel turns every list that is
    // flicked, and it is the box's then.)
    if !view.choosing && !view.renaming {
        flick::flicked(&mut commands.entity(list));
    }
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

/// What of the box that chooses a title is not its rows, top to bottom:
/// the room inside it over and under them, its heading's line, and the gap
/// under that.
const CHOOSE_FIXED: f32 = CHOOSE_PAD * 2.4 + CHOOSE_HEADING * 1.2 + 0.6;

/// How far down the window the box that chooses a title comes with `rows`
/// titles in it, and how many rows of them it shows at once: where Hajun
/// drew it ([`CHOOSE_DOWN`]) with as many as stand in the window from
/// there, seven; higher with more, so that its foot stays in the window,
/// up to the eleven that stand in the window at all; **and with more than
/// that, ten and a half, the rest scrolled to** (since 2026-12-06, a
/// season's end every three days giving up to four: until then the rest
/// were not to be had), the half a row at its foot saying there are more.
fn chooser_fit(rows: usize) -> (f32, f32) {
    let room = window::HEIGHT - 2.0 * window::PAD - CHOOSE_FIXED;
    let most = (room / CHOOSE_ROW).floor();
    let shown = if rows as f32 > most { most - 0.5 } else { rows as f32 };
    let tall = CHOOSE_FIXED + shown * CHOOSE_ROW;
    (CHOOSE_DOWN.min(window::HEIGHT - window::PAD - tall).max(window::PAD), shown)
}

/// The box that chooses a title (Hajun's second picture): "Choose your
/// title" and its cross along its top, and a row for each title you have,
/// a round button beside its words, filled for the one you wear, the
/// newest season's first, in a list that scrolls when there are more than
/// stand in the window ([`chooser_fit`]). Under the title's plate, over
/// the window, which is not darkened round it. As wide as Hajun drew it,
/// and wider for a title longer than his ("S12 Grandmaster Home
/// Builders"), so that none is cut or runs out of it.
fn chooser(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.profile);
    let titles = view.titles;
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
                min_width: Val::VMin(CHOOSE_WIDTH),
                max_width: Val::VMin(window::WIDTH - 2.0 * window::PAD),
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
    // The rows, in a list no taller than the rows it shows at once: it
    // follows a finger dragged along it and goes on thrown (`flick`), and
    // a press that has moved is no tap on the row under it.
    let list = commands
        .spawn((
            ChildOf(within),
            Choices,
            Node {
                flex_direction: FlexDirection::Column,
                max_height: Val::VMin(shown * CHOOSE_ROW),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, view.picking)),
        ))
        .id();
    flick::flicked(&mut commands.entity(list));
    commands.entity(list).observe(pressed).observe(dragged);
    let radio = ui.colours.profile.radio;
    for &title in &titles.owned {
        let worn = title == wearing;
        commands.spawn((
            ChildOf(list),
            Choice::Wear(title),
            TakesPress,
            Button,
            Node {
                height: Val::VMin(CHOOSE_ROW),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.5),
                padding: UiRect::new(Val::VMin(CHOOSE_INDENT), Val::VMin(CHOOSE_INDENT), Val::ZERO, Val::ZERO),
                flex_shrink: 0.0,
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
    fn a_title_kept_here_is_said_again_once_the_server_has_given_it() {
        use roundtown_net::rank::Tier;
        use roundtown_net::{Member, Minigame};
        let me = Member {
            id: 7,
            name: "Hajooon".into(),
            look: "boy".into(),
            ai: false,
        };
        let s1 = Title::Season(roundtown_net::rank::Title {
            season: 1,
            game: Minigame::KnockOff,
            tier: Tier::Bronze,
            top: None,
        });
        let mut world = World::new();
        world.insert_resource(Titles {
            owned: vec![Title::Newcomer],
            worn: s1,
        });
        world.init_resource::<Messages<Ask>>();
        world.insert_resource(Online::for_tests(me));
        // (Kept between its runs, as it is in the game.)
        let saying = world.register_system(say);
        let said = |world: &mut World| -> Vec<Title> {
            world.run_system(saying).expect("said");
            world
                .resource_mut::<Messages<Ask>>()
                .drain()
                .filter_map(|ask| match ask {
                    Ask::Rank(roundtown_net::rank::Ask::Wear(title)) => Some(title),
                    _ => None,
                })
                .collect()
        };
        // Online, with a title kept here that the server has not given:
        // said as it was chosen, once.
        assert_eq!(said(&mut world), [s1]);
        assert!(said(&mut world).is_empty());
        // A season's end gives it: said again, for the server to take now.
        world.resource_mut::<Titles>().owned.push(s1);
        assert_eq!(world.resource::<Titles>().wearing(), s1);
        assert_eq!(said(&mut world), [s1]);
        assert!(said(&mut world).is_empty());
        // Another chosen: said.
        world.resource_mut::<Titles>().worn = Title::Newcomer;
        assert_eq!(said(&mut world), [Title::Newcomer]);
    }

    #[test]
    fn a_season_s_titles_are_the_ones_there_are_the_newest_first_each_on_its_badge_s_colour() {
        use roundtown_net::Minigame;
        use roundtown_net::rank::{Standing, Standings, Tier, season_at};
        let standing = |game, sr, games| Standing {
            game,
            sr,
            placing: 0,
            games,
            top: None,
            group: None,
            above: None,
            below: None,
        };
        let title = |season, game, tier, top| roundtown_net::rank::Title { season, game, tier, top };
        // As the server says them, each season's as it closed, the oldest
        // first: two of season 1, one of season 2 and two of season 12.
        let first = title(1, Minigame::BridgeWars, Tier::Diamond, None);
        let placed = title(1, Minigame::KnockOff, Tier::Master, Some(2));
        let second = title(2, Minigame::HouseBuilder, Tier::Gold, None);
        let longest = title(12, Minigame::HouseBuilder, Tier::Grandmaster, None);
        let hundredth = title(12, Minigame::BridgeWars, Tier::Master, Some(100));
        let mut standings = Standings {
            season: season_at(1_796_040_000),
            games: vec![
                standing(Minigame::BridgeWars, Some(1120), 14),
                standing(Minigame::KnockOff, None, 0),
                standing(Minigame::HouseBuilder, Some(630), 1),
                standing(Minigame::BlendIn, None, 0),
            ],
            titles: vec![first, placed, second, longest, hundredth],
        };
        // Newcomer, then the seasons', the newest season's first and a
        // season's in the selector's order. Hajun, 2026-12-05: "remove the
        // current title thing where the title is based on the current
        // rank": fourteen games of Bridge Wars this season are no title.
        assert_eq!(owned(&standings), [Title::Newcomer, Title::Season(hundredth), Title::Season(longest), Title::Season(second), Title::Season(first), Title::Season(placed)]);
        // His words for them: "S1 Top 2 Bridge Wars", "S1 Grandmaster
        // Bridge Wars", by the selector's names for the games.
        let (wars, homes, knock_off) = (crate::games::name_of(Minigame::BridgeWars), crate::games::name_of(Minigame::HouseBuilder), crate::games::name_of(Minigame::KnockOff));
        assert_eq!(words(Title::Season(first)), format!("S1 Diamond {wars}"));
        assert_eq!(words(Title::Season(placed)), format!("S1 Top 2 {knock_off}"));
        assert_eq!(words(Title::Season(longest)), format!("S12 Grandmaster {homes}"));
        assert_eq!(words(Title::Season(hundredth)), format!("S12 Top 100 {wars}"));
        assert_eq!(words(Title::Season(title(1, Minigame::BridgeWars, Tier::Grandmaster, None))), "S1 Grandmaster Bridge Wars");
        assert_eq!(words(Title::Season(title(1, Minigame::BridgeWars, Tier::Grandmaster, Some(2)))), "S1 Top 2 Bridge Wars");
        // Each on its tier's colour, white words on it; a Top 100's on its
        // badge's dark red, whatever its tier; and no two tiers' alike,
        // nor any Newcomer's grey.
        let colours = ui().colours;
        assert_eq!((colour(Title::Season(first)), colour(Title::Season(second))), (colours.rank.diamond, colours.rank.gold));
        assert_eq!((colour(Title::Season(placed)), colour(Title::Season(hundredth))), (colours.rank.top, colours.rank.top));
        assert_eq!(colour(Title::Newcomer), colours.profile.newcomer);
        assert_eq!(colours.profile.title_words.to_srgba(), Srgba::WHITE);
        let tiers: Vec<Color> = Tier::ALL.iter().map(|&tier| rank::plate_colour(tier, false)).collect();
        for (at, one) in tiers.iter().enumerate() {
            assert_ne!(*one, colours.profile.newcomer);
            assert!(tiers.iter().skip(at + 1).all(|other| other != one), "{one:?}");
        }
        // What you chose is what you are seen in, for as long as you have
        // it: a season's title is kept for good.
        let mut titles = Titles {
            owned: owned(&standings),
            worn: Title::Season(placed),
        };
        assert_eq!(titles.wearing(), Title::Season(placed));
        standings.games[0].sr = Some(2260);
        standings.titles.push(title(13, Minigame::KnockOff, Tier::Bronze, None));
        titles.owned = owned(&standings);
        assert_eq!((titles.owned.len(), titles.owned[1], titles.wearing()), (7, Title::Season(title(13, Minigame::KnockOff, Tier::Bronze, None)), Title::Season(placed)));
        // Their rank in a game as it is now, chosen while that was a title
        // and kept on the device: Newcomer, until they choose again, on
        // their profile and as anyone is told they wear it.
        let gold = Title::Rank {
            game: Minigame::BridgeWars,
            tier: Tier::Gold,
        };
        titles.worn = gold;
        assert_eq!(titles.wearing(), Title::Newcomer);
        let mut wearers = Wearers::default();
        wearers.0.insert(7, gold);
        wearers.0.insert(8, Title::Season(first));
        assert_eq!((wearers.of(7), wearers.of(8), wearers.of(9)), (Title::Newcomer, Title::Season(first), Title::Newcomer));
        // (Its words are kept behind the switch.)
        assert_eq!(words(gold), format!("Gold {wars}"));
        // What is kept of the choice reads back as it was written, and a
        // file from while that was a title reads still.
        for worn in [Title::Season(placed), Title::Season(longest), gold, Title::Newcomer] {
            let kept = serde_json::to_string(&worn).unwrap();
            assert_eq!(serde_json::from_str::<Title>(&kept).unwrap(), worn);
        }
    }

    #[test]
    fn the_box_that_chooses_a_title_stays_in_the_window_however_many_there_are_and_scrolls_past_eleven() {
        let foot = |rows: usize| {
            let (down, shown) = chooser_fit(rows);
            (down, shown, down + CHOOSE_FIXED + shown * CHOOSE_ROW)
        };
        // Where Hajun drew it with Newcomer and a season's four titles,
        // and two more.
        for rows in 1..=7 {
            let (down, shown, foot) = foot(rows);
            assert_eq!((down, shown), (CHOOSE_DOWN, rows as f32));
            assert!(foot <= window::HEIGHT - window::PAD + 1e-3, "{rows}: {foot}");
        }
        // Higher with more, every one of them in sight up to eleven.
        for rows in 8..=11 {
            let (down, shown, foot) = foot(rows);
            assert!(down < CHOOSE_DOWN && down >= window::PAD, "{rows}: {down}");
            assert!(shown == rows as f32 && foot <= window::HEIGHT - window::PAD + 1e-3, "{rows}: {shown}, {foot}");
        }
        // And with more than stand in the window, as a few seasons give
        // (thirty is eight seasons of every game): ten and a half in sight,
        // the half saying the list goes on, the box inside the window.
        for rows in [12, 13, 30, 400] {
            let (down, shown, foot) = foot(rows);
            assert_eq!(shown, 10.5, "{rows}");
            assert!(down >= window::PAD && foot <= window::HEIGHT - window::PAD + 1e-3, "{rows}: {down}, {foot}");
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
        let chooser = CHOOSE_DOWN + CHOOSE_FIXED + 2.0 * CHOOSE_ROW;
        assert!(chooser < window::HEIGHT - window::PAD, "{chooser}");
        assert!(CHOOSE_DOWN < middle, "over the plate's foot, as Hajun drew it");
        // The pencil beside the plate stays in the window, whatever the title.
        assert!(PLATE_WIDTH * 0.5 + PENCIL_GAP + PENCIL < window::WIDTH * 0.5 - window::PAD);
        // And the one beside your name (since 2026-12-06), whatever the
        // name: the longest there is with its tag, "#" and four digits,
        // every width of it an em across, which no letter is.
        let longest = (roundtown_net::profile::LONGEST + 5) as f32 * NAME;
        assert!(longest * 0.5 + PENCIL_GAP + PENCIL < window::WIDTH * 0.5 - window::PAD, "{longest}");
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
