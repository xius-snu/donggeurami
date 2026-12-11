//! The phone's back button, and Escape on the desktop: in a game, "Leave
//! the match?" (since 2026-12-06; Hajun, 2026-12-05: "even if u pressed
//! watch after u got eliminated early, pressing your phones back button
//! should open a exit panel that has "Cancel" or "Leave" so u can leave the
//! match."; and, asked where: every game, at any time, and leaving while
//! you still play counts as quitting).
//!
//! **One place reads the press** ([`read`], as each frame begins, after
//! Bevy has read the frame's keys and before anything of the game has):
//!
//! - **Back** is the phone's button, which the activity tells of
//!   ([`Java_town_donggeurami_MainActivity_backPressed`]: the key itself
//!   never reaches the game, `MainActivity.onKeyDown`); a keyboard's own
//!   Back key (`KeyCode::BrowserBack`, which a scripted run's `key back`
//!   presses); and a key that says it is Back whatever key it is
//!   (`Key::BrowserBack`, which is how winit hands on an Android's, should
//!   one ever come that way).
//! - **Escape** is the desktop's key.
//!
//! What a press does ([`decide`]), in this order:
//!
//! 1. **The box is up**: it goes, as Cancel takes it.
//! 2. **A window is up** (`hud::DialogUp`, one of Bridge Wars' shops, a box
//!    that is typed into): the press is the window's. Every window reads
//!    Escape itself, so **a back press is an Escape press** for them: the
//!    key is pressed here for the frame ([`Back::lent`]) and let go of the
//!    frame after. Nothing opens.
//! 3. **Not in a game**: nothing. In the town back does not close the app
//!    (mine), nor while a game is searched for, the bar having its Cancel;
//!    Escape is the cursor's there, as ever (`grab_cursor`).
//! 4. **In a game** (at a table, in a fight from its waiting room on, in
//!    House Builder; playing, watching after you are out, or with the
//!    results up): **the box opens**. But Escape while the mouse turns the
//!    camera, the cursor taken for it, lets the cursor go as it always has,
//!    and opens the box the next time (mine: a desktop's buttons are
//!    pressed with a cursor that Escape has let go). The cursor is taken
//!    again as the box is put away.
//!
//! **The box** ([`spawn_box`]) is a small window in the middle of the
//! screen, drawn as every window is (`window`), nothing dimmed round it:
//! "Leave the match?", Cancel on the left and Leave on the right. **Leave
//! is the dark red of a no and Cancel a quiet dark**, as the box that asks
//! once more before an account is deleted has them (`settings::sure`):
//! what cannot be undone is never the green of a yes. A press anywhere off
//! it is Cancel. While it is up it holds `hud::DialogUp`: you stand still
//! and every press is its own. It goes by itself with the game.
//!
//! **Leave is each game's own way of leaving**, asked for by [`Leaving`]:
//! a table's `table::Ask::Leave` (`table`; Knock Off's own answer is its
//! screen's, which has two ways out once you are out); Bridge Wars'
//! `arena::Ask::Leave`; House Builder's `builder::Ask::Leave`.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::prelude::*;

use crate::arena::Fighting;
use crate::builder::{self, DIALOG_LAYER};
use crate::hud::{DialogUp, HushesHeadlines, TakesPress};
use crate::signup::NameBox;
use crate::table::AtTable;
use crate::ui::{UiChanged, ui};
use crate::window::{self, Look};

/// How long after one back press another counts, in seconds: one press
/// that came two ways, the activity's word and a key, is one.
const AGAIN: f64 = 0.25;

/// Reading the press, as the frame begins ([`read`]): after Bevy's own
/// reading of the keys, and before everything that reads them.
#[derive(SystemSet, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub(crate) struct BackSystems;

/// Leave was pressed on the box: whichever game you are in leaves it, its
/// own way (the module's own doc).
#[derive(Message, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Leaving;

/// The box, and what a press on a part of it is: its two buttons, and the
/// clear screen behind it, which is Cancel.
#[derive(Component)]
struct LeaveBox;

#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum BoxTap {
    Cancel,
    Leave,
}

/// Where the back button stands from frame to frame.
#[derive(Resource, Default)]
struct Back {
    /// The box is up.
    up: bool,
    /// What was pressed on the box, to be acted on ([`read`]).
    tapped: Option<BoxTap>,
    /// Escape is held down here for the windows, a back press having been
    /// theirs: let go of the frame after.
    lent: bool,
    /// When the last back press that counted came, by the time that
    /// passes ([`AGAIN`]).
    last: Option<f64>,
    /// On the desktop: the cursor is taken for turning the camera
    /// ([`watch_the_cursor`]); and the box has just been put away, for the
    /// cursor to be taken again ([`take_the_cursor`]).
    cursor_taken: bool,
    take_cursor: bool,
}

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Back>()
        .add_message::<Leaving>()
        .add_observer(tap)
        .add_systems(PreUpdate, read.in_set(BackSystems).after(bevy::input::InputSystems))
        .add_systems(Update, redraw);
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    app.add_systems(
        PreUpdate,
        (watch_the_cursor.before(read), take_the_cursor.after(read)).after(bevy::input::InputSystems),
    );
}

/// How many times the phone's back button has been pressed, on Android,
/// since the app opened, as the activity counts them here
/// ([`Java_town_donggeurami_MainActivity_backPressed`]).
#[cfg(target_os = "android")]
static PRESSES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

/// `MainActivity.backPressed()`: the activity, on its own thread, saying
/// that the phone's back button went down (or its back gesture was made,
/// which comes as the same key). JNI finds it by this name. The game
/// reads it as its next frame begins ([`read`]).
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_town_donggeurami_MainActivity_backPressed(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) {
    PRESSES.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the phone's back button has been pressed since this was last
/// asked. Never, anywhere but on Android.
fn pressed_on_the_phone() -> bool {
    #[cfg(target_os = "android")]
    {
        PRESSES.swap(0, std::sync::atomic::Ordering::Relaxed) > 0
    }
    #[cfg(not(target_os = "android"))]
    {
        false
    }
}

/// Which of the two a press is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Press {
    Back,
    Escape,
}

/// What a press finds: the box up; a window up, whose press it is; you in
/// a game; the cursor taken for turning the camera (the desktop's alone).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
struct Finds {
    box_up: bool,
    window_up: bool,
    in_game: bool,
    cursor_taken: bool,
}

/// What a press does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Does {
    Nothing,
    /// The box goes.
    Close,
    /// It is the window's that is up, as an Escape press.
    PassOn,
    /// The box opens.
    Open,
}

/// What `press` does, finding things as `finds` has them: the order the
/// module's doc gives.
fn decide(press: Press, finds: Finds) -> Does {
    if finds.box_up {
        Does::Close
    } else if finds.window_up {
        Does::PassOn
    } else if !finds.in_game || (press == Press::Escape && finds.cursor_taken) {
        Does::Nothing
    } else {
        Does::Open
    }
}

/// Reads the frame's press, if there was one, and does what it does
/// ([`decide`]); does what was pressed on the box; and takes the box down
/// with the game. An Escape press that opens or shuts the box is taken out
/// of the frame's keys, so that nothing else answers it (the cursor's
/// `grab_cursor`); one that is a window's is left for it.
#[allow(clippy::too_many_arguments)]
fn read(
    time: Res<Time<Real>>,
    mut keyboard: ResMut<ButtonInput<KeyCode>>,
    mut keys: MessageReader<KeyboardInput>,
    mut back: ResMut<Back>,
    mut up: ResMut<DialogUp>,
    name_box: Res<NameBox>,
    cards: Query<(), With<crate::market::Card>>,
    (at, fighting, building): (Res<AtTable>, Res<Fighting>, Option<Res<builder::Game>>),
    boxes: Query<Entity, With<LeaveBox>>,
    mut leaving: MessageWriter<Leaving>,
    mut commands: Commands,
) {
    // The key lent to a window last frame, let go of.
    if std::mem::take(&mut back.lent) {
        keyboard.release(KeyCode::Escape);
    }
    let said_back = keys
        .read()
        .any(|key| key.state == ButtonState::Pressed && !key.repeat && key.logical_key == Key::BrowserBack);
    let on_the_phone = pressed_on_the_phone();
    let now = time.elapsed_secs_f64();
    let mut pressed_back = keyboard.just_pressed(KeyCode::BrowserBack) || said_back || on_the_phone;
    if pressed_back {
        if back.last.is_some_and(|last| now - last < AGAIN) {
            pressed_back = false;
        } else {
            back.last = Some(now);
        }
    }
    let press = if pressed_back {
        Some(Press::Back)
    } else if keyboard.just_pressed(KeyCode::Escape) {
        Some(Press::Escape)
    } else {
        None
    };
    let in_game = at.0.is_some() || fighting.venue.is_some() || building.is_some();
    let shut = |back: &mut Back, up: &mut DialogUp, commands: &mut Commands| {
        back.up = false;
        up.0 = false;
        for leave_box in &boxes {
            commands.entity(leave_box).despawn();
        }
    };
    // What was pressed on the box.
    if let Some(tapped) = back.tapped.take()
        && back.up
    {
        shut(&mut back, &mut up, &mut commands);
        match tapped {
            BoxTap::Cancel => back.take_cursor = true,
            BoxTap::Leave => {
                info!("Leave the match?: Leave");
                leaving.write(Leaving);
            }
        }
    }
    // The game gone from under it.
    if back.up && !in_game {
        shut(&mut back, &mut up, &mut commands);
    }
    let Some(press) = press else {
        return;
    };
    let finds = Finds {
        box_up: back.up,
        window_up: up.0 || !cards.is_empty() || name_box.up(),
        in_game,
        cursor_taken: back.cursor_taken,
    };
    match decide(press, finds) {
        Does::Nothing => {}
        Does::Close => {
            shut(&mut back, &mut up, &mut commands);
            back.take_cursor = true;
            keyboard.clear_just_pressed(KeyCode::Escape);
        }
        Does::PassOn => {
            if press == Press::Back {
                keyboard.press(KeyCode::Escape);
                back.lent = true;
            }
        }
        Does::Open => {
            back.up = true;
            up.0 = true;
            spawn_box(&mut commands);
            keyboard.clear_just_pressed(KeyCode::Escape);
        }
    }
}

/// How wide the box's two buttons are, each, for "Cancel" and "Leave".
const BUTTON: f32 = 20.0;

/// The box: "Leave the match?", and under it Cancel and Leave. Over the
/// whole screen behind it something clear that a press on is Cancel, as
/// the window a house is rated in has (`rating`).
fn spawn_box(commands: &mut Commands) {
    let ui = ui();
    let (colours, words) = (ui.colours.window, &ui.words.table);
    commands
        .spawn((
            LeaveBox,
            BoxTap::Cancel,
            TakesPress,
            Button,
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
        .with_children(|screen| {
            screen
                .spawn((
                    // No headline is drawn behind it, which is see-through.
                    HushesHeadlines,
                    window::pane(Node {
                        padding: UiRect::all(Val::VMin(window::PAD)),
                        row_gap: Val::VMin(2.6),
                        align_items: AlignItems::Center,
                        ..default()
                    }),
                ))
                .with_children(|pane| {
                    pane.spawn(builder::label(words.leave_match.clone(), window::TITLE, colours.title));
                    pane.spawn(window::choices()).with_children(|choices| {
                        choices.spawn((BoxTap::Cancel, window::choice_wide(words.cancel.clone(), Look::Quiet, BUTTON)));
                        choices.spawn((BoxTap::Leave, window::choice_wide(words.leave.clone(), Look::No, BUTTON)));
                    });
                });
        });
}

/// Whatever of the box was pressed, to be acted on ([`read`]): only what
/// the press landed on, so that a press on the window is not one on the
/// clear screen behind it.
fn tap(click: On<Pointer<Click>>, taps: Query<&BoxTap>, mut back: ResMut<Back>) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if let Ok(&tapped) = taps.get(click.entity) {
        back.tapped = Some(tapped);
    }
}

/// The box drawn again as the file's words and colours change, on the
/// desktop.
fn redraw(changed: Res<UiChanged>, back: Res<Back>, boxes: Query<Entity, With<LeaveBox>>, mut commands: Commands) {
    if !changed.is_changed() || changed.is_added() || !back.up {
        return;
    }
    for leave_box in &boxes {
        commands.entity(leave_box).despawn();
    }
    spawn_box(&mut commands);
}

/// Whether the cursor is taken for turning the camera, which is where
/// Escape lets it go and does nothing more ([`decide`]).
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn watch_the_cursor(
    cursors: Query<&bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
    mut back: ResMut<Back>,
) {
    let taken = cursors.single().is_ok_and(|cursor| cursor.grab_mode == bevy::window::CursorGrabMode::Locked);
    if back.cursor_taken != taken {
        back.cursor_taken = taken;
    }
}

/// The box put away without leaving, the cursor is taken again for the
/// camera, where the mouse turns it: Escape let it go before the box
/// opened, and until 2026-12-06 Escape again took it back. Not where it is
/// let go for something else (`cursor_for_dialogs`: the camera fixed
/// overhead or held, something dragged, a table's results), nor in a run
/// nobody sees (`in_the_background`), which would take the mouse from
/// whatever is being worked in.
#[cfg(not(any(target_os = "android", target_os = "ios")))]
fn take_the_cursor(
    mut back: ResMut<Back>,
    (orbit, held, wants): (Res<crate::OrbitCamera>, Res<crate::HeldCamera>, Res<crate::hud::WantsPointer>),
    results: Query<(), With<crate::table::ResultsWindow>>,
    mut cursors: Query<&mut bevy::window::CursorOptions, With<bevy::window::PrimaryWindow>>,
) {
    if !back.take_cursor {
        return;
    }
    back.take_cursor = false;
    if back.up || crate::in_the_background() || orbit.overhead || held.0.is_some() || wants.0 || !results.is_empty() {
        return;
    }
    if let Ok(mut cursor) = cursors.single_mut() {
        cursor.grab_mode = bevy::window::CursorGrabMode::Locked;
        cursor.visible = false;
    }
}

#[cfg(test)]
mod tests {
    use bevy::ecs::system::RunSystemOnce;

    use super::*;

    #[test]
    fn a_press_is_the_box_s_then_a_window_s_then_the_game_s() {
        let town = Finds::default();
        let game = Finds { in_game: true, ..town };
        for press in [Press::Back, Press::Escape] {
            // In the town with nothing open, and under a window there:
            // nothing of this module's.
            assert_eq!(decide(press, town), Does::Nothing);
            assert_eq!(decide(press, Finds { window_up: true, ..town }), Does::PassOn);
            // In a game: the box, unless a window is up, whose press it
            // is; and with the box up, the box goes, whatever else is so.
            assert_eq!(decide(press, game), Does::Open);
            assert_eq!(decide(press, Finds { window_up: true, ..game }), Does::PassOn);
            assert_eq!(decide(press, Finds { box_up: true, ..game }), Does::Close);
            assert_eq!(decide(press, Finds { box_up: true, window_up: true, ..game }), Does::Close);
            assert_eq!(decide(press, Finds { box_up: true, cursor_taken: true, ..town }), Does::Close);
        }
        // The desktop's cursor taken for the camera: Escape lets it go, as
        // ever, and the phone's button has nothing to do with it.
        let turning = Finds { cursor_taken: true, ..game };
        assert_eq!(decide(Press::Escape, turning), Does::Nothing);
        assert_eq!(decide(Press::Back, turning), Does::Open);
    }

    /// A world with what the reading goes by, you at a table of Knock Off.
    fn at_a_table() -> World {
        let mut world = World::new();
        world.init_resource::<Time<Real>>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<Messages<KeyboardInput>>();
        world.init_resource::<Messages<Leaving>>();
        world.init_resource::<Back>();
        world.init_resource::<DialogUp>();
        world.init_resource::<NameBox>();
        world.init_resource::<Fighting>();
        world.insert_resource(AtTable(Some(crate::table::Sitting {
            game: roundtown_net::Minigame::KnockOff,
            seat: 0,
            online: false,
            id: 0,
        })));
        world
    }

    /// A frame: `key` pressed as it begins, if any, the press read, and a
    /// quarter of a second gone by after it.
    fn frame(world: &mut World, key: Option<KeyCode>) {
        // As Bevy's own reading of the keys begins a frame.
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        if let Some(key) = key {
            world.resource_mut::<ButtonInput<KeyCode>>().press(key);
        }
        world.run_system_once(read).expect("the press is read");
        if let Some(key) = key {
            world.resource_mut::<ButtonInput<KeyCode>>().release(key);
        }
        world.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(300));
    }

    fn boxes(world: &mut World) -> usize {
        world.query_filtered::<(), With<LeaveBox>>().iter(world).count()
    }

    fn escape(world: &World) -> (bool, bool) {
        let keys = world.resource::<ButtonInput<KeyCode>>();
        (keys.just_pressed(KeyCode::Escape), keys.pressed(KeyCode::Escape))
    }

    #[test]
    fn back_in_a_game_opens_the_box_and_back_again_or_cancel_puts_it_away() {
        let mut world = at_a_table();
        frame(&mut world, None);
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        // Back: the box, which holds the screen.
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (1, true));
        // Back again: gone, and nothing asked of the game.
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        assert!(world.resource::<Messages<Leaving>>().is_empty());
        // Escape opens it too, and is nobody else's that frame; Escape
        // again shuts it, and is nobody else's either.
        frame(&mut world, Some(KeyCode::Escape));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (1, true));
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        world.run_system_once(read).expect("the press is read");
        assert!(!escape(&world).0, "Escape shut the box, and is not the cursor's too");
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        world.resource_mut::<ButtonInput<KeyCode>>().release(KeyCode::Escape);
        world.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(300));
        // Cancel pressed on it.
        frame(&mut world, Some(KeyCode::BrowserBack));
        world.resource_mut::<Back>().tapped = Some(BoxTap::Cancel);
        frame(&mut world, None);
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        assert!(world.resource::<Messages<Leaving>>().is_empty());
        // Leave pressed on it: gone, and the game is asked to leave.
        frame(&mut world, Some(KeyCode::BrowserBack));
        world.resource_mut::<Back>().tapped = Some(BoxTap::Leave);
        frame(&mut world, None);
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        assert_eq!(world.resource::<Messages<Leaving>>().len(), 1);
        // A press on a box that is no longer up asks nothing.
        world.resource_mut::<Back>().tapped = Some(BoxTap::Leave);
        frame(&mut world, None);
        assert_eq!(world.resource::<Messages<Leaving>>().len(), 1);
    }

    #[test]
    fn with_a_window_up_back_is_its_escape_and_only_the_press_after_offers_to_leave() {
        // A window up in the game (Bridge Wars' shop, the bag in House
        // Builder): back is an Escape press for it, for one frame, and no
        // box opens.
        let mut world = at_a_table();
        world.resource_mut::<DialogUp>().0 = true;
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!(boxes(&mut world), 0);
        assert_eq!(escape(&world), (true, true));
        // The window reads it and goes, as it does on the desktop.
        world.resource_mut::<DialogUp>().0 = false;
        // The frame after, the key is let go of, and nothing more happens.
        frame(&mut world, None);
        assert_eq!(escape(&world), (false, false));
        assert_eq!(boxes(&mut world), 0);
        // Back again, nothing up now: the box.
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (1, true));
        assert_eq!(escape(&world), (false, false), "the box is no window to be shut by its own press");
        // A real Escape with a window up is left to the window.
        let mut world = at_a_table();
        world.resource_mut::<DialogUp>().0 = true;
        frame(&mut world, None);
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        world.run_system_once(read).expect("the press is read");
        assert_eq!(escape(&world), (true, true));
        assert_eq!(boxes(&mut world), 0);
    }

    #[test]
    fn in_the_town_back_does_nothing_and_the_box_goes_with_its_game() {
        let mut world = at_a_table();
        world.insert_resource(AtTable(None));
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
        assert_eq!(escape(&world), (false, false));
        // Escape there is left as it was, the cursor's.
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Escape);
        world.run_system_once(read).expect("the press is read");
        assert_eq!(escape(&world), (true, true));
        assert_eq!(boxes(&mut world), 0);
        // In a fight, from its waiting room on, and in House Builder's
        // rooms: a game too.
        let mut world = at_a_table();
        world.insert_resource(AtTable(None));
        world.resource_mut::<Fighting>().venue = Some(crate::island::Venue::Arena(roundtown_net::ArenaMap::Town));
        frame(&mut world, Some(KeyCode::BrowserBack));
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (1, true));
        // The game over and gone with the box up: the box goes with it,
        // and lets go of the screen.
        world.resource_mut::<Fighting>().venue = None;
        frame(&mut world, None);
        assert_eq!((boxes(&mut world), world.resource::<DialogUp>().0), (0, false));
    }

    #[test]
    fn one_press_that_comes_two_ways_is_one() {
        let mut world = at_a_table();
        // The key, and in the same moment a key that says it is Back.
        let window = world.spawn_empty().id();
        world.resource_mut::<Messages<KeyboardInput>>().write(KeyboardInput {
            key_code: KeyCode::BrowserBack,
            logical_key: Key::BrowserBack,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::BrowserBack);
        world.run_system_once(read).expect("the press is read");
        assert_eq!(boxes(&mut world), 1);
        // And again a moment after, by the other way: still the one press,
        // and the box stays up.
        world.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_millis(50));
        world.resource_mut::<ButtonInput<KeyCode>>().clear();
        // Each run of the system here reads the messages from the first:
        // the last frame's are let go of, as a system that stays has read
        // them.
        let gone_by = |world: &mut World| {
            world.resource_mut::<Messages<KeyboardInput>>().update();
            world.resource_mut::<Messages<KeyboardInput>>().update();
        };
        gone_by(&mut world);
        world.resource_mut::<Messages<KeyboardInput>>().write(KeyboardInput {
            key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Android(4)),
            logical_key: Key::BrowserBack,
            state: ButtonState::Pressed,
            text: None,
            repeat: false,
            window,
        });
        world.run_system_once(read).expect("the press is read");
        assert_eq!(boxes(&mut world), 1);
        // A key held down, saying so again and again, is no new press.
        world.resource_mut::<Time<Real>>().advance_by(std::time::Duration::from_secs(1));
        gone_by(&mut world);
        world.resource_mut::<Messages<KeyboardInput>>().write(KeyboardInput {
            key_code: KeyCode::Unidentified(bevy::input::keyboard::NativeKeyCode::Android(4)),
            logical_key: Key::BrowserBack,
            state: ButtonState::Pressed,
            text: None,
            repeat: true,
            window,
        });
        world.run_system_once(read).expect("the press is read");
        assert_eq!(boxes(&mut world), 1);
    }

    /// Every `native` method `MainActivity.java` declares has to be in the
    /// game's library under the name JNI looks for, or the first call of
    /// it is an `UnsatisfiedLinkError`: caught on the Java side each time
    /// (every call is in a `try`), so that the game would go on with that
    /// thing silently doing nothing. The Java is not compiled by anything
    /// run here, so this reads both sides as text.
    #[test]
    fn every_native_method_of_the_activity_is_exported_by_the_game() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let java = std::fs::read_to_string(root.join("mobile/android/app/src/main/java/town/donggeurami/MainActivity.java"))
            .expect("the activity's source is read");
        // `private static native <type> <name>(`: the word after nothing
        // but what a method is declared with, so that a line of a comment
        // with the word in it is no method.
        let declared_with = ["private", "public", "protected", "static", "final", "synchronized"];
        let mut natives = Vec::new();
        for line in java.lines() {
            let Some((before, after)) = line.split_once(" native ") else {
                continue;
            };
            if before.trim().is_empty() || !before.split_whitespace().all(|word| declared_with.contains(&word)) {
                continue;
            }
            let name = after.split('(').next().and_then(|said| said.split_whitespace().last());
            natives.push(name.expect("a native method has a name").to_string());
        }
        assert!(natives.len() >= 11, "the natives were not found: {natives:?}");
        assert!(natives.iter().any(|name| name == "backPressed"), "{natives:?}");
        // Every source file of the game's.
        let mut sources = String::new();
        let mut folders = vec![root.join("src")];
        while let Some(folder) = folders.pop() {
            for entry in std::fs::read_dir(&folder).expect("a folder of the game's source is read") {
                let path = entry.expect("an entry of it").path();
                if path.is_dir() {
                    folders.push(path);
                } else if path.extension().is_some_and(|extension| extension == "rs") {
                    sources.push_str(&std::fs::read_to_string(&path).expect("a source file is read"));
                }
            }
        }
        for name in natives {
            let export = format!("pub extern \"C\" fn Java_town_donggeurami_MainActivity_{name}(");
            assert!(sources.contains(&export), "MainActivity.{name} has no `{export}` in the game");
        }
    }
}
