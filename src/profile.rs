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
//! coins. The rest of it is room for what comes (ranks, `assets/ranks`).
//!
//! **Titles**: everyone wears Newcomer, on a grey plate, and has no other
//! yet. The pencil brings up "Choose your title" under it (Hajun's second
//! picture): every title you have, one to a row with a round button beside
//! it, the one you wear filled; a tap on another wears it, on its own
//! plate (his third picture: "S1 Bridge Wars Top 25" on a dark red), and
//! the box goes; its cross takes it away too. The titles to come are the
//! seasons' (`assets/ranks/ranksystem.txt`), the server's to give and to
//! show anyone who opens your profile; until there is one, what you wear is
//! this device's, and is Newcomer.
//!
//! While it is up it is a dialog ([`DialogUp`]): you stand still, and
//! presses are its own. Its cross, a tap anywhere off it, or on desktop
//! `Escape`, shuts it. Its words and colours are `assets/ui.ron`'s
//! (`words.profile`, `colours.profile`, and the windows' own); its sizes
//! are here, as shares of the short side of the screen, off Hajun's
//! pictures (874 by 402, so a share is four of their pixels).

use bevy::prelude::*;

use crate::Player;
use crate::builder::DIALOG_LAYER;
use crate::hud::{self, DialogUp, TakesPress, YourName, YourTag};
use crate::lobby::Balance;
use crate::net::Online;
use crate::rank::{self, Ranked};
use crate::ui::{UiChanged, fill, ui};
use crate::window;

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
        .init_resource::<Titles>()
        .add_observer(choose)
        .add_systems(Update, (gather, hook, keys, redraw).chain());
}

/// A title worn under your name on your profile. Everyone has Newcomer from
/// the start (Hajun, 2026-11-30); and a season's for each game placed in
/// that season, by the best tier reached in it or a Top 100 place at its
/// end, the server's to give as the season closes (`rank`, since
/// 2026-11-30): "S1 Bridge Wars Gold", "S1 Bridge Wars Top 25".
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub(crate) enum Title {
    #[default]
    Newcomer,
    Season(roundtown_net::rank::Title),
}

impl Title {
    /// What it says, as the file has it.
    fn words(self) -> String {
        let ui = ui();
        match self {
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
        }
    }

    /// The colour of its plate.
    fn colour(self) -> Color {
        match self {
            Title::Newcomer => ui().colours.profile.newcomer,
            Title::Season(title) => rank::plate_colour(title.tier, title.top.is_some()),
        }
    }
}

/// The titles you have, as the server says where you stand (`rank`): the
/// seasons', the newest first, after Newcomer. Offline what you had is
/// kept.
fn gather(ranked: Res<Ranked>, mut titles: ResMut<Titles>) {
    if !ranked.is_changed() {
        return;
    }
    let Some(standings) = &ranked.standings else {
        return;
    };
    let mut seasons: Vec<_> = standings.titles.clone();
    seasons.sort_by(|a, b| b.season.cmp(&a.season).then(roundtown_net::rank::number(a.game).cmp(&roundtown_net::rank::number(b.game))));
    let owned: Vec<Title> = std::iter::once(Title::Newcomer).chain(seasons.into_iter().map(Title::Season)).collect();
    if titles.owned != owned {
        titles.owned = owned;
    }
}

/// The titles you have, and the one you wear.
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

/// Whether the window is up, whether the box that chooses a title is up over
/// it, and whether it is to be drawn again ([`redraw`]); the pencil, drawn
/// once.
#[derive(Resource, Default)]
struct Profile {
    open: bool,
    choosing: bool,
    dirty: bool,
    pencil: Handle<Image>,
}

/// The root of the window, over the whole screen.
#[derive(Component)]
struct ProfileDialog;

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
        }
        Choice::Close => {
            close(&mut commands, &mut profile, &mut up, &dialogs);
            return;
        }
        Choice::Titles => profile.choosing = true,
        Choice::Back => profile.choosing = false,
        Choice::Wear(title) => {
            if titles.owned.contains(&title) && titles.worn != title {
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
/// connection, and on desktop the file's colours and words.
#[allow(clippy::too_many_arguments)]
fn redraw(
    changed: Res<UiChanged>,
    me: Query<(&Name, Ref<Balance>), With<Player>>,
    (tag, online, assets): (Res<YourTag>, Res<Online>, Res<AssetServer>),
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
        || titles.is_changed();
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
    let (colours, words) = (ui.colours.window, &ui.words.profile);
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
    let worn = view.titles.worn;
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
            BackgroundColor(worn.colour()),
            Pickable::IGNORE,
            children![window::words(worn.words(), TITLE, ui.colours.profile.title_words)],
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
            window::words(words.balance.clone(), BALANCE, colours.name),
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
    if view.choosing {
        chooser(commands, assets, panel, view.titles);
    }
}

/// The box that chooses a title (Hajun's second picture): "Choose your
/// title" and its cross along its top, and a row for each title you have,
/// a round button beside its words, filled for the one you wear. Under the
/// title's plate, over the window, which is not darkened round it.
fn chooser(commands: &mut Commands, assets: &AssetServer, panel: Entity, titles: &Titles) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.profile);
    let row = commands
        .spawn((
            ChildOf(panel),
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(CHOOSE_DOWN),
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
        window::words(words.choose_title.clone(), CHOOSE_HEADING, colours.name),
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
    for &title in &titles.owned {
        let worn = title == titles.worn;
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
                window::words(title.words(), CHOOSE_WORDS, colours.name),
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
        assert_eq!(Title::Newcomer.words(), "Newcomer");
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
}
