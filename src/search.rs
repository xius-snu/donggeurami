//! Searching for a game while you stand in the town (since 2026-11-30;
//! Hajun: "right now, when u click a game, u go into a new map right away
//! and waits. but i want to change it so when u click a game, u stay in the
//! lobby, but it shows "Searching (1/4)" and a cancel button on the right.
//! exact design in matchmakingdesign.png. and after 10 second elapsed time
//! with no new player joining, it will fill the rest with bot and say Game
//! Found! - exact design in matchmakingdesign_found.png, and then u go into
//! the waiting room for bridge wars with the 5 sec countown, or the
//! location choosing phase in knock off, skipping the bot joining stage
//! altogether, so players cannot rly easily tell they are bot just by how
//! they joined the game cuz everyone joins same time").
//!
//! A game chosen online (`games`) is asked of the server as it always was,
//! and the server seats you in it but leaves you where you stand
//! (`roundtown_net::search`): **a bar top centre** says so, drawn from
//! Hajun's two pictures. Down its left, the game's name on two lines; past
//! a thin line, "Searching (1/4)", how many of its seats are people's,
//! and under that "Time Elapsed: 0:14", the time since you chose it; at its
//! right end a red Cancel, which gives the search up, fee back. As every
//! seat is taken (the computer's, in the one moment) it says "Game Found!
//! (4/4)", the time stopped where it was; and a moment later the black
//! screen comes down (`games::cover`) for you to go into the game under
//! it, with everyone else at once, where the bar goes.
//!
//! You walk about the town meanwhile, as ever; the game selector does not
//! open until the search is over. Whoever is in a group whose leader chose
//! the game sees the bar too, as the server tells their device. Offline
//! there is nobody to search for: a game chosen there is gone into as it
//! always was, under the black screen, the computer in every other seat.
//!
//! The words and colours are `assets/ui.ron`'s (`words.search`,
//! `colours.search`); the sizes are here, as shares of the short side of
//! the screen, off Hajun's pictures (874 by 402, so a share is four of
//! their pixels). A tap on the bar but for Cancel skips the wait where the
//! server allows it (`RT_ALLOW_SKIP`), as a tap on a table's board does.

use bevy::prelude::*;
use roundtown_net::search::{FOUND_SECS, Search};
use roundtown_net::{ARENA_SEATS, Ask as NetAsk, GAME_SEATS, Minigame, Tell, table as tables};

use crate::Player;
use crate::arena;
use crate::builder::{self, Fill};
use crate::games;
use crate::hud::{DialogUp, TakesPress};
use crate::island::Venue;
use crate::net::Online;
use crate::table;
use crate::ui::{UiChanged, fill, ui};

/// The bar's sizes, in shares of the short side of the screen, off Hajun's
/// picture: how far down from the top of the screen it is (a little below
/// the top of your name's plate, as he drew it), how tall it is and how
/// round its corners; the game's name, its
/// cell and the size of its words; the line after it; the middle, with
/// what it says and the time under it; and Cancel and its word.
const DOWN: f32 = 5.2;
const HEIGHT: f32 = 7.0;
const ROUNDED: f32 = 1.0;
const NAME_WIDTH: f32 = 15.0;
const NAME_TEXT: f32 = 2.5;
const LINE_WIDTH: f32 = 0.25;
const LINE_HEIGHT: f32 = 4.7;
const MIDDLE_WIDTH: f32 = 34.0;
const SAYS_TEXT: f32 = 2.4;
const TIME_TEXT: f32 = 1.7;
const CANCEL_WIDTH: f32 = 17.0;
const CANCEL_TEXT: f32 = 2.9;
/// How long after every seat is taken the black screen comes down, in
/// seconds: "Game Found!" up a moment, and down before the server moves
/// everyone in ([`FOUND_SECS`] after it found the game), with time for the
/// word of it to come.
const COVER_AFTER: f32 = FOUND_SECS - 0.7;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Searching>()
        .add_message::<Start>()
        .add_observer(press)
        .add_systems(
            Update,
            (start, hear, tick, show)
                .chain()
                .before(builder::GameSystems)
                .before(arena::ArenaSystems)
                .before(table::TableSystems),
        );
}

/// Where your search for a game stands, while there is one.
#[derive(Resource, Default)]
pub(crate) struct Searching(pub(crate) Option<Hunt>);

impl Searching {
    /// Whether you are searching for a game.
    pub(crate) fn on(&self) -> bool {
        self.0.is_some()
    }
}

/// A search for a game.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Hunt {
    pub(crate) game: Minigame,
    /// How many of its seats are people's, as the server last said, and
    /// how many it has.
    pub(crate) people: u8,
    pub(crate) seats: u8,
    /// Seconds since you chose it: stopped as it is found.
    pub(crate) elapsed: f32,
    /// Seconds since every seat was taken ("Game Found!").
    pub(crate) found: Option<f32>,
    /// The server has said where it stands: a refusal after that is not
    /// the answer to it.
    pub(crate) heard: bool,
    /// The black screen has come down over it, for you to go in under it.
    pub(crate) covered: bool,
}

impl Hunt {
    fn new(game: Minigame) -> Self {
        Self {
            game,
            people: 1,
            seats: seats_of(game),
            elapsed: 0.0,
            found: None,
            heard: false,
            covered: false,
        }
    }
}

/// A game chosen on the selector online, to search for (`games`).
#[derive(Message, Clone, Copy, Debug)]
pub(crate) struct Start(pub(crate) Minigame);

/// The bar.
#[derive(Component)]
struct Bar;

/// What the bar says, and the time under it.
#[derive(Component)]
struct Says;

#[derive(Component)]
struct Elapsed;

/// A press on the bar: Cancel, or anywhere else on it.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum Tap {
    Cancel,
    Skip,
}

/// How many seats `game` has, as the bar counts them before the server has
/// said.
fn seats_of(game: Minigame) -> u8 {
    let seats = match game {
        Minigame::BridgeWars => ARENA_SEATS,
        Minigame::HouseBuilder => GAME_SEATS,
        other => tables::shape(other).map_or(4, |shape| shape.most),
    };
    seats.min(usize::from(u8::MAX)) as u8
}

/// A game chosen: asked of the server as it always was, by the game's own
/// module, which asks it online (`arena::Ask::Enter`, `builder::Ask::Join`,
/// `table::Ask::Join`), and searched for from here.
fn start(
    mut starts: MessageReader<Start>,
    mut searching: ResMut<Searching>,
    (mut arena_asks, mut builder_asks, mut table_asks): (
        MessageWriter<arena::Ask>,
        MessageWriter<builder::Ask>,
        MessageWriter<table::Ask>,
    ),
) {
    for &Start(game) in starts.read() {
        if searching.on() {
            continue;
        }
        match game {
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
        info!("{game:?}: searching");
        searching.0 = Some(Hunt::new(game));
    }
}

/// What the server says of the search: how many have been found, that it
/// is found, that it is over; or that it turned the game down. Whoever's
/// group leader chose a game is told of it here first.
fn hear(mut tells: MessageReader<Tell>, mut searching: ResMut<Searching>) {
    for tell in tells.read() {
        match tell {
            Tell::Search(Search::Looking { game, people, seats }) => {
                let hunt = searching.0.get_or_insert_with(|| Hunt::new(*game));
                if hunt.game == *game && hunt.found.is_none() {
                    hunt.people = *people;
                    hunt.seats = *seats;
                    hunt.heard = true;
                }
            }
            Tell::Search(Search::Found { game, seats }) => {
                let hunt = searching.0.get_or_insert_with(|| Hunt::new(*game));
                if hunt.game == *game && hunt.found.is_none() {
                    hunt.people = *seats;
                    hunt.seats = *seats;
                    hunt.found = Some(0.0);
                    hunt.heard = true;
                    info!("{game:?}: found");
                }
            }
            Tell::Search(Search::Over) => {
                if searching.0.is_some_and(|hunt| !hunt.covered) {
                    searching.0 = None;
                }
            }
            // The game turned down as it was asked for (the coins, a group
            // someone else leads): its module says why.
            Tell::Refused(_) => {
                if searching.0.is_some_and(|hunt| !hunt.heard) {
                    searching.0 = None;
                }
            }
            _ => {}
        }
    }
}

/// The search goes on: the time since you chose it; and a moment after
/// every seat is taken, the black screen down to go in under. Over once you
/// stand in the game, or with the connection.
#[allow(clippy::too_many_arguments)]
fn tick(
    time: Res<Time>,
    online: Res<Online>,
    me: Query<&Venue, With<Player>>,
    mut searching: ResMut<Searching>,
    mut up: ResMut<DialogUp>,
    mut commands: Commands,
) {
    let Some(hunt) = searching.0.as_mut() else {
        return;
    };
    // (Bridge Wars on either of its maps, since later on 2026-12-11.)
    let here = me.single().ok().copied();
    if !online.is() || here.is_some_and(|here| here.plays(hunt.game)) {
        searching.0 = None;
        return;
    }
    let dt = time.delta_secs();
    match hunt.found.as_mut() {
        None => hunt.elapsed += dt,
        Some(found) => {
            *found += dt;
            if *found >= COVER_AFTER && !hunt.covered {
                hunt.covered = true;
                games::cover(&mut commands, hunt.game);
                up.0 = true;
            }
        }
    }
}

/// A press on the bar: Cancel gives the search up, which the server takes
/// as a game left before it began, fee back; anywhere else skips the wait,
/// where the server allows it.
fn press(
    click: On<Pointer<Click>>,
    taps: Query<&Tap>,
    mut searching: ResMut<Searching>,
    mut asks: MessageWriter<NetAsk>,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    let Ok(&tap) = taps.get(click.entity) else {
        return;
    };
    let Some(hunt) = searching.0 else {
        return;
    };
    match tap {
        Tap::Cancel if !hunt.covered && !final_once_found(&hunt) => {
            asks.write(NetAsk::Leave);
            info!("{:?}: search given up", hunt.game);
            searching.0 = None;
        }
        Tap::Skip if hunt.found.is_none() => {
            asks.write(NetAsk::Skip);
        }
        Tap::Cancel | Tap::Skip => {}
    }
}

/// Whether `hunt`, found, can no longer be given up, its Cancel doing
/// nothing as it does under the black screen: House Builder's of people
/// alone (since 2026-12-06), where a game found with two would be left
/// with one, so that the server holds whoever asks to it (`builder::
/// unseat_searcher` on the server; mine: a press would take the bar away,
/// and the game be gone into a moment later all the same, with no black
/// screen).
fn final_once_found(hunt: &Hunt) -> bool {
    hunt.found.is_some() && hunt.game == Minigame::HouseBuilder && !roundtown_net::builder::COMPUTER
}

/// The bar, up while you search and gone after, as the search stands:
/// written only as what it says changes, the time once a second; and drawn
/// again in the file's colours and words as they change on desktop.
fn show(
    searching: Res<Searching>,
    changed: Res<UiChanged>,
    bars: Query<Entity, With<Bar>>,
    mut says: Query<&mut Text, (With<Says>, Without<Elapsed>)>,
    mut times: Query<&mut Text, (With<Elapsed>, Without<Says>)>,
    mut commands: Commands,
) {
    let redraw = changed.is_changed() && !changed.is_added();
    let Some(hunt) = searching.0 else {
        for bar in &bars {
            commands.entity(bar).despawn();
        }
        return;
    };
    if bars.is_empty() || redraw {
        for bar in &bars {
            commands.entity(bar).despawn();
        }
        spawn(&mut commands, &hunt);
        return;
    }
    let (said, timed) = words_of(&hunt);
    for mut text in &mut says {
        if text.0 != said {
            text.0 = said.clone();
        }
    }
    for mut text in &mut times {
        if text.0 != timed {
            text.0 = timed.clone();
        }
    }
}

/// What the bar says of `hunt`, and the time under it.
fn words_of(hunt: &Hunt) -> (String, String) {
    let ui = ui();
    let words = &ui.words.search;
    let (people, seats) = (hunt.people.to_string(), hunt.seats.to_string());
    let said = if hunt.found.is_some() { &words.found } else { &words.searching };
    let said = fill(said, &[("people", people.as_str()), ("seats", seats.as_str())]);
    let timed = fill(&words.elapsed, &[("time", clock(hunt.elapsed).as_str())]);
    (said, timed)
}

/// `secs` as minutes and seconds: "0:14", "12:05".
fn clock(secs: f32) -> String {
    let whole = secs.max(0.0) as u32;
    format!("{}:{:02}", whole / 60, whole % 60)
}

/// The game's name on two lines, as Hajun drew "Bridge / Wars": broken at
/// its first space.
fn two_lines(name: &str) -> String {
    match name.split_once(' ') {
        Some((first, rest)) => format!("{first}\n{rest}"),
        None => name.to_string(),
    }
}

/// The bar, top centre: the game's name, the line, what it says over the
/// time, and Cancel.
fn spawn(commands: &mut Commands, hunt: &Hunt) {
    let ui = ui();
    let (colours, words) = (ui.colours.search, &ui.words.search);
    let (said, timed) = words_of(hunt);
    let centred = |text: String, size: f32, colour: Color| {
        (
            Text::new(text),
            crate::font::sized(size),
            TextColor(colour),
            TextLayout::new(Justify::Center, LineBreak::NoWrap),
            Pickable::IGNORE,
        )
    };
    let row = commands
        .spawn((
            Bar,
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(DOWN),
                left: Val::ZERO,
                right: Val::ZERO,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let plate = commands
        .spawn((
            ChildOf(row),
            Tap::Skip,
            TakesPress,
            Button,
            Node {
                height: Val::VMin(HEIGHT),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::left(Val::VMin(ROUNDED)),
                ..default()
            },
            BackgroundColor(colours.plate),
        ))
        .id();
    commands.spawn((
        ChildOf(plate),
        Node {
            width: Val::VMin(NAME_WIDTH),
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        children![centred(two_lines(&games::name_of(hunt.game)), NAME_TEXT, colours.words)],
    ));
    commands.spawn((
        ChildOf(plate),
        Node {
            width: Val::VMin(LINE_WIDTH),
            height: Val::VMin(LINE_HEIGHT),
            ..default()
        },
        BackgroundColor(colours.line),
        Pickable::IGNORE,
    ));
    commands.spawn((
        ChildOf(plate),
        Node {
            width: Val::VMin(MIDDLE_WIDTH),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::VMin(0.3),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (Says, centred(said, SAYS_TEXT, colours.words)),
            (Elapsed, centred(timed, TIME_TEXT, colours.soft)),
        ],
    ));
    commands.spawn((
        ChildOf(row),
        Tap::Cancel,
        TakesPress,
        Button,
        Node {
            width: Val::VMin(CANCEL_WIDTH),
            height: Val::VMin(HEIGHT),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::right(Val::VMin(ROUNDED)),
            ..default()
        },
        BackgroundColor(colours.cancel),
        Fill {
            idle: colours.cancel,
            lit: colours.cancel_lit,
        },
        children![centred(words.cancel.clone(), CANCEL_TEXT, colours.cancel_words)],
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_search_is_over_once_you_stand_in_its_game_on_either_map() {
        // Bridge Wars on whichever of its maps the server threw (since
        // later on 2026-12-11): on Mars the bar stood over the fight, a
        // copy against a server on this PC showed, until it went by
        // `Venue::plays`.
        use bevy::ecs::system::RunSystemOnce;
        for map in roundtown_net::ArenaMap::ALL {
            let mut world = World::new();
            world.insert_resource(Time::<()>::default());
            world.insert_resource(Online::for_tests(roundtown_net::Member {
                id: 7,
                name: "me".into(),
                look: "boy".into(),
                ai: false,
            }));
            world.insert_resource(DialogUp::default());
            let mut hunt = Hunt::new(Minigame::BridgeWars);
            hunt.found = Some(0.0);
            world.insert_resource(Searching(Some(hunt)));
            let me = world.spawn((Player, Venue::Town)).id();
            world.run_system_once(tick).expect("it runs");
            assert!(world.resource::<Searching>().0.is_some(), "in the town still, on {map:?}");
            world.entity_mut(me).insert(Venue::Arena(map));
            world.run_system_once(tick).expect("it runs");
            assert!(world.resource::<Searching>().0.is_none(), "stood on {map:?}");
        }
    }

    #[test]
    fn house_builder_found_of_people_alone_is_not_given_up_and_the_others_are() {
        let mut hunt = Hunt::new(Minigame::HouseBuilder);
        assert!(!final_once_found(&hunt));
        hunt.found = Some(0.0);
        assert_eq!(final_once_found(&hunt), !roundtown_net::builder::COMPUTER);
        for game in [Minigame::BridgeWars, Minigame::KnockOff, Minigame::BlendIn] {
            let mut hunt = Hunt::new(game);
            hunt.found = Some(0.0);
            assert!(!final_once_found(&hunt), "{game:?}");
        }
    }

    #[test]
    fn the_bar_says_what_hajun_drew() {
        let mut hunt = Hunt::new(Minigame::BridgeWars);
        hunt.elapsed = 14.6;
        assert_eq!(words_of(&hunt), ("Searching (1/8)".to_string(), "Time Elapsed: 0:14".to_string()));
        hunt.people = 4;
        hunt.seats = 4;
        hunt.found = Some(0.2);
        assert_eq!(words_of(&hunt).0, "Game Found! (4/4)");
        assert_eq!(clock(605.9), "10:05");
        assert_eq!(two_lines("Bridge Wars"), "Bridge\nWars");
        assert_eq!(two_lines("Home Builders"), "Home\nBuilders");
        assert_eq!(seats_of(Minigame::KnockOff), 4);
        assert_eq!(seats_of(Minigame::HouseBuilder), 8);
    }

    #[test]
    fn the_bar_fits_a_phone_lying_on_its_side_and_a_tablet() {
        // The short side is 100 shares; a 4:3 tablet's long side 133. The
        // bar, as wide as Hajun drew it, stands clear of the top bar's two
        // ends there.
        let wide = NAME_WIDTH + LINE_WIDTH + MIDDLE_WIDTH + CANCEL_WIDTH;
        assert!((wide - 66.4).abs() < 1.0, "{wide}");
        assert!(wide < 133.0 - 2.0 * 30.0);
        assert!(COVER_AFTER > 0.5 && COVER_AFTER < FOUND_SECS);
    }
}
