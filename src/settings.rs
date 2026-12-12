//! Settings: the gear beside your name, and the window it opens, with a tab for
//! each kind (Hajun, 2026-10-31: "a setting icon in top right corner ... a
//! semi transparent greyish rectangular popup which will have all sorts of
//! different useful settings"): Graphics (since 2026-12-02, [`graphics`]:
//! shadows and clouds, both on as the game comes, shadows since 2026-12-12
//! and off until then); Controls, with nothing in it
//! yet; Audio (since 2026-12-01; Hajun: "put an audio panel maybe right side
//! of controls. and put a music selector, and put a music volume and a sound
//! effects bar that u can drag from 0~100%"), with the music chosen by the
//! arrows either side of its name, and a bar for how loud it plays and one
//! for the sound effects (`sound::Audio`); and Accounts, with Sign in with
//! Google and Sign in with Apple, blocked out until there is a sign-in to
//! be had, and Delete account. **Your name, with a pencil at the end of its
//! row to change it, stood over them until 2026-12-06** ([`EDIT_NAME`]):
//! it is changed on your profile now, by the pencil beside your name
//! there (`profile`), in the same box. From 2026-10-08 until
//! then your account was a round button beside your balance, shown online
//! only; the gear was top right for an hour, until Hajun's sketch of the
//! screen put it beside your name (`hud`).
//!
//! **It is drawn as the friends' panel is** (`window`, since 2026-11-14;
//! Hajun: "I think I like the ui design/color choice/ close button layout/
//! etc. of the friends tab. I want to use this same design style throughout
//! the project"): the same dark see-through window of the same size, with
//! nothing dimmed round it, its tabs along the top with a white line under
//! the one shown, the bare white cross in its corner, and what is in it
//! from the left, your account on a row as a friend is on theirs. Until
//! then it was a grey glass over the dimmed screen, its tabs gold and grey
//! pills, its cross a disc hung off its corner, and what was in it down its
//! middle on big round-ended buttons.
//!
//! The pencil brings a box up over the window, "Edit name", with your name
//! in it to type into (`signup::NameBox`) and Save, which makes it your name
//! everywhere the sign-up's did (`signup::wear`): in the town's room, over
//! your head, and, online, with the server. The box and what Save does are
//! the profile's too, which brings them up over its own window
//! ([`rename_box`], [`rename`], [`light_rename_save`]).
//!
//! Deleting asks once more, in a box over the window, then asks the login to
//! forget the account and everything kept about it (`login::delete`): Apple
//! asks for a way to delete an account inside the app, even one nobody
//! signed up for (`MULTIPLAYER.md`, "Before a public online release"), and
//! every account here is one of those, made by the login the first time a
//! device asks to play. Then this device forgets its secret and who it was
//! (`signup::Profile`), and starts over from the sign-up's pages as someone
//! new.
//!
//! While the window is up it is a dialog like House Builder's others
//! ([`DialogUp`]): you stand still, and presses go to it alone. The cross in
//! its corner, a tap anywhere off it, or on desktop `Escape`, shuts it; from
//! a box over it, Cancel, a tap on the dark round the box or `Escape` goes
//! back to the window.

use std::sync::Mutex;
use std::sync::mpsc::{Receiver, TryRecvError};

use bevy::prelude::*;

use crate::builder::{self, DIALOG_LAYER, Fill};
use crate::hud::{self, BarLeft, DialogUp, TakesPress};
use crate::lobby::Lobby;
use crate::net::{Link, Online};
use crate::signup::{self, NameBox, Profile, Save, Signup};
use crate::sound::{self, Audio};
use crate::ui::{UiChanged, ui};
use crate::window::{self, Look};
use crate::Player;

mod graphics;

pub(crate) use graphics::Graphics;

/// Sizes, as shares of the short side of the screen, where they are not the
/// windows' own (`window`): the Accounts tab's buttons, wide enough for
/// "Sign in with Google" on one line; and the boxes that come up over the
/// window, Edit name's, for the longest name there is, and the question
/// asked before an account is deleted, for its two lines. The colours and
/// the words are `assets/ui.ron`'s (`ui`).
const CHOICE_WIDTH: f32 = 38.0;
const RENAME_WIDTH: f32 = 62.0;
const SURE_WIDTH: f32 = 62.0;

/// Whether the Accounts tab has your name on a row of its own, with the
/// pencil that changes it at the row's end, over the sign-ins. Off since
/// 2026-12-06 (Hajun, 2026-12-05: "in the profile panel, next to ur
/// username, put a pencil icon too, and that should bring up the change
/// username popup - rn that option is in settings -> accounts. remove it
/// from there and put it in ur profile page"): the name is changed on your
/// profile (`profile`), in this module's box ([`rename_box`]), and the tab
/// has the sign-ins and Delete account. On, the row is back as it was, and
/// the name may be changed from either.
pub(crate) const EDIT_NAME: bool = false;

/// The Audio tab's, as shares of the short side of the screen: the words
/// down its left, wide enough for "Sound Effects"; the number at the end of
/// each bar, for "100%"; the bars and their knobs, as the piggy bank's
/// (`storage`); and the box with the music's name in it. Mine.
const LABEL_WIDTH: f32 = 30.0;
const PERCENT_WIDTH: f32 = 11.0;
const BAR: f32 = 1.6;
const KNOB: f32 = 4.4;
const TRACK_HEIGHT: f32 = 6.4;

/// The Graphics tab's, as a share of the short side of the screen: the
/// button at the end of a row, for "On" and "Off". Mine.
const SWITCH_WIDTH: f32 = 14.0;

pub(crate) fn plugin(app: &mut App) {
    graphics::plugin(app);
    app.init_resource::<Settings>()
        .init_resource::<Deleting>()
        .add_observer(choose)
        .add_systems(Update, (spawn_button, redraw, keys, edit_name, light_save, deleted, follow_the_bars).chain());
}

/// The window, while it is up, the tab it shows, and what is up over it.
#[derive(Resource, Default)]
struct Settings {
    window: Option<Entity>,
    tab: Tab,
    /// The pencil, drawn once.
    pencil: Handle<Image>,
    /// The box up over the window, if one is.
    over: Option<Over>,
    /// A press on one of the buttons to do with your name, to be acted on
    /// ([`edit_name`]).
    pressed: Option<Choice>,
}

/// A box up over the window.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Over {
    /// Edit name: your name in a box to type into.
    Rename,
    /// Asked once more, before an account goes for good.
    Delete,
}

/// The gear beside your name.
#[derive(Component)]
struct SettingsButton;

/// The root of the window, over the whole screen.
#[derive(Component)]
struct SettingsDialog;

/// The window's tabs, in order.
#[derive(Component, Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tab {
    #[default]
    Graphics,
    Controls,
    Audio,
    Accounts,
}

impl Tab {
    const ALL: [Tab; 4] = [Tab::Graphics, Tab::Controls, Tab::Audio, Tab::Accounts];

    /// What the tab is called, as the file has it.
    fn title(self) -> String {
        let ui = ui();
        let words = &ui.words.settings;
        match self {
            Tab::Graphics => words.graphics.clone(),
            Tab::Controls => words.controls.clone(),
            Tab::Audio => words.audio.clone(),
            Tab::Accounts => words.accounts.clone(),
        }
    }
}

/// What a press on one of the settings' buttons does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Choice {
    /// Open the window.
    Open,
    /// Put it away again.
    Close,
    /// Show this tab.
    Show(Tab),
    /// Change your name: the pencil.
    Rename,
    /// Make the name typed your name.
    SaveName,
    /// Keep the name you had: back to the window.
    CancelRename,
    /// Delete the account: asked once more first.
    Delete,
    /// Not after all: back to the window.
    Back,
    /// Delete it, really.
    Confirm,
    /// The music `by` on from the one chosen: the arrows either side of its
    /// name.
    Track(i32),
    /// Shadows on, if they are off, and off, if they are on: the Graphics
    /// tab's first button; and the clouds, its second.
    Shadows,
    Clouds,
}

/// The login's answer, while it is being asked to delete your account.
#[derive(Resource, Default)]
struct Deleting(Option<Mutex<Receiver<Result<(), String>>>>);

/// Everything the window is drawn from ([`window`]).
struct View<'a> {
    tab: Tab,
    over: Option<Over>,
    online: &'a Online,
    profile: &'a Profile,
    pencil: Handle<Image>,
    /// What is typed so far, while your name is being changed.
    typed: &'a str,
    /// Whether what is typed is a name that can be saved.
    saves: bool,
    /// What you have chosen to hear.
    audio: &'a Audio,
    /// What you have chosen to have drawn.
    graphics: &'a Graphics,
}

/// The gear, on the bar top left as it comes up: as the app opens, and again
/// whenever the bar is put up afresh in the file's colours (`hud::restyle`).
fn spawn_button(
    bars: Query<Entity, Added<BarLeft>>,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut settings: ResMut<Settings>,
    mut commands: Commands,
) {
    for bar in &bars {
        if settings.pencil == Handle::default() {
            settings.pencil = images.add(hud::pencil());
        }
        // After your name and the person beside it, in the buttons' own
        // style, with Material's gear on it (`hud::ICONS`; one drawn in code
        // until 2026-11-01, when Hajun asked for the one in their
        // screenshot).
        commands.spawn((
            ChildOf(bar),
            SettingsButton,
            Choice::Open,
            hud::round_button(assets.load("icons/settings.png"), hud::SMALL_BUTTON, Node::default()),
        ));
    }
}

/// Draws the window again in the file's colours and words as it changes on
/// desktop (`ui::reread`), on the tab it is on and with whatever is up over
/// it, what is typed there kept.
#[allow(clippy::too_many_arguments)]
fn redraw(
    changed: Res<UiChanged>,
    online: Res<Online>,
    profile: Res<Profile>,
    name_box: Res<NameBox>,
    audio: Res<Audio>,
    graphics: Res<Graphics>,
    assets: Res<AssetServer>,
    mut settings: ResMut<Settings>,
    dialogs: Query<Entity, With<SettingsDialog>>,
    mut commands: Commands,
) {
    if !changed.is_changed() || changed.is_added() || settings.window.is_none() {
        return;
    }
    show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio, &graphics);
}

/// Opens the window, and goes on from there as its buttons are pressed.
#[allow(clippy::too_many_arguments)]
fn choose(
    click: On<Pointer<Click>>,
    choices: Query<&Choice>,
    online: Res<Online>,
    profile: Res<Profile>,
    link: Res<Link>,
    assets: Res<AssetServer>,
    mut settings: ResMut<Settings>,
    mut name_box: ResMut<NameBox>,
    mut up: ResMut<DialogUp>,
    dialogs: Query<Entity, With<SettingsDialog>>,
    mut deleting: ResMut<Deleting>,
    mut audio: ResMut<Audio>,
    mut graphics: ResMut<Graphics>,
    mut commands: Commands,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    let Ok(&choice) = choices.get(click.entity) else {
        return;
    };
    // (What the window is drawn with, as things stand.)
    let audio_now = audio.clone();
    let graphics_now = graphics.clone();
    match choice {
        Choice::Open if !up.0 => {
            settings.over = None;
            // Always on its first tab (Hajun, 2026-11-27, of the friends'
            // panel: "this goes for the settings page too").
            settings.tab = Tab::default();
            show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio_now, &graphics_now);
            up.0 = true;
        }
        Choice::Open => {}
        Choice::Close => {
            close(&mut commands, &mut settings, &mut name_box, &mut up, &dialogs);
        }
        Choice::Show(tab) => {
            if settings.tab != tab {
                settings.tab = tab;
                show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio_now, &graphics_now);
            }
        }
        Choice::Rename | Choice::SaveName | Choice::CancelRename => {
            settings.pressed = Some(choice);
        }
        Choice::Delete => {
            settings.over = Some(Over::Delete);
            show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio_now, &graphics_now);
        }
        Choice::Back => {
            settings.over = None;
            show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio_now, &graphics_now);
        }
        // Another piece of music, which plays from its start
        // (`sound::follow`); its name changes in place
        // ([`follow_the_bars`]).
        Choice::Track(by) => audio.step(by),
        // Shadows, the other way from how they were (`sky::cast_shadows`
        // follows), and the tab drawn again with its button saying so.
        Choice::Shadows | Choice::Clouds => {
            if choice == Choice::Shadows {
                graphics.shadows = !graphics.shadows;
            } else {
                graphics.clouds = !graphics.clouds;
            }
            let graphics_now = graphics.clone();
            show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio_now, &graphics_now);
        }
        Choice::Confirm => {
            close(&mut commands, &mut settings, &mut name_box, &mut up, &dialogs);
            let ui = ui();
            let words = &ui.words.settings;
            match link.delete_account() {
                Some(answer) => {
                    deleting.0 = Some(Mutex::new(answer));
                    hud::announce(&mut commands, None, &words.deleting, hud::CAPTION, 2.0);
                }
                None => {
                    hud::announce(&mut commands, None, &words.not_online_try, hud::CAPTION, 3.0);
                }
            }
        }
    }
}

/// Puts the window up as things stand, on its tab and with whatever is up
/// over it, in place of the one that was up.
#[allow(clippy::too_many_arguments)]
fn show(
    commands: &mut Commands,
    assets: &AssetServer,
    settings: &mut Settings,
    dialogs: &Query<Entity, With<SettingsDialog>>,
    online: &Online,
    profile: &Profile,
    name_box: &NameBox,
    audio: &Audio,
    graphics: &Graphics,
) {
    take_down(commands, dialogs);
    let renaming = settings.over == Some(Over::Rename);
    let view = View {
        tab: settings.tab,
        over: settings.over,
        online,
        profile,
        pencil: settings.pencil.clone(),
        typed: if renaming && name_box.up() { name_box.text() } else { "" },
        saves: renaming && name_box.name().is_some(),
        audio,
        graphics,
    };
    settings.window = Some(window(commands, assets, &view));
}

/// Takes the window down, with whatever was up over it.
fn close(
    commands: &mut Commands,
    settings: &mut Settings,
    name_box: &mut NameBox,
    up: &mut DialogUp,
    dialogs: &Query<Entity, With<SettingsDialog>>,
) {
    take_down(commands, dialogs);
    // What was being typed goes with the box it was typed in.
    if settings.over == Some(Over::Rename) {
        name_box.close();
    }
    settings.window = None;
    settings.over = None;
    if up.0 {
        up.0 = false;
    }
}

fn take_down(commands: &mut Commands, dialogs: &Query<Entity, With<SettingsDialog>>) {
    for dialog in dialogs {
        commands.entity(dialog).despawn();
    }
}

/// The window as things stand: its tabs along its top, the cross in its
/// corner, what the tab shown holds, and whatever is up over it. Returns its
/// root, which is over the whole screen, shows nothing, and shuts the
/// window at a tap.
fn window(commands: &mut Commands, assets: &AssetServer, view: &View) -> Entity {
    let root = commands
        .spawn((
            SettingsDialog,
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
    let tabs = commands.spawn((ChildOf(panel), window::header())).id();
    for each in Tab::ALL {
        let shown = each == view.tab;
        commands.spawn((
            ChildOf(tabs),
            Choice::Show(each),
            window::tab(shown),
            children![window::words(each.title(), window::TAB_TEXT, window::tab_ink(shown))],
        ));
    }
    commands.spawn((ChildOf(panel), window::cross(assets.load("icons/close.png"), Choice::Close)));
    // What the tab holds, from the left and the top, as a list of friends
    // is.
    let body = commands
        .spawn((
            ChildOf(panel),
            Node {
                flex_grow: 1.0,
                min_height: Val::ZERO,
                flex_direction: FlexDirection::Column,
                margin: UiRect::top(Val::VMin(1.2)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    match view.tab {
        Tab::Graphics => graphics_tab(commands, body, view),
        Tab::Audio => audio_tab(commands, assets, body, view),
        Tab::Accounts => accounts(commands, assets, body, view),
        Tab::Controls => {}
    }
    match view.over {
        Some(Over::Rename) => rename_box(commands, panel, view.typed, view.saves, Choice::CancelRename, Choice::SaveName),
        Some(Over::Delete) => sure(commands, panel),
        None => {}
    }
    root
}

/// The Accounts tab: with [`EDIT_NAME`], who you are, on a row as a friend
/// is on theirs, with the pencil at its end to change your name; the
/// sign-ins to come, blocked out; and, at the foot of the window, Delete
/// account.
fn accounts(commands: &mut Commands, assets: &AssetServer, body: Entity, view: &View) {
    let ui = ui();
    let words = &ui.words.settings;
    if EDIT_NAME {
        name_row(commands, assets, body, view);
    }
    commands.spawn((
        ChildOf(body),
        Node {
            column_gap: Val::VMin(2.0),
            margin: UiRect::top(Val::VMin(if EDIT_NAME { 1.6 } else { 0.4 })),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![
            window::choice_wide(words.sign_in_google.clone(), Look::Blocked, CHOICE_WIDTH),
            window::choice_wide(words.sign_in_apple.clone(), Look::Blocked, CHOICE_WIDTH),
        ],
    ));
    // Whatever room is left, so that Delete account stands at the foot of
    // the window, away from the rest.
    commands.spawn((
        ChildOf(body),
        Node {
            flex_grow: 1.0,
            ..default()
        },
        Pickable::IGNORE,
    ));
    commands.spawn((
        ChildOf(body),
        Node {
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![(Choice::Delete, window::choice_wide(words.delete_account.clone(), Look::No, CHOICE_WIDTH))],
    ));
}

/// The Accounts tab's first row, with [`EDIT_NAME`]: who you are, as a
/// friend is on theirs, and the pencil at its end to change your name.
fn name_row(commands: &mut Commands, assets: &AssetServer, body: Entity, view: &View) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.settings);
    // The name you chose, which the server takes on a moment after it is
    // changed; the server's only before you have chosen one.
    let name = if view.profile.set() {
        view.profile.name.clone()
    } else {
        view.online.me().map_or(words.not_signed_up.clone(), |me| me.name.clone())
    };
    let here = view.online.is();
    let standing = if here { words.guest.clone() } else { words.not_online.clone() };
    commands.spawn((
        ChildOf(body),
        Node {
            height: Val::VMin(window::ROW),
            align_items: AlignItems::Center,
            column_gap: Val::VMin(2.2),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![
            window::avatar(assets.load("icons/person.png"), window::AVATAR, here),
            (
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    min_width: Val::ZERO,
                    row_gap: Val::VMin(0.3),
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    window::words(name, window::NAME, colours.name),
                    window::words(standing, window::STATUS, colours.status),
                ],
            ),
            (Choice::Rename, window::round(view.pencil.clone(), window::ROW_BUTTON, true)),
        ],
    ));
}

/// The Graphics tab: what is worth having drawn and costs the phone more
/// to draw (`graphics`), a row each as a friend is on theirs, what it is
/// over a line about it, and at the row's end a button that says whether
/// it is on, green, or off, and turns it the other way at a press.
fn graphics_tab(commands: &mut Commands, body: Entity, view: &View) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.settings);
    for (what, about, on, choice) in [
        (&words.shadows, &words.shadows_about, view.graphics.shadows, Choice::Shadows),
        (&words.clouds, &words.clouds_about, view.graphics.clouds, Choice::Clouds),
    ] {
        let (says, look) = switch(on);
        commands.spawn((
            ChildOf(body),
            Node {
                height: Val::VMin(window::ROW),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(2.2),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![
                (
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.0,
                        min_width: Val::ZERO,
                        row_gap: Val::VMin(0.3),
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        window::words(what.clone(), window::NAME, colours.name),
                        window::words(about.clone(), window::STATUS, colours.status),
                    ],
                ),
                (choice, window::choice_wide(says, look, SWITCH_WIDTH)),
            ],
        ));
    }
}

/// What the button at the end of a row of the Graphics tab says, and how
/// it looks: "On" in the green of a yes, or "Off" in a quiet grey.
fn switch(on: bool) -> (String, Look) {
    let words = &ui().words.settings;
    if on { (words.on.clone(), Look::Yes) } else { (words.off.clone(), Look::Quiet) }
}

/// Which of the Audio tab's bars: how loud the music plays, or the sound
/// effects.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Loudness {
    Music,
    Effects,
}

impl Loudness {
    /// How far along its bar is, from 0 to 1.
    fn of(self, audio: &Audio) -> f32 {
        match self {
            Loudness::Music => audio.music,
            Loudness::Effects => audio.effects,
        }
    }

    /// Its bar `share` along, to the nearest of its hundred steps; and
    /// nothing changed if it is there already (a finger held still on a
    /// bar is pressing it every frame).
    fn set(self, audio: &mut ResMut<Audio>, share: f32) {
        let share = (share.clamp(0.0, 1.0) * 100.0).round() / 100.0;
        if self.of(audio) == share {
            return;
        }
        match self {
            Loudness::Music => audio.music = share,
            Loudness::Effects => audio.effects = share,
        }
    }
}

/// A bar of the Audio tab, its fill and its knob, and the number at its
/// end, which follow it as it is dragged with nothing drawn again
/// ([`follow_the_bars`]); and the name of the music chosen.
#[derive(Component)]
struct AudioBar(Loudness);
#[derive(Component)]
struct AudioFill(Loudness);
#[derive(Component)]
struct AudioKnob(Loudness);
#[derive(Component)]
struct AudioPercent(Loudness);
#[derive(Component)]
struct TrackTitle;

/// A bar `share` of the way along, as its number says it ("75%").
fn percent(share: f32) -> String {
    let number = format!("{}", (share.clamp(0.0, 1.0) * 100.0).round() as u32);
    crate::ui::fill(&ui().words.settings.percent, &[("percent", &number)])
}

/// The Audio tab: the music, with an arrow either side of its name to
/// choose another (each greyed while there is no other), and a bar for how
/// loud it plays and one for the sound effects, each dragged, or pressed
/// anywhere along it, from 0 to 100%, the number at its end. Each a row,
/// as a friend is, the words down the left.
fn audio_tab(commands: &mut Commands, assets: &AssetServer, body: Entity, view: &View) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.settings);
    let row = || {
        (
            Node {
                height: Val::VMin(window::ROW),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(2.2),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        )
    };
    let label = |text: String| {
        (
            Node {
                width: Val::VMin(LABEL_WIDTH),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![window::words(text, window::NAME, colours.name)],
        )
    };
    let music = commands.spawn((ChildOf(body), row())).id();
    commands.spawn((ChildOf(music), label(words.music.clone())));
    let others = sound::TRACKS.len() > 1;
    let back: Handle<Image> = assets.load("icons/back.png");
    commands.spawn((ChildOf(music), Choice::Track(-1), arrow(back.clone(), false, others)));
    commands.spawn((
        ChildOf(music),
        Node {
            flex_grow: 1.0,
            min_width: Val::ZERO,
            height: Val::VMin(TRACK_HEIGHT),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(0.8)),
            overflow: Overflow::clip_x(),
            ..default()
        },
        BackgroundColor(colours.field),
        Pickable::IGNORE,
        children![(TrackTitle, window::words(view.audio.track().title(), window::NAME, colours.name))],
    ));
    commands.spawn((ChildOf(music), Choice::Track(1), arrow(back, true, others)));
    for (which, title) in [(Loudness::Music, words.music_volume.clone()), (Loudness::Effects, words.effects_volume.clone())] {
        let share = which.of(view.audio);
        let line = commands.spawn((ChildOf(body), row())).id();
        commands.spawn((ChildOf(line), label(title)));
        bar(commands, line, which, share);
        commands.spawn((
            ChildOf(line),
            Node {
                width: Val::VMin(PERCENT_WIDTH),
                justify_content: JustifyContent::FlexEnd,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![(AudioPercent(which), window::words(percent(share), window::NAME, colours.name))],
        ));
    }
}

/// An arrow on a round button, as the window's other round buttons are
/// (`window::round`): the chevron back, or, turned the other way, on; or,
/// if there is nowhere to go, one that shows so.
fn arrow(image: Handle<Image>, on: bool, able: bool) -> impl Bundle {
    let colours = ui().colours.window;
    (
        TakesPress,
        Button,
        Node {
            width: Val::VMin(window::SMALL_BUTTON),
            height: Val::VMin(window::SMALL_BUTTON),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::Percent(50.0)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(colours.button),
        Fill {
            idle: colours.button,
            lit: if able { colours.button_lit } else { colours.button },
        },
        children![(
            ImageNode {
                flip_x: on,
                ..ImageNode::new(image).with_color(if able { colours.button_mark } else { colours.button_off })
            },
            Node {
                width: Val::Percent(58.0),
                height: Val::Percent(58.0),
                ..default()
            },
            Pickable::IGNORE,
        )],
    )
}

/// A bar of the Audio tab, as the piggy bank's is (`storage`): its whole
/// length, how far along it is, and a knob there. A press anywhere on it,
/// or a drag along it, puts it there.
fn bar(commands: &mut Commands, row: Entity, which: Loudness, share: f32) {
    let colours = ui().colours.window;
    commands
        .spawn((
            ChildOf(row),
            AudioBar(which),
            TakesPress,
            Node {
                flex_grow: 1.0,
                min_width: Val::ZERO,
                height: Val::VMin(KNOB),
                margin: UiRect::horizontal(Val::VMin(KNOB * 0.5)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(Color::NONE),
            children![
                (
                    Node {
                        width: Val::Percent(100.0),
                        height: Val::VMin(BAR),
                        border_radius: BorderRadius::all(Val::VMin(BAR)),
                        ..default()
                    },
                    BackgroundColor(colours.bar),
                    Pickable::IGNORE,
                    children![(
                        AudioFill(which),
                        Node {
                            width: Val::Percent(share * 100.0),
                            height: Val::Percent(100.0),
                            border_radius: BorderRadius::all(Val::VMin(BAR)),
                            ..default()
                        },
                        BackgroundColor(colours.bar_fill),
                        Pickable::IGNORE,
                    )],
                ),
                (
                    AudioKnob(which),
                    Node {
                        position_type: PositionType::Absolute,
                        left: Val::Percent(share * 100.0),
                        width: Val::VMin(KNOB),
                        height: Val::VMin(KNOB),
                        margin: UiRect::left(Val::VMin(-KNOB * 0.5)),
                        border_radius: BorderRadius::all(Val::Percent(50.0)),
                        ..default()
                    },
                    BackgroundColor(colours.line),
                    Pickable::IGNORE,
                ),
            ],
        ))
        .observe(press_bar)
        .observe(drag_bar);
}

/// A finger put on a bar, or dragged along it: that far along.
fn press_bar(press: On<Pointer<Press>>, bars: Query<(&AudioBar, &ComputedNode, &UiGlobalTransform)>, mut audio: ResMut<Audio>) {
    if let Ok((bar, node, place)) = bars.get(press.entity) {
        bar.0.set(&mut audio, crate::storage::along_the_bar(node, place, press.pointer_location.position));
    }
}

fn drag_bar(drag: On<Pointer<Drag>>, bars: Query<(&AudioBar, &ComputedNode, &UiGlobalTransform)>, mut audio: ResMut<Audio>) {
    if let Ok((bar, node, place)) = bars.get(drag.entity) {
        bar.0.set(&mut audio, crate::storage::along_the_bar(node, place, drag.pointer_location.position));
    }
}

/// The Audio tab as what is chosen changes, in place, with nothing drawn
/// again (drawn again, a bar a finger is dragging would go with the drag):
/// each bar's fill and knob, the number at its end, and the music's name.
/// Only what differs is written.
fn follow_the_bars(
    audio: Res<Audio>,
    mut fills: Query<(&AudioFill, &mut Node), Without<AudioKnob>>,
    mut knobs: Query<(&AudioKnob, &mut Node), Without<AudioFill>>,
    mut numbers: Query<(&AudioPercent, &mut Text), Without<TrackTitle>>,
    mut titles: Query<&mut Text, (With<TrackTitle>, Without<AudioPercent>)>,
) {
    if !audio.is_changed() {
        return;
    }
    for (fill, mut node) in &mut fills {
        let width = Val::Percent(fill.0.of(&audio) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    for (knob, mut node) in &mut knobs {
        let left = Val::Percent(knob.0.of(&audio) * 100.0);
        if node.left != left {
            node.left = left;
        }
    }
    for (number, mut text) in &mut numbers {
        let said = percent(number.0.of(&audio));
        if text.0 != said {
            text.0 = said;
        }
    }
    let title = audio.track().title();
    for mut text in &mut titles {
        if text.0 != title {
            title.clone_into(&mut text.0);
        }
    }
}

/// The box that changes your name, up over the window `panel`: the name in
/// a box to type into (`typed`, what is in it so far), a line that says so
/// when the name typed cannot be had, Cancel, and Save, green if `saves`
/// and grey if not ([`light_rename_save`] keeps it so as you type). A press
/// on Cancel or on the dark round the box is `cancel`'s, on Save `save`'s:
/// the Accounts tab's, with [`EDIT_NAME`], and the profile's
/// (`profile`, since 2026-12-06). On a phone it slides up out from under
/// the keyboard (`signup::LiftsForKeyboard`), as the friends' boxes do.
pub(crate) fn rename_box<C: Component + Copy>(commands: &mut Commands, panel: Entity, typed: &str, saves: bool, cancel: C, save: C) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.settings);
    let within = window::popup(commands, panel, RENAME_WIDTH, true, cancel);
    commands.spawn((ChildOf(within), window::words(words.edit_name.clone(), window::TITLE, colours.title)));
    commands.spawn((
        ChildOf(within),
        signup::field(
            typed,
            Node {
                height: Val::VMin(window::FIELD_HEIGHT),
                padding: UiRect::horizontal(Val::VMin(2.4)),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(Val::VMin(0.8)),
                overflow: Overflow::clip_x(),
                ..default()
            },
            window::FIELD_TEXT,
            colours.field,
            colours.name,
        ),
    ));
    // "Pick another name.", while the one typed has a swear word in it;
    // nothing otherwise, and as tall either way. From the left, under the
    // box it is about.
    commands
        .spawn((ChildOf(within), signup::name_notice("", window::NOTICE_TEXT, colours.status)))
        .insert(TextLayout::justify(Justify::Left));
    commands.spawn((
        ChildOf(within),
        window::choices(),
        children![
            (cancel, window::choice(words.cancel.clone(), Look::No)),
            (Save, save, window::choice(words.save.clone(), save_look(saves))),
        ],
    ));
}

/// Asked once more, in a box over the window, before an account goes for
/// good. Delete is the dark red of the window's Delete account, and
/// Cancel a quiet grey: nothing here is the green of a yes.
fn sure(commands: &mut Commands, panel: Entity) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.settings);
    let within = window::popup(commands, panel, SURE_WIDTH, false, Choice::Back);
    commands.spawn((ChildOf(within), builder::label(words.delete_sure.clone(), window::TITLE, colours.title)));
    commands.spawn((
        ChildOf(within),
        builder::label(words.delete_warning.clone(), window::CHOICE_TEXT, colours.status),
    ));
    commands.spawn((
        ChildOf(within),
        window::choices(),
        children![
            (Choice::Back, window::choice(words.cancel.clone(), Look::Quiet)),
            (Choice::Confirm, window::choice(words.delete.clone(), Look::No)),
        ],
    ));
}

/// How Save looks: green while what is typed can be saved, and greyed
/// while it is no name.
fn save_look(able: bool) -> Look {
    if able { Look::Yes } else { Look::Greyed }
}

/// The pencil, Save and Cancel, and Enter in the box: from the Accounts tab
/// to the box that changes your name, and back to the tab, with the name
/// changed or not.
#[allow(clippy::too_many_arguments)]
fn edit_name(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut settings: ResMut<Settings>,
    mut name_box: ResMut<NameBox>,
    mut profile: ResMut<Profile>,
    mut lobby: ResMut<Lobby>,
    online: Res<Online>,
    dialogs: Query<Entity, With<SettingsDialog>>,
    mut me: Query<(&mut Name, &mut WorldAssetRoot), With<Player>>,
    assets: Res<AssetServer>,
    audio: Res<Audio>,
    graphics: Res<Graphics>,
    mut commands: Commands,
) {
    let renaming = settings.over == Some(Over::Rename);
    let mut choice = settings.pressed.take();
    if choice.is_none()
        && renaming
        && (keyboard.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) || name_box.entered())
    {
        choice = Some(Choice::SaveName);
    }
    match choice {
        Some(Choice::Rename) if settings.window.is_some() && settings.over.is_none() => {
            settings.over = Some(Over::Rename);
            name_box.open(&profile.name);
        }
        Some(Choice::SaveName) if renaming => {
            if !rename(&mut name_box, &mut profile, &mut lobby, &mut me, &assets) {
                return;
            }
            settings.over = None;
        }
        Some(Choice::CancelRename) if renaming => {
            name_box.close();
            settings.over = None;
        }
        _ => return,
    }
    show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio, &graphics);
}

/// Makes what is typed in the box that changes your name ([`rename_box`])
/// your name, if it is one, everywhere the sign-up's did
/// (`signup::wear`): in the town's room, over your head, and, online, with
/// the server, which the device tells as the profile changes. Then the box
/// is done with. False, and nothing done, while what is typed is no name:
/// Save is grey then, and Enter does nothing. For the Accounts tab and for
/// the profile (`profile`).
pub(crate) fn rename(
    name_box: &mut NameBox,
    profile: &mut ResMut<Profile>,
    lobby: &mut ResMut<Lobby>,
    me: &mut Query<(&mut Name, &mut WorldAssetRoot), With<Player>>,
    assets: &AssetServer,
) -> bool {
    // (The two held as they are, to be written, and so seen to change,
    // only as the name does: the server is told of a profile that has.)
    let Some(name) = name_box.name() else {
        return false;
    };
    if name != profile.name {
        profile.name = name;
        profile.save();
        info!("now {}", profile.name);
        signup::wear(profile, lobby, me, assets);
    }
    name_box.close();
    true
}

/// Greys Save while what is typed is no name.
fn light_save(
    settings: Res<Settings>,
    name_box: Res<NameBox>,
    mut saves: Query<(&mut Fill, &mut BackgroundColor, &Children), With<Save>>,
    mut labels: Query<&mut TextColor>,
) {
    if settings.over != Some(Over::Rename) {
        return;
    }
    light_rename_save(&name_box, &mut saves, &mut labels);
}

/// Save in the box that changes your name ([`rename_box`]) green while
/// what is typed is a name, and grey while it is not: for whichever window
/// has the box up.
pub(crate) fn light_rename_save(
    name_box: &NameBox,
    saves: &mut Query<(&mut Fill, &mut BackgroundColor, &Children), With<Save>>,
    labels: &mut Query<&mut TextColor>,
) {
    let (fill, ink) = save_look(name_box.name().is_some()).colours();
    for (mut was, mut colour, children) in saves {
        if was.idle == fill.idle {
            continue;
        }
        *was = fill;
        colour.0 = fill.idle;
        let mut words = labels.iter_many_mut(children);
        while let Some(mut label) = words.fetch_next() {
            label.0 = ink;
        }
    }
}

/// On desktop, `Escape` shuts the window, or takes away what is up over
/// it.
#[allow(clippy::too_many_arguments)]
fn keys(
    keyboard: Res<ButtonInput<KeyCode>>,
    online: Res<Online>,
    profile: Res<Profile>,
    audio: Res<Audio>,
    graphics: Res<Graphics>,
    assets: Res<AssetServer>,
    mut settings: ResMut<Settings>,
    mut name_box: ResMut<NameBox>,
    mut up: ResMut<DialogUp>,
    dialogs: Query<Entity, With<SettingsDialog>>,
    mut commands: Commands,
) {
    if !keyboard.just_pressed(KeyCode::Escape) || dialogs.is_empty() {
        return;
    }
    match settings.over {
        Some(Over::Rename) => settings.pressed = Some(Choice::CancelRename),
        Some(Over::Delete) => {
            settings.over = None;
            show(&mut commands, &assets, &mut settings, &dialogs, &online, &profile, &name_box, &audio, &graphics);
        }
        None => close(&mut commands, &mut settings, &mut name_box, &mut up, &dialogs),
    }
}

/// The login has answered: the account is gone, and this device starts over
/// as someone new, from the sign-up's pages, as it did the first time it was
/// run; or it could not be done, and nothing has changed.
#[allow(clippy::too_many_arguments)]
fn deleted(
    mut deleting: ResMut<Deleting>,
    mut link: ResMut<Link>,
    mut profile: ResMut<Profile>,
    mut bag: ResMut<crate::bag::Bag>,
    mut signup: ResMut<Signup>,
    mut up: ResMut<DialogUp>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let answer = deleting.0.as_ref().and_then(|answer| {
        match answer.lock().ok()?.try_recv() {
            Ok(answer) => Some(answer),
            Err(TryRecvError::Empty) => None,
            Err(TryRecvError::Disconnected) => Some(Err("the login went quiet".into())),
        }
    });
    let Some(answer) = answer else {
        return;
    };
    deleting.0 = None;
    match answer {
        Ok(()) => {
            info!("the account was deleted: starting over");
            link.start_over();
            profile.forget();
            // What it owned went with it, and what stood on its plot.
            bag.forget();
            signup::open(&mut commands, &assets, &mut signup, &mut up);
        }
        Err(error) => {
            warn!("could not delete the account: {error}");
            hud::announce(
                &mut commands,
                None,
                &ui().words.settings.could_not_delete,
                hud::CAPTION,
                3.0,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_accounts_tab_and_the_boxes_over_the_window_fit_it() {
        // Two sign-ins side by side, within the window's margins; and
        // each box narrower than the window it comes up over.
        let within = window::WIDTH - 2.0 * window::PAD;
        assert!(2.0 * CHOICE_WIDTH + 2.0 < within);
        assert!(RENAME_WIDTH < within && SURE_WIDTH < within);
        // A row, the sign-ins and Delete account, under the tabs, within
        // its height.
        let used = window::TAB_HEIGHT + 1.2 + window::ROW + 1.6 + 2.0 * window::CHOICE_HEIGHT;
        assert!(used < window::HEIGHT - 2.0 * window::PAD);
        // Save is green only while there is a name to save.
        assert_eq!((save_look(true), save_look(false)), (Look::Yes, Look::Greyed));
    }

    #[test]
    fn the_graphics_tab_is_first_and_its_rows_fit_with_shadows_on_as_the_game_comes() {
        assert_eq!((Tab::default(), Tab::ALL[0]), (Tab::Graphics, Tab::Graphics));
        let within = window::WIDTH - 2.0 * window::PAD;
        // What it is and the line about it, and the button, on a row; and
        // its two rows under the tabs.
        assert!(SWITCH_WIDTH + 2.2 + within / 2.0 < within);
        assert!(window::TAB_HEIGHT + 1.2 + 2.0 * window::ROW < window::HEIGHT - 2.0 * window::PAD);
        // Shadows on as the game comes (since 2026-12-12, Hajun's) and the
        // clouds on, and a button says which it is.
        assert!(Graphics::default().shadows && Graphics::default().clouds);
        assert_eq!(switch(true).1, Look::Yes);
        assert_eq!(switch(false).1, Look::Quiet);
        assert_ne!(switch(true).0, switch(false).0);
    }

    #[test]
    fn the_audio_tab_fits_the_window_and_its_tabs_the_row_along_its_top() {
        let within = window::WIDTH - 2.0 * window::PAD;
        // The four tabs, and the cross, along the top.
        assert!(Tab::ALL.len() as f32 * window::TAB_WIDTH + window::CLOSE < within);
        assert_eq!(Tab::ALL[2], Tab::Audio, "right of Controls");
        // Its three rows under the tabs.
        assert!(window::TAB_HEIGHT + 1.2 + 3.0 * window::ROW < window::HEIGHT - 2.0 * window::PAD);
        // The words, a bar at least half the window wide, and its number,
        // on a row; the arrows and the name's box on the music's.
        assert!(LABEL_WIDTH + 2.2 + within / 2.0 + KNOB + 2.2 + PERCENT_WIDTH < within);
        assert!(LABEL_WIDTH + 3.0 * 2.2 + 2.0 * window::SMALL_BUTTON + 30.0 < within);
        // A hundred steps, and what they say.
        assert_eq!(percent(1.0), "100%");
        assert_eq!(percent(0.375), "38%");
        assert_eq!(percent(0.0), "0%");
    }
}
