//! The game selector, behind the gamepad button down the right edge of the
//! screen (`hud::GamesButton`; Hajun, the night of 2026-11-07: "when u press the game
//! icon ui button, it will open a popup game selector menu with 3 games
//! (the first one is called 'Bridge Wars' the second is called 'Home
//! Builders' and third is a ??? coming soon. you select one and you get a
//! quick black loading screen and then when the new map is loaded, the
//! player is teleported"): a dialog like the settings' window, with the
//! games on cards across it. Only in the town. It is drawn as the friends'
//! panel is (`window`, since 2026-11-14, when Hajun asked for that panel's
//! style everywhere): the same dark see-through window, as wide, with
//! nothing dimmed round it, "Games" along its top from the left, the bare
//! white cross in its corner, and its cards the dark of that panel's
//! buttons. Until then it was a black box in the middle of the dimmed
//! screen under a gold title, its cross a disc hung off its corner.
//!
//! **Six games since 2026-11-18** (Hajun: "add these minigames: Blend In,
//! Knock Off, Bridge Race, Last Stand ... add them to the game selector
//! panel"), the four new ones played at tables (`table`); Bridge Race's and
//! Last Stand's cards turned off since 2026-11-19 ([`OFF`]; Hajun, having
//! played all six: "first turn off last stand and bridge race"). Until
//! 2026-11-30 the cards stood two to a row, each its game's name, a line of
//! what it is, "Entrance fee: (coin) 100" and "1st Place Reward: (coin) 400".
//!
//! **As Hajun drew it since 2026-11-30** (`minigameselectordesign.png`, with
//! ranks: `rank`, `docs/ranks.md`): "Play (Season 1)" along its top, the
//! Leaderboard button (`leaderboard`) and the cross at its right; three
//! black cards in a row, Bridge Wars, Knock Off and Home Builder, each your
//! rank in that game over its badge ([`rank::shown`]), your group's average
//! under it, and along its bottom a band of the game's colours, its name and
//! "TAP TO PLAY"; under them what a game costs and pays first, and when the
//! season ends ([`open`]). Blend In's card is off since then ([`OFF`]): his
//! picture has three.
//!
//! **Online, choosing a game leaves you in the town, searching for it**
//! (`search`, since 2026-11-30): the server seats you, the bar top centre
//! says how many have been found, and once it is found the black screen
//! comes down for you to go in under it with everyone else ([`cover`]).
//! Offline, and online until then:
//!
//! Choosing a game, the dialog goes and a black screen comes down
//! ([`Loading`]): [`LOADING_IN`] seconds later, under it, the game is gone
//! into — Bridge Wars' waiting room (`arena::Ask::Enter`), House Builder's
//! lobby, paying its fee (`builder::Ask::Join`, as the House Builder's Play
//! did), or a table of one of the four (`table::Ask::Join`) — and once you
//! stand on the game's island and it has loaded, and a moment more has
//! passed, it lifts. Should nothing come of the choice, it lifts after
//! [`LOADING_MOST`] seconds all the same; should the server turn down a
//! seat at one of the four's tables (`Tell::Refused`), at once, the table
//! saying why across the screen (`table`). Bridge Wars' and House
//! Builder's refusals wait out the black screen as they always have. While
//! it is down you stand still, as under a dialog (`hud::DialogUp`).

use bevy::prelude::*;
use roundtown_net::rules::{ENTRY, PRIZES};
use roundtown_net::{Minigame, Tell, table as tables};

use crate::arena;
use crate::builder::{self, DIALOG_LAYER, Fill};
use crate::friends::Friends;
use crate::hud::{self, DialogUp, GamesButton, TakesPress};
use crate::island::{Islands, Venue};
use crate::leaderboard;
use crate::lobby::Balance;
use crate::net::Online;
use crate::rank::{self, Ranked};
use crate::search::{self, Searching};
use crate::table;
use crate::ui::{UiChanged, fill, ui};
use crate::window;
use crate::{CloseUp, Player};

/// Sizes, as shares of the short side of the screen, off Hajun's picture
/// (874 by 402, so a share is four of its pixels): the window, as wide as
/// he drew it (a little wider than the friends' panel); its title, how far
/// in and down its middle is, and its words; the Leaderboard button, its
/// size, how far its right end is in from the window's and its top down,
/// its words and corners; the cards, how far down the window they begin,
/// how far in from its sides, each card's size, the gap between them and
/// their corners; on a card, its heading, the badge and the gaps round it,
/// what is under the badge and a group's line, and the band along its
/// bottom and its words; and the foot, from the cards to the window's
/// bottom, and its words. **A card is 2.4 taller than he drew it since
/// 2026-12-03** (44.5 until then), for the line he asked for under the SR,
/// "50 more to Diamond" ([`MORE_TEXT`], a little under a group's line's
/// size, so that the longest there is, "250 more to Grandmaster" then and
/// "125 more to Grandmaster" or "3000 above Grandmaster" since 2026-12-06,
/// is clear of a card's sides): with a group's line under that too, the two
/// would not have stood over the band.
const WIDTH: f32 = 118.4;
const TITLE_IN: f32 = 6.0;
const TITLE_DOWN: f32 = 6.2;
const TITLE_TEXT: f32 = 3.2;
const BUTTON_WIDTH: f32 = 20.6;
const BUTTON_HEIGHT: f32 = 5.2;
const BUTTON_IN: f32 = 12.2;
const BUTTON_DOWN: f32 = 3.2;
const BUTTON_TEXT: f32 = 3.2;
const BUTTON_ROUNDED: f32 = 0.6;
const CARDS_DOWN: f32 = 11.2;
const CARDS_IN: f32 = 8.0;
const CARD_WIDTH: f32 = 31.8;
const CARD_HEIGHT: f32 = 46.9;
const CARD_GAP: f32 = 3.5;
const CARD_ROUNDED: f32 = 2.0;
const HEADING_TEXT: f32 = 3.2;
const BADGE: f32 = 16.0;
const BADGE_ABOVE: f32 = 2.3;
const BADGE_BELOW: f32 = 1.3;
const UNDER_TEXT: f32 = 3.2;
const MORE_TEXT: f32 = 2.3;
const GROUP_TEXT: f32 = 2.5;
const BAND: f32 = 11.7;
const BAND_TEXT: f32 = 3.3;
const FOOT: f32 = 8.0;
const FOOT_TEXT: f32 = 2.7;
/// The coin's picture in what a game costs along the foot, a little taller
/// than the words' capitals, its gap to the number either side, and the gap
/// between what a game costs and what first place is paid.
const COIN_SIZE: f32 = 2.6;
const COIN_GAP: f32 = 0.5;
const COSTS_GAP: f32 = 3.0;
/// A badge greyed: last season's while you place again, or any offline.
const GREYED: f32 = 0.22;
/// The cards, in the order Hajun drew them (minigameselectordesign.png,
/// 2026-11-30: Bridge Wars, Knock Off, Home Builder), and after them those
/// whose cards are off.
const CARDS: [Minigame; 6] = [
    Minigame::BridgeWars,
    Minigame::KnockOff,
    Minigame::HouseBuilder,
    Minigame::BlendIn,
    Minigame::BridgeRace,
    Minigame::LastStand,
];
/// The games whose cards are turned off: Bridge Race and Last Stand since
/// 2026-11-19 (Hajun, having played all six: "laststand is a bit too long
/// and unexciting, and bridgerace not sure but its not that fun rn", and
/// then: "first turn off last stand and bridge race"), and Blend In since
/// 2026-11-30, his picture of the selector having three cards and not it
/// (its tab stood on the Leaderboard, as he drew that, until he had it
/// taken off too on 2026-12-04: `leaderboard::OFF`). Only their
/// cards: the games, their tables on the server and their maps are as they
/// were, and an app built before this still shows and plays them. Taken
/// out of here, a card stands again, the cards narrowing to fit.
const OFF: &[Minigame] = &[Minigame::BlendIn, Minigame::BridgeRace, Minigame::LastStand];
/// The black screen: how long it is down before the game is gone into
/// under it, in seconds; how much longer at the least before it lifts, once
/// the island you are on has loaded; how long at the most, should nothing
/// come of the choice; and how long it takes to lift.
const LOADING_IN: f32 = 0.5;
const LOADING_HOLD: f32 = 0.3;
const LOADING_MOST: f32 = 3.0;
const LOADING_OUT: f32 = 0.3;

/// The root of the dialog, the dark behind it.
#[derive(Component)]
struct GamesDialog;

/// Something on the screen a press on which opens the dialog, as the
/// gamepad does and only when that would ([`choose`]): the plate that says
/// what a game did to your rank (`rank`, since 2026-12-03, Hajun's).
#[derive(Component)]
pub(crate) struct Opens;

/// What a press on one of the dialog's buttons does: a game's card, the
/// Leaderboard, or shutting it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Choice {
    Game(Minigame),
    Leaderboard,
    Close,
}

/// Whether the dialog is up, whether it is to be drawn again, and the game
/// you were searching for as it was last drawn (`search`).
#[derive(Resource, Default)]
struct Selector {
    open: bool,
    dirty: bool,
    searching: Option<Minigame>,
}

/// The black screen over everything.
#[derive(Component)]
struct LoadingScreen;

/// The black screen, from coming down to lifting: the game chosen, how
/// long it has been down, whether the game has been gone into yet, and how
/// long it has been lifting, once it is.
#[derive(Resource)]
pub(crate) struct Loading {
    pick: Minigame,
    age: f32,
    fired: bool,
    lifting: Option<f32>,
    /// Down over a search that has found its game ([`cover`]): lifted only
    /// once you stand on the game's own venue, House Builder's lobby too,
    /// not on whatever island has loaded.
    found: bool,
}

impl Loading {
    /// Whether it has begun to lift.
    pub(crate) fn lifting(&self) -> bool {
        self.lifting.is_some()
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Selector>().add_observer(choose).add_systems(
        Update,
        (make_way, keys, draw, load)
            .chain()
            .before(builder::GameSystems)
            .before(arena::ArenaSystems)
            .before(table::TableSystems),
    );
}

/// The cards as they stand on the selector, in a row: the games of
/// [`CARDS`] that are not [`OFF`].
pub(crate) fn shown() -> Vec<Minigame> {
    CARDS.iter().copied().filter(|game| !OFF.contains(game)).collect()
}

/// What `game` is called: on its card, on its table's board and results
/// (`table`), and where a friend is, playing it (`friends`).
pub(crate) fn name_of(game: Minigame) -> String {
    let ui = ui();
    let words = &ui.words.games;
    match game {
        Minigame::BridgeWars => words.bridge_wars.clone(),
        Minigame::HouseBuilder => words.home_builders.clone(),
        Minigame::BlendIn => words.blend_in.clone(),
        Minigame::KnockOff => words.knock_off.clone(),
        Minigame::BridgeRace => words.bridge_race.clone(),
        Minigame::LastStand => words.last_stand.clone(),
    }
}

/// Whether the selector's foot says what a game costs and what first place
/// is paid ("Entrance fee: (coin) 100", "1st Place Reward: (coin) 400"), as
/// it did from 2026-11-29: off since 2026-12-06, when no game costs anything
/// to join, and it says "Play minigames to earn coins!" there (Hajun: "in the
/// minigame selector where it says the entrance fee and 1st place reward
/// coin, remove that and just put "Play minigames to earn coins!"").
const COSTS_IN_THE_FOOT: bool = false;

/// What `game` costs to play, in coins: Bridge Wars' since 2026-11-18
/// (Hajun: "make the cost of bridgewars to be 50 coins as well"; free until
/// then), the four's by their tables, Home Builders' House Builder's own.
/// 100 for every game on the selector from 2026-11-29, nothing since
/// 2026-12-06 (`roundtown_net::table`'s account).
fn fee(game: Minigame) -> u32 {
    match game {
        Minigame::BridgeWars => roundtown_net::bridge_wars::FEE,
        Minigame::HouseBuilder => ENTRY,
        game => tables::shape(game).map_or(0, |shape| shape.fee),
    }
}

/// What first place is paid in `game`, in coins, as its card says under what
/// it costs (since 2026-11-29; Hajun: "under it put "1st Place Reward:
/// coin_icon + 400""): each of the people of Bridge Wars' first team, House
/// Builder's first place, and the four's by their tables. 400 for every game
/// on the selector from then, 300 since 2026-12-06.
fn reward(game: Minigame) -> i32 {
    match game {
        Minigame::BridgeWars => roundtown_net::bridge_wars::PRIZES[0],
        Minigame::HouseBuilder => PRIZES[0],
        game => tables::shape(game).map_or(0, |shape| shape.first),
    }
}

/// The line under a card's price: what first place is paid ([`reward`]).
fn prize(game: Minigame) -> Note {
    Note::Price {
        words: ui().words.games.reward.clone(),
        coins: u32::try_from(reward(game)).unwrap_or(0),
    }
}

/// What a card says under its line: words; or words with a price in them,
/// which stands where they say `{coins}` as the coin's picture and how many
/// (since 2026-11-18; Hajun: "instead of writing the text "50 coins" with
/// the word "coins" use the actual coin icon instead so its "(coin_icon)
/// 50""): "Entrance fee: (coin) 100" and, under it, "1st Place Reward:
/// (coin) 400" since 2026-11-29 ("(coin) 50" and "Needs (coin) 50" until
/// then).
#[derive(Clone, PartialEq, Debug)]
enum Note {
    Words(String),
    Price { words: String, coins: u32 },
}

impl Note {
    /// The words before the price, how many it is, and the words after it;
    /// words alone are all before.
    fn parts(&self) -> (String, Option<String>, String) {
        match self {
            Note::Words(words) => (words.clone(), None, String::new()),
            Note::Price { words, coins } => match words.split_once("{coins}") {
                Some((before, after)) => (before.trim_end().to_string(), Some(hud::money(*coins)), after.trim_start().to_string()),
                None => (words.clone(), Some(hud::money(*coins)), String::new()),
            },
        }
    }

    /// As it reads, the coin's picture as a letter: for measuring it.
    #[cfg(test)]
    fn read(&self) -> String {
        let (before, coins, after) = self.parts();
        let price = coins.map(|coins| format!("O {coins}"));
        [Some(before), price, Some(after)].into_iter().flatten().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ")
    }
}

/// Whether `game` is played by people alone, so that offline, with nobody
/// to play it with, it is not to be had: Blend In, and House Builder since
/// 2026-12-06, its computer's players turned off
/// (`roundtown_net::builder::COMPUTER`).
fn online_only(game: Minigame) -> bool {
    match game {
        Minigame::BlendIn => true,
        Minigame::HouseBuilder => !roundtown_net::builder::COMPUTER,
        _ => false,
    }
}

/// What `game`'s card says under its line, for someone with `balance`
/// coins, `online` or not: what it costs, or why it is not to be had, in
/// the colour of a line that says why something cannot be had; and
/// whether it is to be had. Every game is blocked out without the coins
/// (Bridge Wars too, since it costs); and a game of people alone offline,
/// where there is nobody to play it with ([`online_only`]). A game that
/// cost nothing would say so.
fn price(game: Minigame, balance: u32, online: bool) -> (Note, Option<Color>, bool) {
    let ui = ui();
    let words = &ui.words.games;
    let notice = ui.colours.window.notice;
    let coins = fee(game);
    let priced = |words: &String| Note::Price {
        words: words.clone(),
        coins,
    };
    match game {
        _ if !online && online_only(game) => (Note::Words(words.online_only.clone()), Some(notice), false),
        _ if coins == 0 => (Note::Words(words.free.clone()), None, true),
        _ if balance >= coins => (priced(&words.price), None, true),
        _ => (priced(&words.needs_coins), Some(notice), false),
    }
}

/// A line of what something costs ([`Note`]), under `row`, in `colour`: its
/// words, and where it has a price, the coin's picture and the number, on
/// one line, the picture as tall as the words.
fn spawn_note(commands: &mut Commands, assets: &AssetServer, row: Entity, note: &Note, colour: Color) {
    let (before, coins, after) = note.parts();
    let line = commands
        .spawn((
            ChildOf(row),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::VMin(COIN_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if !before.is_empty() {
        commands.spawn((ChildOf(line), window::words(before, FOOT_TEXT, colour)));
    }
    if let Some(coins) = coins {
        commands.spawn((
            ChildOf(line),
            ImageNode::new(assets.load(hud::COIN_ICON)).with_color(Color::WHITE.with_alpha(colour.alpha())),
            Node {
                width: Val::VMin(COIN_SIZE),
                height: Val::VMin(COIN_SIZE),
                ..default()
            },
            Pickable::IGNORE,
        ));
        commands.spawn((ChildOf(line), window::words(coins, FOOT_TEXT, colour)));
    }
    if !after.is_empty() {
        commands.spawn((ChildOf(line), window::words(after, FOOT_TEXT, colour)));
    }
}

/// Opens the dialog from the gamepad, and goes on from there as its buttons
/// are pressed. Only what the press landed on, not what the click passed up
/// through on its way out, so that a tap on a card is not also a tap off
/// the window, which shuts it.
#[allow(clippy::too_many_arguments)]
fn choose(
    click: On<Pointer<Click>>,
    buttons: Query<(), Or<(With<GamesButton>, With<Opens>)>>,
    choices: Query<&Choice>,
    me: Query<&Venue, With<Player>>,
    close_up: Res<CloseUp>,
    loading: Option<Res<Loading>>,
    (online, searching): (Res<Online>, Res<Searching>),
    (mut starts, mut boards): (MessageWriter<search::Start>, MessageWriter<leaderboard::Show>),
    dialogs: Query<Entity, With<GamesDialog>>,
    mut up: ResMut<DialogUp>,
    mut selector: ResMut<Selector>,
    mut commands: Commands,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if buttons.contains(click.entity) {
        let Ok(&here) = me.single() else {
            return;
        };
        // Only in the town, with nothing else up; and while you search for
        // a game (`search`), not once it is found, the black screen about
        // to come down (since later on 2026-11-30, Hajun: "the minigame
        // selector need to open even during queue, but u just wont be able
        // to select any minigame - u could still look at the leaderboard
        // tho"; it did not open during a search until then).
        let found = searching.0.is_some_and(|hunt| hunt.found.is_some());
        if selector.open || up.0 || close_up.busy() || loading.is_some() || found || here != Venue::Town {
            return;
        }
        selector.open = true;
        selector.dirty = true;
        up.0 = true;
        return;
    }
    let Ok(&choice) = choices.get(click.entity) else {
        return;
    };
    if !selector.open {
        return;
    }
    match choice {
        // The board over the selector (`leaderboard`), on the first game's
        // tab; the selector stays up under it, as Hajun drew it.
        Choice::Leaderboard => {
            boards.write(leaderboard::Show(shown().first().copied().unwrap_or(Minigame::BridgeWars)));
            return;
        }
        Choice::Close => up.0 = false,
        // (No card can be pressed while you search: [`spawn_card`].)
        Choice::Game(_) if searching.on() => return,
        // Online, searched for from the town (`search`, since 2026-11-30).
        Choice::Game(game) if online.is() => {
            up.0 = false;
            starts.write(search::Start(game));
        }
        Choice::Game(game) => begin(&mut commands, game),
    }
    close(&mut commands, &dialogs, &mut selector);
}

/// On desktop, `Escape` shuts the dialog, once the board over it is down.
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    board: Res<leaderboard::BoardUp>,
    dialogs: Query<Entity, With<GamesDialog>>,
    mut selector: ResMut<Selector>,
    mut up: ResMut<DialogUp>,
    mut commands: Commands,
) {
    if !selector.open || board.0 || !keyboard.just_pressed(KeyCode::Escape) {
        return;
    }
    close(&mut commands, &dialogs, &mut selector);
    up.0 = false;
}

/// Draws the dialog as it is opened, and again while it is up as anything
/// on it changes: where you stand (`rank`), your balance, the group you are
/// in, the connection, a search begun or over (`search`; not its every
/// tick), and on desktop the file's colours and words.
#[allow(clippy::too_many_arguments)]
fn draw(
    changed: Res<UiChanged>,
    me: Query<Ref<Balance>, With<Player>>,
    (online, friends, ranked, assets, searching): (Res<Online>, Res<Friends>, Res<Ranked>, Res<AssetServer>, Res<Searching>),
    dialogs: Query<Entity, With<GamesDialog>>,
    mut selector: ResMut<Selector>,
    mut commands: Commands,
) {
    if !selector.open {
        return;
    }
    let Ok(balance) = me.single() else {
        return;
    };
    let hunting = searching.0.map(|hunt| hunt.game);
    let stale = (changed.is_changed() && !changed.is_added())
        || balance.is_changed()
        || ranked.is_changed()
        || friends.is_changed()
        || online.is_changed()
        || selector.searching != hunting;
    if !selector.dirty && !stale {
        return;
    }
    selector.dirty = false;
    selector.searching = hunting;
    for dialog in &dialogs {
        commands.entity(dialog).despawn();
    }
    // In a group someone else leads, its games are theirs to start
    // (`friends`): the cards are blocked out, and say so.
    let follows = online.me().is_some_and(|me| friends.follows(me.id));
    let view = View {
        balance: balance.0,
        online: online.is(),
        follows,
        searching: hunting,
        ranked: &ranked,
        now: rank::unix_now(),
    };
    open(&mut commands, &assets, &view);
}

/// Everything the dialog is drawn from: and the game you are searching
/// for, if you are (`search`), every card blocked out meanwhile.
struct View<'a> {
    balance: u32,
    online: bool,
    follows: bool,
    searching: Option<Minigame>,
    ranked: &'a Ranked,
    now: u64,
}

/// The dialog as Hajun drew it (minigameselectordesign.png, 2026-11-30), a
/// window as the friends' panel is one (`window`): "Play (Season 1)" along
/// its top from the left, the Leaderboard button and the bare white cross
/// at its right; the games on black cards in a row, each your tier in it
/// over its badge and your SR (or "Unranked" and the placements you have
/// played), your group's average under that while you are in one, and
/// along its bottom a band of the game's colours with its name and "TAP TO
/// PLAY"; and under the cards, from the left what a game costs and what
/// first place is paid (mine: his picture leaves them out, and they are
/// still taken and paid), and at the right when the season ends. Its root
/// is over the whole screen, shows nothing, and shuts the dialog at a tap.
/// A card is blocked out, its band greyed, when you have not the coins,
/// saying so; and every one when you follow someone else's group, whose
/// leader starts its games (since 2026-11-13, Hajun: "when youre in the
/// group with ur friend, only the leader can queue for a minigame"), the
/// foot saying so where the costs would be.
fn open(commands: &mut Commands, assets: &AssetServer, view: &View) {
    let ui = ui();
    let (colours, words) = (ui.colours.rank, &ui.words.rank);
    let root = commands
        .spawn((
            GamesDialog,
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
                width: Val::VMin(WIDTH),
                padding: UiRect::new(Val::VMin(CARDS_IN), Val::VMin(CARDS_IN), Val::VMin(CARDS_DOWN), Val::ZERO),
                ..default()
            }),
        ))
        .id();
    let season = view.ranked.season(view.now);
    commands.spawn((
        ChildOf(panel),
        window::words(fill(&words.title, &[("season", season.number.to_string().as_str())]), TITLE_TEXT, colours.words),
        Node {
            position_type: PositionType::Absolute,
            left: Val::VMin(TITLE_IN),
            top: Val::VMin(TITLE_DOWN - TITLE_TEXT * 0.6),
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(panel),
        Choice::Leaderboard,
        TakesPress,
        Button,
        Node {
            position_type: PositionType::Absolute,
            right: Val::VMin(BUTTON_IN),
            top: Val::VMin(BUTTON_DOWN),
            width: Val::VMin(BUTTON_WIDTH),
            height: Val::VMin(BUTTON_HEIGHT),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(BUTTON_ROUNDED)),
            ..default()
        },
        BackgroundColor(colours.button),
        Fill {
            idle: colours.button,
            lit: colours.button_lit,
        },
        children![window::words(words.leaderboard.clone(), BUTTON_TEXT, colours.words)],
    ));
    commands.spawn((ChildOf(panel), window::cross_at(assets.load("icons/close.png"), Choice::Close, window::CLOSE, 6.7, 5.9)));
    let row = commands
        .spawn((
            ChildOf(panel),
            Node {
                column_gap: Val::VMin(CARD_GAP),
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for game in shown() {
        spawn_card(commands, assets, row, game, view);
    }
    // The foot: what a game costs and what first place is paid, or why the
    // cards are blocked out; and when the season ends.
    let foot = commands
        .spawn((
            ChildOf(panel),
            Node {
                height: Val::VMin(FOOT),
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                padding: UiRect::bottom(Val::VMin(FOOT * 0.15)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if view.follows {
        commands.spawn((
            ChildOf(foot),
            window::words(ui.words.friends.only_leader.clone(), FOOT_TEXT, ui.colours.window.notice),
        ));
    } else if !COSTS_IN_THE_FOOT {
        commands.spawn((ChildOf(foot), window::words(ui.words.games.earn.clone(), FOOT_TEXT, colours.season)));
    } else {
        let costs = commands
            .spawn((
                ChildOf(foot),
                Node {
                    column_gap: Val::VMin(COSTS_GAP),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        let game = shown().first().copied().unwrap_or(Minigame::BridgeWars);
        let fee = Note::Price {
            words: ui.words.games.price.clone(),
            coins: fee(game),
        };
        spawn_note(commands, assets, costs, &fee, colours.season);
        spawn_note(commands, assets, costs, &prize(game), colours.season);
    }
    commands.spawn((
        ChildOf(foot),
        window::words(rank::season_ends(&season, view.now), FOOT_TEXT, colours.season),
    ));
}

/// The colours of `game`'s band, from its left end to its right, as Hajun
/// drew them; or a band blocked out.
fn band(game: Minigame, able: bool) -> (Color, Color) {
    let colours = ui().colours.rank;
    if !able {
        return (colours.off_from, colours.off_to);
    }
    match game {
        Minigame::BridgeWars => (colours.bridge_wars_from, colours.bridge_wars_to),
        Minigame::KnockOff => (colours.knock_off_from, colours.knock_off_to),
        Minigame::HouseBuilder => (colours.home_builders_from, colours.home_builders_to),
        Minigame::BlendIn => (colours.blend_in_from, colours.blend_in_to),
        Minigame::BridgeRace | Minigame::LastStand => (colours.other_from, colours.other_to),
    }
}

/// One game's card ([`open`]), pressed to play it if it can be had: not
/// without the coins, nor in a group someone else leads, nor while you
/// search for a game (since later on 2026-11-30), when the one searched
/// for says "Searching..." and the others "Already searching" (mine).
fn spawn_card(commands: &mut Commands, assets: &AssetServer, row: Entity, game: Minigame, view: &View) {
    let colours = ui().colours.rank;
    let (_, _, affordable) = price(game, view.balance, view.online);
    let able = affordable && !view.follows && view.searching.is_none();
    let shown = rank::shown(view.ranked, game, view.online);
    let mut card = commands.spawn((
        ChildOf(row),
        Node {
            width: Val::VMin(CARD_WIDTH),
            flex_shrink: 1.0,
            height: Val::VMin(CARD_HEIGHT),
            flex_direction: FlexDirection::Column,
            border_radius: BorderRadius::all(Val::VMin(CARD_ROUNDED)),
            ..default()
        },
        BackgroundColor(colours.card),
    ));
    if able {
        card.insert((
            Choice::Game(game),
            TakesPress,
            Button,
            Fill {
                idle: colours.card,
                lit: colours.card_lit,
            },
        ));
    } else {
        card.insert(Pickable::IGNORE);
    }
    let card = card.id();
    let top = commands
        .spawn((
            ChildOf(card),
            Node {
                flex_grow: 1.0,
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((ChildOf(top), window::words(shown.heading.clone(), HEADING_TEXT, colours.words)));
    let badge = commands
        .spawn((
            ChildOf(top),
            Node {
                width: Val::VMin(BADGE),
                height: Val::VMin(BADGE),
                margin: UiRect::new(Val::ZERO, Val::ZERO, Val::VMin(BADGE_ABOVE), Val::VMin(BADGE_BELOW)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ImageNode::new(assets.load(shown.badge)).with_color(Color::WHITE.with_alpha(if shown.greyed { GREYED } else { 1.0 })),
            Pickable::IGNORE,
        ))
        .id();
    // A Top 100 place, written over its badge's gem in a black stroke, as
    // the board's places are, as big for the badge and as high on it
    // (`rank::stroked_place`; Hajun's, 2026-12-05).
    if let Some(place) = shown.place {
        rank::stroked_place(commands, badge, place, BADGE);
    }
    commands.spawn((ChildOf(top), window::words(shown.under.clone(), UNDER_TEXT, colours.words)));
    // Right under the SR, smaller and fainter: how much more the tier over
    // yours wants ("50 more to Diamond", Hajun's, 2026-12-03).
    if let Some(more) = shown.more.clone() {
        commands.spawn((
            ChildOf(top),
            Node {
                margin: UiRect::top(Val::VMin(0.4)),
                ..default()
            },
            window::words(more, MORE_TEXT, colours.soft),
        ));
    }
    if let Some(group) = shown.group.clone() {
        commands.spawn((
            ChildOf(top),
            Node {
                margin: UiRect::top(Val::VMin(0.4)),
                ..default()
            },
            window::words(group, GROUP_TEXT, colours.soft),
        ));
    }
    let (from, to) = band(game, able);
    let second = second_line(game, view, affordable);
    commands.spawn((
        ChildOf(card),
        Node {
            height: Val::VMin(BAND),
            flex_shrink: 0.0,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::bottom(Val::VMin(CARD_ROUNDED)),
            ..default()
        },
        BackgroundGradient::from(LinearGradient::to_right(vec![ColorStop::auto(from), ColorStop::auto(to)])),
        Pickable::IGNORE,
        children![
            window::words(name_of(game), BAND_TEXT, colours.words),
            window::words(second, BAND_TEXT, colours.soft),
        ],
    ));
}

/// The second line of `game`'s band, under its name: while you search,
/// "Searching..." on the game searched for and "Already searching" on the
/// rest; and otherwise "TAP TO PLAY", or "Not enough coins" without them,
/// or "Online only" offline for a game of people alone (since 2026-12-06,
/// House Builder's: mine, the words the card's price had for Blend In)
/// (a group's follower's cards say "TAP TO PLAY", greyed, the foot saying
/// why).
fn second_line(game: Minigame, view: &View, affordable: bool) -> String {
    let ui = ui();
    let words = &ui.words.rank;
    match view.searching {
        Some(hunted) if hunted == game => words.searching.clone(),
        Some(_) => words.searching_other.clone(),
        None if !view.online && online_only(game) => ui.words.games.online_only.clone(),
        None if !affordable && !view.follows => ui.words.games.refused_coins.clone(),
        None => words.tap_to_play.clone(),
    }
}

/// The dialog, and the board over it (`leaderboard`), taken down as the
/// black screen comes down over a search that has found its game (since
/// later on 2026-11-30, the dialog opening while you search): you go into
/// the game under it, held still (`hud::DialogUp`) until it lifts.
fn make_way(
    loading: Option<Res<Loading>>,
    dialogs: Query<Entity, With<GamesDialog>>,
    mut selector: ResMut<Selector>,
    mut hides: MessageWriter<leaderboard::Hide>,
    mut commands: Commands,
) {
    if selector.open && loading.is_some() {
        close(&mut commands, &dialogs, &mut selector);
        hides.write(leaderboard::Hide);
    }
}

/// Takes the dialog down.
fn close(commands: &mut Commands, dialogs: &Query<Entity, With<GamesDialog>>, selector: &mut Selector) {
    for dialog in dialogs {
        commands.entity(dialog).despawn();
    }
    selector.open = false;
}

/// Brings the black screen down over a search that has found its game
/// (`search`, since 2026-11-30), for you to go into `pick` under it as the
/// server moves you there: asked of the server already, and lifted once you
/// stand there, as [`load`] lifts any. Whoever brings it down has you stand
/// still under it (`hud::DialogUp`), as the selector did.
pub(crate) fn cover(commands: &mut Commands, pick: Minigame) {
    spawn_screen(commands);
    commands.insert_resource(Loading {
        pick,
        age: LOADING_IN,
        fired: true,
        lifting: None,
        found: true,
    });
}

/// Brings the black screen down, with `pick` to go into under it.
fn begin(commands: &mut Commands, pick: Minigame) {
    spawn_screen(commands);
    commands.insert_resource(Loading {
        pick,
        age: 0.0,
        fired: false,
        lifting: None,
        found: false,
    });
}

/// The black screen over everything.
fn spawn_screen(commands: &mut Commands) {
    commands.spawn((
        LoadingScreen,
        TakesPress,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        GlobalZIndex(DIALOG_LAYER + 5),
    ));
}

/// Whether you have got where `pick` takes you, standing `here`: on an
/// island that has loaded, and for Bridge Wars on its map, for one of the
/// four on its venue, which online the server has to seat you on first
/// (Blend In's being the town's map, loaded with it); for Home Builders, as
/// ever, anywhere loaded.
fn landed(pick: Minigame, here: Venue, islands: &Islands, found: bool) -> bool {
    islands.get(here).is_some() && ((pick == Minigame::HouseBuilder && !found) || here.plays(pick))
}

/// Goes into the game chosen once the black screen has been down a moment,
/// and lifts the screen once you have got there and a moment more has
/// passed, or once it has been down long enough that nothing is coming of
/// the choice, or, for a seat at one of the four's tables, at once if the
/// server has turned it down, the table saying why (`table`). Bridge Wars
/// and House Builder say nothing of a refusal across the screen, and their
/// black screen waits as it did before the four came: left as they were.
#[allow(clippy::too_many_arguments)]
fn load(
    time: Res<Time>,
    loading: Option<ResMut<Loading>>,
    me: Query<&Venue, With<Player>>,
    islands: Res<Islands>,
    mut tells: MessageReader<Tell>,
    mut screens: Query<(Entity, &mut BackgroundColor), With<LoadingScreen>>,
    mut up: ResMut<DialogUp>,
    (mut arena_asks, mut builder_asks, mut table_asks): (
        MessageWriter<arena::Ask>,
        MessageWriter<builder::Ask>,
        MessageWriter<table::Ask>,
    ),
    vote: Option<Res<crate::vote::Shown>>,
    mut commands: Commands,
) {
    let Some(mut loading) = loading else {
        tells.clear();
        return;
    };
    let dt = time.delta_secs();
    loading.age += dt;
    if !loading.fired && loading.age >= LOADING_IN {
        loading.fired = true;
        match loading.pick {
            Minigame::BridgeWars => {
                arena_asks.write(arena::Ask::Enter);
            }
            Minigame::HouseBuilder => {
                builder_asks.write(builder::Ask::Join);
            }
            game => {
                table_asks.write(table::Ask::Join(game));
            }
        }
    }
    // Every word read, whatever it is, so that none is read a frame late.
    let refused = tells.read().filter(|tell| matches!(tell, Tell::Refused(_))).count() > 0;
    let turned_down = refused && loading.fired && loading.pick.at_a_table();
    // Held down while the map of a game of Bridge Wars is voted for (since
    // 2026-12-18, `vote`), however long that takes, and then lifted as
    // ever: once you stand in its waiting room, or a while after the vote.
    if loading.lifting.is_none() && vote.as_deref().is_some_and(|vote| vote.holds(time.elapsed_secs())) {
        loading.age = loading.age.min(LOADING_IN + LOADING_HOLD);
        return;
    }
    let lifted = match loading.lifting {
        Some(lifted) => lifted + dt,
        None => {
            let settled = loading.fired
                && loading.age >= LOADING_IN + LOADING_HOLD
                && me.single().is_ok_and(|&here| landed(loading.pick, here, &islands, loading.found));
            if !settled && loading.age < LOADING_MOST && !turned_down {
                return;
            }
            up.0 = false;
            0.0
        }
    };
    loading.lifting = Some(lifted);
    let left = 1.0 - lifted / LOADING_OUT;
    if left <= 0.0 {
        for (screen, _) in &screens {
            commands.entity(screen).despawn();
        }
        commands.remove_resource::<Loading>();
        return;
    }
    for (_, mut colour) in &mut screens {
        colour.0 = Color::BLACK.with_alpha(left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_cards_stand_as_hajun_drew_them_and_fit_any_screen_lying_on_its_side() {
        // Every game once: the six.
        let mut every: Vec<Minigame> = CARDS.to_vec();
        every.dedup();
        assert_eq!(every.len(), 6);
        for game in Minigame::TABLES {
            assert!(every.contains(&game), "{game:?}");
        }
        // His three, in his order (minigameselectordesign.png), every one of
        // them rated.
        assert_eq!(shown(), [Minigame::BridgeWars, Minigame::KnockOff, Minigame::HouseBuilder]);
        for game in shown() {
            assert!(roundtown_net::rank::GAMES.contains(&game), "{game:?}");
        }
        // The window as wide as he drew it, its cards and the room either
        // side of them filling it, and as tall: the cards, the room over
        // them and the foot. It stands on a tablet, a monitor and a phone,
        // the short side being the height.
        let cards = shown().len() as f32;
        let wide = 2.0 * CARDS_IN + cards * CARD_WIDTH + (cards - 1.0) * CARD_GAP;
        assert!((wide - WIDTH).abs() < 0.5, "{wide} in {WIDTH}");
        // (63.7 as he drew it; a card 2.4 taller since 2026-12-03, for the
        // line under the SR, and still under the board that opens over it.)
        let tall = CARDS_DOWN + CARD_HEIGHT + FOOT;
        assert!((tall - 66.1).abs() < 0.5, "{tall}");
        assert!(tall <= leaderboard::HEIGHT, "{tall}");
        for ratio in [4.0 / 3.0, 16.0 / 9.0, 19.5 / 9.0] {
            assert!(WIDTH <= 100.0 * ratio - 2.0 * hud::EDGE, "{ratio}");
            assert!(tall <= 100.0 - 2.0 * hud::EDGE);
        }
        // The title, clear of the Leaderboard button, and the button's word
        // in it. A letter of Inter is about half as wide as it is tall.
        let ui = ui();
        let title = fill(&ui.words.rank.title, &[("season", "12")]).chars().count() as f32 * TITLE_TEXT * 0.52;
        assert!(TITLE_IN + title < WIDTH - BUTTON_IN - BUTTON_WIDTH - 2.0, "{title}");
        let button = ui.words.rank.leaderboard.chars().count() as f32 * BUTTON_TEXT * 0.52;
        assert!(button <= BUTTON_WIDTH - 2.0, "{button}");
        // On a card: every game's name, "TAP TO PLAY", "Grandmaster", "0/5
        // Placements", a group's line and "Not enough coins" across it;
        // and down it, the heading, the badge and the gaps round it, the SR
        // and a group's line over the band.
        let inside = CARD_WIDTH - 2.0;
        let across = |words: &str, size: f32| words.chars().count() as f32 * size * 0.52;
        for game in every {
            assert!(across(&name_of(game), BAND_TEXT) <= inside, "{game:?}");
        }
        assert!(across(&ui.words.rank.tap_to_play, BAND_TEXT) <= inside);
        assert!(across(&ui.words.games.refused_coins, BAND_TEXT) <= inside);
        assert!(across(&ui.words.rank.grandmaster, HEADING_TEXT) <= inside);
        assert!(across("0/5 Placements", UNDER_TEXT) <= inside);
        assert!(across(&fill(&ui.words.rank.group, &[("sr", "1020")]), GROUP_TEXT) <= inside);
        // The longest lines there are under the SR (`rank::under_words`):
        // half a band short of Grandmaster, the most SR there is over its
        // line, and all of Bronze short of Silver; and in the Top 100, a
        // long way to the place over yours.
        use roundtown_net::rank::{SR_LEAST, SR_MOST, Tier, Under};
        for under in [
            Under::MoreTo(125, Tier::Grandmaster),
            Under::Above(SR_MOST - Tier::Grandmaster.floor(), Tier::Grandmaster),
            Under::MoreTo(Tier::Silver.floor() - SR_LEAST, Tier::Silver),
            Under::MoreToTop(1250, 99),
            Under::AboveTop(1250, 2),
        ] {
            let line = rank::under_words(under);
            assert!(across(&line, MORE_TEXT) <= inside, "{line}");
        }
        // The heading of a Top 100 place is no longer than a tier's.
        assert!(across(&fill(&ui.words.rank.top, &[("place", "100")]), HEADING_TEXT) <= inside);
        let down = HEADING_TEXT * 1.2 + BADGE_ABOVE + BADGE + BADGE_BELOW + UNDER_TEXT * 1.2 + 0.4 + MORE_TEXT * 1.2 + 0.4 + GROUP_TEXT * 1.2;
        assert!(down <= CARD_HEIGHT - BAND - 1.0, "{down}");
        // Along the foot: that minigames earn coins (since 2026-12-06), or
        // what a game costs and what first place is paid (until then, and
        // should they come back, `COSTS_IN_THE_FOOT`), and when the season
        // ends, apart.
        let fee = Note::Price {
            words: ui.words.games.price.clone(),
            coins: 100,
        };
        let costs = across(&fee.read(), FOOT_TEXT) + COIN_SIZE + COSTS_GAP + across(&prize(Minigame::KnockOff).read(), FOOT_TEXT) + COIN_SIZE;
        let foot = costs.max(across(&ui.words.games.earn, FOOT_TEXT));
        // (A season is three days since 2026-12-06, and the longest thing
        // said of its end is its last day's hours, a letter longer than
        // the sixty days this was written for: two and a half between the
        // two by this count of letters, which is wider than the font.)
        let ends = across(&fill(&ui.words.rank.ends_days, &[("count", "60")]), FOOT_TEXT);
        assert!(foot + ends + 3.0 <= WIDTH - 2.0 * CARDS_IN, "{foot} and {ends}");
        let ends = across(&fill(&ui.words.rank.ends_hours, &[("count", "23")]), FOOT_TEXT);
        assert!(foot + ends + 2.5 <= WIDTH - 2.0 * CARDS_IN, "{foot} and {ends}");
    }

    #[test]
    fn each_card_says_what_its_game_costs_or_why_it_is_not_to_be_had() {
        let ui = ui();
        let words = &ui.words.games;
        // Every game on the selector costs nothing since 2026-12-06 (Hajun:
        // "i want it so it has no entrance fees, but instead, the last place
        // is -100 coin ... adjust the 1st 2nd 3rd price accordingly so its
        // 100 less than what it was before"), when each paid first 300; 100
        // and 400 from 2026-11-29. Since 2026-12-08 Bridge Wars pays first
        // 1,000 and Knock Off 400 (Hajun: "for bridge wars make it so 1st:
        // 1000 coins ... and for knock off make it so its: 1st: 400 coins").
        for game in shown() {
            let first = match game {
                Minigame::BridgeWars => 1000,
                Minigame::KnockOff => 400,
                _ => 300,
            };
            assert_eq!((fee(game), reward(game)), (0, first), "{game:?}");
        }
        // Every game at its fee, the four's by their tables, Bridge Wars' by
        // its rules, Home Builders' its own; and each to be had with no
        // coins at all ("u can still play when u have 50 coin").
        assert_eq!(fee(Minigame::BridgeWars), roundtown_net::bridge_wars::FEE);
        assert_eq!(fee(Minigame::HouseBuilder), ENTRY);
        for game in CARDS {
            let cost = fee(game);
            if let Some(shape) = tables::shape(game) {
                assert_eq!(cost, shape.fee);
            }
            let (said, tint, able) = price(game, 0, true);
            assert!(able && tint.is_none(), "{game:?}");
            assert_eq!(said, Note::Words(words.free.clone()), "{game:?}");
        }
        // The coin's picture where the words say how many, and no "coins"
        // (Hajun: "(coin_icon) 50"), the file's words round it ("Entrance
        // fee:" and "1st Place Reward:" from 2026-11-29, on the foot should
        // it say them again, `COSTS_IN_THE_FOOT`).
        let reads = |words: &str, coins: u32| words.replace("{coins}", &format!("O {coins}")).trim().to_string();
        let fee = Note::Price {
            words: words.price.clone(),
            coins: 100,
        };
        assert_eq!(fee.parts().1.as_deref(), Some("100"));
        assert_eq!(fee.read(), reads(&words.price, 100));
        assert_eq!(prize(Minigame::KnockOff).read(), reads(&words.reward, 400));
        // (A thousand with its comma, as every number of coins is written.)
        assert_eq!(prize(Minigame::BridgeWars).read(), words.reward.replace("{coins}", "O 1,000").trim());
        assert_eq!(prize(Minigame::HouseBuilder).read(), reads(&words.reward, PRIZES[0] as u32));
        // Blend In needs people, and House Builder since 2026-12-06: offline
        // neither is to be had, whatever you have; the rest are.
        for game in [Minigame::BlendIn, Minigame::HouseBuilder] {
            assert_eq!(price(game, 10_000, false).0, Note::Words(words.online_only.clone()), "{game:?}");
            assert!(!price(game, 10_000, false).2, "{game:?}");
            assert!(price(game, 10_000, true).2, "{game:?}");
        }
        for game in [Minigame::BridgeWars, Minigame::KnockOff, Minigame::BridgeRace, Minigame::LastStand] {
            assert!(price(game, 10_000, false).2, "{game:?}");
        }
        // Words with no price in them are words.
        assert_eq!(Note::Words("Free".into()).parts(), ("Free".to_string(), None, String::new()));
    }

    #[test]
    fn the_black_screen_lifts_where_each_game_is_played() {
        let mut islands = Islands::default();
        // Nothing loaded: nowhere to have landed.
        assert!(!landed(Minigame::KnockOff, Venue::KnockOff, &islands, false));
        islands.set_for_tests(Venue::Town);
        islands.set_for_tests(Venue::KnockOff);
        islands.set_for_tests(Venue::Lobby);
        for found in [false, true] {
            assert!(landed(Minigame::KnockOff, Venue::KnockOff, &islands, found));
            assert!(!landed(Minigame::KnockOff, Venue::Town, &islands, found), "not yet seated");
            // Blend In on the town's map, which is loaded with the town.
            assert!(landed(Minigame::BlendIn, Venue::BlendIn, &islands, found));
            assert!(!landed(Minigame::BlendIn, Venue::Town, &islands, found));
        }
        // Home Builders anywhere loaded, as ever; but over a search that
        // has found it (`search`, since 2026-11-30), only in its lobby, as
        // the server moves you there a moment after.
        assert!(landed(Minigame::HouseBuilder, Venue::Town, &islands, false));
        assert!(!landed(Minigame::HouseBuilder, Venue::Town, &islands, true));
        assert!(landed(Minigame::HouseBuilder, Venue::Lobby, &islands, true));
        // Bridge Wars on whichever of its maps the server threw (since
        // later on 2026-12-11), each loaded with the rest.
        for map in roundtown_net::ArenaMap::ALL {
            islands.set_for_tests(Venue::Arena(map));
            assert!(landed(Minigame::BridgeWars, Venue::Arena(map), &islands, true), "{map:?}");
        }
        assert!(!landed(Minigame::BridgeWars, Venue::Town, &islands, true), "not yet seated");
    }

    #[test]
    fn a_refusal_lifts_the_black_screen_at_once_for_a_table_alone() {
        use bevy::ecs::system::RunSystemOnce;
        use roundtown_net::Refusal;
        for (pick, at_once) in [
            (Minigame::KnockOff, true),
            (Minigame::BlendIn, true),
            (Minigame::BridgeWars, false),
            (Minigame::HouseBuilder, false),
        ] {
            let mut world = World::new();
            world.init_resource::<Time>();
            world.init_resource::<Islands>();
            world.init_resource::<DialogUp>();
            world.init_resource::<Messages<Tell>>();
            world.init_resource::<Messages<arena::Ask>>();
            world.init_resource::<Messages<builder::Ask>>();
            world.init_resource::<Messages<table::Ask>>();
            world.spawn((Player, Venue::Town));
            // Down a moment, the game asked for, and nowhere yet.
            world.insert_resource(Loading {
                pick,
                age: LOADING_IN + 0.1,
                fired: true,
                lifting: None,
                found: false,
            });
            world.resource_mut::<Messages<Tell>>().write(Tell::Refused(Refusal::Busy));
            world.run_system_once(load).expect("loaded");
            assert_eq!(world.resource::<Loading>().lifting.is_some(), at_once, "{pick:?}");
            // Nothing across the screen from here: a table says why itself.
            assert_eq!(world.query::<&Text>().iter(&world).count(), 0, "{pick:?}");
        }
    }
}
