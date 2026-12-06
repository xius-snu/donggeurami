//! The two windows of the house of your plot (since 2026-12-06), made as
//! every window is (`crate::window`; Hajun, 2026-11-14: "I want to use this
//! same design style throughout the project"):
//!
//! * **"Choose your house"**, up over the town as soon as your plot has no
//!   house (Hajun, 2026-12-05: after choosing a character, "there should be
//!   a panel that cannot be closed, to choose ur house"): the Square House
//!   on the left and the Flat House on the right, each its picture and its
//!   name, a press on one choosing it ([`super::change::Lifting`]). No
//!   cross, and Escape does nothing while it is up, nor does a tap round
//!   it: it holds `hud::DialogUp`, which keeps you standing and the cursor
//!   free. Never over the sign-up's pages, and in a game only in House
//!   Builder, as building begins, the game's bag having no house.
//! * **The house's settings**, opened by the gear the edit menu has on your
//!   house where the bin is on anything else (`crate::editor::Gear`): the
//!   two shapes side by side, each its picture, its name, an arrow either
//!   side of how many floors (grey where there is nowhere to go), and under
//!   that "Unlock Next Floor:" and its price, green with the coins for it
//!   and grey with the price red without; "All floors unlocked" at ten. The
//!   house that stands is outlined. An arrow under it changes it at once;
//!   under the other, it only changes how many floors that one shows, and a
//!   press on that one's picture changes to it ([`super::change`]); with
//!   anything going back into the bag a box asks first, "5 things will go
//!   back to your bag", Cancel or Change. Shut by its cross or a tap round
//!   it.

use bevy::prelude::*;
use roundtown_net::Ask;
use roundtown_net::bag::{self as rules, Floors, Shape};

use super::super::stand::{Home, Mine};
use super::super::{BuildSystems, PIECES, Stock};
use super::change::{Change, Changing, Lifting, SAID_SECS, Said, paid_or_said};
use crate::Player;
use crate::bag::Bag;
use crate::builder::{Building, DIALOG_LAYER, Fill, Game};
use crate::editor::{Edit, Gear};
use crate::hud::{self, DialogUp, TakesPress};
use crate::lobby::Balance;
use crate::net::Online;
use crate::signup::Signup;
use crate::ui::{UiChanged, fill, ui};
use crate::window::{self, Look};

/// Each card: the house's picture, how far the picture is in from the
/// card's edges, and the line round the card of the house that stands.
const PICTURE: f32 = 21.0;
const FIRST_PICTURE: f32 = 30.0;
const PICTURE_PAD: f32 = 0.8;
const CHOSEN_EDGE: f32 = 0.5;
/// Between the two cards, and between the things on one.
const BETWEEN: f32 = 3.0;
const ON_A_CARD: f32 = 1.4;
/// How wide "10 Floors" is given between its arrows, so that the arrows
/// stay where they are whatever the number.
const FLOORS_WIDE: f32 = 17.0;
/// The coin on the button that unlocks a floor.
const COIN: f32 = 3.4;
/// The box that asks before things go back into the bag.
const ASKING_WIDE: f32 = 62.0;

/// How wide the box saying why something was not done is: the three
/// things it says each on one line ("Take the coins out of the piggy bank
/// first." is some 62 across), and anything longer on more.
const TOLD_WIDE: f32 = 72.0;

/// How long why something was not done stays in the window, unless it is
/// pressed away ([`Said`]).
const TOLD_SECS: f32 = 3.0;

/// Which of the two windows is up.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Up {
    First,
    Settings,
}

/// The windows of the house of your plot: which is up, if either is, how
/// many floors each shape's card shows in the settings (by its place in
/// `Shape::ALL`: as many as are unlocked, until its arrows have been
/// pressed), and what is drawn.
#[derive(Resource, Default)]
pub(crate) struct HouseWindow {
    up: Option<Up>,
    shows: [Option<u8>; 2],
    /// Why what was pressed was not done, in a box over the cards, and for
    /// how many seconds more.
    said: Option<(String, f32)>,
    drawn: Option<View>,
}

impl HouseWindow {
    /// Whether either window is up.
    pub(crate) fn is_up(&self) -> bool {
        self.up.is_some()
    }
}

/// What the windows are drawn from.
#[derive(Clone, PartialEq, Debug)]
struct View {
    up: Up,
    /// The house that stands, as its shape and floors: none for the Wide
    /// Roof House, which is of neither shape, or with no house.
    house: Option<(Shape, u8)>,
    floors: Floors,
    /// How many floors each shape's card shows.
    shows: [u8; 2],
    coins: u32,
    /// A floor's unlocking or a change is on its way: nothing more is
    /// pressed until it has gone through.
    busy: bool,
    /// The box asking whether so many things may go back into the bag, and
    /// whether any of them has something kept in it, which goes with it.
    asking: Option<(usize, bool)>,
    /// The box saying why what was pressed was not done.
    said: Option<String>,
}

/// What is pressed on them.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Tap {
    Nothing,
    Close,
    /// A house's picture.
    Choose(Shape),
    /// An arrow under it, a floor fewer or more.
    Step(Shape, i8),
    Unlock(Shape),
    /// The box's Change, and its Cancel.
    Sure,
    NotSure,
    /// The box that says why something was not done, pressed away.
    Heard,
}

/// The root of whichever window is up.
#[derive(Component)]
struct Root;

/// What has been pressed since the last frame.
#[derive(Resource, Default)]
struct Pressed(Vec<Tap>);

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<HouseWindow>()
        .init_resource::<Pressed>()
        .add_observer(press)
        .add_systems(Update, (open, act, tell, draw).chain().after(BuildSystems));
}

/// The place of `shape` in `Shape::ALL`: its card's.
fn place(shape: Shape) -> usize {
    Shape::ALL.iter().position(|of| *of == shape).unwrap_or(0)
}

fn press(click: On<Pointer<Click>>, taps: Query<&Tap>, mut pressed: ResMut<Pressed>) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if let Ok(&tap) = taps.get(click.entity) {
        pressed.0.push(tap);
    }
}

/// Puts the first house's window up while your plot has no house, and takes
/// it down as it gets one or you go; opens the house's settings at its
/// gear, and shuts them as your house goes.
#[allow(clippy::too_many_arguments)]
fn open(
    mut edits: MessageReader<Edit>,
    gears: Query<(), (With<Mine>, With<Gear>)>,
    (bag, online, home): (Res<Bag>, Res<Online>, Res<Home>),
    (signup, building, game): (Res<Signup>, Res<Building>, Option<Res<Game>>),
    time: Res<Time>,
    mut window: ResMut<HouseWindow>,
    mut changing: ResMut<Changing>,
    mut up: ResMut<DialogUp>,
) {
    let geared = edits.read().any(|edit| matches!(edit, Edit::Gear(target) if gears.contains(*target)));
    let no_house = bag.known(online.is()) && bag.has.house().is_none();
    // In a game of House Builder, once the words that open the time to
    // build are gone, not to be under them (since 2026-12-06).
    let in_game = building.0.is_some() && game.is_some_and(|game| game.opened(time.elapsed_secs()));
    let first = no_house && home.yard.is_some() && !signup.up() && (!home.in_game || in_game);
    let was = window.up;
    match window.up {
        Some(Up::First) if !first => window.up = None,
        None if first && !up.0 => window.up = Some(Up::First),
        Some(Up::Settings) if no_house || home.yard.is_none() => window.up = None,
        None if geared && !up.0 && !no_house => {
            window.up = Some(Up::Settings);
            window.shows = [None, None];
        }
        _ => {}
    }
    if window.up != was {
        changing.0 = None;
        window.said = None;
    }
    // Held for as long as either is up, whatever else lets go of it.
    let held = window.up.is_some();
    if was.is_some() != held || (held && !up.0) {
        up.0 = held;
    }
}

/// Acts on what was pressed.
#[allow(clippy::too_many_arguments)]
fn act(
    mut pressed: ResMut<Pressed>,
    online: Res<Online>,
    mut bag: ResMut<Bag>,
    mut asks: MessageWriter<Ask>,
    mut me: Query<&mut Balance, With<Player>>,
    (mut window, mut changing, mut lifting): (ResMut<HouseWindow>, ResMut<Changing>, ResMut<Lifting>),
    mut up: ResMut<DialogUp>,
    mut said: ResMut<Said>,
) {
    let taps = std::mem::take(&mut pressed.0);
    let Some(shown) = window.up else {
        return;
    };
    let online = online.is();
    let busy = changing.0.is_some() || bag.waits();
    for tap in taps {
        match tap {
            Tap::Nothing => {}
            Tap::Close if shown == Up::Settings => {
                window.up = None;
                changing.0 = None;
                up.0 = false;
            }
            Tap::Close => {}
            Tap::Choose(shape) if shown == Up::First => {
                let floors = bag.has.floors.of(shape);
                let done = bag.choose_house(online, &mut asks, shape, floors, &[], &[]);
                if matches!(done, Ok(Some(_))) {
                    lifting.0 = Some(super::change::LIFTS_WITHIN);
                    window.up = None;
                    up.0 = false;
                }
                paid_or_said(done, online && bag.speaks(), &mut me, &mut said);
                return;
            }
            Tap::Choose(shape) if !busy => {
                // The house that stands is changed by its arrows.
                if bag.has.house().and_then(|house| rules::house_of(&house.kind)).is_some_and(|(stands, _)| stands == shape) {
                    continue;
                }
                let floors = shows(&window, &bag.has.floors, None, shape);
                changing.0 = Some(Change::to(shape, floors));
            }
            Tap::Step(shape, by) if !busy => {
                let unlocked = bag.has.floors.of(shape);
                let stands = bag.has.house().and_then(|house| rules::house_of(&house.kind)).filter(|(of, _)| *of == shape);
                let now = stands.map_or_else(|| shows(&window, &bag.has.floors, None, shape), |(_, floors)| floors);
                let to = now.saturating_add_signed(by).clamp(1, unlocked);
                if to == now {
                    continue;
                }
                match stands {
                    Some(_) => changing.0 = Some(Change::to(shape, to)),
                    None => window.shows[place(shape)] = Some(to),
                }
            }
            Tap::Unlock(shape) if !busy => {
                let done = match me.single_mut() {
                    Ok(mut balance) => bag.unlock(online, &mut asks, &mut balance, shape),
                    Err(_) => continue,
                };
                match done {
                    // What a card shows follows what is unlocked again.
                    Ok(()) => window.shows[place(shape)] = None,
                    Err(no) => paid_or_said(Err(no), false, &mut me, &mut said),
                }
            }
            Tap::Sure => {
                if let Some(change) = changing.0.as_mut() {
                    change.sure();
                }
            }
            Tap::NotSure => changing.0 = None,
            Tap::Heard => window.said = None,
            Tap::Choose(_) | Tap::Step(..) | Tap::Unlock(_) => {}
        }
    }
}

/// Says why what was pressed was not done ([`Said`]): in a box over the
/// cards of whichever window is up, for [`TOLD_SECS`] or until it is
/// pressed away; with neither up, across the screen as anything else is.
fn tell(time: Res<Time>, mut said: ResMut<Said>, mut window: ResMut<HouseWindow>, mut commands: Commands) {
    if said.0.is_some()
        && let Some(words) = said.0.take()
    {
        match window.up {
            Some(_) => window.said = Some((words, TOLD_SECS)),
            None => {
                hud::announce(&mut commands, None, &words, hud::CAPTION, SAID_SECS);
            }
        }
    }
    if window.said.is_some() {
        let gone = window.said.as_mut().is_some_and(|(_, left)| {
            *left -= time.delta_secs();
            *left <= 0.0
        });
        if gone {
            window.said = None;
        }
    }
}

/// How many floors the card of `shape` shows: the house that stands, if it
/// is of that shape; otherwise as many as its arrows have come to, no more
/// than are unlocked; or as many as are unlocked.
fn shows(window: &HouseWindow, floors: &Floors, house: Option<(Shape, u8)>, shape: Shape) -> u8 {
    let unlocked = floors.of(shape);
    match house.filter(|(of, _)| *of == shape) {
        Some((_, stands)) => stands,
        None => window.shows[place(shape)].map_or(unlocked, |shows| shows.clamp(1, unlocked)),
    }
}

/// Draws whichever window is up again as what it shows changes, and takes
/// it down as it goes.
#[allow(clippy::too_many_arguments)]
fn draw(
    mut window: ResMut<HouseWindow>,
    (bag, changing): (Res<Bag>, Res<Changing>),
    me: Query<&Balance, With<Player>>,
    roots: Query<Entity, With<Root>>,
    changed: Res<UiChanged>,
    (assets, stock): (Res<AssetServer>, Res<Stock>),
    mut commands: Commands,
) {
    let view = window.up.map(|up| {
        let house = bag.has.house().and_then(|house| rules::house_of(&house.kind));
        View {
            up,
            house,
            floors: bag.has.floors,
            shows: Shape::ALL.map(|shape| shows(&window, &bag.has.floors, house, shape)),
            coins: bag.coins(me.single().map_or(0, |balance| balance.0)),
            busy: changing.0.is_some() || bag.waits(),
            asking: changing.0.as_ref().and_then(Change::asks).map(|back| {
                let holding = back.iter().any(|&id| bag.workings.holds_anything(id));
                (back.len(), holding)
            }),
            said: window.said.as_ref().map(|(words, _)| words.clone()),
        }
    });
    if view == window.drawn && !changed.is_changed() {
        return;
    }
    for root in &roots {
        commands.entity(root).despawn();
    }
    if let Some(view) = &view {
        spawn(&mut commands, &assets, &stock, view);
    }
    window.drawn = view;
}

/// The window as `view` has it: its root, over the whole screen; the pane,
/// its title and, on the settings, its cross; the two cards; and the box
/// that asks, if it does.
fn spawn(commands: &mut Commands, assets: &AssetServer, stock: &Stock, view: &View) {
    let ui = ui();
    let colours = ui.colours.window;
    let settings = view.up == Up::Settings;
    let root = commands
        .spawn((
            Root,
            if settings { Tap::Close } else { Tap::Nothing },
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
    let pane = commands
        .spawn((
            ChildOf(root),
            Tap::Nothing,
            window::pane(Node {
                width: Val::VMin(window::WIDTH),
                height: Val::VMin(window::HEIGHT),
                padding: UiRect::all(Val::VMin(window::PAD)),
                ..default()
            }),
        ))
        .id();
    let title = if settings { &ui.words.bag.house_title } else { &ui.words.bag.choose_house };
    commands.spawn((ChildOf(pane), window::header(), children![window::words(title.clone(), window::TITLE, colours.title)]));
    if settings {
        commands.spawn((ChildOf(pane), window::cross(assets.load("icons/close.png"), Tap::Close)));
    }
    let body = commands
        .spawn((
            ChildOf(pane),
            Node {
                flex_grow: 1.0,
                min_height: Val::ZERO,
                column_gap: Val::VMin(BETWEEN),
                margin: UiRect::top(Val::VMin(1.2)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for shape in Shape::ALL {
        card(commands, assets, stock, view, body, shape);
    }
    if let Some((count, holding)) = view.asking {
        asking(commands, pane, count, holding);
    }
    if let Some(words) = &view.said {
        told(commands, pane, words);
    }
}

/// The card of the house of `shape`.
fn card(commands: &mut Commands, assets: &AssetServer, stock: &Stock, view: &View, body: Entity, shape: Shape) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.bag);
    let settings = view.up == Up::Settings;
    let floors = view.shows[place(shape)];
    let stands = view.house.is_some_and(|(of, _)| of == shape);
    // The whole card is pressed to choose that house (since 2026-12-06;
    // Hajun: "rn u need to press the house image directly, but that entire
    // select box should be the pressable button, not just the house
    // image"; its picture alone until then): any in the first window, and
    // in the settings the one that does not stand. Its arrows and its
    // Unlock are buttons of their own on it, each pressed for itself
    // ([`press`] takes a press for what it landed on alone).
    let pressed = !view.busy && (!settings || !stands);
    let mut card = commands.spawn((
        ChildOf(body),
        Tap::Choose(shape),
        TakesPress,
        Button,
        Node {
            flex_grow: 1.0,
            flex_basis: Val::ZERO,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            row_gap: Val::VMin(ON_A_CARD),
            padding: UiRect::all(Val::VMin(1.6)),
            border: UiRect::all(Val::VMin(CHOSEN_EDGE)),
            border_radius: BorderRadius::all(Val::VMin(window::CARD_ROUNDED)),
            ..default()
        },
        BackgroundColor(colours.card),
        BorderColor::all(if stands && settings { ui.colours.bag.house_chosen } else { Color::NONE }),
    ));
    if pressed {
        card.insert(Fill {
            idle: colours.card,
            lit: colours.card_lit,
        });
    }
    let card = card.id();
    // Its picture, a part of the card that takes no press of its own.
    let size = if settings { PICTURE } else { FIRST_PICTURE };
    let picture = commands
        .spawn((
            ChildOf(card),
            Node {
                width: Val::VMin(size),
                height: Val::VMin(size),
                padding: UiRect::all(Val::VMin(PICTURE_PAD)),
                border_radius: BorderRadius::all(Val::VMin(window::CARD_ROUNDED)),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if let Some(def) = shape.kind(floors).and_then(|kind| PIECES.iter().find(|def| def.kind == kind)) {
        commands.spawn((ChildOf(picture), window::picture(stock.picture(def), Val::Percent(100.0), Color::WHITE)));
    }
    let name = match shape {
        Shape::Square => &words.square_house,
        Shape::Flat => &words.flat_house,
    };
    commands.spawn((ChildOf(card), window::words(name.clone(), window::NAME, colours.name)));
    if !settings {
        return;
    }
    // How many floors, between its arrows.
    let unlocked = view.floors.of(shape);
    let row = commands
        .spawn((
            ChildOf(card),
            Node {
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let back: Handle<Image> = assets.load("icons/back.png");
    commands.spawn((ChildOf(row), Tap::Step(shape, -1), arrow(back.clone(), false, !view.busy && floors > 1)));
    commands.spawn((
        ChildOf(row),
        Node {
            width: Val::VMin(FLOORS_WIDE),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![window::words(floors_words(floors), window::NAME, colours.name)],
    ));
    commands.spawn((ChildOf(row), Tap::Step(shape, 1), arrow(back, true, !view.busy && floors < unlocked)));
    // The next floor to unlock, and its price.
    match rules::unlock_price(unlocked.saturating_add(1)) {
        Some(price) => unlock(commands, assets, card, shape, price, view.coins >= price, view.busy),
        None => {
            commands.spawn((ChildOf(card), window::words(words.all_unlocked.clone(), window::CHOICE_TEXT, colours.status)));
        }
    }
}

/// "1 Floor", "2 Floors".
fn floors_words(floors: u8) -> String {
    let words = &ui().words.bag;
    let said = if floors == 1 { &words.floor } else { &words.floors };
    fill(said, &[("count", &floors.to_string())])
}

/// An arrow on a round button, as the settings' are: the chevron back, or,
/// turned the other way, on; grey where there is nowhere to go.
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

/// "Unlock Next Floor:", the coin and the price, on a button as the shop's
/// Buy is: green with the coins for it, and grey without, its price red; grey
/// too while something else is on its way, its price as it is.
#[allow(clippy::too_many_arguments)]
fn unlock(commands: &mut Commands, assets: &AssetServer, card: Entity, shape: Shape, price: u32, affords: bool, busy: bool) {
    let ui = ui();
    let colours = ui.colours.bag;
    let able = affords && !busy;
    let fill = if able {
        Fill {
            idle: colours.buy,
            lit: colours.buy_lit,
        }
    } else {
        Fill {
            idle: colours.deal_off,
            lit: colours.deal_off,
        }
    };
    let (ink, price_ink) = match (able, affords) {
        (true, _) => (colours.on_deal, colours.on_deal),
        (false, true) => (colours.on_deal_off, colours.on_deal_off),
        (false, false) => (colours.on_deal_off, colours.price_cannot_afford),
    };
    commands.spawn((
        ChildOf(card),
        Tap::Unlock(shape),
        TakesPress,
        Button,
        Node {
            height: Val::VMin(window::CHOICE_HEIGHT),
            padding: UiRect::horizontal(Val::VMin(2.0)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            column_gap: Val::VMin(0.8),
            border_radius: BorderRadius::all(Val::VMin(0.8)),
            flex_shrink: 0.0,
            ..default()
        },
        BackgroundColor(fill.idle),
        fill,
        children![
            window::words(ui.words.bag.unlock_next.clone(), window::CHOICE_TEXT, ink),
            window::picture(assets.load(hud::COIN_ICON), Val::VMin(COIN), Color::WHITE),
            window::words(hud::money(price), window::CHOICE_TEXT, price_ink),
        ],
    ));
}

/// The box that asks before `count` things go back into the bag, saying so
/// if what is kept in any of them goes too (`holding`).
fn asking(commands: &mut Commands, pane: Entity, count: usize, holding: bool) {
    let ui = ui();
    let words = &ui.words.bag;
    let said = match (count == 1, holding) {
        (true, false) => words.goes_back.clone(),
        (true, true) => words.goes_back_holding.clone(),
        (false, false) => fill(&words.go_back, &[("count", &count.to_string())]),
        (false, true) => fill(&words.go_back_holding, &[("count", &count.to_string())]),
    };
    let inside = window::popup(commands, pane, ASKING_WIDE, false, Tap::NotSure);
    sentence(commands, inside, said);
    let row = commands.spawn((ChildOf(inside), window::choices())).id();
    commands.spawn((ChildOf(row), Tap::NotSure, window::choice(words.cancel.clone(), Look::No)));
    commands.spawn((ChildOf(row), Tap::Sure, window::choice(words.change.clone(), Look::Yes)));
}

/// The box that says why what was pressed was not done ([`Said`]), over the
/// cards as the box that asks is, so as not to be under the window; gone
/// at a press on it or round it.
fn told(commands: &mut Commands, pane: Entity, words: &str) {
    let inside = window::popup(commands, pane, TOLD_WIDE, false, Tap::Heard);
    commands.entity(inside).insert(Tap::Heard);
    sentence(commands, inside, words.to_string());
}

/// What one of the boxes over the cards says, in the middle of it, and on
/// as many lines as it takes where it is wider than the box: whatever the
/// file's words come to ("4 things, and what is in them, will go back to
/// your bag" is too wide for one), never past its edges, which
/// `window::words` on a line of its own would run.
fn sentence(commands: &mut Commands, inside: Entity, said: String) {
    let row = commands
        .spawn((
            ChildOf(inside),
            Node {
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands
        .spawn((ChildOf(row), window::words(said, window::POPUP_TEXT, ui().colours.window.name)))
        .insert(TextLayout::justify(Justify::Center));
}
