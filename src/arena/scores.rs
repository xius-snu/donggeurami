//! The scoreboard at the end of a game of Bridge Wars (since 2026-12-08;
//! Hajun, after APK 85: "at the end of bridgewars on win screen, rn it
//! shows 5s timer before exiting. but i think it should instead show an
//! unclosable scoreboard panel similar as knockoff that shows 8 ppl's stats
//! ordered by coin reward (so team's place) first and then by killcount. so
//! #1&#2 is both the winning team ppl, but #1 is the person with more kills
//! than #2, and #3&#4 is the 2nd place team, and again #3 is more kill than
//! #4 and so on until #8. and so #1 and #2 would be same coin reward. and
//! #3 and #4 same coin reward. and also the same exit/play again button as
//! knockoff, with similar timer for auto going to lobby. and also i guess
//! you can still use ur joystick/move around and press the buttons that is
//! not covered by the scoreboard even in that end screen. but no confetti
//! animation thing").
//!
//! A window as Knock Off's results are (`table`'s), in the middle of the
//! screen a moment after the game is over ([`AFTER`]), for everyone still
//! in the game, out or not: the game's name, and who won beside it; a row
//! to each of the eight seats, numbered "#1" to "#8", the best first
//! ([`rows`]): by where its team came, which is what it was paid, and then
//! by how many it killed (`rules::count_kill`); each with its name in its
//! team's colour, its kills and its coins, the computer's what its place
//! pays a person, as Knock Off's results have them; your own row picked
//! out; the time to the town; and Exit and Play again.
//!
//! **Nothing closes it** (no cross, as Knock Off's has): it stays until the
//! time is up ([`rules::RESULTS_SECS`], 15 s as a table's results are, 6
//! until now) or a button of its own is pressed. **Nor is it a dialog**:
//! you walk about and jump under it, and every button it does not stand
//! over presses. The board top centre, whose clock was the "5s timer", is
//! away while it is up, the time to the town being said on it; no headline
//! is drawn behind it, nor a name over a head, nor your prize's line.

use bevy::prelude::*;
use roundtown_net::bridge_wars as rules;
use roundtown_net::{ARENA_SEATS, ARENA_TEAMS, Minigame, arena_team};

use super::{Ask, AsksFor, Game, InArena, PrizeLine, Stage, clock, result_line};
use crate::builder;
use crate::hud;
use crate::tags::HidesNames;
use crate::ui::{UiChanged, fill, ui};
use crate::window::{self, Look};

/// How long the scoreboard waits to come up after the game is over, in
/// seconds: for the headline to be read across the screen first
/// ("Victory!"), as Knock Off's results wait for theirs (`table`'s
/// `RESULTS_AFTER`).
const AFTER: f32 = 2.0;

/// Sizes, as shares of the short side of the screen: each row, eight of
/// them, and the room between two (smaller than a table's four, 7.4 and
/// 0.6, for all of it to stand on a phone held sideways with room above
/// and below, mine); in a row the number, the kills and the coins, and the
/// coin's picture beside them; and each of the two buttons, as wide as a
/// table's.
const ROW: f32 = 5.6;
const ROW_GAP: f32 = 0.4;
const NUMBER_WIDTH: f32 = 8.0;
const KILLS_WIDTH: f32 = 14.0;
const COINS_WIDTH: f32 = 17.0;
const COIN: f32 = 3.4;
const CHOICE: f32 = 22.0;

/// A row of the scoreboard: whose seat it is, which team that is, the
/// name in it, how many they killed, what their place paid (or would pay
/// a person, for the computer's), and whether it is yours.
#[derive(Clone, PartialEq, Debug)]
pub(super) struct Row {
    pub(super) seat: usize,
    pub(super) team: u8,
    pub(super) name: String,
    pub(super) kills: u16,
    pub(super) coins: i32,
    pub(super) mine: bool,
}

/// The rows, the best first: by where each seat's team came (`places`,
/// from 0), which is what it was paid, more first; then by how many it
/// killed, more first (Hajun: "ordered by coin reward (so team's place)
/// first and then by killcount"); then, for a tie, by team and by seat, so
/// that every device has them in the same order. A seat nobody ever sat
/// in has no row.
pub(super) fn rows(game: &Game, places: &[u8; ARENA_TEAMS]) -> Vec<Row> {
    let paid = rules::prizes(places, &[true; ARENA_SEATS]);
    let mut rows: Vec<Row> = (0..ARENA_SEATS)
        .filter_map(|seat| {
            let member = game.seats.get(seat).filter(|member| member.id != 0)?;
            Some(Row {
                seat,
                team: arena_team(seat),
                name: member.name.clone(),
                kills: game.kills[seat],
                coins: paid.get(seat).copied().unwrap_or(0),
                mine: seat == game.me && !game.watched,
            })
        })
        .collect();
    rows.sort_by(|one, other| {
        places[usize::from(one.team)]
            .cmp(&places[usize::from(other.team)])
            .then(other.coins.cmp(&one.coins))
            .then(other.kills.cmp(&one.kills))
            .then(one.team.cmp(&other.team))
            .then(one.seat.cmp(&other.seat))
    });
    rows
}

/// What a scoreboard was drawn from: drawn again should any of it change.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct Drawn {
    winner: Option<u8>,
    places: [u8; ARENA_TEAMS],
    kills: [u16; ARENA_SEATS],
    me: usize,
}

/// The scoreboard ([`spawn`]).
#[derive(Component)]
pub(super) struct Board(Drawn);

/// The line on it that counts down to the town.
#[derive(Component)]
pub(super) struct BackIn;

/// Puts the scoreboard up a moment after the game is over ([`AFTER`]) and
/// once where each team came is known (`Game::places`), and writes the time
/// to the town on it as it counts down; takes it down once the game is not
/// over, and draws it again as what it shows changes, or the file's words
/// or colours do on desktop. Its line of your prize goes as it comes up.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    time: Res<Time>,
    game: Option<Res<Game>>,
    changed: Res<UiChanged>,
    mut since: Local<f32>,
    boards: Query<(Entity, &Board)>,
    mut backs: Query<&mut Text, With<BackIn>>,
    prizes: Query<Entity, With<PrizeLine>>,
    assets: Res<AssetServer>,
    mut commands: Commands,
) {
    let over = game.as_deref().and_then(|game| match game.stage {
        Stage::Over { winner, left } => game.places.map(|places| (game, winner, places, left)),
        _ => None,
    });
    let Some((game, winner, places, left)) = over else {
        if *since != 0.0 {
            *since = 0.0;
        }
        for (board, _) in &boards {
            commands.entity(board).try_despawn();
        }
        return;
    };
    *since += time.delta_secs();
    if *since < AFTER {
        return;
    }
    let drawn = Drawn {
        winner,
        places,
        kills: game.kills,
        me: game.me,
    };
    let redraw = changed.is_changed() && !changed.is_added();
    let mut kept = false;
    for (board, up) in &boards {
        if up.0 == drawn && !redraw && !kept {
            kept = true;
        } else {
            commands.entity(board).try_despawn();
        }
    }
    let back = fill(&ui().words.table.back_in, &[("time", &clock(left))]);
    if !kept {
        for line in &prizes {
            commands.entity(line).try_despawn();
        }
        spawn(&mut commands, &assets, game, drawn, &back);
    }
    for mut text in &mut backs {
        if text.0 != back {
            text.0.clone_from(&back);
        }
    }
}

/// The scoreboard: its title and who won along its top, the heading over
/// the kills, a row to each seat ([`rows`]), the time to the town (`back`,
/// as it is now), and Exit and Play again; in the middle of the screen,
/// over the game, which goes on under it. Not a dialog: only a press on it
/// is its own.
fn spawn(commands: &mut Commands, assets: &AssetServer, game: &Game, drawn: Drawn, back: &str) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words);
    let title = fill(&words.table.results, &[("game", &crate::games::name_of(Minigame::BridgeWars))]);
    let won = drawn.winner.map_or(colours.name, |team| ui.colours.arena.team(team));
    let pane = commands
        .spawn((
            InArena,
            Board(drawn),
            // No name over a head is drawn under it (`place_tags`), nor a
            // headline behind it (`hud::hush_under`): it is see-through.
            HidesNames,
            hud::HushesHeadlines,
            window::pane(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Percent(50.0),
                width: Val::VMin(window::WIDTH),
                padding: UiRect::all(Val::VMin(window::PAD)),
                ..default()
            }),
            UiTransform::from_translation(Val2::new(Val::Percent(-50.0), Val::Percent(-50.0))),
            GlobalZIndex(builder::DIALOG_LAYER - 1),
        ))
        .id();
    // Its title, and who won at the other end of the row: where a window's
    // cross would be, there being none.
    commands.spawn((
        ChildOf(pane),
        Node {
            height: Val::VMin(window::TAB_HEIGHT),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::SpaceBetween,
            column_gap: Val::VMin(2.0),
            padding: UiRect::horizontal(Val::VMin(1.6)),
            flex_shrink: 0.0,
            ..default()
        },
        Pickable::IGNORE,
        children![
            window::words(title, window::TITLE, colours.title),
            window::words(result_line(drawn.winner), window::NAME, won),
        ],
    ));
    let list = commands
        .spawn((
            ChildOf(pane),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::VMin(ROW_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // What the middle column counts, once, over it.
    commands.spawn((
        ChildOf(list),
        Node {
            align_items: AlignItems::FlexEnd,
            column_gap: Val::VMin(1.6),
            padding: UiRect::horizontal(Val::VMin(1.6)),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (
                Node {
                    flex_grow: 1.0,
                    min_width: Val::ZERO,
                    ..default()
                },
                Pickable::IGNORE,
            ),
            (
                Node {
                    width: Val::VMin(KILLS_WIDTH),
                    flex_shrink: 0.0,
                    justify_content: JustifyContent::FlexEnd,
                    ..default()
                },
                Pickable::IGNORE,
                children![window::words(words.arena.kills.clone(), window::STATUS, colours.status)],
            ),
            (
                Node {
                    width: Val::VMin(COINS_WIDTH),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
            ),
        ],
    ));
    for (nth, row) in rows(game, &drawn.places).into_iter().enumerate() {
        let number = fill(&words.arena.scores_number, &[("number", &(nth + 1).to_string())]);
        let line = commands
            .spawn((
                ChildOf(list),
                Node {
                    height: Val::VMin(ROW),
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(1.6),
                    padding: UiRect::horizontal(Val::VMin(1.6)),
                    border_radius: BorderRadius::all(Val::VMin(1.2)),
                    ..default()
                },
                BackgroundColor(if row.mine { colours.row_mine } else { Color::NONE }),
                Pickable::IGNORE,
            ))
            .id();
        commands.spawn((
            ChildOf(line),
            Node {
                width: Val::VMin(NUMBER_WIDTH),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![window::words(number, window::NAME, colours.name)],
        ));
        // The name in its team's colour, as the chat has it.
        commands.spawn((
            ChildOf(line),
            Node {
                flex_grow: 1.0,
                min_width: Val::ZERO,
                overflow: Overflow::clip_x(),
                ..default()
            },
            Pickable::IGNORE,
            children![window::words(row.name.clone(), window::NAME, ui.colours.arena.team(row.team))],
        ));
        commands.spawn((
            ChildOf(line),
            Node {
                width: Val::VMin(KILLS_WIDTH),
                flex_shrink: 0.0,
                justify_content: JustifyContent::FlexEnd,
                ..default()
            },
            Pickable::IGNORE,
            children![window::words(row.kills.to_string(), window::NAME, colours.name)],
        ));
        // "+1000", "0": what the place paid, the coin beside it.
        commands.spawn((
            ChildOf(line),
            Node {
                width: Val::VMin(COINS_WIDTH),
                flex_shrink: 0.0,
                justify_content: JustifyContent::FlexEnd,
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.0),
                ..default()
            },
            Pickable::IGNORE,
            children![
                window::words(hud::gained(row.coins), window::NAME, colours.name),
                (
                    ImageNode::new(assets.load(hud::COIN_ICON)),
                    Node {
                        width: Val::VMin(COIN),
                        height: Val::VMin(COIN),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ),
            ],
        ));
    }
    commands.spawn((
        ChildOf(pane),
        Node {
            margin: UiRect::top(Val::VMin(1.6)),
            padding: UiRect::horizontal(Val::VMin(1.6)),
            ..default()
        },
        Pickable::IGNORE,
        children![(BackIn, window::words(back.to_string(), window::STATUS, colours.status))],
    ));
    commands.spawn((
        ChildOf(pane),
        Node {
            justify_content: JustifyContent::Center,
            column_gap: Val::VMin(3.0),
            margin: UiRect::top(Val::VMin(2.0)),
            ..default()
        },
        Pickable::IGNORE,
        children![
            (AsksFor(Ask::Exit), window::choice_wide(words.arena.exit.clone(), Look::No, CHOICE)),
            (AsksFor(Ask::Again), window::choice_wide(words.arena.play_again.clone(), Look::Yes, CHOICE)),
        ],
    ));
}

#[cfg(test)]
mod tests {
    use super::super::tests::a_game;
    use super::*;

    #[test]
    fn the_rows_are_by_place_and_then_by_kills_and_each_is_paid_its_teams_coins() {
        let mut game = a_game();
        // Team 2 first, team 0 second, team 3 third, team 1 last. Seats
        // 2 and 6 are team 2's, 0 and 4 team 0's (yours, seat 0), 3 and 7
        // team 3's, 1 and 5 team 1's.
        let places = [1, 3, 0, 2];
        game.kills = [1, 0, 2, 4, 3, 5, 6, 4];
        let board = rows(&game, &places);
        let order: Vec<usize> = board.iter().map(|row| row.seat).collect();
        // Within a team, the one with more kills first (6 over 2, 3 over
        // 1, 5 over 0); with as many (seats 3 and 7, four each), by seat.
        assert_eq!(order, [6, 2, 4, 0, 3, 7, 5, 1]);
        let coins: Vec<i32> = board.iter().map(|row| row.coins).collect();
        assert_eq!(coins, [1000, 1000, 500, 500, 250, 250, 0, 0]);
        // The computer's rows are what their place pays a person; yours is
        // picked out, and no other.
        assert!(board.iter().all(|row| row.mine == (row.seat == 0)));
        assert_eq!(board[0].name, "Seat 6");
        assert_eq!((board[0].team, board[0].kills), (2, 6));
        // Two teams sharing a place share what it pays, and their people
        // go by their kills, whichever team they are on.
        let tied = rows(&game, &[0, 0, 2, 3]);
        let order: Vec<usize> = tied.iter().map(|row| row.seat).collect();
        assert_eq!(order, [5, 4, 0, 1, 6, 2, 3, 7]);
        assert!(tied[..4].iter().all(|row| row.coins == 750), "{tied:?}");
        // A seat nobody sat in has no row; a game looked on at, no row of
        // yours.
        game.seats[5].id = 0;
        game.watched = true;
        let fewer = rows(&game, &places);
        assert_eq!(fewer.len(), ARENA_SEATS - 1);
        assert!(fewer.iter().all(|row| row.seat != 5 && !row.mine));
    }

    #[test]
    fn it_comes_up_a_moment_after_the_end_and_goes_with_the_game() {
        // An app with somewhere for its pictures to come from, its time
        // moved on by hand.
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, bevy::asset::AssetPlugin::default()));
        app.init_asset::<Image>();
        app.init_resource::<UiChanged>();
        app.insert_resource(a_game());
        let world = app.world_mut();
        // One system, run again and again, as a frame runs it: what it
        // keeps from one run to the next is its own.
        let show = world.register_system(show);
        let boards = |world: &mut World| world.query::<&Board>().iter(world).count();
        let step = |world: &mut World, secs: f32| {
            world.resource_mut::<Time>().advance_by(std::time::Duration::from_secs_f32(secs));
            world.run_system(show).expect("it runs");
        };
        // In the fight: nothing.
        step(world, 1.0);
        assert_eq!(boards(world), 0);
        // Over, with the places known: not at once, but a moment after.
        {
            let mut game = world.resource_mut::<Game>();
            game.stage = Stage::Over { winner: Some(1), left: 15.0 };
            game.places = Some([1, 0, 2, 3]);
        }
        step(world, 1.0);
        assert_eq!(boards(world), 0);
        step(world, AFTER);
        assert_eq!(boards(world), 1);
        let back = world.query_filtered::<&Text, With<BackIn>>().single(world).expect("one").0.clone();
        assert_eq!(back, fill(&ui().words.table.back_in, &[("time", &clock(15.0))]));
        // Eight rows, and Exit and Play again on it: nothing else is
        // pressed, nor closes it.
        let asks: Vec<Ask> = world.query::<&AsksFor>().iter(world).map(|asks| asks.0).collect();
        assert_eq!(asks, [Ask::Exit, Ask::Again]);
        // It stays as it is, drawn once, counting down.
        world.resource_mut::<Game>().stage = Stage::Over { winner: Some(1), left: 9.2 };
        step(world, 1.0);
        assert_eq!(boards(world), 1);
        let back = world.query_filtered::<&Text, With<BackIn>>().single(world).expect("one").0.clone();
        assert_eq!(back, fill(&ui().words.table.back_in, &[("time", &clock(9.2))]));
        // The game gone: so is it.
        world.remove_resource::<Game>();
        step(world, 1.0);
        assert_eq!(boards(world), 0);
    }
}
