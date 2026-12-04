//! Friends: the panel behind the speech bubble under the gift, down the
//! right edge of the screen (`hud::FriendsButton`; since 2026-11-13, Hajun,
//! with four sketches of it, `friendtabdesign1.png` to `4`: "The friend
//! panel popup will open when u tap the top right corner chat bubblt icon
//! under the gift icon ... you should be able to search the username, and
//! it will give u a list of everyone with that username and u can choose
//! which one to add, and when u add the other person, will get a small 1
//! badge next to the chat icon, and the "message" tab inside the panel,
//! andthey can accept or reject the add friend request ... inviting to
//! group should also land in the same panel's messaging icon tab with the
//! small 1 circular badge in gold background as a subscript of the chat
//! icon").
//!
//! Everything about friends is the server's (`roundtown_net::social`,
//! `server/src/social.rs`): this shows what it last said ([`Friends`]) and
//! asks it for whatever is pressed. Offline there are no friends, and the
//! panel says so.
//!
//! **The panel** ([`draw`]) is dark and see-through, as sketched, with two
//! tabs along its top. **Friends**: your group, if you are in one, with
//! Leave; and your friends, whoever is here first, each with where they
//! are, their level, a button that asks them into your group (the sketch's
//! question comes first, "Would you like to invite ... to your group?"),
//! and a gear with Message and Remove Friend under it. The person with a
//! plus by the heading opens **Add Friend**: a name is typed and looked
//! for, everyone of that name comes back with their tags, and "Add friend"
//! beside one asks them; under them is your own name and tag, with a
//! button that copies it. **The envelope** is your inbox: who has asked to
//! be your friend, who has asked you into their group, and what your
//! friends have written, each with its answer beside it; how many wait
//! there is counted in gold on its corner, and on the speech bubble's
//! ([`hang_badge`]). A message is seen off by its OK, and by a reply to it
//! as that is sent ([`sent`], since 2026-11-23).
//!
//! It is a dialog (`hud::DialogUp`): you stand still, and a press on it is
//! its own. The cross or Escape shuts it, and so does a press anywhere off
//! it, as it goes down, which is then whatever it landed on's as well: the
//! stick, the jump button, a button, the town ([`press_outside`]). It is
//! drawn again
//! whole whenever what it shows changes ([`redraw`]), as the settings'
//! window is, which keeps what is typed (`signup::NameBox`) and how far a
//! list is scrolled ([`Scrolled`]).
//!
//! **A group's leader starts its games** (`games`): everyone of it who is
//! free to goes in with them, and is told so across the screen
//! ([`hear`]); anyone else in a group finds the game selector's cards
//! blocked out.

use bevy::clipboard::Clipboard;
use bevy::prelude::*;
use bevy::ui_widgets::ScrollArea;
use bevy::window::PrimaryWindow;
use roundtown_net::social::{
    Act, Card, Found, GROUP_MOST, Group, MESSAGE_LONGEST, Mail, Minigame, News, Outcome, Post, Presence, SOUGHT_LONGEST, Tie,
    handle, message,
};
use roundtown_net::{Ask, Refusal, Tell, profile};

use crate::CloseUp;
use crate::builder::{self, DIALOG_LAYER, Fill};
use crate::clock::TownClock;
use crate::hud::{self, DialogUp, FriendsButton, TakesPress};
use crate::net::Online;
use crate::signup::{self, NameBox};
use crate::table;
use crate::ui::{UiChanged, fill, ui};
use crate::window::{
    self, AVATAR, FIELD_HEIGHT, FIELD_TEXT, HEADING, HEIGHT, Look, NAME, NOTICE_TEXT, PAD, POPUP_TEXT, ROW, ROW_BUTTON,
    SMALL_BUTTON, STATUS, TAB_ICON, TITLE as POPUP_TITLE, WIDTH, avatar, picture, words,
};

// The third tab, the houses' board (since 2026-11-27; the board alone
// since 2026-12-04, your own house's stats and ratings being on your
// profile, which draws them with what is here).
pub(crate) mod house;

// The panel's own look is every window's now (`window`, since 2026-11-14,
// when Hajun asked for it everywhere): its size and padding, its tabs, its
// cross, its headings and rows, its round buttons and the boxes that come
// up over it are drawn by what is there, in sizes off Hajun's sketches of
// this panel. What is here is this panel's alone.

/// Add Friend's box: wide enough for the longest name there is with its
/// tag after it, beside "Add friend".
const ADD_WIDTH: f32 = 76.0;
const FOUND_ROW: f32 = 6.8;
/// How many of the players a search found are in sight at once: past
/// that the list of them scrolls.
const FOUND_SHOWN: usize = 3;
/// How far in from the search bar's left the hint in it begins: where
/// what is typed begins, and past the caret.
const HINT_IN: f32 = 4.3;
const FOUND_AVATAR: f32 = 5.2;
/// The gear's menu, and the count on a corner.
const MENU_WIDTH: f32 = 27.0;
const MENU_ROW: f32 = 6.8;
const MENU_TEXT: f32 = 3.0;
const BADGE: f32 = 4.6;
/// How long the line that says what came of something stays, in seconds.
const NOTICE_SECS: f32 = 3.5;
/// How far a press may be dragged and still be a tap on what it began on,
/// rather than a drag to scroll a list.
const TAP_SLOP: f32 = 16.0;
/// A line said across the screen about your group ([`toast`]): how big,
/// how far down the screen, as a share of its height, and for how long, in
/// seconds.
const TOAST_TEXT: f32 = 4.0;
const TOAST_DOWN: f32 = 66.0;
const TOAST_SECS: f32 = 3.5;
/// How often the list of friends is drawn again with nothing else changed,
/// in seconds, while a friend who is gone is on it: how long they have been
/// gone is written in whole minutes.
const AGAIN_EVERY: f32 = 60.0;

/// What the server last said of your friends, your inbox and your group:
/// nothing, offline.
#[derive(Resource, Default, Debug, PartialEq)]
pub(crate) struct Friends {
    /// The tag after your name, and your level.
    me: Option<(u16, u16)>,
    friends: Vec<Card>,
    inbox: Vec<Mail>,
    group: Option<Group>,
    /// What was last looked for, and who goes by it.
    found: Option<(String, Vec<Found>)>,
    /// Everything of yours has been said as it stood when this device came
    /// online, the server's greeting ending with your group: what is said
    /// of your inbox and your group after it is news, and is told across
    /// the screen ([`hear`], since 2026-12-03).
    greeted: bool,
}

impl Friends {
    /// Whether you, whose account is `me`, are in a group someone else
    /// leads: its games are theirs to start (`games`).
    pub(crate) fn follows(&self, me: u64) -> bool {
        self.group.as_ref().is_some_and(|group| group.leader != me)
    }

    /// Your friends as the panel lists them: whoever is here first, and
    /// then by name.
    fn listed(&self) -> Vec<&Card> {
        let mut listed: Vec<&Card> = self.friends.iter().collect();
        listed.sort_by_key(|card| (!card.presence.online(), card.name.to_lowercase(), card.id));
        listed
    }

    /// Whether `card`, a friend, can be asked into your group just now by
    /// you, whose account is `me`: they are here, and are not in it; and
    /// either you are in none, or you lead yours and it has room.
    fn can_invite(&self, me: Option<u64>, card: &Card) -> bool {
        card.presence.online()
            && self.group.as_ref().is_none_or(|group| {
                Some(group.leader) == me
                    && group.members.len() < GROUP_MOST
                    && group.members.iter().all(|member| member.id != card.id)
            })
    }
}

/// The panel: whether it is up, the tab it shows, and what is up over it.
#[derive(Resource, Default)]
struct Panel {
    open: bool,
    tab: Tab,
    over: Option<Over>,
}

#[derive(Clone, Copy, PartialEq, Eq, Default, Debug)]
enum Tab {
    #[default]
    Friends,
    Mail,
    /// The houses' board (`house`, since 2026-11-27; with your own house's
    /// page over it until 2026-12-04, which is your profile's since).
    House,
}

/// What is up over the panel.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Over {
    /// Add Friend: a name to look for, and who goes by it.
    Add,
    /// "Would you like to invite ... to your group?"
    Invite(u64),
    /// The gear's menu beside this friend, where on the screen it was
    /// pressed.
    Menu(u64, Vec2),
    /// "Remove ... from your friends?"
    Remove(u64),
    /// A message being written to the friend `to`; and, written in reply to
    /// one of theirs that waits in your inbox, that one's number there
    /// (`answers`), which is seen off as the reply is sent ([`sent`]).
    Write { to: u64, answers: Option<u64> },
}

/// What a press on something of the panel's does.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
enum Tap {
    /// Nothing: a button that cannot be pressed just now.
    Nothing,
    Close,
    /// Away with what is up over the panel.
    Back,
    Show(Tab),
    Add,
    Search,
    Befriend(u64),
    Copy,
    AskInvite(u64),
    Invite(u64),
    Menu(u64),
    /// Begins a message to the friend `to`: from the gear's menu, one that
    /// answers nothing; from Reply beside a message in your inbox, one
    /// that answers it (`answers`, its number there).
    Write { to: u64, answers: Option<u64> },
    Send,
    AskRemove(u64),
    Remove(u64),
    Answer(u64, bool),
    Leave,
    Kick(u64),
    /// Something of the House tab's (`house`).
    House(house::HouseTap),
}

/// The presses on the panel since they were last acted on ([`act`]), each
/// with where on the screen it landed; and that the speech bubble was
/// pressed.
#[derive(Resource, Default)]
struct Pressed {
    taps: Vec<(Tap, Vec2)>,
    open: bool,
    /// How far the press now down has been dragged, so that a drag to
    /// scroll a list is not also a tap on what it began on.
    dragged: f32,
    /// The press now down, or last down, put the panel away as it landed
    /// outside it ([`press_outside`]): let go on the speech bubble, it does
    /// not open the panel again.
    shut_it: bool,
    /// When the press now down, or last down, went down, by the game's
    /// time: one press is heard of once for everything under it.
    began: f64,
}

impl Pressed {
    /// A press has gone down at `now`: the first word of it starts it
    /// afresh, with nothing dragged and nothing shut.
    fn begin(&mut self, now: f64) {
        if self.began != now {
            self.began = now;
            self.dragged = 0.0;
            self.shut_it = false;
        }
    }
}

/// The line along the panel's bottom that says what came of something, and
/// how long it has been up.
#[derive(Resource, Default)]
struct Notice(Option<(String, f32)>);

/// How far each list was scrolled, to draw it there again.
#[derive(Resource, Default)]
struct Scrolled {
    friends: f32,
    mail: f32,
    found: f32,
    house: f32,
    board: f32,
}

/// The lists that scroll.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
enum List {
    Friends,
    Mail,
    Found,
    /// A house's ratings, and the board (`house`).
    House,
    Board,
}

/// The root of the panel, over the whole screen.
#[derive(Component)]
struct Root;

/// The line that says what came of something.
#[derive(Component)]
struct NoticeLine;

/// A line across the screen, and how long it has been up.
#[derive(Component)]
struct Toast(f32);

/// What stands in Add Friend's search bar until something is typed
/// ("Friend's Username").
#[derive(Component)]
struct Hint;

/// The count on the speech bubble's corner, and the number in it.
#[derive(Component)]
struct HudBadge;
#[derive(Component)]
struct BadgeCount;

pub(crate) fn plugin(app: &mut App) {
    house::plugin(app);
    app.init_resource::<Friends>()
        .init_resource::<Panel>()
        .init_resource::<Pressed>()
        .init_resource::<Notice>()
        .init_resource::<Scrolled>()
        .add_observer(press)
        .add_observer(start_press)
        .add_systems(
            Update,
            (hear, forget_offline, show_tag, act, redraw, show_hint, show_notice, remember_scroll, hang_badge, count_badge, clear_toasts)
                .chain(),
        )
        // Before the stick and the jump button are read for you, so that
        // the press that puts the panel away walks or jumps you as well.
        .add_systems(Update, shut_under_a_press.before(crate::read_player_input));
}

// ------------------------------------------------------------ what is heard

/// What the server says about your friends, into [`Friends`]; what came of
/// something asked, onto the panel's bottom line; and, taken into a game by
/// your group's leader, the panel put away and the game named across the
/// screen: Bridge Wars or House Builder as the server seats you, and one of
/// the four games' tables as the table begins here (`table::Entered`), once
/// for each table, and not again as the table you are at is begun afresh
/// (your seat at it moved before play, or this device put back in it).
///
/// **Asked into a group, and someone come into yours**, each is said across
/// the screen (since 2026-12-03; Hajun: "when u invite your friend to a
/// group and they joined, it should give text popup notification that they
/// joined your group, and also when u got the invite, it should say that
/// that person invited you to join their group"): "Mochi invited you to
/// join their group." as an invitation comes into your inbox
/// ([`newly_invited`]), and "Mochi joined your group." to everyone already
/// in it as someone comes ([`newly_joined`]; whoever is in it, not its
/// leader alone, mine). By this device alone, from what the server says
/// anyway: not of what stood as it came online ([`Friends::greeted`]).
///
/// One line across the screen at a time ([`toast`]): the newest, whatever
/// was up taken down for it. Two at once were drawn over each other where
/// they stand, unreadable: as at the end of a game at a table, where both of
/// a group press "Play again", the follower is told only its leader starts a
/// game, and a moment later that the group is playing the next (seen
/// 2026-11-18, two copies against a server on this PC; mine).
#[allow(clippy::too_many_arguments)]
fn hear(
    mut tells: MessageReader<Tell>,
    mut tables: MessageReader<table::Entered>,
    mut friends: ResMut<Friends>,
    mut panel: ResMut<Panel>,
    mut notice: ResMut<Notice>,
    mut up: ResMut<DialogUp>,
    mut name_box: ResMut<NameBox>,
    online: Res<Online>,
    toasts: Query<Entity, With<Toast>>,
    mut commands: Commands,
) {
    // The line to put across the screen, the last of this frame's: a table
    // begun last of all, over a refusal it has made stale.
    let mut said = None;
    for tell in tells.read() {
        let ui = ui();
        let words = &ui.words.friends;
        match tell {
            Tell::Social(news) => match news {
                News::Me { tag, level } => friends.me = Some((*tag, *level)),
                News::Friends(cards) => friends.friends.clone_from(cards),
                News::Friend(card) => {
                    if let Some(known) = friends.friends.iter_mut().find(|known| known.id == card.id) {
                        *known = card.clone();
                    }
                }
                News::Inbox(mail) => {
                    if friends.greeted
                        && let Some(from) = newly_invited(&friends.inbox, mail)
                    {
                        said = Some(fill(&words.invited_you, &[("name", &from.name)]));
                    }
                    friends.inbox.clone_from(mail);
                }
                News::Group(group) => {
                    if friends.greeted
                        && let (Some(now), Some(me)) = (group.as_ref(), online.me())
                        && let Some(came) = newly_joined(friends.group.as_ref(), now, me.id)
                    {
                        said = Some(fill(&words.joined, &[("name", &came.name)]));
                    }
                    friends.group.clone_from(group);
                    // The last of what the server says as you come.
                    friends.greeted = true;
                }
                News::Found { sought, people } => friends.found = Some((sought.clone(), people.clone())),
                // Left behind, the panel is as likely shut: said across the
                // screen.
                News::Said(Outcome::LeftBehind) => said = Some(words.said.left_behind.clone()),
                // Moved to the channel your group is in, your land with
                // you (since 2026-11-23): the same.
                News::Said(Outcome::Gathered) => said = Some(words.said.gathered.clone()),
                News::Said(outcome) => notice.0 = Some((said_in_words(*outcome), 0.0)),
            },
            // Seated in a game without having asked: the leader of your
            // group did. Each game by its own name, Bridge Wars and House
            // Builder's here; and since 2026-11-18 whichever of the four sat
            // you at its table, above, as its table begins.
            Tell::Seated { .. } | Tell::Joined { .. } => {
                let follows = online.me().is_some_and(|me| friends.follows(me.id));
                if follows {
                    let game = match tell {
                        Tell::Seated { .. } => crate::games::name_of(Minigame::BridgeWars),
                        _ => crate::games::name_of(Minigame::HouseBuilder),
                    };
                    said = Some(fill(&words.summoned, &[("game", &game)]));
                }
                if panel.open {
                    shut(&mut panel, &mut up, &mut name_box);
                }
            }
            Tell::Refused(Refusal::NotLeader) => said = Some(words.only_leader.clone()),
            _ => {}
        }
    }
    let follows = online.me().is_some_and(|me| friends.follows(me.id));
    for entered in tables.read() {
        if !entered.online || entered.same_table {
            continue;
        }
        if follows {
            let ui = ui();
            said = Some(fill(&ui.words.friends.summoned, &[("game", &crate::games::name_of(entered.game))]));
        }
        if panel.open {
            shut(&mut panel, &mut up, &mut name_box);
        }
    }
    if let Some(said) = said {
        for before in &toasts {
            commands.entity(before).despawn();
        }
        toast(&mut commands, &said);
    }
}

/// Who has asked you into their group, if anyone has since your inbox was
/// `before`: whoever the newest invitation in it `now` is from that was not
/// there. (One that still waits and is asked again is the same one, and is
/// said once: the server sends nothing for it.)
fn newly_invited<'a>(before: &[Mail], now: &'a [Mail]) -> Option<&'a Card> {
    now.iter()
        .rev()
        .find(|mail| mail.what == Post::Invite && before.iter().all(|old| old.id != mail.id))
        .map(|mail| &mail.from)
}

/// Who has come into your group, if anyone has since it was `before`: the
/// last of those in it `now` who were not, you (`me`) apart. Nobody where
/// it is you who have come into theirs: no group before and someone else
/// leading this one, or a group none of whose others is in this one.
fn newly_joined<'a>(before: Option<&Group>, now: &'a Group, me: u64) -> Option<&'a Card> {
    let was_in = |id: u64| before.is_some_and(|before| before.members.iter().any(|old| old.id == id));
    let mine_still = match before {
        None => now.leader == me,
        Some(_) => now.members.iter().any(|member| member.id != me && was_in(member.id)),
    };
    if !mine_still {
        return None;
    }
    now.members.iter().rev().find(|member| member.id != me && !was_in(member.id))
}

/// A line across the lower middle of the screen for a few seconds, over
/// whatever else is up: what is said to you about your group while the
/// panel is as likely shut. Lower than a headline, which a game puts its
/// own name in as you arrive in it, and clear of you in the middle. The
/// only one up ([`hear`] takes down the one before).
fn toast(commands: &mut Commands, text: &str) {
    commands.spawn((
        Toast(0.0),
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            right: Val::ZERO,
            top: Val::Vh(TOAST_DOWN),
            justify_content: JustifyContent::Center,
            ..default()
        },
        GlobalZIndex(DIALOG_LAYER + 6),
        Pickable::IGNORE,
        children![hud::words(text, TOAST_TEXT, ui().colours.text)],
    ));
}

/// Takes each line across the screen away once it has been up its while.
fn clear_toasts(time: Res<Time>, mut toasts: Query<(Entity, &mut Toast)>, mut commands: Commands) {
    for (entity, mut toast) in &mut toasts {
        toast.0 += time.delta_secs();
        if toast.0 > TOAST_SECS {
            commands.entity(entity).despawn();
        }
    }
}

/// What the server made of something asked, in the file's words.
fn said_in_words(said: Outcome) -> String {
    let ui = ui();
    let words = &ui.words.friends.said;
    match said {
        Outcome::Asked => &words.asked,
        Outcome::Befriended => &words.befriended,
        Outcome::Unfriended => &words.unfriended,
        Outcome::Already => &words.already,
        Outcome::Full => &words.full,
        Outcome::TheirsFull => &words.theirs_full,
        Outcome::NoSuch => &words.no_such,
        Outcome::NotFriend => &words.not_friend,
        Outcome::Offline => &words.offline,
        Outcome::Invited => &words.invited,
        Outcome::NotLeader => &words.not_leader,
        Outcome::GroupFull => &words.group_full,
        Outcome::Stale => &words.stale,
        Outcome::Sent => &words.sent,
        Outcome::InboxFull => &words.inbox_full,
        Outcome::NotAMessage => &words.not_a_message,
        Outcome::LeftBehind => &words.left_behind,
        Outcome::Gathered => &words.gathered,
    }
    .clone()
}

/// Offline, there are no friends: whatever the server last said is
/// forgotten, until it says it again.
fn forget_offline(online: Res<Online>, mut friends: ResMut<Friends>) {
    if !online.is() && *friends != Friends::default() {
        *friends = Friends::default();
    }
}

// ------------------------------------------------------------ what is pressed

/// A new press: nothing dragged yet.
fn start_press(_press: On<Pointer<Press>>, time: Res<Time>, mut pressed: ResMut<Pressed>) {
    pressed.begin(time.elapsed_secs_f64());
}

/// A press outside the panel puts the panel away as it goes down, and is
/// not the panel's: whatever it landed on has it as well, the stick, the
/// jump button, a button, the town (Hajun, 2026-11-13: "it should close
/// just from the DOWN. and also when i for example touch the joystick as
/// the way of closing it or jump button, it should register the joystick
/// tap/drag or the jump button rather than needing to press twice"; until
/// then a tap, down and up, on the dark round the panel shut it, and that
/// tap was the panel's alone). The panel's root is over the whole screen,
/// takes no press for itself and lets what is under it be pressed
/// ([`draw`]); this hears the ones that land on it and on nothing of the
/// panel's. Put away here, before anything reads the press for the world
/// (picking's presses come before `Update`), the panel is no dialog by
/// the time the stick and the jump button are read.
fn press_outside(
    press: On<Pointer<Press>>,
    time: Res<Time>,
    mut pressed: ResMut<Pressed>,
    mut panel: ResMut<Panel>,
    mut up: ResMut<DialogUp>,
    mut name_box: ResMut<NameBox>,
) {
    if press.button != PointerButton::Primary || press.original_event_target() != press.entity {
        return;
    }
    pressed.begin(time.elapsed_secs_f64());
    if panel.open {
        shut(&mut panel, &mut up, &mut name_box);
        pressed.shut_it = true;
    }
}

/// Whatever of the panel's was tapped or clicked, or the speech bubble, to
/// be acted on ([`act`]). Only what the press landed on, not what the
/// click passed up through on its way out, so that a tap on a row is not
/// also a tap outside the panel; and not a press dragged to scroll a list.
fn press(
    click: On<Pointer<Click>>,
    taps: Query<&Tap>,
    bubbles: Query<(), With<FriendsButton>>,
    mut pressed: ResMut<Pressed>,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    // The speech bubble opens the panel; not with the press that has just
    // put it away, which shuts it and no more.
    if bubbles.contains(click.entity) && !pressed.shut_it {
        pressed.open = true;
    }
    if let Ok(&tap) = taps.get(click.entity)
        && pressed.dragged <= TAP_SLOP
    {
        let at = click.pointer_location.position;
        pressed.taps.push((tap, at));
    }
}

/// Scrolls a list with a finger, or a mouse held down, dragged over it.
fn drag_list(drag: On<Pointer<Drag>>, mut lists: Query<(&ComputedNode, &mut ScrollPosition), With<List>>, mut pressed: ResMut<Pressed>) {
    pressed.dragged = pressed.dragged.max(drag.distance.length());
    let Ok((node, mut scroll)) = lists.get_mut(drag.entity) else {
        return;
    };
    let shown = node.size().y * node.inverse_scale_factor();
    let whole = node.content_size().y * node.inverse_scale_factor();
    let most = (whole - shown).max(0.0);
    let to = (scroll.y - drag.delta.y).clamp(0.0, most);
    if scroll.y != to {
        scroll.y = to;
    }
}

/// A press that lands on nothing that takes one, with the panel up, puts
/// the panel away in the frame it lands, before you are moved by it: a
/// finger put on the stick or on the jump button, or on the town. Picking
/// tells of the same press ([`press_outside`]), and of one on a button
/// under the panel, which this leaves to it; but the stick and the jump
/// button do not go by picking, and a jump is read only in the frame its
/// press lands (`read_player_input`, which stands you still under a
/// dialog), so the panel has to be no dialog by then whatever picking's
/// own time is.
fn shut_under_a_press(
    touches: Res<Touches>,
    mouse: Res<ButtonInput<MouseButton>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    presses: hud::Presses,
    mut panel: ResMut<Panel>,
    mut up: ResMut<DialogUp>,
    mut name_box: ResMut<NameBox>,
) {
    if !panel.open {
        return;
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let fingers = touches.iter_just_pressed().map(|touch| touch.position());
    let cursor = if mouse.just_pressed(MouseButton::Left) { window.cursor_position() } else { None };
    if fingers.chain(cursor).any(|at| !presses.claimed(window, at)) {
        shut(&mut panel, &mut up, &mut name_box);
    }
}

/// Puts the panel away.
fn shut(panel: &mut Panel, up: &mut DialogUp, name_box: &mut NameBox) {
    if matches!(panel.over, Some(Over::Add | Over::Write { .. })) {
        name_box.close();
    }
    panel.open = false;
    panel.over = None;
    if up.0 {
        up.0 = false;
    }
}

/// Does what was pressed: the speech bubble opens the panel, and the
/// panel's own buttons go on from there, asking the server for whatever is
/// its to do. On desktop `Escape` backs out of what is up over the panel,
/// or shuts it, and `Enter` looks for the name typed, or sends the message.
/// A message sent in reply to one in your inbox sees that one off as well
/// ([`sent`]).
#[allow(clippy::too_many_arguments)]
fn act(
    mut pressed: ResMut<Pressed>,
    mut panel: ResMut<Panel>,
    mut friends: ResMut<Friends>,
    mut name_box: ResMut<NameBox>,
    mut up: ResMut<DialogUp>,
    (online, close_up, keyboard): (Res<Online>, Res<CloseUp>, Res<ButtonInput<KeyCode>>),
    mut clipboard: ResMut<Clipboard>,
    (mut notice, mut house, mut scrolled): (ResMut<Notice>, ResMut<house::HouseView>, ResMut<Scrolled>),
    mut asks: MessageWriter<Ask>,
) {
    if pressed.open {
        pressed.open = false;
        // With nothing else up, and not while the camera is on someone
        // being talked to.
        if !panel.open && !up.0 && !close_up.busy() {
            panel.open = true;
            panel.over = None;
            // Always on Friends, its lists at their tops, and the House
            // tab on what it opens on when it is gone to, the board
            // (Hajun, 2026-11-27: "each time u open the social panel, it
            // should be the friends tab not the last tab u opened, and
            // same for the tab in the house tab should be reset each time
            // u go to the house tab").
            panel.tab = Tab::Friends;
            *scrolled = Scrolled::default();
            house.reset();
            up.0 = true;
        }
    }
    let mut taps: Vec<(Tap, Vec2)> = if pressed.taps.is_empty() { Vec::new() } else { std::mem::take(&mut pressed.taps) };
    if !panel.open {
        return;
    }
    if keyboard.just_pressed(KeyCode::Escape) {
        taps.push((if panel.over.is_some() { Tap::Back } else { Tap::Close }, Vec2::ZERO));
    }
    let typing = matches!(panel.over, Some(Over::Add | Over::Write { .. }));
    if typing && (name_box.entered() || keyboard.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])) {
        let tap = if panel.over == Some(Over::Add) { Tap::Search } else { Tap::Send };
        taps.push((tap, Vec2::ZERO));
    }
    let mut ask = |act: Act| {
        asks.write(Ask::Social(act));
    };
    for (tap, at) in taps {
        // Whatever is typed into goes with the box it was typed in.
        let leaves_typing = !matches!(tap, Tap::Search | Tap::Send | Tap::Befriend(_) | Tap::Copy | Tap::Nothing);
        if leaves_typing && matches!(panel.over, Some(Over::Add | Over::Write { .. })) {
            name_box.close();
        }
        match tap {
            Tap::Nothing => {}
            Tap::Close => shut(&mut panel, &mut up, &mut name_box),
            Tap::Back => panel.over = None,
            Tap::Show(tab) => {
                // The House tab gone to is the board, from its top, looking
                // at nobody's house, every time (Hajun's, as above).
                if tab == Tab::House {
                    house.reset();
                    scrolled.house = 0.0;
                    scrolled.board = 0.0;
                }
                panel.tab = tab;
                panel.over = None;
            }
            Tap::Add => {
                panel.over = Some(Over::Add);
                name_box.open_for("", SOUGHT_LONGEST);
                friends.found = None;
            }
            Tap::Search => {
                // As the server looks for it: cleaned as a name is.
                let sought = roundtown_net::social::sought(&name_box.shown());
                if roundtown_net::text::length(&sought) >= profile::SHORTEST {
                    ask(Act::Find(sought));
                }
            }
            // Asked, and looked for again, so that what stands beside them
            // is what they are to you now.
            Tap::Befriend(id) => {
                ask(Act::Befriend(id));
                if let Some((sought, _)) = &friends.found {
                    ask(Act::Find(sought.clone()));
                }
            }
            Tap::Copy => {
                if let (Some(me), Some((tag, _))) = (online.me(), friends.me)
                    && copy(&handle(&me.name, tag), &mut clipboard)
                {
                    notice.0 = Some((ui().words.friends.copied.clone(), 0.0));
                }
            }
            Tap::AskInvite(id) => panel.over = Some(Over::Invite(id)),
            Tap::Invite(id) => {
                ask(Act::Invite(id));
                panel.over = None;
            }
            Tap::Menu(id) => panel.over = Some(Over::Menu(id, at)),
            Tap::Write { to, answers } => {
                panel.over = Some(Over::Write { to, answers });
                name_box.open_for("", MESSAGE_LONGEST);
            }
            // With something typed that is a message, it is sent; and a
            // reply sees off the message it answers ([`sent`]), if that
            // still waits in your inbox: one gone from it while the reply
            // was typed has nothing left to see off, and asking would only
            // be told it is stale.
            Tap::Send => {
                if let (Some(Over::Write { to, answers }), Some(text)) = (panel.over, message(&name_box.shown())) {
                    let waits = |mail: &u64| friends.inbox.iter().any(|waiting| waiting.id == *mail);
                    for asked in sent(to, text, answers.filter(waits)) {
                        ask(asked);
                    }
                    name_box.close();
                    panel.over = None;
                }
            }
            Tap::AskRemove(id) => panel.over = Some(Over::Remove(id)),
            Tap::Remove(id) => {
                ask(Act::Unfriend(id));
                panel.over = None;
            }
            Tap::Answer(mail, yes) => ask(Act::Answer { mail, yes }),
            Tap::Leave => ask(Act::LeaveGroup),
            Tap::Kick(id) => ask(Act::Kick(id)),
            Tap::House(tap) => house.tap(tap),
        }
    }
}

/// What sending `text` to the friend `to` asks of the server, in order: the
/// message; and, written in reply to one that waits in your inbox, numbered
/// `answers`, that one seen off right after it, as its OK sees it off
/// (Hajun, 2026-11-23: "replying to message should automatically count as
/// pressing "Ok" so the 1 notification disappears"). It is out of your
/// inbox then, and off the count on the envelope and on the two people's
/// button. Only a reply that is sent does it: Reply pressed and the box
/// then put away sends nothing, and a message begun from a friend's gear
/// answers none.
fn sent(to: u64, text: String, answers: Option<u64>) -> impl Iterator<Item = Act> {
    let seen = answers.map(|mail| Act::Answer { mail, yes: true });
    [Some(Act::Write { to, text }), seen].into_iter().flatten()
}

/// What is to be copied to an Android phone's clipboard, until its
/// activity has taken it. Bevy's own clipboard reaches the system's on
/// desktop and nowhere on a phone, so `MainActivity` looks here a few times
/// a second (`clipLength`, `clipByte`, `clipTaken`), by numbers alone:
/// nothing of Java's is touched from this side, as the keyboard's height is
/// handed over (`signup::IME_INSET`).
#[cfg(target_os = "android")]
static TO_COPY: std::sync::Mutex<Vec<u8>> = std::sync::Mutex::new(Vec::new());

/// `MainActivity.clipLength()`: how many bytes wait to be copied, or none.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_town_donggeurami_MainActivity_clipLength(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
) -> i32 {
    TO_COPY.lock().map_or(0, |text| text.len() as i32)
}

/// `MainActivity.clipByte(int)`: the byte at `index` of what waits, or -1.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_town_donggeurami_MainActivity_clipByte(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    index: i32,
) -> i32 {
    let Ok(text) = TO_COPY.lock() else {
        return -1;
    };
    usize::try_from(index)
        .ok()
        .and_then(|index| text.get(index))
        .map_or(-1, |&byte| i32::from(byte))
}

/// `MainActivity.clipTaken()`: what waited has been copied.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_town_donggeurami_MainActivity_clipTaken(_env: *mut std::ffi::c_void, _class: *mut std::ffi::c_void) {
    if let Ok(mut text) = TO_COPY.lock() {
        text.clear();
    }
}

/// Copies `text` to the clipboard: the system's on desktop, and on Android
/// by way of its activity. Whether it could be.
fn copy(text: &str, clipboard: &mut Clipboard) -> bool {
    #[cfg(target_os = "android")]
    if let Ok(mut waiting) = TO_COPY.lock() {
        *waiting = text.as_bytes().to_vec();
    }
    clipboard.set_text(text.to_string()).is_ok()
}

// --------------------------------------------------------------- the panel

/// Everything [`draw`] draws the panel from.
struct View<'a> {
    panel: &'a Panel,
    friends: &'a Friends,
    /// Your account and the name you go by, online.
    me: Option<(u64, &'a str)>,
    /// The town's time, in seconds since 1970, for how long someone has
    /// been gone.
    now: f64,
    /// What is typed so far, if anything is being.
    typed: &'a str,
    scrolled: &'a Scrolled,
    /// The window, in logical pixels.
    window: Vec2,
    /// What the server said of houses, for the House tab, and the star
    /// its ratings are drawn with.
    house: &'a house::HouseView,
    star: Option<Handle<Image>>,
}

/// Puts the panel up while it is open, and draws it again whenever what it
/// shows has changed: what the server said, what is up over it, the file's
/// colours and words. Takes it down once it is shut.
#[allow(clippy::too_many_arguments)]
fn redraw(
    panel: Res<Panel>,
    friends: Res<Friends>,
    changed: Res<UiChanged>,
    online: Res<Online>,
    clock: Res<TownClock>,
    name_box: Res<NameBox>,
    scrolled: Res<Scrolled>,
    windows: Query<&Window, With<PrimaryWindow>>,
    roots: Query<Entity, With<Root>>,
    assets: Res<AssetServer>,
    time: Res<Time>,
    (house, star): (Res<house::HouseView>, Option<Res<builder::StarImage>>),
    (mut was_online, mut drawn_for): (Local<bool>, Local<f32>),
    mut commands: Commands,
) {
    if !panel.open {
        for root in &roots {
            commands.entity(root).despawn();
        }
        return;
    }
    let came_or_went = std::mem::replace(&mut *was_online, online.is()) != online.is();
    // How long a friend has been gone is written in whole minutes, and
    // would be left standing with nothing else changing.
    *drawn_for += time.delta_secs();
    let aged = *drawn_for >= AGAIN_EVERY
        && panel.tab == Tab::Friends
        && panel.over.is_none()
        && friends.friends.iter().any(|card| matches!(card.presence, Presence::Offline { since } if since != 0));
    let stale = panel.is_changed()
        || friends.is_changed()
        || (house.is_changed() && panel.tab == Tab::House)
        || (changed.is_changed() && !changed.is_added())
        || came_or_went
        || aged;
    if !stale && !roots.is_empty() {
        return;
    }
    *drawn_for = 0.0;
    for root in &roots {
        commands.entity(root).despawn();
    }
    let Ok(window) = windows.single() else {
        return;
    };
    let view = View {
        panel: &panel,
        friends: &friends,
        me: online.me().map(|me| (me.id, me.name.as_str())),
        now: clock.now(),
        typed: if name_box.up() { name_box.text() } else { "" },
        scrolled: &scrolled,
        window: Vec2::new(window.width(), window.height()),
        house: &house,
        star: star.map(|star| star.0.clone()),
    };
    draw(&mut commands, &assets, &view);
}

/// How many rows tall Add Friend's list of who was found is, `found` being
/// how many a search turned up, if anything has been looked for: none
/// before that, so that the box is no taller than its search bar and your
/// own name under it (Hajun, 2026-11-13: "there should be barely any gap
/// between the search bar and the "My ID" box. that gap only appears after
/// you press enter/click the search icon"); one for "Nobody goes by that
/// name."; and one to each player found, up to [`FOUND_SHOWN`], past which
/// the list scrolls.
fn found_rows(found: Option<usize>) -> usize {
    found.map_or(0, |people| people.clamp(1, FOUND_SHOWN))
}

/// Has your tag written after your name on its plate, top left, for as
/// long as the server has said what it is (`hud::YourTag`): none offline.
fn show_tag(friends: Res<Friends>, mut plate: ResMut<hud::YourTag>) {
    plate.set_if_neq(hud::YourTag(friends.me.map(|(tag, _)| tag)));
}

/// Shows the hint in the search bar while nothing is typed in it, and puts
/// it away at the first letter: what is typed changes without the panel
/// being drawn again.
fn show_hint(name_box: Res<NameBox>, mut hints: Query<&mut Visibility, With<Hint>>) {
    let shown = if name_box.is_empty() { Visibility::Inherited } else { Visibility::Hidden };
    for mut visibility in &mut hints {
        visibility.set_if_neq(shown);
    }
}

// Words, a picture and the disc with someone's picture on it are the
// windows' own (`window::words`, `picture`, `avatar`); so is each of the
// buttons under here, which only says what a press on it does.

/// A round button with `image` on it, `size` across, that does `tap`; or,
/// if it cannot be pressed just now, that does nothing and shows so.
fn round(image: Handle<Image>, size: f32, tap: Tap, able: bool) -> impl Bundle {
    (if able { tap } else { Tap::Nothing }, window::round(image, size, able))
}

/// A button with a picture on it and nothing behind it: the cross, the
/// chevron back, the glass, the two sheets. `lit`, a disc comes up behind
/// it under the pointer or a finger; the cross has none (Hajun, 2026-11-13:
/// "i dont want the circle hover/click background that appears when u press
/// the close button ... it should just close it").
fn bare(image: Handle<Image>, size: f32, tap: Tap, lit: bool) -> impl Bundle {
    (tap, window::bare(image, size, lit))
}

/// A button with words on it, in `look`: green for yes and dark red for
/// no, as sketched, and the dark of the round buttons for one that only
/// puts something away.
fn choice(text: impl Into<String>, tap: Tap, look: Look) -> impl Bundle {
    (tap, window::choice(text, look))
}

/// Words that are pressed, or, when there is nothing to press, that only
/// say: "Add friend", "Requested".
fn link(text: impl Into<String>, tap: Tap, able: bool) -> impl Bundle {
    (if able { tap } else { Tap::Nothing }, window::link(text, able))
}

/// How many wait, in gold, hung off the corner of whatever it is spawned
/// under: the envelope, the speech bubble.
fn badge(count: usize, marker: impl Bundle) -> impl Bundle {
    let colours = ui().colours.window;
    (
        marker,
        Node {
            position_type: PositionType::Absolute,
            right: Val::VMin(-BADGE * 0.4),
            bottom: Val::VMin(-BADGE * 0.3),
            min_width: Val::VMin(BADGE),
            height: Val::VMin(BADGE),
            padding: UiRect::horizontal(Val::VMin(BADGE * 0.22)),
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            border_radius: BorderRadius::all(Val::VMin(BADGE * 0.5)),
            ..default()
        },
        BackgroundColor(colours.badge),
        Pickable::IGNORE,
        children![(BadgeCount, builder::label(counted(count), BADGE * 0.66, colours.badge_text))],
    )
}

/// A count as a badge writes it: past nine, "9+".
fn counted(count: usize) -> String {
    if count > 9 { "9+".into() } else { count.to_string() }
}

/// A line that only says something, in a list with nothing else to show.
fn note(commands: &mut Commands, list: Entity, text: &str) {
    let colours = ui().colours.window;
    commands.spawn((
        ChildOf(list),
        Node {
            padding: UiRect::axes(Val::VMin(0.4), Val::VMin(2.4)),
            ..default()
        },
        Pickable::IGNORE,
        children![words(text, HEADING, colours.status)],
    ));
}

/// Where a friend is, as the line under their name says it, at `now` by
/// the town's clock.
fn whereabouts(presence: &Presence, now: f64) -> String {
    let ui = ui();
    let words = &ui.words.friends;
    // Each game by its own name on the selector's card (`games`).
    let game = |game: &Minigame| crate::games::name_of(*game);
    match presence {
        Presence::Town { channel } => fill(&words.in_town, &[("channel", &(u32::from(*channel) + 1).to_string())]),
        Presence::Home => words.at_home.clone(),
        Presence::Playing { game: which, queued: true } => fill(&words.in_queue, &[("game", &game(which))]),
        Presence::Playing { game: which, queued: false } => fill(&words.in_game, &[("game", &game(which))]),
        Presence::Offline { since: 0 } => words.offline.clone(),
        Presence::Offline { since } => {
            let gone = (now - *since as f64).max(0.0);
            fill(&words.offline_for, &[("time", &how_long(gone))])
        }
    }
}

/// `seconds` as the file's words have it: a moment, so many minutes, hours
/// or days, whole ones, counted down.
fn how_long(seconds: f64) -> String {
    let ui = ui();
    let words = &ui.words.friends;
    let (count, unit) = if seconds < 60.0 {
        return words.moments.clone();
    } else if seconds < 3_600.0 {
        (seconds / 60.0, &words.minutes)
    } else if seconds < 86_400.0 {
        (seconds / 3_600.0, &words.hours)
    } else {
        (seconds / 86_400.0, &words.days)
    };
    let count = count as u64;
    fill(&unit[usize::from(count != 1)], &[("n", &count.to_string())])
}

/// The panel as things stand: its root, over the whole screen, which a
/// press on, as it goes down, shuts it ([`press_outside`]). The root takes
/// no press for itself and lets what is under it be pressed, so that the
/// press that shuts the panel is whatever else it landed on's as well; the
/// panel itself, and whatever comes up over it, takes its own.
fn draw(commands: &mut Commands, assets: &AssetServer, view: &View) -> Entity {
    let colours = ui().colours.window;
    let root = commands
        .spawn((
            Root,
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
            Pickable {
                should_block_lower: false,
                is_hoverable: true,
            },
        ))
        .observe(press_outside)
        .id();
    let panel = commands
        .spawn((
            ChildOf(root),
            window::pane(Node {
                width: Val::VMin(WIDTH),
                height: Val::VMin(HEIGHT),
                // More at the bottom, where the line that says what came of
                // something goes.
                padding: UiRect {
                    bottom: Val::VMin(PAD + NOTICE_TEXT),
                    ..UiRect::all(Val::VMin(PAD))
                },
                ..default()
            }),
        ))
        .id();
    header(commands, assets, panel, view);
    match view.panel.tab {
        Tab::Friends => friends_tab(commands, assets, panel, view),
        Tab::Mail => mail_tab(commands, assets, panel, view),
        Tab::House => house::tab(commands, assets, panel, view),
    }
    match view.panel.over {
        Some(Over::Add) => add_friend(commands, assets, panel, view),
        Some(Over::Invite(id)) => question(commands, panel, view, id, true),
        Some(Over::Remove(id)) => question(commands, panel, view, id, false),
        Some(Over::Write { to, .. }) => writing(commands, panel, view, to),
        Some(Over::Menu(id, at)) => menu(commands, root, view, id, at),
        None => {}
    }
    // What came of something, along the bottom, over whatever else is up.
    commands.spawn((
        ChildOf(panel),
        NoticeLine,
        Visibility::Hidden,
        builder::label("", NOTICE_TEXT, colours.notice),
        Node {
            position_type: PositionType::Absolute,
            left: Val::VMin(PAD),
            right: Val::VMin(PAD),
            bottom: Val::VMin(1.4),
            ..default()
        },
    ));
    root
}

/// The panel's top: its three tabs, and the cross. The third is the
/// houses' board, under the leaderboard's picture (Hajun, 2026-12-04:
/// "make that icon the leaderboard icon instead of house icon"; the house
/// until then, and with `house::INNER_TABS`).
fn header(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    // Clear of the cross on the corner.
    let row = commands.spawn((ChildOf(panel), window::header())).id();
    for (tab, image, waiting) in [
        (Tab::Friends, "friends", 0),
        (Tab::Mail, "mail", view.friends.inbox.len()),
        (Tab::House, if house::INNER_TABS { "home" } else { "leaderboard" }, 0),
    ] {
        let shown = view.panel.tab == tab;
        let button = commands.spawn((ChildOf(row), Tap::Show(tab), window::tab(shown))).id();
        let mark = commands
            .spawn((
                ChildOf(button),
                Node {
                    width: Val::VMin(TAB_ICON),
                    height: Val::VMin(TAB_ICON),
                    ..default()
                },
                Pickable::IGNORE,
                children![picture(
                    assets.load(format!("icons/{image}.png")),
                    Val::Percent(100.0),
                    window::tab_ink(shown),
                )],
            ))
            .id();
        if waiting > 0 {
            commands.spawn((ChildOf(mark), badge(waiting, ())));
        }
    }
    // Nothing of your own beside the cross: your tag is on your profile
    // (`profile`; after your name on its plate top left until 2026-12-04,
    // `hud::YourTag`), and your own level is shown nowhere for now (Hajun,
    // 2026-11-13; both stood here for an evening).
    commands.spawn((ChildOf(panel), window::cross(assets.load("icons/close.png"), Tap::Close)));
}

/// A list that scrolls, filling what is left of whatever it is spawned
/// under, where it was last scrolled to.
fn list(commands: &mut Commands, parent: Entity, which: List, scrolled: f32) -> Entity {
    commands
        .spawn((
            ChildOf(parent),
            which,
            ScrollArea,
            Node {
                flex_grow: 1.0,
                min_height: Val::ZERO,
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                margin: UiRect::top(Val::VMin(1.2)),
                ..default()
            },
            ScrollPosition(Vec2::new(0.0, scrolled)),
        ))
        .observe(drag_list)
        .id()
}

/// A heading in a list, with whatever goes beside it spawned under what
/// this gives back.
fn heading(commands: &mut Commands, list: Entity, text: String) -> Entity {
    let colours = ui().colours.window;
    commands
        .spawn((
            ChildOf(list),
            Node {
                height: Val::VMin(SMALL_BUTTON + 0.8),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.6),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![words(text, HEADING, colours.title)],
        ))
        .id()
}

/// The Friends tab: your group, if you are in one, and your friends.
fn friends_tab(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    let ui = ui();
    let said = &ui.words.friends;
    let list = list(commands, panel, List::Friends, view.scrolled.friends);
    let Some((me, _)) = view.me else {
        note(commands, list, &said.not_online);
        return;
    };
    if let Some(group) = &view.friends.group {
        let count = [("count", group.members.len().to_string()), ("most", GROUP_MOST.to_string())];
        let count: Vec<(&str, &str)> = count.iter().map(|(name, value)| (*name, value.as_str())).collect();
        let head = heading(commands, list, fill(&said.group, &count));
        commands.spawn((ChildOf(head), link(said.leave.clone(), Tap::Leave, true)));
        for member in &group.members {
            let mut name = member.name.clone();
            for (is, word) in [(member.id == group.leader, &said.leader), (member.id == me, &said.you)] {
                if is {
                    name.push_str(&format!("  ({word})"));
                }
            }
            let row = row(commands, assets, list, member, name, view.now);
            // Whoever leads puts the others out.
            if group.leader == me && member.id != me {
                commands.spawn((ChildOf(row), round(assets.load("icons/close.png"), ROW_BUTTON, Tap::Kick(member.id), true)));
            }
        }
    }
    let here = view.friends.friends.iter().filter(|card| card.presence.online()).count();
    let count = [("online", here.to_string()), ("all", view.friends.friends.len().to_string())];
    let count: Vec<(&str, &str)> = count.iter().map(|(name, value)| (*name, value.as_str())).collect();
    let head = heading(commands, list, fill(&said.friends, &count));
    commands.spawn((ChildOf(head), bare(assets.load("icons/add_friend.png"), SMALL_BUTTON, Tap::Add, true)));
    if view.friends.friends.is_empty() {
        note(commands, list, &said.no_friends);
    }
    for card in view.friends.listed() {
        let row = row(commands, assets, list, card, card.name.clone(), view.now);
        let can_invite = view.friends.can_invite(Some(me), card);
        commands.spawn((ChildOf(row), round(assets.load("icons/groups.png"), ROW_BUTTON, Tap::AskInvite(card.id), can_invite)));
        commands.spawn((ChildOf(row), round(assets.load("icons/settings.png"), ROW_BUTTON, Tap::Menu(card.id), true)));
    }
}

/// One of a list's rows: someone's picture, their `name` over where they
/// are, and their level; whatever buttons go at its end are spawned under
/// what this gives back.
fn row(commands: &mut Commands, assets: &AssetServer, list: Entity, card: &Card, name: String, now: f64) -> Entity {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    let here = card.presence.online();
    let ink = if here { colours.name } else { colours.name_off };
    commands
        .spawn((
            ChildOf(list),
            Node {
                height: Val::VMin(ROW),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(2.2),
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
            children![
                avatar(assets.load("icons/person.png"), AVATAR, here),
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
                    children![words(name, NAME, ink), words(whereabouts(&card.presence, now), STATUS, colours.status)],
                ),
                (
                    Node {
                        margin: UiRect::right(Val::VMin(1.0)),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![words(fill(&said.level, &[("level", &card.level.to_string())]), NAME, ink)],
                ),
            ],
        ))
        .id()
}

/// The envelope's tab: who has asked to be your friend, who has asked you
/// into their group, and what your friends have written, the newest first,
/// each with its answer beside it.
fn mail_tab(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    let list = list(commands, panel, List::Mail, view.scrolled.mail);
    if view.me.is_none() {
        note(commands, list, &said.not_online);
        return;
    }
    if view.friends.inbox.is_empty() {
        note(commands, list, &said.no_mail);
    }
    for mail in view.friends.inbox.iter().rev() {
        let line = match &mail.what {
            Post::Request => said.wants_friend.clone(),
            Post::Invite => said.wants_group.clone(),
            Post::Message(text) => text.clone(),
        };
        let row = commands
            .spawn((
                ChildOf(list),
                Node {
                    min_height: Val::VMin(ROW),
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(2.2),
                    padding: UiRect::vertical(Val::VMin(0.8)),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    avatar(assets.load("icons/person.png"), AVATAR, mail.from.presence.online()),
                    (
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_grow: 1.0,
                            flex_basis: Val::ZERO,
                            min_width: Val::ZERO,
                            row_gap: Val::VMin(0.3),
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![
                            words(mail.from.handle(), NAME - 0.2, colours.name),
                            // What a friend wrote may run to a second line.
                            (
                                Text::new(line),
                                crate::font::sized(STATUS + 0.4),
                                TextColor(colours.status),
                                TextLayout::justify(Justify::Left),
                                Pickable::IGNORE,
                            ),
                        ],
                    ),
                ],
            ))
            .id();
        match mail.what {
            Post::Request => {
                commands.spawn((ChildOf(row), choice(said.accept.clone(), Tap::Answer(mail.id, true), Look::Yes)));
                commands.spawn((ChildOf(row), choice(said.reject.clone(), Tap::Answer(mail.id, false), Look::No)));
            }
            Post::Invite => {
                commands.spawn((ChildOf(row), choice(said.join.clone(), Tap::Answer(mail.id, true), Look::Yes)));
                commands.spawn((ChildOf(row), choice(said.reject.clone(), Tap::Answer(mail.id, false), Look::No)));
            }
            Post::Message(_) => {
                commands.spawn((ChildOf(row), choice(said.reply.clone(), reply_to(mail), Look::Yes)));
                commands.spawn((ChildOf(row), choice(said.seen.clone(), Tap::Answer(mail.id, true), Look::Plain)));
            }
        }
    }
}

/// What Reply beside the message `mail` in your inbox does: begins a
/// message back to whoever wrote it, which answers that one, so that the
/// reply sent sees it off ([`sent`]).
fn reply_to(mail: &Mail) -> Tap {
    Tap::Write {
        to: mail.from.id,
        answers: Some(mail.id),
    }
}

/// A box up over the panel, the panel darkened behind it, which a tap on
/// the dark takes away: what goes in it is spawned under what this gives
/// back. One that is typed into slides up out from under a phone's
/// keyboard.
fn popup(commands: &mut Commands, panel: Entity, width: f32, typed_into: bool) -> Entity {
    window::popup(commands, panel, width, typed_into, Tap::Back)
}

/// Add Friend: a name to look for, everyone who goes by it, and your own
/// name and tag to give to someone looking for you.
fn add_friend(commands: &mut Commands, assets: &AssetServer, panel: Entity, view: &View) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    let within = popup(commands, panel, ADD_WIDTH, true);
    commands.spawn((
        ChildOf(within),
        Node {
            align_items: AlignItems::Center,
            column_gap: Val::VMin(1.4),
            ..default()
        },
        Pickable::IGNORE,
        children![
            bare(assets.load("icons/back.png"), SMALL_BUTTON, Tap::Back, true),
            words(said.add_friend.clone(), POPUP_TITLE, colours.title),
        ],
    ));
    // The name typed, in a pill, with the glass at its end; and in it,
    // until something is typed, what goes there ([`show_hint`]).
    commands.spawn((
        ChildOf(within),
        Node {
            height: Val::VMin(FIELD_HEIGHT),
            align_items: AlignItems::Center,
            padding: UiRect::new(Val::VMin(3.2), Val::VMin(0.9), Val::ZERO, Val::ZERO),
            border_radius: BorderRadius::all(Val::VMin(FIELD_HEIGHT * 0.5)),
            ..default()
        },
        BackgroundColor(colours.field),
        Pickable::IGNORE,
        children![
            signup::field(
                view.typed,
                Node {
                    flex_grow: 1.0,
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip_x(),
                    ..default()
                },
                FIELD_TEXT,
                Color::NONE,
                colours.name,
            ),
            bare(assets.load("icons/search.png"), SMALL_BUTTON, Tap::Search, true),
            (
                Hint,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::VMin(HINT_IN),
                    top: Val::ZERO,
                    height: Val::Percent(100.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                if view.typed.is_empty() { Visibility::Inherited } else { Visibility::Hidden },
                Pickable::IGNORE,
                children![words(said.search_hint.clone(), FIELD_TEXT, colours.hint)],
            ),
        ],
    ));
    // Who goes by it: nothing at all until something has been looked for,
    // so that your own name stands right under the search bar, and then as
    // many rows as were found, up to as many as are shown at once.
    let people: &[Found] = view.friends.found.as_ref().map_or(&[], |(_, people)| people);
    let rows = found_rows(view.friends.found.as_ref().map(|(_, people)| people.len()));
    if rows > 0 {
        let found = commands
            .spawn((
                ChildOf(within),
                List::Found,
                ScrollArea,
                Node {
                    height: Val::VMin(FOUND_ROW * rows as f32),
                    flex_direction: FlexDirection::Column,
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                ScrollPosition(Vec2::new(0.0, view.scrolled.found)),
            ))
            .observe(drag_list)
            .id();
        if people.is_empty() {
            // One row, the words level with where a name would be.
            commands.spawn((
                ChildOf(found),
                Node {
                    height: Val::VMin(FOUND_ROW),
                    align_items: AlignItems::Center,
                    padding: UiRect::left(Val::VMin(0.4)),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
                children![words(said.nobody.clone(), HEADING, colours.status)],
            ));
        }
        for person in people {
            let (text, able) = match person.tie {
                Tie::Stranger => (&said.add, true),
                Tie::Asked => (&said.asked, false),
                Tie::Friend => (&said.is_friend, false),
                Tie::AskedYou => (&said.accept, true),
            };
            commands.spawn((
                ChildOf(found),
                Node {
                    height: Val::VMin(FOUND_ROW),
                    align_items: AlignItems::Center,
                    column_gap: Val::VMin(2.0),
                    flex_shrink: 0.0,
                    ..default()
                },
                Pickable::IGNORE,
                children![
                    avatar(assets.load("icons/person.png"), FOUND_AVATAR, person.card.presence.online()),
                    (
                        Node {
                            flex_grow: 1.0,
                            min_width: Val::ZERO,
                            overflow: Overflow::clip_x(),
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![words(person.card.handle(), FIELD_TEXT, colours.name)],
                    ),
                    link(text.clone(), Tap::Befriend(person.card.id), able),
                ],
            ));
        }
    }
    // Your own, to give to someone looking for you, and the two sheets
    // that copy it. An iPhone's clipboard is out of the game's reach: no
    // sheets there.
    // The tag fainter than the name, as sketched.
    let (mine, tag) = match (view.me, view.friends.me) {
        (Some((_, name)), Some((tag, _))) => (name.to_string(), format!("#{tag}")),
        _ => default(),
    };
    let bar = commands
        .spawn((
            ChildOf(within),
            Node {
                height: Val::VMin(FIELD_HEIGHT),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(2.6),
                padding: UiRect::new(Val::VMin(2.4), Val::VMin(0.9), Val::ZERO, Val::ZERO),
                border_radius: BorderRadius::all(Val::VMin(0.8)),
                ..default()
            },
            BackgroundColor(colours.field),
            Pickable::IGNORE,
            children![
                words(said.my_id.clone(), FIELD_TEXT, colours.status),
                (
                    Node {
                        flex_grow: 1.0,
                        min_width: Val::ZERO,
                        overflow: Overflow::clip_x(),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![words(mine, FIELD_TEXT, colours.name), words(tag, FIELD_TEXT, colours.name_off)],
                ),
            ],
        ))
        .id();
    if cfg!(not(target_os = "ios")) {
        commands.spawn((ChildOf(bar), bare(assets.load("icons/copy.png"), SMALL_BUTTON, Tap::Copy, true)));
    }
}

/// What the friend whose account is `id` goes by, as far as is known.
fn name_of(view: &View, id: u64) -> String {
    let known = view.friends.friends.iter().find(|card| card.id == id);
    let written = view.friends.inbox.iter().map(|mail| &mail.from).find(|card| card.id == id);
    known.or(written).map_or_else(String::new, |card| card.name.clone())
}

/// One of the two questions, as sketched: whether to ask this friend into
/// your group, or whether to have them your friend no longer; Cancel, and
/// Yes.
fn question(commands: &mut Commands, panel: Entity, view: &View, id: u64, invite: bool) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    let (asked, yes) = if invite { (&said.invite_ask, Tap::Invite(id)) } else { (&said.remove_ask, Tap::Remove(id)) };
    let within = popup(commands, panel, 48.0, false);
    commands.spawn((
        ChildOf(within),
        builder::label(fill(asked, &[("name", &name_of(view, id))]), POPUP_TEXT, colours.title),
    ));
    commands.spawn((
        ChildOf(within),
        Node {
            justify_content: JustifyContent::Center,
            column_gap: Val::VMin(3.0),
            margin: UiRect::top(Val::VMin(0.6)),
            ..default()
        },
        Pickable::IGNORE,
        children![choice(said.cancel.clone(), Tap::Back, Look::No), choice(said.yes.clone(), yes, Look::Yes)],
    ));
}

/// A message being written to the friend whose account is `id`: what is
/// typed so far, Cancel, and Send.
fn writing(commands: &mut Commands, panel: Entity, view: &View, id: u64) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    let within = popup(commands, panel, 80.0, true);
    commands.spawn((
        ChildOf(within),
        words(fill(&said.message_to, &[("name", &name_of(view, id))]), POPUP_TITLE, colours.title),
    ));
    commands.spawn((
        ChildOf(within),
        signup::field(
            view.typed,
            Node {
                width: Val::Percent(100.0),
                min_height: Val::VMin(FIELD_TEXT * 1.3 * 3.0 + 3.0),
                padding: UiRect::axes(Val::VMin(2.4), Val::VMin(1.5)),
                align_items: AlignItems::FlexStart,
                border_radius: BorderRadius::all(Val::VMin(0.8)),
                ..default()
            },
            FIELD_TEXT,
            colours.field,
            colours.name,
        ),
    ));
    commands.spawn((
        ChildOf(within),
        Node {
            justify_content: JustifyContent::Center,
            column_gap: Val::VMin(3.0),
            ..default()
        },
        Pickable::IGNORE,
        children![choice(said.cancel.clone(), Tap::Back, Look::No), choice(said.send.clone(), Tap::Send, Look::Yes)],
    ));
}

/// The gear's menu beside the friend whose account is `id`, where the gear
/// was pressed at `at`: Message, and Remove Friend. A tap anywhere else
/// takes it away.
fn menu(commands: &mut Commands, root: Entity, view: &View, id: u64, at: Vec2) {
    let ui = ui();
    let (colours, said) = (ui.colours.window, &ui.words.friends);
    commands.spawn((
        ChildOf(root),
        Tap::Back,
        TakesPress,
        Node {
            position_type: PositionType::Absolute,
            left: Val::ZERO,
            top: Val::ZERO,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));
    // Hung from where the gear was pressed, to its left, and kept on the
    // screen.
    let share = view.window.min_element() / 100.0;
    let (wide, tall) = (MENU_WIDTH * share, 2.0 * MENU_ROW * share);
    let left = (at.x - wide + 2.0 * share).clamp(0.0, (view.window.x - wide).max(0.0));
    let top = (at.y + 1.0 * share).clamp(0.0, (view.window.y - tall).max(0.0));
    let entry = |text: &str, tap: Tap| {
        (
            tap,
            TakesPress,
            Button,
            Node {
                height: Val::VMin(MENU_ROW),
                align_items: AlignItems::Center,
                padding: UiRect::horizontal(Val::VMin(2.2)),
                border: UiRect::all(Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(colours.menu),
            BorderColor::all(colours.menu_rim),
            Fill {
                idle: colours.menu,
                lit: colours.menu_lit,
            },
            children![words(text.to_string(), MENU_TEXT, colours.name)],
        )
    };
    commands.spawn((
        ChildOf(root),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(left),
            top: Val::Px(top),
            width: Val::VMin(MENU_WIDTH),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        Pickable::IGNORE,
        children![entry(&said.message, message_to(id)), entry(&said.remove, Tap::AskRemove(id))],
    ));
}

/// What Message under the gear of the friend whose account is `id` does:
/// begins a message to them, which answers nothing in your inbox.
fn message_to(id: u64) -> Tap {
    Tap::Write { to: id, answers: None }
}

// ------------------------------------------------------ what stays in step

/// Keeps the line along the panel's bottom saying what came of something,
/// for a while, and then nothing.
fn show_notice(time: Res<Time>, mut notice: ResMut<Notice>, mut lines: Query<(&mut Text, &mut Visibility), With<NoticeLine>>) {
    if let Some((_, age)) = notice.bypass_change_detection().0.as_mut() {
        *age += time.delta_secs();
        if *age > NOTICE_SECS {
            notice.0 = None;
        }
    }
    let (said, shown) = match &notice.0 {
        Some((said, _)) => (said.as_str(), Visibility::Inherited),
        None => ("", Visibility::Hidden),
    };
    for (mut text, mut visibility) in &mut lines {
        if text.0 != said {
            text.0 = said.to_string();
        }
        visibility.set_if_neq(shown);
    }
}

/// Remembers how far each list is scrolled, for when the panel is drawn
/// again.
fn remember_scroll(lists: Query<(&List, &ScrollPosition), Changed<ScrollPosition>>, mut scrolled: ResMut<Scrolled>) {
    for (list, at) in &lists {
        let kept = match list {
            List::Friends => &mut scrolled.friends,
            List::Mail => &mut scrolled.mail,
            List::Found => &mut scrolled.found,
            List::House => &mut scrolled.house,
            List::Board => &mut scrolled.board,
        };
        *kept = at.y;
    }
}

/// Hangs the count on the speech bubble's corner as the bubble comes up:
/// as the app opens, and whenever the bar is put up afresh.
fn hang_badge(bubbles: Query<Entity, Added<FriendsButton>>, mut commands: Commands) {
    for bubble in &bubbles {
        commands.spawn((ChildOf(bubble), badge(0, (HudBadge, Visibility::Hidden))));
    }
}

/// Keeps the count on the speech bubble's corner what waits in your inbox,
/// and away with nothing waiting.
fn count_badge(
    friends: Res<Friends>,
    hung: Query<(), Added<HudBadge>>,
    mut badges: Query<(&mut Visibility, &Children), With<HudBadge>>,
    mut counts: Query<&mut Text, With<BadgeCount>>,
) {
    if !friends.is_changed() && hung.is_empty() {
        return;
    }
    let waiting = friends.inbox.len();
    for (mut visibility, children) in &mut badges {
        visibility.set_if_neq(if waiting > 0 { Visibility::Inherited } else { Visibility::Hidden });
        let mut numbers = counts.iter_many_mut(children);
        while let Some(mut text) = numbers.fetch_next() {
            let count = counted(waiting);
            if text.0 != count {
                text.0 = count;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(id: u64, name: &str, presence: Presence) -> Card {
        Card {
            id,
            name: name.into(),
            tag: 1000 + id as u16,
            level: 1,
            presence,
        }
    }

    const HERE: Presence = Presence::Town { channel: 0 };
    const GONE: Presence = Presence::Offline { since: 1_000_000 };

    #[test]
    fn friends_are_listed_whoever_is_here_first_and_then_by_name() {
        let friends = Friends {
            friends: vec![card(1, "bobby", GONE), card(2, "Zed", HERE), card(3, "Alba", GONE), card(4, "alex", HERE)],
            ..default()
        };
        let listed: Vec<u64> = friends.listed().iter().map(|card| card.id).collect();
        assert_eq!(listed, vec![4, 2, 3, 1]);
    }

    #[test]
    fn only_someone_here_and_not_in_your_group_can_be_asked_into_it_and_only_by_its_leader() {
        let (here, gone) = (card(2, "Bobby", HERE), card(3, "Dongi", GONE));
        // In no group: anyone who is here.
        let mut friends = Friends::default();
        assert!(friends.can_invite(Some(1), &here));
        assert!(!friends.can_invite(Some(1), &gone));
        assert!(!friends.follows(1));
        // Leading one: whoever is not in it, while it has room.
        friends.group = Some(Group {
            leader: 1,
            members: vec![card(1, "Hajooon", HERE), here.clone()],
        });
        assert!(!friends.can_invite(Some(1), &here), "in it already");
        assert!(friends.can_invite(Some(1), &card(4, "Mochi", HERE)));
        assert!(!friends.follows(1));
        // Following one: nobody, and its games are the leader's to start.
        assert!(!friends.can_invite(Some(2), &card(4, "Mochi", HERE)));
        assert!(friends.follows(2));
        // Full: nobody.
        let full = (1..=GROUP_MOST as u64).map(|id| card(id, "P", HERE)).collect();
        friends.group = Some(Group { leader: 1, members: full });
        assert!(!friends.can_invite(Some(1), &card(9, "Mochi", HERE)));
    }

    #[test]
    fn where_a_friend_is_reads_as_the_sketch_has_it() {
        assert_eq!(whereabouts(&Presence::Town { channel: 0 }, 0.0), "In Main Lobby #1");
        assert_eq!(whereabouts(&Presence::Home, 0.0), "At home");
        let queue = Presence::Playing {
            game: Minigame::BridgeWars,
            queued: true,
        };
        assert_eq!(whereabouts(&queue, 0.0), "Bridge Wars: In Queue");
        let game = Presence::Playing {
            game: Minigame::HouseBuilder,
            queued: false,
        };
        assert_eq!(whereabouts(&game, 0.0), "Home Builder: In Game");
        // Each of the four games of 2026-11-18 by its own name, whatever
        // the file calls it.
        let file = ui();
        let race = Presence::Playing {
            game: Minigame::BridgeRace,
            queued: true,
        };
        let queued = fill(&file.words.friends.in_queue, &[("game", &file.words.games.bridge_race)]);
        assert_eq!(whereabouts(&race, 0.0), queued);
        let stand = Presence::Playing {
            game: Minigame::LastStand,
            queued: false,
        };
        let playing = fill(&file.words.friends.in_game, &[("game", &file.words.games.last_stand)]);
        assert_eq!(whereabouts(&stand, 0.0), playing);
        for game in Minigame::TABLES {
            let presence = Presence::Playing { game, queued: false };
            assert_ne!(whereabouts(&presence, 0.0), whereabouts(&Presence::Playing { game: Minigame::HouseBuilder, queued: false }, 0.0));
        }
        // Gone: for how long, in whole minutes, hours and days, one of
        // each said as one; and with no word of when, only that they are.
        let since = 1_700_000_000u64;
        let at = |after: f64| whereabouts(&Presence::Offline { since }, since as f64 + after);
        assert_eq!(at(5.0), "Offline for a moment");
        assert_eq!(at(60.0), "Offline for 1 minute");
        assert_eq!(at(59.0 * 60.0 + 59.0), "Offline for 59 minutes");
        assert_eq!(at(3_600.0), "Offline for 1 hour");
        assert_eq!(at(15.0 * 3_600.0 + 120.0), "Offline for 15 hours");
        assert_eq!(at(86_400.0), "Offline for 1 day");
        assert_eq!(at(3.0 * 86_400.0), "Offline for 3 days");
        assert_eq!(at(-30.0), "Offline for a moment", "a clock a little behind");
        assert_eq!(whereabouts(&Presence::Offline { since: 0 }, 5.0), "Offline");
    }

    #[test]
    fn a_count_past_nine_is_nine_and_more_and_every_outcome_has_its_words() {
        assert_eq!(counted(1), "1");
        assert_eq!(counted(9), "9");
        assert_eq!(counted(10), "9+");
        for said in [
            Outcome::Asked,
            Outcome::Befriended,
            Outcome::Unfriended,
            Outcome::Already,
            Outcome::Full,
            Outcome::TheirsFull,
            Outcome::NoSuch,
            Outcome::NotFriend,
            Outcome::Offline,
            Outcome::Invited,
            Outcome::NotLeader,
            Outcome::GroupFull,
            Outcome::Stale,
            Outcome::Sent,
            Outcome::InboxFull,
            Outcome::NotAMessage,
            Outcome::LeftBehind,
            Outcome::Gathered,
        ] {
            assert!(!said_in_words(said).is_empty(), "{said:?}");
        }
    }

    #[test]
    fn the_panel_fits_a_phone_lying_on_its_side_and_a_tablet() {
        // The short side is 100 shares: a phone's long side is over 200, a
        // 4:3 tablet's 133. The panel, and the widest box over it, fit
        // both with room round them. (Its rows and its cross are every
        // window's: `window`'s own test.)
        assert!(WIDTH < 133.0 - 2.0 * hud::EDGE);
        assert!(HEIGHT < 100.0 - 2.0 * hud::EDGE);
        assert!(80.0 < WIDTH - 2.0 * PAD, "the box a message is written in");
        assert!(ADD_WIDTH < WIDTH - 2.0 * PAD, "Add Friend's box");
    }

    #[test]
    fn a_press_on_nothing_puts_the_panel_away_in_the_frame_it_lands() {
        use bevy::ecs::system::RunSystemOnce;
        use bevy::input::touch::{TouchInput, TouchPhase, touch_screen_input_system};

        let mut world = World::new();
        let window = world.spawn((Window::default(), PrimaryWindow)).id();
        world.init_resource::<Messages<TouchInput>>();
        world.init_resource::<Touches>();
        world.init_resource::<ButtonInput<MouseButton>>();
        world.init_resource::<NameBox>();
        world.insert_resource(Panel { open: true, ..default() });
        world.insert_resource(DialogUp(true));
        // Nothing pressed: it stays up, a dialog.
        world.run_system_once(shut_under_a_press).expect("looked");
        assert!(world.resource::<Panel>().open && world.resource::<DialogUp>().0);
        // A finger down where nothing takes a press, as on the stick: away
        // at once, and no dialog, before the finger has come up.
        world.resource_mut::<Messages<TouchInput>>().write(TouchInput {
            phase: TouchPhase::Started,
            position: Vec2::new(200.0, 640.0),
            window,
            force: None,
            id: 1,
        });
        world.run_system_once(touch_screen_input_system).expect("the touch is read");
        world.run_system_once(shut_under_a_press).expect("looked");
        assert!(!world.resource::<Panel>().open && !world.resource::<DialogUp>().0);
        // Shut, a press is nothing of its own.
        world.insert_resource(DialogUp(true));
        world.run_system_once(shut_under_a_press).expect("looked");
        assert!(world.resource::<DialogUp>().0, "another dialog is not its to put away");
    }

    #[test]
    fn a_follower_is_told_once_of_a_table_its_leader_sits_it_at_and_not_as_the_table_is_begun_afresh() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Messages<Tell>>();
        world.init_resource::<Messages<table::Entered>>();
        world.init_resource::<Friends>();
        world.init_resource::<Notice>();
        world.init_resource::<NameBox>();
        world.insert_resource(Panel { open: true, ..default() });
        world.insert_resource(DialogUp(true));
        let me = roundtown_net::Member {
            id: 7,
            name: "Dubu".into(),
            look: "boy".into(),
            ai: false,
        };
        world.insert_resource(Online::for_tests(me));
        // In a group someone else leads.
        world.resource_mut::<Friends>().group = Some(Group {
            leader: 9,
            members: Vec::new(),
        });
        let toasts = |world: &mut World| world.query::<&Toast>().iter(world).count();
        let heard = |world: &mut World, online: bool, same_table: bool| {
            world.resource_mut::<Messages<table::Entered>>().write(table::Entered {
                game: Minigame::KnockOff,
                seat: 1,
                online,
                same_table,
            });
            world.run_system_once(hear).expect("heard");
            world.resource_mut::<Messages<table::Entered>>().drain().for_each(drop);
        };
        // Sat at a table by the leader: told so, and the panel put away.
        heard(&mut world, true, false);
        assert_eq!(toasts(&mut world), 1);
        assert!(!world.resource::<Panel>().open && !world.resource::<DialogUp>().0);
        // The same table begun afresh, a seat moved or the device put back
        // in it: nothing more said, and the panel left as it is.
        world.insert_resource(Panel { open: true, ..default() });
        heard(&mut world, true, true);
        assert_eq!(toasts(&mut world), 1);
        assert!(world.resource::<Panel>().open);
        // A table this device hosts, offline: nobody's but yours.
        heard(&mut world, false, false);
        assert_eq!(toasts(&mut world), 1);
        // Told only the leader starts a game (a "Play again" of your own at
        // the results), and a moment later taken on to the next table by
        // the leader: one line across the screen at a time, the newest,
        // never two drawn over each other.
        let said = |world: &mut World| -> Vec<String> {
            let mut toasts = world.query_filtered::<&Children, With<Toast>>();
            let lines: Vec<Entity> = toasts.iter(world).flat_map(|children| children.to_vec()).collect();
            lines.into_iter().filter_map(|line| world.get::<Text>(line).map(|text| text.0.clone())).collect()
        };
        world.resource_mut::<Messages<Tell>>().write(Tell::Refused(Refusal::NotLeader));
        world.run_system_once(hear).expect("heard");
        world.resource_mut::<Messages<Tell>>().drain().for_each(drop);
        assert_eq!(said(&mut world), [ui().words.friends.only_leader.clone()]);
        heard(&mut world, true, false);
        let summoned = fill(&ui().words.friends.summoned, &[("game", &crate::games::name_of(Minigame::KnockOff))]);
        assert_eq!(said(&mut world), [summoned.clone()]);
        // Both in the one frame: the table begun is the newer word.
        world.resource_mut::<Messages<Tell>>().write(Tell::Refused(Refusal::NotLeader));
        heard(&mut world, true, false);
        world.resource_mut::<Messages<Tell>>().drain().for_each(drop);
        assert_eq!(said(&mut world), [summoned]);
    }

    #[test]
    fn being_asked_into_a_group_and_someone_coming_into_yours_are_said_across_the_screen() {
        use bevy::ecs::system::RunSystemOnce;
        // (Hajun, 2026-12-03: "when u invite your friend to a group and
        // they joined, it should give text popup notification that they
        // joined your group, and also when u got the invite, it should say
        // that that person invited you to join their group".)
        let mut world = World::new();
        world.init_resource::<Messages<Tell>>();
        world.init_resource::<Messages<table::Entered>>();
        world.init_resource::<Friends>();
        world.init_resource::<Notice>();
        world.init_resource::<NameBox>();
        world.init_resource::<Panel>();
        world.insert_resource(DialogUp(false));
        let me = roundtown_net::Member {
            id: 1,
            name: "Hajooon".into(),
            look: "boy".into(),
            ai: false,
        };
        world.insert_resource(Online::for_tests(me));
        let (hajooon, mochi, dubu) = (card(1, "Hajooon", HERE), card(4, "Mochi", HERE), card(5, "Dubu", HERE));
        let mail = |id: u64, from: &Card, what: Post| Mail {
            id,
            from: from.clone(),
            what,
        };
        // What is across the screen after the server has said `news`.
        let said = |world: &mut World, news: Vec<News>| -> Vec<String> {
            for line in world.query_filtered::<Entity, With<Toast>>().iter(world).collect::<Vec<_>>() {
                world.despawn(line);
            }
            for news in news {
                world.resource_mut::<Messages<Tell>>().write(Tell::Social(news));
            }
            world.run_system_once(hear).expect("heard");
            world.resource_mut::<Messages<Tell>>().drain().for_each(drop);
            let mut toasts = world.query_filtered::<&Children, With<Toast>>();
            let lines: Vec<Entity> = toasts.iter(world).flat_map(|children| children.to_vec()).collect();
            lines.into_iter().filter_map(|line| world.get::<Text>(line).map(|text| text.0.clone())).collect()
        };
        let words = &ui().words.friends;
        let invited = |name: &str| fill(&words.invited_you, &[("name", name)]);
        let joined = |name: &str| fill(&words.joined, &[("name", name)]);
        assert!(invited("Mochi").contains("Mochi") && joined("Mochi").contains("Mochi"));
        // As the device comes online: an invitation that waited, and the
        // group you are in. What stood is not news.
        let waiting = vec![mail(7, &mochi, Post::Invite)];
        let greeting = vec![
            News::Me { tag: 1001, level: 1 },
            News::Friends(vec![mochi.clone(), dubu.clone()]),
            News::Inbox(waiting.clone()),
            News::Group(None),
        ];
        assert!(said(&mut world, greeting).is_empty());
        assert!(world.resource::<Friends>().greeted);
        // A friend asks you into their group: said, once. A request to be
        // friends and a message are the inbox's count's to say.
        let mut inbox = waiting.clone();
        inbox.push(mail(8, &dubu, Post::Request));
        assert!(said(&mut world, vec![News::Inbox(inbox.clone())]).is_empty());
        inbox.push(mail(9, &dubu, Post::Invite));
        assert_eq!(said(&mut world, vec![News::Inbox(inbox.clone())]), [invited("Dubu")]);
        inbox.push(mail(10, &mochi, Post::Message("hi".into())));
        assert!(said(&mut world, vec![News::Inbox(inbox.clone())]).is_empty());
        // One answered, the rest still waiting: nothing new.
        inbox.remove(0);
        assert!(said(&mut world, vec![News::Inbox(inbox)]).is_empty());
        // Whoever you asked says yes: a group of the two of you, yours to
        // lead, and they have come into it.
        let two = Group {
            leader: 1,
            members: vec![hajooon.clone(), mochi.clone()],
        };
        assert_eq!(said(&mut world, vec![News::Group(Some(two.clone()))]), [joined("Mochi")]);
        // The same group said again, someone in it somewhere else: nothing.
        assert!(said(&mut world, vec![News::Group(Some(two.clone()))]).is_empty());
        // Another comes: said of them alone.
        let three = Group {
            leader: 1,
            members: vec![hajooon.clone(), mochi.clone(), dubu.clone()],
        };
        assert_eq!(said(&mut world, vec![News::Group(Some(three.clone()))]), [joined("Dubu")]);
        // One leaves: nothing. The group gone: nothing.
        assert!(said(&mut world, vec![News::Group(Some(two))]).is_empty());
        assert!(said(&mut world, vec![News::Group(None)]).is_empty());
        // You come into someone else's: it is you who joined, and nobody
        // is said to have joined yours; whoever comes after you is.
        let theirs = Group {
            leader: 4,
            members: vec![mochi.clone(), hajooon.clone()],
        };
        assert!(said(&mut world, vec![News::Group(Some(theirs))]).is_empty());
        let theirs = Group {
            leader: 4,
            members: vec![mochi.clone(), hajooon.clone(), dubu.clone()],
        };
        assert_eq!(said(&mut world, vec![News::Group(Some(theirs))]), [joined("Dubu")]);
        // Offline and back: everything is said afresh as it stands, and
        // none of it across the screen.
        world.insert_resource(Friends::default());
        assert!(said(&mut world, vec![News::Inbox(vec![mail(11, &dubu, Post::Invite)]), News::Group(Some(three))]).is_empty());
        // The pieces by themselves.
        assert_eq!(newly_invited(&[], &[mail(1, &mochi, Post::Invite), mail(2, &dubu, Post::Invite)]).map(|card| card.id), Some(5));
        let other = Group {
            leader: 9,
            members: vec![card(9, "Bori", HERE), hajooon.clone()],
        };
        let was = Group {
            leader: 1,
            members: vec![hajooon.clone(), mochi.clone()],
        };
        assert_eq!(newly_joined(Some(&was), &other, 1), None, "another group altogether");
    }

    #[test]
    fn add_friend_is_no_taller_than_what_it_has_to_show() {
        // Nothing looked for yet: no room kept for anyone, and your own
        // name stands right under the search bar.
        assert_eq!(found_rows(None), 0);
        // Looked for, and nobody found: a row to say so.
        assert_eq!(found_rows(Some(0)), 1);
        // A row to each player found, up to as many as are shown at once;
        // past that the list scrolls.
        assert_eq!(found_rows(Some(1)), 1);
        assert_eq!(found_rows(Some(2)), 2);
        assert_eq!(found_rows(Some(FOUND_SHOWN)), FOUND_SHOWN);
        assert_eq!(found_rows(Some(20)), FOUND_SHOWN);
    }

    /// A message from the friend whose account is 2, numbered 31 in your
    /// inbox.
    fn letter() -> Mail {
        Mail {
            id: 31,
            from: card(2, "Bobby", HERE),
            what: Post::Message("play at 9?".into()),
        }
    }

    #[test]
    fn a_reply_asks_for_the_message_and_then_for_the_one_it_answers_to_be_seen_off() {
        // A reply: the message, and right after it the one it answers seen
        // off, as its OK sees it off (Hajun: "replying to message should
        // automatically count as pressing "Ok"").
        let reply: Vec<Act> = sent(2, "On my way".into(), Some(31)).collect();
        assert_eq!(reply, [Act::Write { to: 2, text: "On my way".into() }, Act::Answer { mail: 31, yes: true }]);
        // One that answers nothing: the message alone.
        let plain: Vec<Act> = sent(2, "Hello".into(), None).collect();
        assert_eq!(plain, [Act::Write { to: 2, text: "Hello".into() }]);
        // Reply beside a message answers that message, to whoever wrote
        // it; Message under a friend's gear answers none.
        assert_eq!(reply_to(&letter()), Tap::Write { to: 2, answers: Some(31) });
        assert_eq!(message_to(2), Tap::Write { to: 2, answers: None });
    }

    #[test]
    fn the_panel_opens_on_friends_and_the_house_tab_on_the_board() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Pressed>();
        world.init_resource::<Friends>();
        world.init_resource::<NameBox>();
        world.init_resource::<Notice>();
        world.init_resource::<house::HouseView>();
        world.init_resource::<CloseUp>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<Clipboard>();
        world.init_resource::<Messages<Ask>>();
        world.insert_resource(Online::default());
        world.insert_resource(DialogUp(false));
        // Left on the house, on the board, looking at someone's, scrolled.
        world.insert_resource(Panel {
            open: false,
            tab: Tab::House,
            over: None,
        });
        world.insert_resource(Scrolled {
            friends: 30.0,
            board: 50.0,
            ..default()
        });
        world.resource_mut::<house::HouseView>().tap(house::HouseTap::Look(7));
        // Opened again: on Friends, at the top, the house tab on what it
        // opens on, the board (Hajun, 2026-12-04: "put the leaderboard
        // directly with no separate 2 innertab"), looking at nobody's.
        world.resource_mut::<Pressed>().open = true;
        world.run_system_once(act).expect("acted");
        assert!(world.resource::<Panel>().open);
        assert_eq!(world.resource::<Panel>().tab, Tab::Friends);
        assert_eq!((world.resource::<Scrolled>().friends, world.resource::<Scrolled>().board), (0.0, 0.0));
        let view = world.resource::<house::HouseView>();
        assert_eq!((view.sub, view.looking), (house::Sub::Board, None));
        assert!(!house::INNER_TABS);
        // To the board, someone's house on it; to the envelope and back to
        // the board: looking at nobody's again, from the top.
        for tap in [Tap::Show(Tab::House), Tap::House(house::HouseTap::Look(9))] {
            world.resource_mut::<Pressed>().taps.push((tap, Vec2::ZERO));
        }
        world.run_system_once(act).expect("acted");
        let view = world.resource::<house::HouseView>();
        assert_eq!((view.sub, view.looking), (house::Sub::Board, Some(9)));
        world.resource_mut::<Scrolled>().board = 40.0;
        for tap in [Tap::Show(Tab::Mail), Tap::Show(Tab::House)] {
            world.resource_mut::<Pressed>().taps.push((tap, Vec2::ZERO));
        }
        world.run_system_once(act).expect("acted");
        assert_eq!(world.resource::<Panel>().tab, Tab::House);
        let view = world.resource::<house::HouseView>();
        assert_eq!((view.sub, view.looking), (house::Sub::Board, None));
        assert_eq!(world.resource::<Scrolled>().board, 0.0);
    }

    #[test]
    fn only_a_reply_that_is_sent_sees_its_message_off() {
        use bevy::ecs::system::RunSystemOnce;
        let mut world = World::new();
        world.init_resource::<Pressed>();
        world.init_resource::<Friends>();
        world.init_resource::<NameBox>();
        world.init_resource::<Notice>();
        world.init_resource::<house::HouseView>();
        world.init_resource::<Scrolled>();
        world.init_resource::<CloseUp>();
        world.init_resource::<ButtonInput<KeyCode>>();
        world.init_resource::<Clipboard>();
        world.init_resource::<Messages<Ask>>();
        world.insert_resource(Online::default());
        world.insert_resource(Panel {
            open: true,
            tab: Tab::Mail,
            over: None,
        });
        world.insert_resource(DialogUp(true));
        world.resource_mut::<Friends>().inbox = vec![letter()];
        // What the panel asks of the server, acting on what was pressed.
        let asked = |world: &mut World| -> Vec<Act> {
            world.run_system_once(act).expect("acted");
            let asks: Vec<Ask> = world.resource_mut::<Messages<Ask>>().drain().collect();
            asks.into_iter()
                .filter_map(|ask| match ask {
                    Ask::Social(what) => Some(what),
                    _ => None,
                })
                .collect()
        };
        let press = |world: &mut World, tap: Tap| -> Vec<Act> {
            world.resource_mut::<Pressed>().taps.push((tap, Vec2::ZERO));
            asked(world)
        };
        let typed = |world: &mut World, text: &str| world.resource_mut::<NameBox>().open_for(text, MESSAGE_LONGEST);
        let reply = Some(Over::Write { to: 2, answers: Some(31) });
        let both = [Act::Write { to: 2, text: "On my way".into() }, Act::Answer { mail: 31, yes: true }];
        // Reply pressed: its box is up, and nothing is asked.
        assert!(press(&mut world, reply_to(&letter())).is_empty());
        assert_eq!(world.resource::<Panel>().over, reply);
        // Send with nothing typed: nothing, and the box stays.
        assert!(press(&mut world, Tap::Send).is_empty());
        assert_eq!(world.resource::<Panel>().over, reply);
        // Something typed and the box cancelled: nothing, and it has gone.
        typed(&mut world, "On my way");
        assert!(press(&mut world, Tap::Back).is_empty());
        assert_eq!(world.resource::<Panel>().over, None);
        assert!(!world.resource::<NameBox>().up());
        // Reply, something typed, and the panel shut by its cross: nothing.
        press(&mut world, reply_to(&letter()));
        typed(&mut world, "On my way");
        assert!(press(&mut world, Tap::Close).is_empty());
        assert!(!world.resource::<Panel>().open);
        world.resource_mut::<Panel>().open = true;
        // Reply, something typed, and Send: the message, and then the one
        // it answers seen off; the box away.
        press(&mut world, reply_to(&letter()));
        typed(&mut world, "On my way");
        assert_eq!(press(&mut world, Tap::Send), both);
        assert_eq!(world.resource::<Panel>().over, None);
        assert!(!world.resource::<NameBox>().up());
        // Enter in the box does as Send does.
        press(&mut world, reply_to(&letter()));
        typed(&mut world, "On my way");
        world.resource_mut::<ButtonInput<KeyCode>>().press(KeyCode::Enter);
        assert_eq!(asked(&mut world), both);
        world.resource_mut::<ButtonInput<KeyCode>>().reset_all();
        // A message begun from the friend's gear answers nothing: the
        // message alone, with theirs still waiting.
        press(&mut world, message_to(2));
        assert_eq!(world.resource::<Panel>().over, Some(Over::Write { to: 2, answers: None }));
        typed(&mut world, "Hello");
        assert_eq!(press(&mut world, Tap::Send), [Act::Write { to: 2, text: "Hello".into() }]);
        // A reply to one that has gone from your inbox while it was typed:
        // the message alone, there being nothing left to see off.
        press(&mut world, reply_to(&letter()));
        typed(&mut world, "On my way");
        world.resource_mut::<Friends>().inbox.clear();
        assert_eq!(press(&mut world, Tap::Send), both[..1]);
    }
}
