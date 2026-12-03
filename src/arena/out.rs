//! Out of a game of Bridge Wars before it is over: the panel, looking on at
//! your teammate, and where your team came (since 2026-12-03; Hajun: "when
//! ur in a group and u play bridewars and one of u are eliminated first,
//! then the "youre out" popup need to have the option "Spectate" or "Exit".
//! spectate will make it so ur camera just follows your teammate. also at
//! the end of the game, it should also popup like which place you did if ur
//! team got 2nd place or 3rd place etc like "Your team placed 3rd!" Also
//! even if u decide to "Exit", you should get the same coin/sr reward as
//! the final place that your teammate did").
//!
//! **The panel** ([`Panel`]) is in the middle of the screen while you are
//! out for good and not looking on, a window as the friends' panel is one.
//! What it says is a [`Says`], and it is made again as that changes:
//!
//! - **out before your teammate** ([`Says::MateOn`]): "You're out!", that
//!   they are still fighting, and online that your team's reward is yours
//!   either way; Exit, and **Spectate** where Play again was. Whoever the
//!   teammate is, a friend, a stranger or the computer's (mine: he spoke of
//!   a group).
//! - **your team out, or the game over** ([`Says::Done`]): **"Your team
//!   placed 3rd!"**, under "You're out!" or, the game over, under who won;
//!   Exit and Play again, as ever. Where the place is not known (below),
//!   what the panel said until now.
//!
//! The game's result is the panel's to say for whoever is out, where a
//! headline stood behind it until now; whoever is still standing at the end
//! has the headline as before, "Victory!" being first place said already
//! (mine).
//!
//! **Looking on** ([`look_on`], [`Strip`]): Spectate takes the panel away
//! and puts the camera over your teammate (`crate::Lookout`), going to them
//! across the map in a moment and with them from then on; whose view it is
//! stands in a slim window along the foot of the screen, with Exit. Other
//! teams' going is across the screen again meanwhile (`eliminate`). As
//! your teammate goes out too the camera stays where it was and the panel
//! is back, with where the team came.
//!
//! **Where your team came** ([`place`]) is how many teams were still in the
//! fight as it went out, which is what the game's prizes go by
//! (`rules::places`): counted here as that happens, so that it is said at
//! once, and online said again by the server as the game ends
//! (`rank::Placed`, `Game::placed`), which is the last word. A game come
//! back to with the team out already (the app closed and opened again) has
//! no count of its own, and says the place only as the server does.
//!
//! **Exit pays as staying does**, online: that is the server's
//! (`server/src/arena.rs`: the game plays on for whoever has left it, and
//! pays and rates them as their team comes). Offline the game is this
//! device's own and ends with you, with nothing paid, as it always has;
//! looking on plays it out and is paid as the team comes.

use bevy::prelude::*;
use bevy_replicon::prelude::Remote;
use roundtown_net::{ARENA_SEATS, ARENA_TEAMS, Member, arena_team};

use super::{Ask, AsksFor, Game, InArena, Stage, result_line};
use crate::builder;
use crate::ui::{UiChanged, fill, ui};
use crate::window;
use crate::{Lookout, Player, WalkCycle};

/// The panel, a window as the friends' panel is one (`window`): how wide
/// at the least (wider for a line that is, a teammate called by their rank
/// and a long name: "Grandmaster ... is still fighting."), its headline and
/// the lines with it, the smaller note under them, how wide its two buttons
/// are, for "Play again" to fit, and how far down the screen it stands, as
/// a share of the screen's height.
const PANEL_WIDTH: f32 = 58.0;
const PANEL_TITLE: f32 = 4.4;
const PANEL_TEXT: f32 = 3.0;
const PANEL_NOTE: f32 = 2.5;
const PANEL_BUTTON_WIDTH: f32 = 22.0;
const PANEL_DOWN: f32 = 26.0;
/// The slim window while you look on: how far up from the bottom of the
/// screen it stands, as a share of its short side, as Last Stand's for
/// whoever is out does (`last_stand::screen`).
const STRIP_UP: f32 = 3.0;
/// How fast the camera comes over whoever is looked on at as that begins:
/// what is left of the way goes by this many times itself a second, so it
/// is across the map in half a second and with them from then on.
const COMES_OVER: f32 = 7.0;
/// How fast the view goes down after someone going down, in metres a
/// second: a step down is kept up with.
const SINKS: f32 = 2.0;
/// The level the view never goes under: the land's. A fall into the void
/// is not followed down at all, and looking on at someone already falling
/// begins over the land they left, not in the dark under it (it began at
/// their height, 12 m down, in a game of two copies on 2026-12-03, and
/// stayed there once they were out).
const FLOOR: f32 = 0.0;

impl Game {
    /// Your teammate's seat: the other of your team's two, a seat being
    /// its team's number or that and four (`arena_team`).
    pub(super) fn mate(&self) -> usize {
        (self.me + ARENA_TEAMS) % ARENA_SEATS
    }

    /// Your teammate, while they are still in the fight: someone in the
    /// seat, and not out of it (online, gone from it either; the server
    /// says both the same way since 2026-12-03, `ArenaRound::out`).
    pub(super) fn mate_in_play(&self) -> Option<&Member> {
        let seat = self.mate();
        let mate = self.seats.get(seat)?;
        (mate.id != 0 && !self.out[seat]).then_some(mate)
    }
}

/// What the panel says. By seats and teams, not by their words, so that
/// asking it every frame makes nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Says {
    /// Out before your teammate, who is in seat `mate` and still in it:
    /// look on at them, or go. `paid`: the game goes on without you and
    /// pays you as your team comes, which it does online.
    MateOn { mate: usize, paid: bool },
    /// Your team out, or the game over: where it came, if that is known;
    /// and, the game over, who won it (none, a draw).
    Done { place: Option<u8>, over: Option<Option<u8>> },
}

/// What the panel is to say now, if it is to be up: out for good, in a game
/// that is yours to play, and not looking on at a teammate still in it.
pub(super) fn says(game: &Game) -> Option<Says> {
    if !game.out_of_it() {
        return None;
    }
    let over = match game.stage {
        Stage::Over { winner, .. } => Some(winner),
        _ => None,
    };
    match game.mate_in_play() {
        Some(_) if over.is_none() && game.spectating => None,
        Some(_) if over.is_none() => Some(Says::MateOn {
            mate: game.mate(),
            paid: game.online,
        }),
        _ => Some(Says::Done { place: game.placed, over }),
    }
}

/// Whose seat you are looking on at, while you are: out, asked to, and
/// your teammate still in a fight that is on.
fn looked_on(game: &Game) -> Option<usize> {
    (game.spectating && game.playing() && game.out_of_it() && game.mate_in_play().is_some()).then(|| game.mate())
}

/// Whether your team is still in the fight, and how many teams are.
fn standing(game: &Game) -> (bool, u8) {
    let mut teams = [false; ARENA_TEAMS];
    for seat in 0..game.seats.len().min(ARENA_SEATS) {
        if !game.out[seat] {
            teams[usize::from(arena_team(seat))] = true;
        }
    }
    let mine = teams[usize::from(game.my_team()) % ARENA_TEAMS];
    (mine, teams.iter().filter(|&&team| team).count() as u8)
}

/// Marks where your team came, once ([`Game::placed`]): as it is first
/// seen out of the fight, how many teams are still in it, which is how
/// many lasted longer (teams gone together share a place, as
/// `rules::places` has it); and still in it as the game ends, first. Only
/// of a team this device has seen in the fight: come back to a game with
/// it out already, the place is the server's to say.
pub(super) fn place(game: Option<ResMut<Game>>) {
    let Some(mut game) = game else {
        return;
    };
    if game.placed.is_some() || game.watched || !game.teams_out() {
        return;
    }
    let (mine, teams) = standing(&game);
    if mine {
        if !game.team_seen_in {
            game.team_seen_in = true;
        }
        if game.over() {
            game.placed = Some(0);
        }
    } else if game.team_seen_in {
        info!("Bridge Wars: your team is out, {teams} still in it");
        game.placed = Some(teams);
    }
}

/// "Your team placed 3rd!": `place` from 0, as the results of a table say
/// a place (`words.table.places`).
pub(crate) fn placed_line(place: u8) -> String {
    fill(&ui().words.arena.placed, &[("place", &crate::table::place_word(place))])
}

/// The panel in the middle of the screen while you are out, and what it
/// says ([`Says`]). (The end had one for everyone for a day; Hajun found a
/// "times up popup" in the way and had it taken out, 2026-11-09: the end
/// is a headline for whoever is still standing.)
#[derive(Component)]
pub(super) struct Panel(Says);

/// The slim window along the foot of the screen while you look on at your
/// teammate, with whose view it is and Exit: their seat.
#[derive(Component)]
pub(super) struct Strip(usize);

/// Keeps the panel up while you are out for good and not looking on, made
/// again as what it says changes or the file's words do; and the slim
/// window while you look on.
pub(super) fn show(
    game: Option<Res<Game>>,
    changed: Res<UiChanged>,
    panels: Query<(Entity, &Panel)>,
    strips: Query<(Entity, &Strip)>,
    mut commands: Commands,
) {
    let game = game.as_deref();
    let redraw = changed.is_changed() && !changed.is_added();
    let wanted = game.and_then(says);
    let mut kept = false;
    for (panel, up) in &panels {
        if Some(up.0) == wanted && !redraw && !kept {
            kept = true;
        } else {
            commands.entity(panel).despawn();
        }
    }
    if !kept && let (Some(says), Some(game)) = (wanted, game) {
        spawn_panel(&mut commands, game, says);
    }
    let wanted = game.and_then(looked_on);
    let mut kept = false;
    for (strip, up) in &strips {
        if Some(up.0) == wanted && !redraw && !kept {
            kept = true;
        } else {
            commands.entity(strip).despawn();
        }
    }
    if !kept && let (Some(seat), Some(game)) = (wanted, game) {
        spawn_strip(&mut commands, game, seat);
    }
}

/// A line of the panel: its words, how big, and in what colour.
type Line = (String, f32, Color);

/// The panel's lines from the top, and what its second button asks and
/// says, the first being Exit.
fn written(game: &Game, says: Says) -> (Vec<Line>, Ask, String) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.arena);
    let title = |text: String| (text, PANEL_TITLE, colours.title);
    let line = |text: String| (text, PANEL_TEXT, colours.status);
    match says {
        Says::MateOn { mate, paid } => {
            let name = game.seats.get(mate).map_or("", |member| member.name.as_str());
            let mut lines = vec![title(words.out.clone()), line(fill(&words.mate_plays_on, &[("name", name)]))];
            if paid {
                // A note, smaller than what the panel is about.
                lines.push((words.reward_either_way.clone(), PANEL_NOTE, colours.status));
            }
            (lines, Ask::Spectate, words.spectate.clone())
        }
        Says::Done { place, over } => {
            let result = over.map(result_line);
            let lines = match place {
                // The place the headline, under how the game went, as a
                // headline across the screen has its caption over it.
                Some(place) => vec![line(result.unwrap_or_else(|| words.out.clone())), title(placed_line(place))],
                None => vec![title(words.out.clone()), line(result.unwrap_or_else(|| words.anchor_gone.clone()))],
            };
            (lines, Ask::Again, words.play_again.clone())
        }
    }
}

/// The panel: its lines, and its two buttons under them, in the middle of
/// the screen. Not a dialog: the world goes on round it, and only a press
/// on it is its own. Drawn as the friends' panel is, and laid out as one
/// of that panel's questions (`window`, since 2026-11-14, when Hajun asked
/// for that panel's style everywhere): white on the windows' dark, Exit the
/// dark red of a no and the other button the green of a yes. (A black box
/// with a gold headline and round-ended grey and gold buttons until then.)
fn spawn_panel(commands: &mut Commands, game: &Game, says: Says) {
    let (lines, asks, yes) = written(game, says);
    let exit = ui().words.arena.exit.clone();
    commands
        .spawn((
            InArena,
            Panel(says),
            // No headline is drawn behind it, which is see-through
            // (`hud::hush_under`): what one says is in the chat too.
            crate::hud::HushesHeadlines,
            window::pane(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                top: Val::Vh(PANEL_DOWN),
                // As wide as its widest line, and never narrower than it
                // was drawn: a line is broken only where the screen ends.
                min_width: Val::VMin(PANEL_WIDTH),
                align_items: AlignItems::Center,
                row_gap: Val::VMin(1.6),
                padding: UiRect::all(Val::VMin(window::PAD)),
                ..default()
            }),
            // Half its own width back, so that it is centred.
            UiTransform::from_translation(Val2::new(Val::Percent(-50.0), Val::ZERO)),
            GlobalZIndex(builder::DIALOG_LAYER - 1),
        ))
        .with_children(|panel| {
            for (text, size, colour) in lines {
                panel.spawn(builder::label(text, size, colour));
            }
            panel
                .spawn((
                    Node {
                        justify_content: JustifyContent::Center,
                        column_gap: Val::VMin(3.0),
                        margin: UiRect::top(Val::VMin(1.0)),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|choices| {
                    choices.spawn((AsksFor(Ask::Exit), window::choice_wide(exit, window::Look::No, PANEL_BUTTON_WIDTH)));
                    choices.spawn((AsksFor(asks), window::choice_wide(yes, window::Look::Yes, PANEL_BUTTON_WIDTH)));
                });
        });
}

/// The slim window along the foot of the screen while you look on at
/// whoever is in `seat`: "Spectating Mochi" and Exit beside it, between
/// the stick and the buttons, the fight being what the screen is for.
fn spawn_strip(commands: &mut Commands, game: &Game, seat: usize) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.arena);
    let name = game.seats.get(seat).map_or("", |member| member.name.as_str());
    let said = fill(&words.spectating, &[("name", name)]);
    let exit = words.exit.clone();
    commands
        .spawn((
            InArena,
            Strip(seat),
            window::pane(Node {
                position_type: PositionType::Absolute,
                left: Val::Percent(50.0),
                bottom: Val::VMin(STRIP_UP),
                padding: UiRect::axes(Val::VMin(window::PAD), Val::VMin(1.4)),
                ..default()
            }),
            UiTransform::from_translation(Val2::new(Val::Percent(-50.0), Val::ZERO)),
            GlobalZIndex(builder::DIALOG_LAYER - 1),
        ))
        .with_children(|pane| {
            // (A window is laid out from the top down, `window::pane`: its
            // one row, the words and then Exit beside them.)
            pane.spawn((
                Node {
                    flex_direction: FlexDirection::Row,
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(3.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn(window::words(said, window::TITLE, colours.title));
                row.spawn((AsksFor(Ask::Exit), window::choice(exit, window::Look::No)));
            });
        });
}

/// Where the view is while you look on: whether the camera has been put
/// anywhere by it, to be given back once; how far it still is from over
/// whoever is looked on at, across the ground; and how high it stands.
/// None of the last two until it has begun.
#[derive(Default)]
pub(super) struct View {
    wrote: bool,
    shown: Option<(Vec2, f32)>,
}

/// Looking on at your teammate, the camera is over them
/// (`crate::Lookout`): from over you as it begins, across the map to them
/// in a moment ([`COMES_OVER`]), and with them from then on, wherever they
/// go, but no faster down than [`SINKS`]. Once they are out too it stays
/// where it was; and with the game gone, or one that is not looked on at,
/// the camera is given back, once.
#[allow(clippy::type_complexity)]
pub(super) fn look_on(
    time: Res<Time>,
    game: Option<Res<Game>>,
    me: Query<&Transform, With<Player>>,
    remotes: Query<(&Member, &Transform), (With<Remote>, With<WalkCycle>, Without<Player>)>,
    bodies: Query<&Transform, Without<Player>>,
    mut lookout: ResMut<Lookout>,
    mut view: Local<View>,
) {
    let Some(game) = game.filter(|game| game.spectating && !game.watched) else {
        if std::mem::take(&mut view.wrote) {
            lookout.set_if_neq(Lookout(None));
        }
        view.shown = None;
        return;
    };
    // Where they stand: online the server's body of them, offline this
    // device's own. Out, or not in sight, the view stays where it is.
    let feet = looked_on(&game).and_then(|seat| {
        if game.online {
            let mate = game.seats.get(seat)?;
            remotes.iter().find(|(member, _)| member.id == mate.id).map(|(_, at)| at.translation)
        } else {
            let body = game.bodies.get(seat).copied().flatten()?;
            bodies.get(body).ok().map(|at| at.translation)
        }
    });
    let Some(feet) = feet else {
        return;
    };
    let (behind, height) = match view.shown {
        Some(shown) => shown,
        // From over you, where the camera is.
        None => begin(me.single().map_or(feet.xz(), |you| you.translation.xz()), feet),
    };
    let (behind, height) = follow(behind, height, feet.y, time.delta_secs());
    view.shown = Some((behind, height));
    view.wrote = true;
    let over = feet.xz() + behind;
    lookout.set_if_neq(Lookout(Some(Vec3::new(over.x, height, over.y))));
}

/// The view as looking on begins, the camera over `you` and whoever is
/// looked on at standing at `feet`: how far it is behind them, and at
/// their height, or the land's if they are under it ([`FLOOR`]).
fn begin(you: Vec2, feet: Vec3) -> (Vec2, f32) {
    (you - feet.xz(), feet.y.max(FLOOR))
}

/// The view a frame `dt` on: how far it still is `behind` whoever is
/// looked on at, a share of that gone, and nothing once it is as good as
/// there; and its `height`, theirs at once going up, going down no faster
/// than [`SINKS`], and never under the land ([`FLOOR`]).
fn follow(behind: Vec2, height: f32, theirs: f32, dt: f32) -> (Vec2, f32) {
    let behind = behind * (-COMES_OVER * dt).exp();
    let behind = if behind.length_squared() < 1e-4 { Vec2::ZERO } else { behind };
    let theirs = theirs.max(FLOOR);
    let height = if theirs >= height { theirs } else { (height - SINKS * dt).max(theirs) };
    (behind, height)
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use roundtown_net::bridge_wars as rules;

    use super::super::tests::a_game;
    use super::*;

    #[test]
    fn out_before_your_teammate_the_panel_offers_spectate_and_with_your_team_out_where_it_came() {
        let words = &ui().words;
        let mut game = a_game();
        // In the fight: no panel. (You are seat 0; your teammate seat 4.)
        assert_eq!((game.mate(), says(&game)), (4, None));
        // Out before them: Spectate or Exit, and nothing of a reward that
        // only a game online goes on to pay.
        game.out[0] = true;
        assert_eq!(says(&game), Some(Says::MateOn { mate: 4, paid: false }));
        let (lines, asks, yes) = written(&game, says(&game).unwrap());
        let said: Vec<&str> = lines.iter().map(|(text, ..)| text.as_str()).collect();
        assert_eq!(said, [words.arena.out.as_str(), fill(&words.arena.mate_plays_on, &[("name", "Seat 4")]).as_str()]);
        assert!(said[1].contains("Seat 4"), "{said:?}");
        assert_eq!((asks, yes.as_str()), (Ask::Spectate, words.arena.spectate.as_str()));
        // Online it does, and the panel says so.
        game.online = true;
        let (lines, ..) = written(&game, says(&game).unwrap());
        assert_eq!(lines.len(), 3);
        assert_eq!(lines[2].0, words.arena.reward_either_way);
        game.online = false;
        // Looking on: nothing in the way, and whose view it is.
        game.spectating = true;
        assert_eq!((says(&game), looked_on(&game)), (None, Some(4)));
        // Your teammate out too, third of four: the panel is back, with
        // where the team came and Play again.
        game.team_seen_in = true;
        game.out[1] = true;
        game.out[5] = true;
        game.out[4] = true;
        game.placed = Some(2);
        assert_eq!(says(&game), Some(Says::Done { place: Some(2), over: None }));
        assert_eq!(looked_on(&game), None);
        let (lines, asks, yes) = written(&game, says(&game).unwrap());
        let said: Vec<(&str, f32)> = lines.iter().map(|(text, size, _)| (text.as_str(), *size)).collect();
        let third = fill(&words.arena.placed, &[("place", &words.table.places[2])]);
        assert!(third.contains(words.table.places[2].as_str()) && third != words.arena.placed, "{third:?}");
        assert_eq!(said, [(words.arena.out.as_str(), PANEL_TEXT), (third.as_str(), PANEL_TITLE)]);
        assert_eq!((asks, yes.as_str()), (Ask::Again, words.arena.play_again.as_str()));
        // The game over: who won, over where yours came.
        game.stage = Stage::Over { winner: Some(3), left: 5.0 };
        let (lines, ..) = written(&game, says(&game).unwrap());
        assert_eq!(lines[0].0, result_line(Some(3)));
        assert_eq!(lines[1].0, third);
        // Out with your teammate still standing as the game ends: the
        // panel, not Spectate, the fight being over.
        let mut won = a_game();
        won.out[0] = true;
        won.placed = Some(0);
        won.stage = Stage::Over { winner: Some(0), left: 5.0 };
        assert_eq!(says(&won), Some(Says::Done { place: Some(0), over: Some(Some(0)) }));
        assert_eq!(written(&won, says(&won).unwrap()).0[1].0, placed_line(0));
        assert!(placed_line(0).contains(words.table.places[0].as_str()));
        // Where the place is not known, a game come back to with the team
        // out already: what the panel said before there were places.
        let mut back = a_game();
        back.out[0] = true;
        back.out[4] = true;
        let (lines, ..) = written(&back, says(&back).unwrap());
        let said: Vec<&str> = lines.iter().map(|(text, ..)| text.as_str()).collect();
        assert_eq!(said, [words.arena.out.as_str(), words.arena.anchor_gone.as_str()]);
        // A game the computer plays alone, looked on at, asks nothing.
        back.watched = true;
        assert_eq!(says(&back), None);
        // A teammate who was never there, or has gone from the game: the
        // team is you alone, and out with you.
        let mut alone = a_game();
        alone.out[0] = true;
        alone.seats[4].id = 0;
        assert!(matches!(says(&alone), Some(Says::Done { .. })));
    }

    #[test]
    fn where_your_team_came_is_counted_as_it_goes_out_and_is_what_the_prizes_go_by() {
        // Every order the four teams can go out in, one after another, a
        // second apart, and the last left standing: the place this device
        // counts for each seat's team is the place the prizes go by.
        let orders = [[1, 2, 3, 0], [0, 1, 2, 3], [3, 0, 2, 1], [2, 3, 0, 1], [1, 0, 3, 2]];
        for order in orders {
            for me in 0..ARENA_TEAMS {
                let mut world = World::new();
                let mut game = a_game();
                game.me = me;
                world.insert_resource(game);
                let mut out_at = [None; ARENA_TEAMS];
                world.run_system_once(place).expect("it runs");
                for (nth, &team) in order[..3].iter().enumerate() {
                    // One of a team out: the team is still in.
                    world.resource_mut::<Game>().out[team] = true;
                    world.run_system_once(place).expect("it runs");
                    world.resource_mut::<Game>().out[team + ARENA_TEAMS] = true;
                    out_at[team] = Some(nth as f32);
                    world.run_system_once(place).expect("it runs");
                }
                world.resource_mut::<Game>().stage = Stage::Over {
                    winner: Some(order[3] as u8),
                    left: 6.0,
                };
                world.run_system_once(place).expect("it runs");
                let placed = world.resource::<Game>().placed;
                assert_eq!(placed, Some(rules::places(&out_at)[me]), "team {me}, out in the order {order:?}");
            }
        }
        // Two teams out in the same moment share the place, the better of
        // the two: third and third, of four.
        let mut world = World::new();
        world.insert_resource(a_game());
        world.run_system_once(place).expect("it runs");
        {
            let mut game = world.resource_mut::<Game>();
            for seat in [0, 4, 1, 5] {
                game.out[seat] = true;
            }
        }
        world.run_system_once(place).expect("it runs");
        assert_eq!(world.resource::<Game>().placed, Some(2));
        assert_eq!(rules::places(&[Some(9.0), Some(9.0), None, None])[0], 2);
        // Out in the moment that ends the game, the last but one: second.
        let mut world = World::new();
        let mut game = a_game();
        for seat in [1, 5, 2, 6] {
            game.out[seat] = true;
        }
        world.insert_resource(game);
        world.run_system_once(place).expect("it runs");
        {
            let mut game = world.resource_mut::<Game>();
            game.out[0] = true;
            game.out[4] = true;
            game.stage = Stage::Over { winner: Some(3), left: 6.0 };
        }
        world.run_system_once(place).expect("it runs");
        assert_eq!(world.resource::<Game>().placed, Some(1));
        // Still standing as the time runs out, with others: first, shared.
        let mut world = World::new();
        let mut game = a_game();
        game.stage = Stage::Over { winner: None, left: 6.0 };
        world.insert_resource(game);
        world.run_system_once(place).expect("it runs");
        assert_eq!(world.resource::<Game>().placed, Some(0));
        // A game come back to with your team out already: how many teams
        // it outlasted is not this device's to say, and it says nothing
        // until the server does.
        let mut world = World::new();
        let mut game = a_game();
        for seat in [0, 4, 1, 5] {
            game.out[seat] = true;
        }
        world.insert_resource(game);
        world.run_system_once(place).expect("it runs");
        world.resource_mut::<Game>().stage = Stage::Over { winner: Some(2), left: 6.0 };
        world.run_system_once(place).expect("it runs");
        assert_eq!(world.resource::<Game>().placed, None);
        // Nor of a game the computer plays alone, nor before the fight.
        let mut world = World::new();
        let mut game = a_game();
        game.stage = Stage::Countdown { left: 3.0 };
        world.insert_resource(game);
        world.run_system_once(place).expect("it runs");
        assert!(!world.resource::<Game>().team_seen_in);
    }

    #[test]
    fn the_view_comes_over_whoever_is_looked_on_at_and_goes_with_them_but_not_down_into_the_void() {
        // From 130 m off, an island away: within a metre in three quarters
        // of a second, and there, to the hair, soon after.
        let (mut behind, mut height) = (Vec2::new(130.0, 0.0), 1.0);
        let dt = 1.0 / 120.0;
        for _ in 0..90 {
            (behind, height) = follow(behind, height, 1.0, dt);
        }
        assert!(behind.length() < 1.0, "{behind}");
        for _ in 0..240 {
            (behind, height) = follow(behind, height, 1.0, dt);
        }
        assert_eq!((behind, height), (Vec2::ZERO, 1.0));
        // Up with them at once, a jump; and down with them as they land.
        assert_eq!(follow(Vec2::ZERO, 1.0, 2.6, dt).1, 2.6);
        let mut height = 2.6;
        for _ in 0..120 {
            height = follow(Vec2::ZERO, height, 1.0, dt).1;
        }
        assert_eq!(height, 1.0);
        // A fall into the void, 30 m in a couple of seconds, is followed
        // no further down than the land.
        let mut height = 1.0;
        for frame in 0..240 {
            let fallen = 0.5 * 20.0 * (frame as f32 * dt).powi(2);
            height = follow(Vec2::ZERO, height, 1.0 - fallen.min(30.0), dt).1;
        }
        assert_eq!(height, FLOOR);
        // And looking on at someone already 12 m down begins over the land
        // they left, from over you, as it does at someone standing on it.
        let falling = begin(Vec2::new(0.0, 130.0), Vec3::new(4.0, -12.3, 120.0));
        assert_eq!(falling, (Vec2::new(-4.0, 10.0), FLOOR));
        let standing = begin(Vec2::new(0.0, 130.0), Vec3::new(4.0, 1.5, 120.0));
        assert_eq!(standing, (Vec2::new(-4.0, 10.0), 1.5));
    }

    #[test]
    fn looking_on_puts_the_camera_over_your_teammate_and_gives_it_back_with_the_game() {
        let mut world = World::new();
        world.init_resource::<Time>();
        world.init_resource::<Lookout>();
        world.spawn((Player, Transform::from_xyz(0.0, 1.0, 130.0)));
        let mate = world.spawn(Transform::from_xyz(4.0, 1.0, 120.0)).id();
        let mut game = a_game();
        game.bodies = vec![None; ARENA_SEATS];
        game.bodies[4] = Some(mate);
        world.insert_resource(game);
        // (One system kept, as the game keeps it: what it knows of the
        // view goes from frame to frame.)
        let look_on = world.register_system(look_on);
        let mut look = |world: &mut World| {
            world.run_system(look_on).expect("it runs");
            world.resource::<Lookout>().0
        };
        // In the fight, and out with the panel up: the camera is yours.
        assert_eq!(look(&mut world), None);
        world.resource_mut::<Game>().out[0] = true;
        assert_eq!(look(&mut world), None);
        // Looking on: from over you, toward them.
        world.resource_mut::<Game>().spectating = true;
        assert_eq!(look(&mut world), Some(Vec3::new(0.0, 1.0, 130.0)));
        // (No time passes in a world whose clock is not run: the view is
        // as far behind as it was. They move, and it moves as far.)
        world.entity_mut(mate).get_mut::<Transform>().unwrap().translation.x = 6.0;
        assert_eq!(look(&mut world), Some(Vec3::new(2.0, 1.0, 130.0)));
        // They are out too: the view stays where it was, under the panel.
        world.resource_mut::<Game>().out[4] = true;
        world.entity_mut(mate).get_mut::<Transform>().unwrap().translation.y = -30.0;
        assert_eq!(look(&mut world), Some(Vec3::new(2.0, 1.0, 130.0)));
        // The game gone: the camera is yours again.
        world.remove_resource::<Game>();
        assert_eq!(look(&mut world), None);
    }
}
