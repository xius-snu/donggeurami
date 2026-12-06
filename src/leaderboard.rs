//! A game's board (since 2026-11-30, Hajun's
//! `minigameselectordesign_leaderboard.png`), over the game selector from
//! its Leaderboard button (`games`), the selector still up under it as he
//! drew it.
//!
//! **As he drew it**: a window as the friends' panel is one (`window`), the
//! games along its top as tabs, Bridge Wars, Knock Off and Home Builder
//! (and Blend In, as he drew it, until 2026-12-04, when he had its tab
//! taken off: [`OFF`]), the one shown white with its line under it, and the
//! bare white cross in its corner; "Leaderboard" under them from the left;
//! and a row
//! for everyone placed in that game this season, the highest SR first: a
//! badge with the place written on it, the name, the SR, and how many
//! games of it they have played. A hundred at the most, scrolled as the
//! bag's lists are (`flick`); your own row lit, and if you are placed
//! further down than the hundred, your row under them, past a line (mine).
//!
//! **Every row's badge is the Top 100's** (Hajun's `top100_notext.png`,
//! blank, with the place written over it) since later on 2026-11-30, Hajun:
//! "the leaderboard should only have that top100_notext icon with the numer
//! on top ... even tho on my minigame selector, it says the true rank (ex:
//! silver)". The selector's cards and the plate after a game still show
//! your tier. Until then only whoever was in the Top 100
//! (`rank::top_worthy`) had it, and anyone else their tier's badge, which
//! was mine ([`TIER_BADGES`], off).
//!
//! Each tab asks the server for its board as it is shown
//! (`rank::Ask::Board`), and the board is drawn again as it comes. Offline
//! there is none. Its cross, a tap anywhere off it, or on desktop `Escape`,
//! takes it down, back to the selector.

use bevy::input::mouse::{MouseScrollUnit, MouseWheel};
use bevy::prelude::*;
use roundtown_net::rank::{self, Row, Tier};
use roundtown_net::{Ask, Minigame};

use crate::builder::DIALOG_LAYER;
use crate::flick::{self, Coasting, Throw, Track};
use crate::games;
use crate::hud::TakesPress;
use crate::net::Online;
use crate::rank::{Ranked, SMALL_TOP_BADGE, small_badge, stroked_place};
use crate::ui::{UiChanged, fill, ui};
use crate::window;

/// Sizes, as shares of the short side of the screen, off Hajun's picture
/// (874 by 402, so a share is four of its pixels): the window; the room in
/// from its left and right, and over its tabs; the tabs, how tall, their
/// words and the gap between them; the cross, how far its middle is in and
/// down; the heading, its words and the gap round it; a row, how tall, its
/// badge (the place's words on it are sized by the badge,
/// `rank::PLACE_SIZE`: 2.2 here), how far in the badge is, the gap after
/// it, the name's column and the SR's, and their words; and the room under
/// the list.
const WIDTH: f32 = 92.0;
pub(crate) const HEIGHT: f32 = 67.7;
const SIDE: f32 = 3.5;
const OVER_TABS: f32 = 1.0;
const TAB_HEIGHT: f32 = 7.4;
const TAB_TEXT: f32 = 3.1;
const TAB_GAP: f32 = 3.6;
const CROSS_IN: f32 = 6.2;
const CROSS_DOWN: f32 = 5.2;
const HEADING_TEXT: f32 = 3.1;
const HEADING_GAP: f32 = 2.0;
const ROW: f32 = 7.0;
const BADGE: f32 = 5.6;
const BADGE_IN: f32 = 0.7;
const BADGE_GAP: f32 = 2.2;
const NAME_WIDTH: f32 = 25.8;
const SR_WIDTH: f32 = 23.2;
const ROW_TEXT: f32 = 3.1;
const BOTTOM: f32 = 2.4;
/// How far a turn of the mouse's wheel scrolls the list, in rows.
const WHEEL_ROWS: f32 = 1.5;
/// The games the board may have a tab for, in the order Hajun drew them.
const GAMES: [Minigame; 4] = [Minigame::BridgeWars, Minigame::KnockOff, Minigame::HouseBuilder, Minigame::BlendIn];
/// Those of them whose tab is turned off: Blend In's since 2026-12-04
/// (Hajun: "also the minigame leaderboard, remove Blend In"), its card
/// being off the selector since 2026-11-30 (`games::OFF`). Only the tab:
/// the server keeps its board as it did, and an app from before still shows
/// it. Taken out of here, the tab stands again, the fourth.
const OFF: &[Minigame] = &[Minigame::BlendIn];

/// The games the board has a tab for: [`GAMES`] that are not [`OFF`].
fn tabbed() -> impl Iterator<Item = Minigame> {
    GAMES.into_iter().filter(|game| !OFF.contains(game))
}

/// The tab the board opens on when `game`'s is asked for: its own, or the
/// first there is if it has none.
fn tab_for(game: Minigame) -> Minigame {
    tabbed().find(|&tab| tab == game).or_else(|| tabbed().next()).unwrap_or(game)
}
/// Whether a row of someone not in the Top 100 has their tier's badge with
/// the place on it, as it did until later on 2026-11-30 (mine). Off, every
/// row has the Top 100's (Hajun's: "the leaderboard should only have that
/// top100_notext icon with the numer on top").
const TIER_BADGES: bool = false;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<BoardUp>()
        .init_resource::<Shown>()
        .add_message::<Show>()
        .add_message::<Hide>()
        .add_observer(press)
        .add_systems(Update, (show, hide, keys, wheel, draw).chain().after(flick::coast));
}

/// The board shown over the selector, on `game`'s tab (`games`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Show(pub(crate) Minigame);

/// The board taken down with the selector under it (`games`), as the black
/// screen comes down over a search that has found its game.
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Hide;

/// Whether the board is up.
#[derive(Resource, Default)]
pub(crate) struct BoardUp(pub(crate) bool);

/// The tab shown, whether the board is to be drawn again, and the press
/// on its list now down: where the list was as it went down, and where it
/// has been, for how fast it is going as it comes up.
#[derive(Resource, Default)]
struct Shown {
    game: Option<Minigame>,
    dirty: bool,
    from: f32,
    track: Track,
}

/// The root of the board, over the whole screen.
#[derive(Component)]
struct BoardRoot;

/// The list that scrolls.
#[derive(Component)]
struct List;

/// What a press on the board does.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Choice {
    Tab(Minigame),
    Close,
}

/// The board shown, on the tab asked for, its board asked of the server.
fn show(mut shows: MessageReader<Show>, mut up: ResMut<BoardUp>, mut shown: ResMut<Shown>, online: Res<Online>, mut asks: MessageWriter<Ask>) {
    for &Show(game) in shows.read() {
        let game = tab_for(game);
        up.0 = true;
        shown.game = Some(game);
        shown.dirty = true;
        if online.is() {
            asks.write(Ask::Rank(rank::Ask::Board(game)));
        }
    }
}

/// A tab, the cross, or a tap off the board. Only what the press landed on.
fn press(
    click: On<Pointer<Click>>,
    choices: Query<&Choice>,
    online: Res<Online>,
    mut up: ResMut<BoardUp>,
    mut shown: ResMut<Shown>,
    roots: Query<Entity, With<BoardRoot>>,
    mut asks: MessageWriter<Ask>,
    mut commands: Commands,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    let Ok(&choice) = choices.get(click.entity) else {
        return;
    };
    if !up.0 {
        return;
    }
    match choice {
        Choice::Tab(game) => {
            if shown.game != Some(game) {
                shown.game = Some(game);
                shown.dirty = true;
                if online.is() {
                    asks.write(Ask::Rank(rank::Ask::Board(game)));
                }
            }
        }
        Choice::Close => take_down(&mut commands, &mut up, &mut shown, &roots),
    }
}

/// The board taken down with the selector ([`Hide`]).
fn hide(mut hides: MessageReader<Hide>, mut up: ResMut<BoardUp>, mut shown: ResMut<Shown>, roots: Query<Entity, With<BoardRoot>>, mut commands: Commands) {
    if hides.read().count() > 0 && up.0 {
        take_down(&mut commands, &mut up, &mut shown, &roots);
    }
}

/// On desktop, `Escape` takes the board down, back to the selector.
fn keys(keyboard: Res<ButtonInput<KeyCode>>, mut up: ResMut<BoardUp>, mut shown: ResMut<Shown>, roots: Query<Entity, With<BoardRoot>>, mut commands: Commands) {
    if up.0 && keyboard.just_pressed(KeyCode::Escape) {
        take_down(&mut commands, &mut up, &mut shown, &roots);
    }
}

fn take_down(commands: &mut Commands, up: &mut BoardUp, shown: &mut Shown, roots: &Query<Entity, With<BoardRoot>>) {
    for root in roots {
        commands.entity(root).despawn();
    }
    up.0 = false;
    shown.game = None;
    shown.dirty = false;
}

/// On desktop, the mouse's wheel scrolls the list, a row and a half a turn.
fn wheel(mut wheels: MessageReader<MouseWheel>, up: Res<BoardUp>, windows: Query<&Window>, mut lists: Query<(&ComputedNode, &mut ScrollPosition), With<List>>) {
    let turned: f32 = wheels
        .read()
        .map(|wheel| match wheel.unit {
            MouseScrollUnit::Line => wheel.y,
            MouseScrollUnit::Pixel => wheel.y / MouseScrollUnit::SCROLL_UNIT_CONVERSION_FACTOR,
        })
        .sum();
    if !up.0 || turned == 0.0 {
        return;
    }
    // A row in logical pixels: a share of the window's short side.
    let short = windows.iter().next().map_or(400.0, |window| window.width().min(window.height()));
    let row = ROW / 100.0 * short;
    for (node, mut scroll) in &mut lists {
        let to = (scroll.y - turned * WHEEL_ROWS * row).clamp(0.0, flick::room(node));
        if scroll.y != to {
            scroll.y = to;
        }
    }
}

/// Draws the board as it is shown, as another tab is, and as its board
/// comes from the server; and on desktop as the file's words and colours
/// change.
#[allow(clippy::too_many_arguments)]
fn draw(
    changed: Res<UiChanged>,
    up: Res<BoardUp>,
    mut shown: ResMut<Shown>,
    (ranked, online, assets): (Res<Ranked>, Res<Online>, Res<AssetServer>),
    roots: Query<Entity, With<BoardRoot>>,
    mut commands: Commands,
) {
    let Some(game) = shown.game.filter(|_| up.0) else {
        return;
    };
    let stale = (changed.is_changed() && !changed.is_added()) || ranked.is_changed() || online.is_changed();
    if !shown.dirty && !stale {
        return;
    }
    shown.dirty = false;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let me = online.me().map(|me| me.id);
    spawn(&mut commands, &assets, game, &ranked, online.is(), me);
}

/// What the list says in place of rows: offline, on its way, or nobody
/// placed yet.
fn empty_words(ranked: &Ranked, game: Minigame, online: bool) -> Option<String> {
    let ui = ui();
    let words = &ui.words.rank;
    if !online {
        return Some(words.board_offline.clone());
    }
    match ranked.boards.get(&game) {
        None => Some(words.board_waiting.clone()),
        Some(board) if board.rows.is_empty() => Some(words.board_empty.clone()),
        Some(_) => None,
    }
}

/// The board on `game`'s tab.
fn spawn(commands: &mut Commands, assets: &AssetServer, game: Minigame, ranked: &Ranked, online: bool, me: Option<u64>) {
    let ui = ui();
    let (colours, words) = (ui.colours.rank, &ui.words.rank);
    let root = commands
        .spawn((
            BoardRoot,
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
            GlobalZIndex(DIALOG_LAYER + 2),
        ))
        .id();
    // Darker than a window, standing over the selector's (as Hajun drew it).
    let panel = commands
        .spawn((
            ChildOf(root),
            window::pane(Node {
                width: Val::VMin(WIDTH),
                height: Val::VMin(HEIGHT),
                padding: UiRect::new(Val::VMin(SIDE), Val::VMin(SIDE), Val::VMin(OVER_TABS), Val::VMin(BOTTOM)),
                ..default()
            }),
        ))
        .insert(BackgroundColor(colours.board))
        .id();
    let tabs = commands
        .spawn((
            ChildOf(panel),
            Node {
                height: Val::VMin(TAB_HEIGHT),
                column_gap: Val::VMin(TAB_GAP),
                align_items: AlignItems::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    for tab in tabbed() {
        let on = tab == game;
        commands.spawn((
            ChildOf(tabs),
            Choice::Tab(tab),
            TakesPress,
            Button,
            Node {
                height: Val::Percent(100.0),
                align_items: AlignItems::Center,
                border: UiRect::bottom(Val::VMin(window::LINE)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(if on { ui.colours.window.line } else { Color::NONE }),
            children![window::words(games::name_of(tab), TAB_TEXT, window::tab_ink(on))],
        ));
    }
    commands.spawn((ChildOf(panel), window::cross_at(assets.load("icons/close.png"), Choice::Close, window::CLOSE, CROSS_IN, CROSS_DOWN)));
    commands.spawn((
        ChildOf(panel),
        Node {
            margin: UiRect::vertical(Val::VMin(HEADING_GAP)),
            flex_shrink: 0.0,
            ..default()
        },
        window::words(words.board.clone(), HEADING_TEXT, colours.words),
    ));
    if let Some(said) = empty_words(ranked, game, online) {
        commands.spawn((
            ChildOf(panel),
            Node {
                flex_grow: 1.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
            children![window::words(said, ROW_TEXT, colours.season)],
        ));
        return;
    }
    let Some(board) = ranked.boards.get(&game) else {
        return;
    };
    let list = commands
        .spawn((
            ChildOf(panel),
            List,
            Node {
                flex_grow: 1.0,
                flex_basis: Val::ZERO,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(begin_drag)
        .observe(drag_list)
        .observe(let_go)
        .id();
    for row in &board.rows {
        spawn_row(commands, assets, list, row, Some(row.who) == me);
    }
    // Your own row, placed further down than the hundred.
    if let Some(mine) = &board.mine {
        commands.spawn((
            ChildOf(panel),
            Node {
                height: Val::VMin(window::LINE * 0.5),
                margin: UiRect::vertical(Val::VMin(0.8)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ui.colours.window.line.with_alpha(0.3)),
            Pickable::IGNORE,
        ));
        let holder = commands
            .spawn((
                ChildOf(panel),
                Node {
                    flex_shrink: 0.0,
                    flex_direction: FlexDirection::Column,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        spawn_row(commands, assets, holder, mine, true);
    }
}

/// One row of the board: the badge with the place on it, the name, the SR
/// and the games played; lit if it is yours.
fn spawn_row(commands: &mut Commands, assets: &AssetServer, list: Entity, row: &Row, mine: bool) {
    let ui = ui();
    let (colours, words) = (ui.colours.rank, &ui.words.rank);
    let line = commands
        .spawn((
            ChildOf(list),
            Node {
                height: Val::VMin(ROW),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                padding: UiRect::left(Val::VMin(BADGE_IN)),
                border_radius: BorderRadius::all(Val::VMin(window::CARD_ROUNDED)),
                ..default()
            },
            BackgroundColor(if mine { colours.mine } else { Color::NONE }),
            Pickable::IGNORE,
        ))
        .id();
    let badge = commands
        .spawn((
            ChildOf(line),
            Node {
                width: Val::VMin(BADGE),
                height: Val::VMin(BADGE),
                margin: UiRect::right(Val::VMin(BADGE_GAP)),
                flex_shrink: 0.0,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            ImageNode::new(assets.load(badge_of(row))),
            Pickable::IGNORE,
        ))
        .id();
    // Its place, on the badge's middle, on its gem, in a black stroke, as
    // big for the badge as on every badge (`rank::stroked_place`).
    stroked_place(commands, badge, row.place, BADGE);
    let column = |width: Option<f32>| Node {
        width: width.map_or(Val::Auto, Val::VMin),
        flex_shrink: 0.0,
        overflow: Overflow::clip_x(),
        ..default()
    };
    commands.spawn((
        ChildOf(line),
        column(Some(NAME_WIDTH)),
        Pickable::IGNORE,
        children![window::words(row.name.clone(), ROW_TEXT, colours.words)],
    ));
    commands.spawn((
        ChildOf(line),
        column(Some(SR_WIDTH)),
        Pickable::IGNORE,
        children![window::words(fill(&words.sr, &[("sr", row.sr.to_string().as_str())]), ROW_TEXT, colours.words)],
    ));
    commands.spawn((
        ChildOf(line),
        column(None),
        Pickable::IGNORE,
        children![window::words(fill(&words.games_played, &[("count", row.games.to_string().as_str())]), ROW_TEXT, colours.words)],
    ));
}

/// The picture a row's place is written over: the Top 100's badge, blank,
/// for everyone; with [`TIER_BADGES`] on, their tier's for whoever is not
/// in the Top 100.
fn badge_of(row: &Row) -> &'static str {
    if TIER_BADGES && !row.top { small_badge(Tier::of(row.sr)) } else { SMALL_TOP_BADGE }
}

/// A press goes down on the list: it stops if it was going on by itself.
fn begin_drag(start: On<Pointer<DragStart>>, time: Res<Time<Real>>, lists: Query<&ScrollPosition, With<List>>, mut shown: ResMut<Shown>, mut commands: Commands) {
    let Ok(scroll) = lists.get(start.entity) else {
        return;
    };
    commands.entity(start.entity).try_remove::<Coasting>();
    shown.from = scroll.y;
    shown.track.begin(time.elapsed_secs_f64());
}

/// The list follows a finger, or the mouse held down, dragged along it.
fn drag_list(drag: On<Pointer<Drag>>, time: Res<Time<Real>>, mut lists: Query<(&ComputedNode, &mut ScrollPosition), With<List>>, mut shown: ResMut<Shown>) {
    let Ok((node, mut scroll)) = lists.get_mut(drag.entity) else {
        return;
    };
    shown.track.moved(time.elapsed_secs_f64(), time.delta_secs_f64(), drag.distance);
    let to = (shown.from - drag.distance.y).clamp(0.0, flick::room(node));
    if scroll.y != to {
        scroll.y = to;
    }
}

/// The list let go: flicked, it goes on by itself and slows to a stop
/// (`flick::coast`); let go by a finger that had stopped, it stays.
fn let_go(end: On<Pointer<DragEnd>>, time: Res<Time<Real>>, lists: Query<&ComputedNode, With<List>>, shown: Res<Shown>, mut commands: Commands) {
    let Ok(node) = lists.get(end.entity) else {
        return;
    };
    if flick::room(node) <= 0.0 {
        return;
    }
    let now = time.elapsed_secs_f64();
    let speed = -shown.track.speed(now, time.delta_secs_f64()).y;
    if let Some(throw) = Throw::at(speed) {
        commands.entity(end.entity).insert(Coasting::new(throw, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tabs_and_a_row_fit_the_window_as_hajun_drew_it() {
        // The tabs' words, all four that Hajun drew, a letter of Inter about
        // half as wide as it is tall, with the gaps between them, clear of
        // the cross.
        let tabs: f32 = GAMES.iter().map(|&game| games::name_of(game).chars().count() as f32 * TAB_TEXT * 0.52).sum::<f32>()
            + TAB_GAP * (GAMES.len() - 1) as f32;
        assert!(tabs <= WIDTH - SIDE - (CROSS_IN + window::CLOSE * 0.5), "{tabs}");
        // A row: the badge, the name's column and the SR's, and "152 Games
        // Played" after them.
        let games = fill(&ui().words.rank.games_played, &[("count", "152")]).chars().count() as f32 * ROW_TEXT * 0.5;
        let row = BADGE_IN + BADGE + BADGE_GAP + NAME_WIDTH + SR_WIDTH + games;
        assert!(row <= WIDTH - 2.0 * SIDE, "{row}");
        // A name of the longest there may be fits its column: 16 widths.
        assert!(16.0 * ROW_TEXT * 0.52 <= NAME_WIDTH, "{}", 16.0 * ROW_TEXT * 0.52);
        // The window stands on any screen lying on its side.
        assert!(HEIGHT <= 100.0 - 2.0 * crate::hud::EDGE);
        // Every tab is a game that is rated.
        for game in GAMES {
            assert!(rank::GAMES.contains(&game), "{game:?}");
        }
    }

    #[test]
    fn blend_in_has_no_tab_and_the_board_opens_on_one_it_has() {
        // Hajun, 2026-12-04: "the minigame leaderboard, remove Blend In".
        let shown: Vec<Minigame> = tabbed().collect();
        assert_eq!(shown, [Minigame::BridgeWars, Minigame::KnockOff, Minigame::HouseBuilder]);
        // Asked for on a tab it has, that one; on Blend In's, the first.
        assert_eq!(tab_for(Minigame::KnockOff), Minigame::KnockOff);
        assert_eq!(tab_for(Minigame::HouseBuilder), Minigame::HouseBuilder);
        assert_eq!(tab_for(Minigame::BlendIn), Minigame::BridgeWars);
        // Every card on the selector has its tab.
        for game in games::shown() {
            assert!(shown.contains(&game), "{game:?} has a card and no tab");
        }
    }

    #[test]
    fn every_row_has_the_top_100_badge_whatever_its_tier() {
        // Hajun at the top of the board in Silver: the Top 100's badge with
        // their place on it, not Silver's; so too someone in the Top 100,
        // and your own row past the hundred.
        let row = |place, sr, top| Row {
            place,
            who: 1,
            name: "Hajun".to_string(),
            tag: 1000,
            sr,
            games: 3,
            top,
        };
        for row in [row(1, 880, false), row(2, 1800, true), row(152, 600, false)] {
            assert_eq!(badge_of(&row), SMALL_TOP_BADGE, "{row:?}");
        }
        assert!(std::path::Path::new("assets").join(SMALL_TOP_BADGE).exists());
    }

    #[test]
    fn the_list_says_why_it_is_empty() {
        let ranked = Ranked::default();
        let words = &ui().words.rank;
        assert_eq!(empty_words(&ranked, Minigame::KnockOff, false), Some(words.board_offline.clone()));
        assert_eq!(empty_words(&ranked, Minigame::KnockOff, true), Some(words.board_waiting.clone()));
    }
}
