//! The sign of your own plot, as you change it (since 2026-12-06).
//!
//! **It says your name and a word for your plot that you choose** (since
//! later on 2026-12-06; Hajun: "for the plot sign, i actually dont want free
//! text cuz thats a bit risky, so instead the popup will be a uneditable
//! textbox with just "username's " and the next part is a dropdown that is
//! default selected as "land", and u can press the dropdown to change it
//! from "land" to "house" or "shop" or "wonderland" or "island" or
//! "apartment" or "building" or "lounge" or "property" and then a
//! cancel/confirm button, (confirm button greyed out if unchanged, and
//! become green if changed)."): "Hajun's shop" (`roundtown_net::land::Place`).
//!
//! **A bubble with a pencil in it** stands over your own sign while you
//! stand within [`REACH`] of it ([`offer`]; a thing in the world, as every
//! bubble is, `bubble`): in the town, on your feet, out of your car and out
//! of edit mode, with nothing else up. Nobody else's sign has one. A tap on
//! it, or E on desktop, opens **the box** ([`spawn_chooser`]): "Edit Sign";
//! a box with your name in it as the sign says it, "Hajun's", that nothing
//! is typed into, and beside it the word the sign says now, which a press
//! drops the nine down under, the one it says ticked, a press on one
//! choosing it; and Cancel in dark red on the left and Confirm on the
//! right, grey until another word is chosen than the sign says, and green
//! then. With the list down, a press anywhere else, or Escape (the phone's
//! back button, which `back` lends it), puts it away; with it away, either
//! is Cancel.
//!
//! **What it says is yours** ([`Own`]): online the account's, kept by the
//! server with it (`players.place`), which says what is on the sign of
//! everyone in your channel (`Deed::sign`) and answers Confirm
//! (`land::Tell::Signed`): the box goes once it says yes, and says it was
//! not saved if no answer comes. Offline the device's own, in [`FILE`]
//! beside `profile.json`. A sign says its owner's name as they go by it
//! then.
//!
//! **From that morning until then a sign said words of your own**, typed
//! into the box (Hajun, 2026-12-05: "ur plot's sign, the one with the
//! "username's land" thing should have a proximity thing as well with a
//! pencil/edit icon. and when u press it, it gives a small popup where it
//! has the current name "username's land" in a textbox and u can edit the
//! whole thing and cancel/save buttons"). That box is kept, behind the
//! switch both sides go by (`roundtown_net::land::WORDS`, off), and is put
//! up in place of the other with it on ([`spawn_box`]): what the sign says
//! on its two lines, typed into as every box is (`signup::NameBox`), and
//! kept to the board ([`follow`]): two lines of [`SIGN_LINE`] widths
//! (`roundtown_net::land::sign`, the rule the server goes by too). Enter
//! begins the second line, once; typing past what the first holds goes on
//! to the second by itself, the word that would not fit taken down whole;
//! with the second full, nothing more goes in. With a common swear word in
//! it Confirm is grey and the box says so, as a name with one is refused
//! (`profile::rude`). On a phone (never run on one): Android's keyboard
//! keeps what is typed as one line of its own and sends its Enter as an
//! action, not a letter (`signup::android_text`, `imeAction`), so the box
//! keeps what is typed flat, as the keyboard has it, and where the first
//! line ends on this side ([`Editing::cut`]): set by Enter and by the wrap,
//! moved with the words by a change inside the first line, wherever the
//! keyboard's caret was, or worked out again ([`follow`]), gone when what
//! is typed is deleted back past it; and what does not fit is taken back
//! out of the keyboard's own text, as the box is opened again with what
//! does (`NameBox::open_for`). An iPhone's keyboard sends keys, as a
//! desktop's.

use bevy::prelude::*;
use roundtown_net::land::{self as rule, Place, SIGN_LINE, Unwritten};
use roundtown_net::text;
use roundtown_net::{Ask, Tell};
use serde::{Deserialize, Serialize};

use super::{Plot, Plots, SIGN_DEEP, SIGN_HIGH, SIGN_WIDE, Sign, right_of};
use crate::builder::{DIALOG_LAYER, Fill};
use crate::bubble::{self, Bubble, Looks, Says, Tapped};
use crate::customize::Customize;
use crate::drive::Driving;
use crate::hud::{DialogUp, TakesPress};
use crate::island::Venue;
use crate::lobby::Seat;
use crate::net::Online;
use crate::rest::Resting;
use crate::signup::{self, LiftsForKeyboard, NameBox};
use crate::ui::{fill, ui};
use crate::window::{self, Look};
use crate::{CloseUp, Dead, Player, Riding};

/// The file this device keeps what your sign says in, for the town with
/// no server, beside `profile.json`; and the number of its shape: 2 since
/// later on 2026-12-06, the word chosen (`place`) beside words of your own
/// (`sign`), which were all a file of 1 had.
const FILE: &str = "sign.json";
const VERSION: u32 = 2;
/// How near your sign you stand for its bubble to come up, in metres from
/// the nearest edge of it along the ground, and how near to keep it up, so
/// that it does not flicker at the edge of that; and how far over or under
/// its foot your feet may be. Mine (a step or two, as a seat's is, `rest`).
const REACH: f32 = 2.0;
const KEEP_REACH: f32 = 2.6;
const HIGHER: f32 = 1.6;
/// How far over the top of the sign the point of its bubble is, in metres.
const OVER_THE_TOP: f32 = 0.12;
/// The most the box takes of what the game writes, in widths: two lines of
/// [`SIGN_LINE`], and a space at the end of each where one was typed. What
/// is on each line is kept to the board by [`follow`].
const MOST: usize = 2 * SIGN_LINE + 2;
/// The box: how wide it is, how tall the field the words are typed into
/// (two lines of them), and the room either side of them in it, as shares
/// of the short side of the screen, as `window`'s are. Mine; a test holds a
/// line of the widest letter there is to the field.
const BOX_WIDE: f32 = 70.0;
const FIELD_HIGH: f32 = 10.5;
const FIELD_PAD: f32 = 2.4;
/// How long the caret is on and off for, and how long Save waits for the
/// server's answer before the box says it was not saved, in seconds.
const BLINK_SECS: f32 = 0.5;
const ANSWER_SECS: f32 = 6.0;
/// The box your sign's word is chosen in ([`spawn_chooser`]): how far down
/// the screen its top is, so that the nine words the list drops down fit
/// under it on a phone lying on its side, its foot about nine tenths of the
/// way down; the room between the box with your name in it and the one the
/// word is dropped down from; how tall each word of the list is, as tall as
/// a button with words on it, for a finger; and how big the arrow on it is.
/// As shares of the short side of the screen. Mine; a test holds the list
/// to the screen and the widest word to its box.
const CHOOSER_DOWN: f32 = 14.0;
const ROW_GAP: f32 = 1.6;
const PICK_ROW: f32 = window::CHOICE_HEIGHT;
const ARROW_TEXT: f32 = 2.0;
/// The arrow on the box the word is dropped down from, down while the list
/// is away and up while it is down, and the tick by the word the sign says
/// in the list: pictures drawn with letters the game's font has.
const DOWN: &str = "\u{25BC}";
const UP: &str = "\u{25B2}";
const TICK: &str = "\u{2713}";

/// What your own sign says: online as the server last said (`told`, your
/// deed among your channel's, or its answer to Confirm), offline as this
/// device keeps it (`kept`, [`FILE`]); and of the two, the one that goes
/// now (`now`), which the sign is drawn with (`keep_signs`) and the box
/// opens on. "land" until you choose another (`land::Sign`'s default).
/// Written only as it changes.
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Own {
    kept: rule::Sign,
    told: rule::Sign,
    now: rule::Sign,
}

/// [`FILE`] as it is written: the word chosen, by its key (nothing for
/// "land"), or words of your own (all a file of version 1 had).
#[derive(Serialize, Deserialize)]
struct Saved {
    version: u32,
    #[serde(default)]
    sign: Option<String>,
    #[serde(default)]
    place: Option<String>,
}

impl Own {
    /// What your sign says now.
    pub(crate) fn now(&self) -> &rule::Sign {
        &self.now
    }

    /// What this device kept from its last run, as it may be said now
    /// (`land::Sign::as_kept`: words of your own, from a file of version 1,
    /// say whose land it is); "land", if it is not there or not whole.
    fn load() -> Self {
        let kept = crate::map::data_file(FILE)
            .and_then(|path| std::fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str::<Saved>(&text).ok())
            .filter(|saved| (1..=VERSION).contains(&saved.version))
            .map(|saved| match (saved.sign, saved.place) {
                (Some(words), _) => rule::Sign::Words(words),
                (None, place) => rule::Sign::Says(place.as_deref().and_then(Place::from_key).unwrap_or_default()),
            })
            .unwrap_or_default()
            .as_kept();
        Self {
            now: kept.clone(),
            kept,
            told: rule::Sign::default(),
        }
    }

    /// Keeps what this device has for the next run: written beside the file
    /// and renamed over it, as the profile is (`signup::Profile::save`).
    fn save(&self) {
        let Some(path) = crate::map::data_file(FILE) else {
            warn!("nowhere to keep what your sign says");
            return;
        };
        let (sign, place) = match &self.kept {
            rule::Sign::Words(words) => (Some(words.clone()), None),
            rule::Sign::Says(place) => (None, (*place != Place::Land).then(|| place.key().to_string())),
        };
        let saved = Saved {
            version: VERSION,
            sign,
            place,
        };
        let written = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| serde_json::to_string_pretty(&saved).map_err(std::io::Error::other))
            .and_then(|text| {
                let partial = path.with_extension("json.new");
                std::fs::write(&partial, text)?;
                std::fs::rename(&partial, &path)
            });
        if let Err(error) = written {
            warn!("could not keep what your sign says in {}: {error}", path.display());
        }
    }
}

/// The box, while it is up ([`open`]): whether words are typed into it
/// (the box of the morning of 2026-12-06, `land::WORDS`) or a word chosen;
/// whether it came up online, what is chosen going to the server then and
/// to this device otherwise; how long Confirm has waited for the server's
/// answer, while it does; and what the box says of the answer if it was
/// no, or never came. Choosing: the word the sign said as it came up, the
/// one chosen, and whether the list of them is down. Typing: where the
/// first line ends in what is typed, in letters, if there is a second
/// (`cut`, [`follow`]), what was typed as the frame before saw it, and how
/// long the caret has blinked.
#[derive(Resource, Default)]
struct Editing {
    up: bool,
    typed: bool,
    online: bool,
    waiting: Option<f32>,
    said: Option<Said>,
    was: Place,
    chosen: Place,
    dropped: bool,
    cut: Option<usize>,
    before: String,
    blink: f32,
}

/// What the box says of Confirm: the server would not have it, or never
/// answered.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Said {
    No(Unwritten),
    Unanswered,
}

/// The bubble over your sign: the plot it stands on.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
struct Pencil(usize);

/// What a press on something of the box does: Cancel, and the screen round
/// the box words are typed into, take it away; the screen round the box a
/// word is chosen in puts its list away, if it is down, and takes the box
/// away if not; Confirm keeps what is chosen or typed; the box the word is
/// dropped down from drops the list down or puts it away, a word of the
/// list is chosen, and a press anywhere else in the box puts the list away;
/// and the field words are typed into asks a phone for its keyboard again.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum SignTap {
    Cancel,
    Round,
    Save,
    Field,
    Drop,
    Pick(Place),
    Shut,
}

/// The presses on the box since [`act`] last looked.
#[derive(Resource, Default)]
struct Taps(Vec<SignTap>);

/// The box, over everything; the words in the field they are typed into,
/// the line under it, and Confirm.
#[derive(Component)]
struct SignBox;
#[derive(Component)]
pub(crate) struct SignWords;
#[derive(Component)]
pub(crate) struct SignNotice;
#[derive(Component)]
struct SignSave;
/// The word the sign is to say, on the box it is dropped down from; the
/// arrow beside it; the list dropped down; and the tick by a word of it.
#[derive(Component)]
pub(crate) struct SignChoice;
#[derive(Component)]
struct SignArrow;
#[derive(Component)]
pub(crate) struct SignList;
#[derive(Component)]
struct SignTick(Place);

pub(super) fn plugin(app: &mut App) {
    app.insert_resource(Own::load())
        .init_resource::<Editing>()
        .init_resource::<Taps>()
        .add_observer(press)
        .add_systems(
            Update,
            (
                hear.before(super::keep_signs),
                offer.after(crate::move_bodies).before(bubble::BubbleSystems),
                // After the keys of the frame are typed into whatever box was
                // up already, so that the E that opens this one is not typed
                // into it (`signup::Typed`).
                (open, type_in, act, show_typed, show_choice).chain().after(bubble::Taps).after(signup::Typed),
            ),
        );
}

/// What a sign says, `sign` being what its owner chose for it and `name`
/// the name they go by: "Hajun's\nshop" (`words.land.sign`, with a word of
/// `words.land.places`); or, while signs may be written on (`land::WORDS`),
/// their own words. For every sign there is (`keep_signs`), and the box
/// your own is changed in.
pub(crate) fn words_for(name: &str, sign: &rule::Sign) -> String {
    let said = &ui().words.land;
    let place = match sign {
        rule::Sign::Words(words) if rule::WORDS => return words.clone(),
        rule::Sign::Says(place) => *place,
        rule::Sign::Words(_) => Place::Land,
    };
    fill(&said.sign, &[("name", name), ("place", said.places.of(place))])
}

/// Keeps [`Own`]: what the server says your sign says, on your deed among
/// your channel's (`Tell::Plots`) and in its answer to Confirm; and which
/// of that and this device's own goes now: the server's online, this
/// device's offline.
fn hear(mut tells: MessageReader<Tell>, online: Res<Online>, mut own: ResMut<Own>) {
    let me = online.me().map(|me| me.id);
    let mut told = None;
    for tell in tells.read() {
        match tell {
            Tell::Plots(deeds) => {
                if let Some(mine) = deeds.iter().find(|deed| Some(deed.who) == me) {
                    told = Some(mine.sign.clone());
                }
            }
            Tell::Land(rule::Tell::Signed(Ok(sign))) => told = Some(sign.clone()),
            _ => {}
        }
    }
    if let Some(told) = told
        && own.told != told
    {
        own.told = told;
    }
    if !online.is() && own.told != rule::Sign::default() {
        own.told = rule::Sign::default();
    }
    let now = if online.is() { own.told.clone() } else { own.kept.clone() };
    if own.now != now {
        own.now = now;
    }
}

/// How far `at`, across the ground, is from the edge of the sign on `plot`:
/// a box as wide as it post to post and as deep as its posts, as it is in
/// the town's shape (`solid`). Nothing, inside it.
fn off_the_sign(plot: &Plot, at: Vec2) -> f32 {
    let from = at - plot.sign;
    let across = (from.dot(right_of(-plot.front)).abs() - SIGN_WIDE * 0.5).max(0.0);
    let through = (from.dot(plot.front).abs() - SIGN_DEEP * 0.5).max(0.0);
    Vec2::new(across, through).length()
}

/// Whether feet at `you` are near enough the sign on `plot` for its bubble:
/// about level with its foot, and within [`REACH`] of it along the ground,
/// or [`KEEP_REACH`] with its bubble `held` up already.
fn near_enough(plot: &Plot, you: Vec3, held: bool) -> bool {
    let reach = if held { KEEP_REACH } else { REACH };
    (you.y - plot.ground).abs() <= HIGHER && off_the_sign(plot, you.xz()) <= reach
}

/// Where the point of the bubble over the sign on `plot` is: over the middle
/// of its top.
fn tip_of(plot: &Plot) -> Vec3 {
    Vec3::new(plot.sign.x, plot.ground + SIGN_HIGH + OVER_THE_TOP, plot.sign.y)
}

/// Keeps the bubble with the pencil over your own sign while you are near
/// it ([`near_enough`]), and takes it away otherwise: in the town, on your
/// feet, off the buses, out of your car and out of edit mode, with nothing
/// else up. Your sign is the one on the plot your seat is (`lobby::Seat`),
/// once it stands there (`keep_signs`).
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn offer(
    me: Query<(&Transform, &Seat, &Venue, &Riding, Has<Resting>), (With<Player>, Without<Dead>)>,
    plots: Res<Plots>,
    signs: Query<&Sign>,
    bubbles: Query<(Entity, &Pencil, &Bubble)>,
    looks: Option<Res<Looks>>,
    (dialog, close_up, driving, customize): (Res<DialogUp>, Res<CloseUp>, Res<Driving>, Res<Customize>),
    mut commands: Commands,
) {
    let mut wanted: Option<(usize, Vec3)> = None;
    if let Ok((at, seat, &venue, on_a_bus, rests)) = me.single()
        && venue == Venue::Town
        && on_a_bus.0.is_none()
        && !rests
        && !dialog.0
        && !close_up.busy()
        && !driving.in_a_car()
        && !customize.on()
        && let Some(&index) = plots.of_seat.get(seat.0)
        && let Some(plot) = plots.all.get(index)
        && signs.iter().any(|sign| sign.plot == index)
    {
        let held = bubbles.iter().any(|(_, over, _)| over.0 == index);
        if near_enough(plot, at.translation, held) {
            wanted = Some((index, tip_of(plot)));
        }
    }
    let stays = |over: &Pencil, up: &Bubble| wanted.is_some_and(|(index, tip)| over.0 == index && up.tip == tip);
    for (bubble, over, up) in &bubbles {
        if !stays(over, up) {
            commands.entity(bubble).despawn();
        }
    }
    let (Some((index, tip)), Some(looks)) = (wanted, looks) else {
        return;
    };
    if !bubbles.iter().any(|(_, over, up)| stays(over, up)) {
        commands.spawn((Pencil(index), looks.bubble(Says::Edit, tip, Venue::Town)));
    }
}

/// Whatever of the box was pressed, to be acted on ([`act`]): only what the
/// press landed on.
fn press(click: On<Pointer<Click>>, taps: Query<&SignTap>, mut pressed: ResMut<Taps>) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    if let Ok(&tap) = taps.get(click.entity) {
        pressed.0.push(tap);
    }
}

/// `words` as the box takes them: flat, their lines one after the other, as
/// a phone's keyboard keeps what is typed, and where the first line ends, in
/// letters, if there is a second. Any line past the second goes on the
/// second, after a space.
fn flattened(words: &str) -> (String, Option<usize>) {
    let mut lines = words.split('\n');
    let first = lines.next().unwrap_or_default();
    let rest: Vec<&str> = lines.collect();
    if rest.is_empty() {
        return (first.to_string(), None);
    }
    (format!("{first}{}", rest.join(" ")), Some(first.chars().count()))
}

/// A tap on the bubble over your sign, or E on desktop with it the nearest
/// bubble (`bubble::tap`): the box comes up, on what the sign says now: the
/// word it says chosen ([`spawn_chooser`]), or, while signs may be written
/// on (`land::WORDS`), its words, to go on from ([`spawn_box`]).
#[allow(clippy::too_many_arguments)]
fn open(
    mut tapped: MessageReader<Tapped>,
    pencils: Query<(), With<Pencil>>,
    me: Query<&Name, With<Player>>,
    (own, online): (Res<Own>, Res<Online>),
    mut editing: ResMut<Editing>,
    mut name_box: ResMut<NameBox>,
    mut up: ResMut<DialogUp>,
    mut commands: Commands,
) {
    for &Tapped(bubble) in tapped.read() {
        if !pencils.contains(bubble) || editing.up || up.0 || name_box.up() {
            continue;
        }
        let Ok(name) = me.single() else {
            continue;
        };
        if rule::WORDS {
            let words = words_for(name.as_str(), own.now());
            let (flat, cut) = flattened(&words);
            let (cut, back) = follow(&flat, &flat, cut, false);
            let flat = back.unwrap_or(flat);
            name_box.open_for(&flat, MOST);
            *editing = Editing {
                up: true,
                typed: true,
                cut,
                online: online.is(),
                ..default()
            };
            let (first, second) = lines(&flat, &flat, cut);
            spawn_box(&mut commands, &shown(&first, second.as_deref(), true));
            editing.before = flat;
        } else {
            let was = match own.now() {
                rule::Sign::Says(place) => *place,
                rule::Sign::Words(_) => Place::Land,
            };
            *editing = Editing {
                up: true,
                online: online.is(),
                was,
                chosen: was,
                ..default()
            };
            spawn_chooser(&mut commands, name.as_str(), was);
        }
        up.0 = true;
    }
}

/// Where the first of the sign's two lines ends in `typed`, what is in the
/// box now, flat, as a phone's keyboard keeps it (`NameBox::text`), given
/// `before`, what was in it the frame before, `cut`, where the first line
/// ended in that, in letters (`None`: there was one line), and whether
/// Enter was pressed: where it ends now, and what to put back in the box in
/// place of `typed` if all of that cannot be on the sign (Hajun: "the
/// textbox should allow pressing enter to give newline (max 2 lines) and
/// also should go to the next line automatically when u reach the character
/// length limit for that line depending on the sign size").
///
/// - A letter taken off the end of a second line with nothing on it takes
///   the new line instead, and the letter is put back: a phone's keyboard,
///   which has no new line to take, took it (and with it any space the
///   first line ended in, which nothing shows).
/// - Deleted back past where it ended, there is one line again.
/// - Enter on the first line begins the second there; on the second it does
///   nothing, the board having room for two.
/// - Past [`SIGN_LINE`] widths of a first line, the second begins by itself
///   ([`wrapped`]).
/// - What does not fit on the second is taken back out: nothing more goes
///   in.
/// - Changed inside the first line and not at the end of everything (an
///   Android keyboard can put the caret anywhere in the box, whose text is
///   the activity's), the first line ends where it did among its words, if
///   it still fits on the board; if it does not, or the change ran over
///   where it ended, the lines are worked out again as typing does
///   ([`wrapped`]), and a line ended by Enter between two words gives way,
///   a space put between them.
/// - A change not at the end that does not fit is undone, rather than
///   anything typed taken out.
fn follow(before: &str, typed: &str, cut: Option<usize>, entered: bool) -> (Option<usize>, Option<String>) {
    let letters = typed.chars().count();
    let was = before.chars().count();
    if let Some(at) = cut
        && at == was
        && letters + 1 == at
        && before.starts_with(typed)
    {
        let back = before.trim_end();
        return (None, (back != typed).then(|| back.to_string()));
    }
    let (front, end) = alike(before, typed);
    let amid = end > 0;
    let wrap = |typed: &str| (text::length(typed) > SIGN_LINE).then(|| wrapped(typed));
    let mut typed = typed.to_string();
    let now = match cut {
        Some(at) if amid && front < at => {
            if was - end <= at {
                let moved = at + letters - was;
                if text::length(typed[..byte_of(&typed, moved)].trim_end()) <= SIGN_LINE {
                    Some(moved)
                } else {
                    if by_enter(before, at) {
                        typed.insert(byte_of(&typed, moved), ' ');
                    }
                    wrap(&typed)
                }
            } else {
                wrap(&typed)
            }
        }
        cut => {
            let mut cut = cut.filter(|&at| at <= letters);
            if entered && cut.is_none() {
                cut = Some(letters);
            }
            cut.or_else(|| wrap(&typed))
        }
    };
    let spaced = typed.chars().count() != letters;
    let Some(at) = now else {
        return (None, spaced.then_some(typed));
    };
    let (first, second) = typed.split_at(byte_of(&typed, at));
    let fits = text::fitted(second, SIGN_LINE);
    if fits.len() < second.len() {
        if amid {
            return (cut, Some(before.to_string()));
        }
        return (Some(at), Some(format!("{first}{fits}")));
    }
    (Some(at), spaced.then_some(typed))
}

/// How many letters `before` and `typed` begin with alike, and how many
/// after those they end with alike: where one was changed into the other.
fn alike(before: &str, typed: &str) -> (usize, usize) {
    let front = before.chars().zip(typed.chars()).take_while(|(was, is)| was == is).count();
    let room = before.chars().count().min(typed.chars().count()) - front;
    let end = (before.chars().rev().zip(typed.chars().rev()))
        .take(room)
        .take_while(|(was, is)| was == is)
        .count();
    (front, end)
}

/// Whether the first line of `before` ending `at` letters in was ended there
/// by Enter between two words: no space either side, and not where the wrap
/// would have ended it ([`wrapped`]), as in a word longer than a line.
fn by_enter(before: &str, at: usize) -> bool {
    let (first, second) = before.split_at(byte_of(before, at));
    !first.is_empty()
        && !first.ends_with(' ')
        && !second.is_empty()
        && !second.starts_with(' ')
        && wrapped(before) != at
}

/// Where the letter numbered `at` begins in `text`, in bytes: its end, past
/// its last letter.
fn byte_of(text: &str, at: usize) -> usize {
    text.char_indices().nth(at).map_or(text.len(), |(byte, _)| byte)
}

/// Where the second line begins in `typed`, a first line grown past
/// [`SIGN_LINE`] widths, in letters: after the last space before the first
/// letter that does not fit, so that the word it is in goes down whole, if
/// there is one with something before it on the line and the word fits on a
/// line of its own; otherwise at that letter. A space that does not fit
/// ends the first line, unseen there. The same whether what is typed comes a
/// letter at a time or pasted whole.
fn wrapped(typed: &str) -> usize {
    let fits = text::fitted(typed, SIGN_LINE);
    let over = fits.chars().count();
    if typed[fits.len()..].starts_with(' ') {
        return over + 1;
    }
    let word = |from: usize| typed[from..].split(' ').next().unwrap_or_default();
    match fits.rfind(' ') {
        Some(space) if !fits[..space].trim().is_empty() && text::length(word(space + 1)) <= SIGN_LINE => fits[..=space].chars().count(),
        _ => over,
    }
}

/// The lines of `typed`, what is in the box as typed, its first ending `cut`
/// letters in if it has a second: each with its letters put together from
/// their pieces, and after the last whatever is still being composed (what
/// `shown`, `NameBox::shown`, has past what is typed).
fn lines(typed: &str, shown: &str, cut: Option<usize>) -> (String, Option<String>) {
    let composing = shown.strip_prefix(text::whole(typed).as_str()).unwrap_or("");
    match cut {
        Some(at) => {
            let (first, second) = typed.split_at(byte_of(typed, at));
            (text::whole(first), Some(format!("{}{composing}", text::whole(second))))
        }
        None => (format!("{}{composing}", text::whole(typed)), None),
    }
}

/// The words in the box as the sign would say them, a new line between its
/// two lines if it has two ([`lines`]).
fn words_of(name_box: &NameBox, cut: Option<usize>) -> String {
    match lines(name_box.text(), &name_box.shown(), cut) {
        (first, Some(second)) => format!("{first}\n{second}"),
        (first, None) => first,
    }
}

/// The lines as the field shows them, one under the other, with the caret
/// after the last while it blinks on.
fn shown(first: &str, second: Option<&str>, caret: bool) -> String {
    let caret = if caret { "|" } else { "" };
    match second {
        Some(second) => format!("{first}\n{second}{caret}"),
        None => format!("{first}{caret}"),
    }
}

/// Takes what was typed into the box this frame (`NameBox`, as everything
/// is typed into) onto the sign's two lines ([`follow`]): what does not fit
/// is taken back out of the box, as it is opened again with what does. Only
/// while words are typed into it (`land::WORDS`).
fn type_in(keyboard: Res<ButtonInput<KeyCode>>, mut editing: ResMut<Editing>, mut name_box: ResMut<NameBox>) {
    if !editing.up || !editing.typed || !name_box.up() {
        return;
    }
    // Enter, as a desktop's key, or as a phone's keyboard says it.
    let entered = name_box.entered() | keyboard.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]);
    let typed = name_box.text().to_string();
    if typed == editing.before && !entered {
        return;
    }
    let (cut, back) = follow(&editing.before, &typed, editing.cut, entered);
    if let Some(back) = &back {
        name_box.open_for(back, MOST);
    }
    editing.cut = cut;
    editing.before = back.unwrap_or(typed);
    // The caret shown where it has gone, and what the server said of what
    // was there before let be.
    editing.blink = 0.0;
    editing.said = None;
}

/// Does what was pressed on the box: Cancel, or the screen round it, takes
/// it away, as do Escape on desktop, the connection coming or going, and
/// leaving the town; but with the list of words down, the screen round the
/// box and Escape put the list away first. The list drops down and is put
/// away, and a word of it is chosen. Confirm, another word being chosen
/// than the sign says (or words a sign may say being typed), sends it to
/// the server online, which answers ([`hear`] keeps what it says), and
/// keeps it on this device offline. Words typed that are the words every
/// sign begins with are no words of your own: the sign goes on saying
/// whose land it is under whatever name you go by.
#[allow(clippy::too_many_arguments)]
fn act(
    mut taps: ResMut<Taps>,
    mut tells: MessageReader<Tell>,
    (keyboard, time, online): (Res<ButtonInput<KeyCode>>, Res<Time>, Res<Online>),
    me: Query<(&Name, &Venue), With<Player>>,
    mut editing: ResMut<Editing>,
    mut name_box: ResMut<NameBox>,
    mut own: ResMut<Own>,
    mut up: ResMut<DialogUp>,
    mut asks: MessageWriter<Ask>,
    boxes: Query<Entity, With<SignBox>>,
    mut commands: Commands,
) {
    let taps = std::mem::take(&mut taps.0);
    let answer = tells
        .read()
        .filter_map(|tell| match tell {
            Tell::Land(rule::Tell::Signed(answer)) => Some(answer.clone()),
            _ => None,
        })
        .last();
    if !editing.up {
        return;
    }
    let me = me.single().ok();
    let name = me.map_or(String::new(), |(name, _)| name.as_str().to_string());
    let mut close = online.is() != editing.online || me.is_none_or(|(_, &venue)| venue != Venue::Town);
    let mut round = keyboard.just_pressed(KeyCode::Escape);
    for tap in taps {
        match tap {
            SignTap::Cancel => close = true,
            SignTap::Round => round = true,
            SignTap::Field => name_box.ask_for_the_keyboard_again(),
            SignTap::Drop => editing.dropped = !editing.dropped,
            SignTap::Shut => editing.dropped = false,
            SignTap::Pick(place) => {
                editing.chosen = place;
                editing.dropped = false;
                editing.said = None;
            }
            SignTap::Save if editing.waiting.is_none() => {
                // Grey, nothing chosen that the sign does not say already,
                // or the words typed none a sign may say: the box says why
                // ([`show_typed`]).
                let (sign, asked) = if editing.typed {
                    let Ok(sign) = rule::sign(&words_of(&name_box, editing.cut)) else {
                        continue;
                    };
                    let plain = rule::sign(&words_for(&name, &rule::Sign::default())).ok().flatten();
                    let sign = sign.filter(|sign| Some(sign) != plain.as_ref());
                    let asked = rule::Ask::Sign(sign.clone().unwrap_or_default());
                    (sign.map_or_else(rule::Sign::default, rule::Sign::Words), asked)
                } else {
                    if editing.chosen == editing.was {
                        continue;
                    }
                    (rule::Sign::Says(editing.chosen), rule::Ask::Place(editing.chosen))
                };
                if editing.online {
                    asks.write(Ask::Land(asked));
                    editing.waiting = Some(0.0);
                    editing.said = None;
                } else {
                    if own.kept != sign {
                        own.kept = sign;
                        own.save();
                        info!("your sign says {:?}, on this device", own.kept);
                    }
                    close = true;
                }
            }
            SignTap::Save => {}
        }
    }
    if round {
        if editing.dropped {
            editing.dropped = false;
        } else {
            close = true;
        }
    }
    if let Some(waited) = editing.waiting {
        editing.waiting = Some(waited + time.delta_secs());
        match answer {
            Some(Ok(_)) => close = true,
            Some(Err(why)) => {
                editing.waiting = None;
                editing.said = Some(Said::No(why));
            }
            None if waited > ANSWER_SECS => {
                editing.waiting = None;
                editing.said = Some(Said::Unanswered);
            }
            None => {}
        }
    }
    if close {
        if editing.typed {
            name_box.close();
        }
        *editing = Editing::default();
        up.0 = false;
        for entity in &boxes {
            commands.entity(entity).despawn();
        }
    }
}

/// Keeps the box words are typed into showing what is typed on its two
/// lines, the caret blinking after it; under it why Confirm cannot be
/// pressed, or why what was confirmed was not kept; and Confirm grey while
/// it cannot be pressed. Written only as it changes.
#[allow(clippy::type_complexity)]
fn show_typed(
    time: Res<Time>,
    name_box: Res<NameBox>,
    mut editing: ResMut<Editing>,
    mut words: Query<&mut Text, (With<SignWords>, Without<SignNotice>)>,
    mut notices: Query<&mut Text, (With<SignNotice>, Without<SignWords>)>,
    mut saves: Query<(&mut Fill, &mut BackgroundColor, &Children), With<SignSave>>,
    mut labels: Query<&mut TextColor>,
) {
    if !editing.up || !editing.typed {
        return;
    }
    editing.blink += time.delta_secs();
    let caret = (editing.blink / BLINK_SECS) as u32 % 2 == 0;
    let (first, second) = lines(name_box.text(), &name_box.shown(), editing.cut);
    let now = shown(&first, second.as_deref(), caret);
    for mut text in &mut words {
        if text.0 != now {
            text.0.clone_from(&now);
        }
    }
    let ui = ui();
    let said = &ui.words.land;
    let checked = rule::sign(&words_of(&name_box, editing.cut));
    let notice = match (editing.said, &checked) {
        (Some(Said::No(Unwritten::Rude)), _) | (None, Err(Unwritten::Rude)) => said.sign_refused.as_str(),
        (Some(Said::No(Unwritten::Long)), _) | (None, Err(Unwritten::Long)) => said.sign_long.as_str(),
        (Some(Said::Unanswered), _) => said.sign_unsaved.as_str(),
        (None, Ok(_)) => "",
    };
    for mut text in &mut notices {
        if text.0 != notice {
            notice.clone_into(&mut text.0);
        }
    }
    let able = editing.waiting.is_none() && checked.is_ok();
    paint_save(able, &mut saves, &mut labels);
}

/// Keeps the box a word is chosen in showing what is chosen: the word on
/// the box it is dropped down from, its arrow down or up, the list down or
/// away, the tick by the word chosen; under them that Confirm was not
/// answered, if it was not; and Confirm green once another word is chosen
/// than the sign says, and grey while none is or the server's answer is
/// waited for. Written only as it changes.
#[allow(clippy::type_complexity)]
fn show_choice(
    editing: Res<Editing>,
    mut texts: ParamSet<(
        Query<&mut Text, With<SignChoice>>,
        Query<&mut Text, With<SignArrow>>,
        Query<&mut Text, With<SignNotice>>,
    )>,
    mut lists: Query<&mut Node, With<SignList>>,
    mut ticks: Query<(&SignTick, &mut Visibility)>,
    mut saves: Query<(&mut Fill, &mut BackgroundColor, &Children), With<SignSave>>,
    mut labels: Query<&mut TextColor>,
) {
    if !editing.up || editing.typed {
        return;
    }
    let ui = ui();
    let said = &ui.words.land;
    let word = said.places.of(editing.chosen);
    for mut text in texts.p0().iter_mut() {
        if text.0 != word {
            word.clone_into(&mut text.0);
        }
    }
    let arrow = if editing.dropped { UP } else { DOWN };
    for mut text in texts.p1().iter_mut() {
        if text.0 != arrow {
            arrow.clone_into(&mut text.0);
        }
    }
    let notice = if editing.said.is_some() { said.sign_unsaved.as_str() } else { "" };
    for mut text in texts.p2().iter_mut() {
        if text.0 != notice {
            notice.clone_into(&mut text.0);
        }
    }
    let display = if editing.dropped { Display::Flex } else { Display::None };
    for mut node in &mut lists {
        if node.display != display {
            node.display = display;
        }
    }
    for (tick, mut shown) in &mut ticks {
        shown.set_if_neq(if tick.0 == editing.chosen { Visibility::Inherited } else { Visibility::Hidden });
    }
    let able = editing.waiting.is_none() && editing.chosen != editing.was;
    paint_save(able, &mut saves, &mut labels);
}

/// Confirm green while it is `able` to be pressed, and grey while not, its
/// words with it: written only as that changes.
#[allow(clippy::type_complexity)]
fn paint_save(able: bool, saves: &mut Query<(&mut Fill, &mut BackgroundColor, &Children), With<SignSave>>, labels: &mut Query<&mut TextColor>) {
    let (fill, ink) = (if able { Look::Yes } else { Look::Greyed }).colours();
    for (mut was, mut colour, children) in saves {
        if was.idle == fill.idle {
            continue;
        }
        *was = fill;
        colour.0 = fill.idle;
        let mut inks = labels.iter_many_mut(children);
        while let Some(mut label) = inks.fetch_next() {
            label.0 = ink;
        }
    }
}

/// Puts the box up over everything: "Edit Sign", the field the words are
/// typed into with `words` in it on their lines, the line under it that
/// says what is wrong with them, and Cancel and Save. As the rating's
/// window is (`rating`): a window's pane over the world, nothing dimmed
/// round it, and a press on the screen round it Cancel. On a phone it
/// slides up out from under the keyboard, its top kept on the screen
/// (`signup::LiftsForKeyboard::whole`), as the friends' boxes do.
fn spawn_box(commands: &mut Commands, words: &str) {
    let ui = ui();
    let (colours, said) = (&ui.colours.window, &ui.words.land);
    let root = commands
        .spawn((
            SignBox,
            SignTap::Cancel,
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
        .id();
    let pane = commands
        .spawn((
            ChildOf(root),
            window::pane(Node {
                width: Val::VMin(BOX_WIDE),
                padding: UiRect::all(Val::VMin(window::PAD)),
                row_gap: Val::VMin(2.0),
                ..default()
            }),
            LiftsForKeyboard::whole(),
        ))
        .id();
    commands.spawn((ChildOf(pane), window::words(said.sign_title.clone(), window::TITLE, colours.title)));
    commands.spawn((
        ChildOf(pane),
        SignTap::Field,
        TakesPress,
        Button,
        Node {
            height: Val::VMin(FIELD_HIGH),
            padding: UiRect::horizontal(Val::VMin(FIELD_PAD)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(0.8)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(colours.field),
        children![(
            SignWords,
            Text::new(words),
            crate::font::sized(window::FIELD_TEXT),
            TextColor(colours.name),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        )],
    ));
    // Why Save cannot be pressed, in the colour of a warning, from the left
    // under the field; a line tall with nothing to say, so that nothing
    // moves as it speaks.
    commands.spawn((
        ChildOf(pane),
        SignNotice,
        window::words("", window::NOTICE_TEXT, ui.colours.warn),
        Node {
            min_height: Val::VMin(window::NOTICE_TEXT * 1.2),
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(pane),
        window::choices(),
        children![
            (SignTap::Cancel, window::choice(said.cancel.clone(), Look::No)),
            (SignTap::Save, SignSave, window::choice(said.confirm.clone(), Look::Yes)),
        ],
    ));
}

/// Puts the box your sign's word is chosen in up over everything: "Edit
/// Sign"; the box with your name in it as the sign says it, "Hajun's",
/// which nothing is typed into, and beside it the box `chosen` is dropped
/// down from, the list of all nine under it, away until it is pressed and
/// over everything else of the box; the line under them that says Confirm
/// was not answered; and Cancel and Confirm, Confirm grey until another
/// word is chosen. As the rating's window is (`rating`): a window's pane
/// over the world, nothing dimmed round it, a press on the screen round it
/// Cancel (with the list away); but high enough on the screen for the list
/// to drop down under the word ([`CHOOSER_DOWN`]).
fn spawn_chooser(commands: &mut Commands, name: &str, chosen: Place) {
    let ui = ui();
    let (colours, said) = (&ui.colours.window, &ui.words.land);
    let root = commands
        .spawn((
            SignBox,
            SignTap::Round,
            TakesPress,
            Button,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::FlexStart,
                padding: UiRect::top(Val::VMin(CHOOSER_DOWN)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            GlobalZIndex(DIALOG_LAYER),
        ))
        .id();
    let pane = commands
        .spawn((
            ChildOf(root),
            SignTap::Shut,
            window::pane(Node {
                width: Val::VMin(BOX_WIDE),
                padding: UiRect::all(Val::VMin(window::PAD)),
                row_gap: Val::VMin(2.0),
                ..default()
            }),
        ))
        .id();
    commands.spawn((ChildOf(pane), window::words(said.sign_title.clone(), window::TITLE, colours.title)));
    let row = commands
        .spawn((
            ChildOf(pane),
            Node {
                height: Val::VMin(window::FIELD_HEIGHT),
                column_gap: Val::VMin(ROW_GAP),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // Your name as the sign says it, in a box like one that is typed into,
    // which nothing is: as big as a field's words, or smaller for a name
    // too long for them.
    let whose = fill(&said.sign_whose, &[("name", name)]);
    let size = fitted_size(&whose, whose_room());
    commands.spawn((
        ChildOf(row),
        Node {
            flex_grow: 1.0,
            min_width: Val::ZERO,
            padding: UiRect::horizontal(Val::VMin(FIELD_PAD)),
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(0.8)),
            overflow: Overflow::clip(),
            ..default()
        },
        BackgroundColor(colours.field),
        Pickable::IGNORE,
        children![window::words(whose, size, colours.name)],
    ));
    // The word, dropped down from here.
    let wide = drop_wide();
    let drop = commands
        .spawn((
            ChildOf(row),
            SignTap::Drop,
            TakesPress,
            Button,
            Node {
                width: Val::VMin(wide),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(Val::VMin(FIELD_PAD)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                border_radius: BorderRadius::all(Val::VMin(0.8)),
                ..default()
            },
            BackgroundColor(colours.field),
            Fill {
                idle: colours.field,
                lit: colours.button_lit,
            },
            children![
                (SignChoice, window::words(said.places.of(chosen).to_string(), window::FIELD_TEXT, colours.name)),
                (SignArrow, window::words(DOWN, ARROW_TEXT, colours.status)),
            ],
        ))
        .id();
    // The list it drops down: the nine, in Hajun's order, drawn as the
    // gear's menu beside a friend is (`friends::menu`), under it and over
    // everything else of the box.
    let list = commands
        .spawn((
            ChildOf(drop),
            SignList,
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                top: Val::Percent(100.0),
                left: Val::ZERO,
                width: Val::Percent(100.0),
                margin: UiRect::top(Val::VMin(0.6)),
                flex_direction: FlexDirection::Column,
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(colours.menu),
            BorderColor::all(colours.menu_rim),
            GlobalZIndex(DIALOG_LAYER + 1),
            Pickable::IGNORE,
        ))
        .id();
    for place in Place::ALL {
        let ticked = if place == chosen { Visibility::Inherited } else { Visibility::Hidden };
        commands.spawn((
            ChildOf(list),
            SignTap::Pick(place),
            TakesPress,
            Button,
            Node {
                height: Val::VMin(PICK_ROW),
                flex_shrink: 0.0,
                padding: UiRect::horizontal(Val::VMin(FIELD_PAD)),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::SpaceBetween,
                ..default()
            },
            BackgroundColor(colours.menu),
            Fill {
                idle: colours.menu,
                lit: colours.menu_lit,
            },
            children![
                window::words(said.places.of(place).to_string(), window::FIELD_TEXT, colours.name),
                (SignTick(place), window::words(TICK, window::FIELD_TEXT, colours.name), ticked),
            ],
        ));
    }
    // That Confirm was not answered, in the colour of a warning, from the
    // left under them; a line tall with nothing to say, so that nothing
    // moves as it speaks.
    commands.spawn((
        ChildOf(pane),
        SignNotice,
        window::words("", window::NOTICE_TEXT, ui.colours.warn),
        Node {
            min_height: Val::VMin(window::NOTICE_TEXT * 1.2),
            ..default()
        },
    ));
    commands.spawn((
        ChildOf(pane),
        window::choices(),
        children![
            (SignTap::Cancel, window::choice(said.cancel.clone(), Look::No)),
            (SignTap::Save, SignSave, window::choice(said.confirm.clone(), Look::Greyed)),
        ],
    ));
}

/// How wide the box the word is dropped down from is, and its list: the
/// widest of the nine words as this device has them (`words.land.places`),
/// and beside it the arrow or the tick, whichever is wider, with room either
/// side.
fn drop_wide() -> f32 {
    let places = &ui().words.land.places;
    let widest = Place::ALL.into_iter().map(|place| crate::quick::em_width(places.of(place))).fold(0.0, f32::max);
    let mark = (crate::quick::em_width(DOWN) * ARROW_TEXT).max(crate::quick::em_width(TICK) * window::FIELD_TEXT);
    widest * window::FIELD_TEXT + 1.2 + mark + 2.0 * FIELD_PAD
}

/// How much room the words in the box with your name in it have across,
/// beside the box the word is dropped down from.
fn whose_room() -> f32 {
    BOX_WIDE - 2.0 * window::PAD - ROW_GAP - drop_wide() - 2.0 * FIELD_PAD
}

/// How big `words` are written in the box with your name in it, `room`
/// across: as big as a field's words, or as much smaller as a long name
/// needs to fit on its line.
fn fitted_size(words: &str, room: f32) -> f32 {
    let wide = crate::quick::em_width(words);
    if wide * window::FIELD_TEXT <= room { window::FIELD_TEXT } else { room / wide }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_line_is_typed_and_enter_begins_the_second_once() {
        // Typed on one line, as it fits.
        assert_eq!(follow("Hajun", "Hajun S", None, false), (None, None));
        // Enter: the second line begins there, with nothing on it yet; and
        // what is typed after it is on it.
        assert_eq!(follow("Hajun", "Hajun", None, true), (Some(5), None));
        assert_eq!(follow("Hajun", "HajunShop", Some(5), false), (Some(5), None));
        assert_eq!(lines("HajunShop", "HajunShop", Some(5)), ("Hajun".to_string(), Some("Shop".to_string())));
        // Enter on the second line: nothing, there being no third.
        assert_eq!(follow("HajunShop", "HajunShop", Some(5), true), (Some(5), None));
        // Enter with nothing typed: the first line is empty.
        assert_eq!(follow("", "", None, true), (Some(0), None));
    }

    #[test]
    fn typing_past_the_first_line_goes_on_to_the_second_by_itself() {
        // At the word that would not fit, taken down whole, the space ending
        // the first line.
        assert_eq!(follow("Welcome to my hous", "Welcome to my house", None, false), (Some(14), None));
        assert_eq!(lines("Welcome to my house", "Welcome to my house", Some(14)).1.as_deref(), Some("house"));
        // Pasted whole, as typed a letter at a time: the word that would not
        // fit goes down whole, and what the second line has no room for is
        // taken back out.
        let pasted = "Welcome to my lovely little house";
        let (cut, back) = follow("", pasted, None, false);
        assert_eq!((cut, back.as_deref()), (Some(14), Some("Welcome to my lovely little hous")));
        // A space that does not fit ends the first line, unseen.
        let wide = "W".repeat(SIGN_LINE);
        assert_eq!(follow(&wide, &format!("{wide} "), None, false), (Some(SIGN_LINE + 1), None));
        // With no space on the line, at the letter.
        assert_eq!(follow(&wide, &format!("{wide}W"), None, false), (Some(SIGN_LINE), None));
        // A word longer than a line goes by the letter, as it would not fit
        // on a line of its own.
        let long = format!("a {}", "x".repeat(SIGN_LINE + 2));
        assert_eq!(follow(&long[..long.len() - 1], &long, None, false).0, Some(SIGN_LINE));
        // A space at the very front is no place to begin the second line.
        assert_eq!(follow(&format!(" {wide}"), &format!(" {wide}"), None, false).0, Some(SIGN_LINE));
        // Hangul is two widths a syllable: nine to a line, and the tenth
        // goes on the second.
        let nine = "\u{D558}".repeat(SIGN_LINE / 2);
        assert_eq!(follow(&nine, &format!("{nine}\u{C900}"), None, false), (Some(SIGN_LINE / 2), None));
        // Marks on a vowel are no width: eighteen vowels with two each fit.
        let marked = "e\u{302}\u{301}".repeat(SIGN_LINE);
        assert_eq!(follow(&marked, &marked, None, false), (None, None));
    }

    #[test]
    fn nothing_goes_in_past_the_second_line_and_deleting_takes_the_lines_back() {
        let wide = "W".repeat(SIGN_LINE);
        // The second line full: what is typed past it is taken back out.
        let over = format!("Hajun{wide}W");
        assert_eq!(follow(&format!("Hajun{wide}"), &over, Some(5), false), (Some(5), Some(format!("Hajun{wide}"))));
        // A whole paste at once: two lines, and the rest taken out.
        let pasted = "y".repeat(3 * SIGN_LINE);
        let (cut, back) = follow("", &pasted, None, false);
        assert_eq!((cut, back.map(|back| back.chars().count())), (Some(SIGN_LINE), Some(2 * SIGN_LINE)));
        // A letter taken off a second line with nothing on it takes the new
        // line instead, and is put back; with a space the first line ended
        // in, that too.
        assert_eq!(follow("Hajun", "Haju", Some(5), false), (None, Some("Hajun".to_string())));
        assert_eq!(follow("Hajun ", "Hajun", Some(6), false), (None, None));
        let (cut, back) = follow(&format!("{wide} "), &wide, Some(SIGN_LINE + 1), false);
        assert_eq!((cut, back), (None, None));
        // ... and then the first line is one line, with no second: a full
        // one does not go down again.
        assert_eq!(follow(&wide, &wide, None, false), (None, None));
        // Deleted back past where the first line ended, at once: one line.
        assert_eq!(follow("HajunShop", "Haj", Some(5), false), (None, None));
        // Down to the second line's beginning: still two, the second empty.
        assert_eq!(follow("HajunS", "Hajun", Some(5), false), (Some(5), None));
    }

    /// The two lines of `typed` ending the first `cut` letters in, each no
    /// wider than the board as it draws them, and every word on them one of
    /// `words`, whole.
    fn whole_lines(typed: &str, cut: Option<usize>, words: &[&str]) -> (String, String) {
        let (first, second) = lines(typed, typed, cut);
        let second = second.unwrap_or_default();
        for line in [&first, &second] {
            assert!(text::length(line.trim_end()) <= SIGN_LINE, "{line:?} is wider than the board");
            for word in line.split_whitespace() {
                assert!(words.contains(&word), "{word:?} is no whole word, in {line:?}");
            }
        }
        (first, second)
    }

    /// Changed in the middle of the first line, as an Android keyboard can
    /// with its caret moved there (the box's text is the activity's): both
    /// lines still fit and no word is split.
    #[test]
    fn a_letter_put_in_the_middle_of_the_first_line() {
        let words = ["Welcome", "Wellcome", "to", "my", "lovely", "house", "cafe", "Open", "daily"];
        // The second line begun by itself at "lovely": the first still ends
        // before it.
        let typed = "Wellcome to my lovely house";
        assert_eq!(follow("Welcome to my lovely house", typed, Some(14), false), (Some(15), None));
        assert_eq!(whole_lines(typed, Some(15), &words), ("Wellcome to my ".into(), "lovely house".into()));
        // A first line ended by Enter and full, the second "Open daily", the
        // box flat as a phone's keyboard keeps it: a letter more does not
        // fit, and the lines are worked out again, the Enter giving way to
        // a space.
        let (cut, back) = follow("Welcome to my cafeOpen daily", "Wellcome to my cafeOpen daily", Some(18), false);
        assert_eq!((cut, back.as_deref()), (Some(15), Some("Wellcome to my cafe Open daily")));
        assert_eq!(whole_lines(&back.unwrap(), cut, &words), ("Wellcome to my ".into(), "cafe Open daily".into()));
        // Both lines full: nothing goes in, in the middle of either.
        let full = "W".repeat(2 * SIGN_LINE);
        let (cut, back) = follow(&full, &format!("WWWx{}", "W".repeat(2 * SIGN_LINE - 3)), Some(SIGN_LINE), false);
        assert_eq!((cut, back), (Some(SIGN_LINE), Some(full)));
        let full = format!("Hajun{}", "W".repeat(SIGN_LINE));
        let (cut, back) = follow(&full, &format!("HajunWWx{}", "W".repeat(SIGN_LINE - 2)), Some(5), false);
        assert_eq!((cut, back), (Some(5), Some(full)));
    }

    #[test]
    fn a_hangul_syllable_put_where_a_latin_letter_was() {
        let words = ["Come", "to", "my", "cafes", "A", "\u{D55C}", "open", "every", "day"];
        let before = "Come to my cafes A open every day";
        assert_eq!(follow("", before, None, false), (Some(19), None));
        assert_eq!(whole_lines(before, Some(19), &words), ("Come to my cafes A ".into(), "open every day".into()));
        // The first line as wide as the board, "A" taken for a syllable two
        // widths wide, as many letters: it no longer fits, and goes down
        // whole.
        let typed = before.replace('A', "\u{D55C}");
        let (cut, back) = follow(before, &typed, Some(19), false);
        assert_eq!((cut, back), (Some(17), None));
        assert_eq!(whole_lines(&typed, cut, &words), ("Come to my cafes ".into(), "\u{D55C} open every day".into()));
        // Where it still fits, the line ends where it did.
        let short = "Come to cafes A open every day";
        assert_eq!(follow(short, &short.replace('A', "\u{D55C}"), Some(16), false), (Some(16), None));
    }

    #[test]
    fn a_deletion_in_the_first_line() {
        let words = ["Come", "to", "my", "cafes", "A", "open", "every", "day", "Wecome", "cafe", "Open", "daily"];
        // A word taken out: the first line ends before "open" still.
        let typed = "Come to cafes A open every day";
        assert_eq!(follow("Come to my cafes A open every day", typed, Some(19), false), (Some(16), None));
        assert_eq!(whole_lines(typed, Some(16), &words), ("Come to cafes A ".into(), "open every day".into()));
        // A first line ended by Enter keeps its end.
        let typed = "Wecome to my cafeOpen daily";
        assert_eq!(follow("Welcome to my cafeOpen daily", typed, Some(18), false), (Some(17), None));
        assert_eq!(whole_lines(typed, Some(17), &words), ("Wecome to my cafe".into(), "Open daily".into()));
        // Taken out across where the first line ended: worked out again,
        // one line if it fits on one.
        let typed = "Come to my cafes every day";
        let (cut, back) = follow("Come to my cafes A open every day", typed, Some(19), false);
        assert_eq!((cut, back), (Some(17), None));
        assert_eq!(whole_lines(typed, cut, &words), ("Come to my cafes ".into(), "every day".into()));
        assert_eq!(follow("Come to my cafes A open every day", "Come every day", Some(19), false), (None, None));
    }

    #[test]
    fn the_box_opens_on_what_the_sign_says_on_its_two_lines() {
        assert_eq!(flattened("Hajooon's\nland"), ("Hajooon'sland".to_string(), Some(9)));
        assert_eq!(flattened("Hajun Shop"), ("Hajun Shop".to_string(), None));
        // A line past the second goes on the second, after a space.
        assert_eq!(flattened("a\nb\nc"), ("ab c".to_string(), Some(1)));
        // Shown as the sign would say it, the caret after the last line.
        assert_eq!(shown("Hajooon's", Some("land"), true), "Hajooon's\nland|");
        assert_eq!(shown("Hajun Shop", None, false), "Hajun Shop");
        // What a desktop's input method is still composing goes after the
        // last line, and is saved with it.
        assert_eq!(lines("ab", "ab\u{D55C}", Some(1)), ("a".to_string(), Some("b\u{D55C}".to_string())));
        // A syllable typed in its parts is put together on its line.
        assert_eq!(lines("\u{1112}\u{1161}\u{11AB}", "\u{D55C}", None), ("\u{D55C}".to_string(), None));
        // Whatever the box lets through, the rule takes: the words every
        // sign begins with, under the longest name there is, fit as they are.
        let longest = "W".repeat(roundtown_net::profile::LONGEST);
        let (flat, cut) = flattened(&format!("{longest}'s\nland"));
        assert_eq!(follow(&flat, &flat, cut, false), (cut, None));
    }

    #[test]
    fn the_bubble_comes_up_by_your_sign_and_stands_over_it() {
        let plot = Plot {
            middle: Vec2::new(0.0, 0.0),
            ground: 0.3,
            corners: [Vec2::ZERO; 4],
            ring: 0,
            front: Vec2::new(0.0, 1.0),
            street: true,
            sign: Vec2::new(9.0, 10.5),
        };
        // In front of it, beside it, and behind it on the plot: within reach.
        assert!(near_enough(&plot, Vec3::new(9.0, 0.3, 10.5 + 0.15 + 1.9), false));
        assert!(near_enough(&plot, Vec3::new(9.0 + 1.53 + 1.9, 0.3, 10.5), false));
        assert!(near_enough(&plot, Vec3::new(9.0, 0.3, 10.5 - 1.0), false));
        // A step further: not yet, but kept while it is up.
        assert!(!near_enough(&plot, Vec3::new(9.0, 0.3, 10.5 + 0.15 + 2.3), false));
        assert!(near_enough(&plot, Vec3::new(9.0, 0.3, 10.5 + 0.15 + 2.3), true));
        assert!(!near_enough(&plot, Vec3::new(9.0, 0.3, 10.5 + 0.15 + KEEP_REACH + 0.1), true));
        // On a roof over it: no.
        assert!(!near_enough(&plot, Vec3::new(9.0, 3.0, 10.5 + 1.0), false));
        // Its point over the middle of the sign's top.
        assert_eq!(tip_of(&plot), Vec3::new(9.0, 0.3 + SIGN_HIGH + OVER_THE_TOP, 10.5));
    }

    #[test]
    fn a_sign_says_your_name_and_the_word_you_chose() {
        assert_eq!(words_for("Hajooon", &rule::Sign::default()), "Hajooon's\nland");
        assert_eq!(words_for("Hajooon", &rule::Sign::Says(Place::Wonderland)), "Hajooon's\nwonderland");
        // Words of anyone's own, kept from the morning they could be
        // written: whose land it is (`land::WORDS`, off).
        assert!(!rule::WORDS);
        assert_eq!(words_for("Hajooon", &rule::Sign::Words("Hajun Shop".into())), "Hajooon's\nland");
        // Each of the nine fits on the board, under the longest name there
        // is, by the rule the board's words were held to (`land::sign`).
        let longest = "W".repeat(roundtown_net::profile::LONGEST);
        for place in Place::ALL {
            assert!(rule::sign(&words_for(&longest, &rule::Sign::Says(place))).is_ok(), "{place:?}");
        }
    }

    #[test]
    fn the_box_has_room_for_every_word_and_your_name_and_its_list_drops_down_on_the_screen() {
        // The box the word is dropped down from, and its list, as wide as
        // the widest word and its tick.
        let places = &ui().words.land.places;
        for place in Place::ALL {
            let wide = (ems(places.of(place)) + 0.3 + ems(TICK)) * window::FIELD_TEXT + 2.0 * FIELD_PAD;
            assert!(wide <= drop_wide(), "{place:?}: {wide} of {}", drop_wide());
        }
        // And no wider than it needs: the name beside it has the rest.
        assert!(drop_wide() < 0.45 * (BOX_WIDE - 2.0 * window::PAD), "{}", drop_wide());
        // Your name beside it: a name as most are, as big as a field's
        // words; the longest there is, smaller, and still big enough to
        // read.
        assert_eq!(fitted_size("Hajooon's", whose_room()), window::FIELD_TEXT);
        let longest = format!("{}'s", "W".repeat(roundtown_net::profile::LONGEST));
        let size = fitted_size(&longest, whose_room());
        assert!(size < window::FIELD_TEXT && size > 1.6, "{size}");
        assert!(ems(&longest) * size <= whose_room() + 1e-3);
        // The list's foot on the screen of a phone lying on its side, under
        // the box's title and the word, each word as tall as a button with
        // words on it, for a finger.
        let foot = CHOOSER_DOWN + window::PAD + window::TITLE * 1.25 + 2.0 + window::FIELD_HEIGHT + 0.6 + Place::ALL.len() as f32 * PICK_ROW;
        assert!(foot < 95.0, "{foot}");
        assert!(PICK_ROW >= window::CHOICE_HEIGHT);
    }

    /// How wide `line` is in ems, set in the game's own fonts, each letter
    /// from the first that has it, as the sign's words are (`draw_words`).
    fn ems(line: &str) -> f32 {
        let fonts: Vec<swash::FontRef> = crate::font::files().iter().filter_map(|file| swash::FontRef::from_index(file, 0)).collect();
        line.chars()
            .filter_map(|letter| {
                fonts.iter().find_map(|font| {
                    let glyph = font.charmap().map(letter);
                    (glyph != 0).then(|| font.glyph_metrics(&[]).scale(1.0).advance_width(glyph))
                })
            })
            .sum()
    }

    #[test]
    fn the_field_has_room_for_a_line_of_the_widest_letters_and_two_lines() {
        // The field's room across, inside the box's padding and its own.
        let room = BOX_WIDE - 2.0 * window::PAD - 2.0 * FIELD_PAD;
        for line in ["W".repeat(SIGN_LINE), "M".repeat(SIGN_LINE), "\u{D558}".repeat(SIGN_LINE / 2), "\u{1EA4}".repeat(SIGN_LINE)] {
            let wide = ems(&format!("{line}|")) * window::FIELD_TEXT;
            assert!(wide <= room, "{line}: {wide} of {room}");
        }
        // And not much more than that: the box is no wider than it needs.
        assert!(ems(&"W".repeat(SIGN_LINE)) * window::FIELD_TEXT > room * 0.8);
        // Two lines, each as tall as the text has them, with room over and
        // under.
        assert!(2.0 * 1.2 * window::FIELD_TEXT < FIELD_HIGH - 1.5);
        // On a phone lying on its side, and a tablet.
        assert!(BOX_WIDE < 133.0 - 2.0 * crate::hud::EDGE);
    }
}
