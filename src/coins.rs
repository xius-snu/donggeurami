//! Coins flown into your balance (since 2026-11-30; Hajun: "i want to add a
//! visual effect for after minigame finish, u getting coin. so after match
//! finish and ur back in the lobby, it should popup bunch of small coinicon
//! and then they all go toward your coin icon in left corner and ur coin
//! number increase and also there is small "+400" white text that shows how
//! much coin is being added with black stroke that pops up and floats up
//! fade in the middle of where the coin icon poped up. u can do sth similar
//! to brawlstar's animation of trophies being added after match ends").
//!
//! **What a game pays you is held back** ([`Held`]): your balance rising
//! while a game you are in is over, its results up (Bridge Wars', a
//! table's, House Builder's: [`Over`]), or in the town a moment after you
//! come back from one ([`GRACE`]), is its prize, and the number top left
//! (`hud::count_balance`) is your balance less what is held. **Back in the
//! town**, a moment after you arrive ([`ARRIVE_WAIT`]), it bursts out of
//! the middle of the screen as so many coins ([`burst`]), its "+400" over
//! them, white in a black stroke, rising as it fades ([`Plus`]); the coins
//! hang a moment and fly one after another, the nearest first, into the
//! coin top left ([`Flying`]), which swells as each lands ([`Swell`]), and
//! the number counts up by each one's share. Games played one after another
//! without the town between come to the town as one sum.
//!
//! **Coins from something on the screen** ([`Coins::expect`]): whatever
//! knows coins may be coming for it, and from where, says so, and the next
//! rise of that much, in the town and within [`EXPECT_SECS`], bursts out of
//! there at once. The rating's Submit (`rating`): the first rating of
//! someone's house in a season pays `house::RATE_REWARD` (Hajun, the same
//! evening: "the center should be towards the submit button when u press
//! submit").
//!
//! Each coin is moved by its `UiTransform` alone, which lays nothing out
//! again; its `Node` is written once, as it is put up.

use std::f32::consts::TAU;

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use crate::Player;
use crate::arena::Fighting;
use crate::builder::DIALOG_LAYER;
use crate::hud::{self, BalanceCoin, BalanceText};
use crate::island::Venue;
use crate::lobby::Balance;
use crate::rank::Ranked;
use crate::table::TableView;
use crate::ui::{fill, ui};

/// How big each coin that flies is, as a share of the short side of the
/// screen: a little under the coin top left (`hud`'s 5), "small coin
/// icons".
const COIN: f32 = 4.4;
/// How far out of where they burst the coins come, at the most, as a share
/// of the short side: out of the middle of the screen, and out of a button.
const SPREAD: f32 = 16.0;
const SPREAD_BUTTON: f32 = 10.0;
/// How many coins fly for so many: more for more, from [`FEWEST`] to
/// [`MOST`] (sixteen for 400, six for 50).
const FEWEST: u32 = 5;
const MOST: u32 = 16;
/// In seconds: how long a coin takes to come out, and how far apart they
/// come out; how long after the burst the first sets off for your balance,
/// how far apart the rest follow it, and about how long each takes to get
/// there (a tenth more or less).
const POP: f32 = 0.34;
const POP_EACH: f32 = 0.018;
const HANG: f32 = 0.65;
const STREAM: f32 = 0.055;
const FLIGHT: f32 = 0.46;
/// How far a coin hanging drifts on outward, as a share of the short side.
const DRIFT: f32 = 1.2;
/// How far a coin's way bends to one side, as a share of how far it goes:
/// from the least, by up to so much more.
const BEND: f32 = 0.16;
const BEND_MORE: f32 = 0.2;
/// How big a coin is as it lands, as a share of the coin top left.
const LANDS: f32 = 0.85;
/// The words over the burst ("+400"): how big, as a share of the short
/// side; how thick the black stroke round them is, as a share of their
/// size; how far they rise, as a share of the short side; and in seconds,
/// when they come up, how long they take to, when they begin to fade, and
/// when they are gone.
const PLUS_TEXT: f32 = 5.0;
const PLUS_STROKE: f32 = 0.08;
const PLUS_RISE: f32 = 7.0;
const PLUS_IN: f32 = 0.05;
const PLUS_POP: f32 = 0.3;
const PLUS_FADE: f32 = 1.0;
const PLUS_GONE: f32 = 1.6;
/// The coin top left as each lands: how much bigger it swells, and the
/// number beside it, and how quickly that goes, in seconds.
const SWELL_COIN: f32 = 0.3;
const SWELL_NUMBER: f32 = 0.12;
const SWELL_SECS: f32 = 0.16;
/// In seconds: how long after you are back in the town a game's coins burst
/// out; how long a rise of your balance in the town after a game that was
/// over is still that game's (a prize the database answers late); how long
/// a rise away from the town waits to be known as a game's prize (the
/// game's own word that it is over can come a frame after it); how long a
/// rise is waited for from something on the screen; and how long a game's
/// coins wait in the town for the coin top left to be there before they are
/// let go of unflown (it always is).
const ARRIVE_WAIT: f32 = 0.6;
const GRACE: f32 = 4.0;
const UNSURE: f32 = 1.0;
/// How long after you come back to the town from a game that was not over
/// (Leave pressed, out of it) its end may still pay you, in seconds: a game
/// of Bridge Wars is twenty minutes, and its results some more.
const LEFT_MOST: f32 = 25.0 * 60.0;
pub(crate) const EXPECT_SECS: f32 = 8.0;
const WAIT_MOST: f32 = 5.0;
/// Over everything on the screen but the opening's cover: the coins, and
/// the words over them a layer higher.
const LAYER: i32 = DIALOG_LAYER + 7;
/// Where a game's coins burst out of: the middle of the screen, as shares
/// of its width and height.
const MIDDLE: Vec2 = Vec2::new(0.5, 0.5);
/// How small something not yet come out is drawn, rather than nothing: a
/// transform of no size at all has no inverse.
const SMALLEST: f32 = 1e-4;

/// Coins in your balance that have not landed in it yet: the number top
/// left is your balance less these (`hud::count_balance`).
#[derive(Resource, Default, PartialEq, Debug)]
pub(crate) struct Held(pub(crate) u32);

/// The coin top left swelling as coins land in it, from 1 just as one has
/// to none.
#[derive(Resource, Default)]
struct Swell(f32);

/// What is waiting to be flown in, and what is being waited for.
#[derive(Resource, Default, Debug)]
pub(crate) struct Coins {
    /// What games have paid you since you were last in the town, to burst
    /// out as you come back.
    won: u32,
    /// Rises of your balance away from the town not yet known to be a
    /// game's, each how much and how much longer it may be ([`UNSURE`]).
    unsure: Vec<(u32, f32)>,
    /// Rises waited for from something on the screen ([`Coins::expect`]).
    expected: Vec<Expected>,
    /// Whether you were in the town, and, away from it, whether a game was
    /// over, as last looked.
    in_town: bool,
    was_over: bool,
    /// How long you have been in the town since you came back, and how much
    /// longer a rise there is the game's you came back from.
    back: f32,
    grace: f32,
    /// Back in the town from a game that was not over, how much longer its
    /// end may pay you ([`LEFT_MOST`]); and the rises there meanwhile, each
    /// how much and how much longer it may be its prize ([`UNSURE`]).
    left: f32,
    recent: Vec<(u32, f32)>,
    /// How many games of yours the server had said it rated (`rank`), as
    /// last looked; and whether it has looked at all (the town as the app
    /// opens is come back to from no game).
    rated: u32,
    looked: bool,
    /// Your balance as last seen.
    seen: Option<u32>,
}

/// A rise waited for: how much, from where on the screen (shares of its
/// width and height from its top left), and for how much longer.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Expected {
    coins: u32,
    from: Vec2,
    left: f32,
}

/// What a rise of your balance is.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Came {
    /// Nothing to fly: the number shows it at once.
    Nothing,
    /// A game's prize, held for the town.
    Won(u32),
    /// Waited for from `from`: to burst out of there now.
    Burst(u32, Vec2),
}

impl Coins {
    /// `coins` may be coming for something at `from` on the screen, as
    /// shares of its width and height from its top left: the next rise of
    /// that much in the town, within [`EXPECT_SECS`], bursts out of there.
    pub(crate) fn expect(&mut self, coins: u32, from: Vec2) {
        self.expected.push(Expected {
            coins,
            from,
            left: EXPECT_SECS,
        });
    }

    /// Where you are now, in the `town` or not, and whether a game you are
    /// in is `over`: what comes to be held of a game's prize by it, coming
    /// back to the town from a game that was over, or seeing that it is.
    fn moved(&mut self, town: bool, over: bool) -> u32 {
        let mut held = 0;
        let first = !std::mem::replace(&mut self.looked, true);
        if town && !self.in_town {
            self.back = 0.0;
            if self.was_over {
                self.grace = GRACE;
                held += self.settle();
            } else if !first {
                // Out of a game before its end: it may pay you yet.
                self.left = LEFT_MOST;
            }
        }
        if !town && over {
            held += self.settle();
        }
        if !town {
            self.left = 0.0;
            self.recent.clear();
        }
        self.in_town = town;
        if !town {
            self.was_over = over;
        }
        held
    }

    /// The server has said it rated a game of yours (`rank`): in the town,
    /// out of a game before its end, that game is over now, and what it
    /// pays you is its prize, held for the burst ([`GRACE`]), the rise just
    /// before this word too (since later on 2026-11-30, Hajun: "coin
    /// animation need to show even when u press "leave" after u lost if u
    /// got some coin"; it was not flown in until then). What comes to be
    /// held by it.
    fn game_rated(&mut self, town: bool) -> u32 {
        if !town || self.left <= 0.0 {
            return 0;
        }
        self.grace = GRACE;
        let sum: u32 = self.recent.drain(..).map(|(coins, _)| coins).sum();
        self.won += sum;
        sum
    }

    /// Every rise not yet known to be a game's is: held for the town.
    fn settle(&mut self) -> u32 {
        let sum: u32 = self.unsure.drain(..).map(|(coins, _)| coins).sum();
        self.won += sum;
        sum
    }

    /// Your balance has risen by `rise`, you being in the `town` or not and
    /// a game you are in `over` or not.
    fn rose(&mut self, rise: u32, town: bool, over: bool) -> Came {
        if !town {
            if over {
                self.won += rise;
                return Came::Won(rise);
            }
            self.unsure.push((rise, UNSURE));
            return Came::Nothing;
        }
        if self.grace > 0.0 {
            self.won += rise;
            return Came::Won(rise);
        }
        match self.expected.iter().position(|expected| expected.coins == rise) {
            Some(at) => Came::Burst(rise, self.expected.remove(at).from),
            None => {
                // Out of a game before its end, a rise may be its prize,
                // the word that it is over coming a moment after ([`Coins::game_rated`]).
                if self.left > 0.0 {
                    self.recent.push((rise, UNSURE));
                }
                Came::Nothing
            }
        }
    }

    /// `dt` seconds on.
    fn tick(&mut self, dt: f32) {
        self.grace = (self.grace - dt).max(0.0);
        self.left = (self.left - dt).max(0.0);
        for (_, left) in self.unsure.iter_mut().chain(&mut self.recent) {
            *left -= dt;
        }
        self.unsure.retain(|&(_, left)| left > 0.0);
        self.recent.retain(|&(_, left)| left > 0.0);
        for expected in &mut self.expected {
            expected.left -= dt;
        }
        self.expected.retain(|expected| expected.left > 0.0);
        if self.in_town {
            self.back += dt;
        }
    }

    /// A game's coins, if they are due to burst out: in the town a moment.
    fn due(&mut self) -> Option<u32> {
        (self.in_town && self.won > 0 && self.back >= ARRIVE_WAIT).then(|| std::mem::take(&mut self.won))
    }
}

/// Whether a game you are in is over, its results up: what is paid you
/// then is its prize. Bridge Wars from the moment it is won or drawn (its
/// teams are out and it is not being fought: `Fighting`, which only its
/// game writes of its venue), a game at a table, House Builder.
#[derive(SystemParam)]
struct Over<'w> {
    fighting: Res<'w, Fighting>,
    table: Res<'w, TableView>,
    builder: Option<Res<'w, crate::builder::Game>>,
}

impl Over<'_> {
    fn now(&self) -> bool {
        let fighting = &*self.fighting;
        let arena = fighting.venue.is_some_and(|venue| venue.is_arena()) && fighting.teams_out && !fighting.playing && !fighting.watched;
        arena || self.table.over() || self.builder.as_deref().is_some_and(crate::builder::Game::over)
    }
}

/// The coin top left, where it is on the screen, in pixels: its middle,
/// how wide its picture is, and the screen's size and how many pixels a
/// logical one is.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Screen {
    to: Vec2,
    wide: f32,
    size: Vec2,
    scale: f32,
}

impl Screen {
    /// A hundredth of the short side, in pixels.
    fn vmin(&self) -> f32 {
        self.size.min_element() / 100.0
    }
}

/// The coin top left, if it is laid out and showing.
fn screen(
    targets: &Query<(&UiGlobalTransform, &ComputedNode, &ComputedUiRenderTargetInfo, &InheritedVisibility), With<BalanceCoin>>,
) -> Option<Screen> {
    targets.iter().find_map(|(place, node, target, shown)| {
        let size = target.physical_size().as_vec2();
        (shown.get() && node.size().x > 0.0 && size.min_element() > 0.0).then(|| Screen {
            to: place.translation,
            wide: node.size().x,
            size,
            scale: target.scale_factor(),
        })
    })
}

/// The systems of coins flying in: after whatever pays (online, `net`'s
/// word in `PreUpdate`; offline, House Builder's own), and before the
/// number top left is written (`hud::count_balance`).
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct CoinSystems;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Held>()
        .init_resource::<Coins>()
        .init_resource::<Swell>()
        .add_systems(
            Update,
            (watch, fly, rise, swell)
                .chain()
                .in_set(CoinSystems)
                .after(crate::builder::GameSystems),
        );
}

/// Watches your balance: what a game pays you held for the town and burst
/// out there, and what something on the screen waited for burst out of
/// it as it comes.
#[allow(clippy::too_many_arguments)]
fn watch(
    time: Res<Time>,
    me: Query<(&Balance, &Venue), With<Player>>,
    over: Over,
    ranked: Res<Ranked>,
    targets: Query<(&UiGlobalTransform, &ComputedNode, &ComputedUiRenderTargetInfo, &InheritedVisibility), With<BalanceCoin>>,
    assets: Res<AssetServer>,
    mut coins: ResMut<Coins>,
    mut held: ResMut<Held>,
    mut commands: Commands,
) {
    let Ok((balance, &here)) = me.single() else {
        return;
    };
    let (town, over) = (here == Venue::Town, over.now());
    let mut holding = held.0 + coins.moved(town, over);
    // A game of yours rated: one you left before its end may pay you now.
    if coins.rated != ranked.rated {
        coins.rated = ranked.rated;
        holding += coins.game_rated(town);
    }
    let mut now = None;
    if let Some(seen) = coins.seen
        && balance.0 > seen
    {
        match coins.rose(balance.0 - seen, town, over) {
            Came::Won(won) => holding += won,
            Came::Burst(sum, from) => now = Some((sum, from)),
            Came::Nothing => {}
        }
    }
    coins.seen = Some(balance.0);
    coins.tick(time.delta_secs());
    match screen(&targets) {
        Some(screen) => {
            if let Some(won) = coins.due() {
                burst(&mut commands, &assets, won, MIDDLE, SPREAD, &screen);
            }
            if let Some((sum, from)) = now {
                holding += sum;
                burst(&mut commands, &assets, sum, from, SPREAD_BUTTON, &screen);
            }
        }
        // Nowhere to fly to, which never lasts: what is waited for is shown
        // at once, and a game's coins at the most a while on.
        None => {
            if coins.in_town && coins.won > 0 && coins.back > WAIT_MOST {
                holding = holding.saturating_sub(std::mem::take(&mut coins.won));
            }
        }
    }
    held.set_if_neq(Held(holding.min(balance.0)));
}

/// So many coins fly for `sum`: more for more, never more than there are.
fn count(sum: u32) -> u32 {
    let many = ((sum as f32).sqrt() * 0.8).round() as u32;
    many.clamp(FEWEST, MOST).min(sum).max(1)
}

/// `sum` shared between `count` coins, as evenly as it goes: the first ones
/// a coin more.
fn shares(sum: u32, count: u32) -> Vec<u32> {
    let count = count.max(1);
    (0..count).map(|coin| sum / count + u32::from(coin < sum % count)).collect()
}

/// A coin on its way into your balance.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
struct Flying {
    /// Seconds since its burst.
    age: f32,
    /// Where its burst was, as shares of the screen's width and height
    /// from its top left.
    from: Vec2,
    /// Where it comes out to from there, as shares of the short side, x to
    /// the right and y down.
    out: Vec2,
    /// When it comes out and when it sets off, in seconds after its burst,
    /// and how long it takes to get there.
    delay: f32,
    leave: f32,
    flight: f32,
    /// How far its way bends to the side, as a share of how far it goes,
    /// and which way: toward the side it came out on.
    bend: f32,
    /// How many coins of the sum it is.
    share: u32,
}

impl Flying {
    /// Where it hangs `age` seconds after its burst on a screen `screen`:
    /// its middle, in pixels, and how big it is drawn.
    fn hanging(&self, age: f32, screen: &Screen) -> (Vec2, f32) {
        let vmin = screen.vmin();
        let from = self.from * screen.size;
        let t = age - self.delay;
        if t <= 0.0 {
            return (from, 0.0);
        }
        let came = (t / POP).min(1.0);
        let drift = if t > POP {
            self.out.normalize_or_zero() * DRIFT * vmin * (1.0 - (-(t - POP) * 2.5).exp())
        } else {
            Vec2::ZERO
        };
        (from + self.out * vmin * out_cubic(came) + drift, out_back(came).max(0.0))
    }

    /// Where it is `age` seconds after its burst, and how big; none once it
    /// has landed in the coin top left.
    fn at(&self, age: f32, screen: &Screen) -> Option<(Vec2, f32)> {
        if age < self.leave {
            return Some(self.hanging(age, screen));
        }
        let gone = (age - self.leave) / self.flight;
        if gone >= 1.0 {
            return None;
        }
        let (start, _) = self.hanging(self.leave, screen);
        let way = screen.to - start;
        let bend = start + way * 0.35 + Vec2::new(-way.y, way.x) * self.bend;
        let lands = screen.wide * LANDS / (COIN * screen.vmin());
        Some((bezier(start, bend, screen.to, in_back(gone)), 1.0 + (lands - 1.0) * gone * gone))
    }
}

/// Bursts `sum` out of `from` (shares of the screen from its top left):
/// so many coins out every way round, up to `spread` (shares of the short
/// side), each a share of it, and its "+400" over them.
fn burst(commands: &mut Commands, assets: &AssetServer, sum: u32, from: Vec2, spread: f32, screen: &Screen) {
    let coins = count(sum);
    let turn = fastrand::f32() * TAU;
    let start = from * screen.size;
    let towards = (screen.to - start).normalize_or_zero();
    let outs: Vec<Vec2> = (0..coins)
        .map(|coin| {
            let angle = turn + TAU * (coin as f32 + fastrand::f32() * 0.6) / coins as f32;
            Vec2::from_angle(angle) * spread * (0.45 + 0.55 * fastrand::f32().sqrt())
        })
        .collect();
    // The nearest the coin top left set off first.
    let mut order: Vec<usize> = (0..outs.len()).collect();
    order.sort_by(|&a, &b| outs[b].normalize_or_zero().dot(towards).total_cmp(&outs[a].normalize_or_zero().dot(towards)));
    for ((rank, &coin), share) in order.iter().enumerate().zip(shares(sum, coins)) {
        let out = outs[coin];
        let delay = coin as f32 * POP_EACH;
        // Its way bends toward the side it came out on.
        let way = screen.to - (start + out * screen.vmin());
        let side = Vec2::new(-way.y, way.x).dot(out).signum();
        commands.spawn((
            Flying {
                age: 0.0,
                from,
                out,
                delay,
                leave: (HANG + rank as f32 * STREAM).max(delay + POP),
                flight: FLIGHT * (0.9 + 0.2 * fastrand::f32()),
                bend: side * (BEND + BEND_MORE * fastrand::f32()),
                share,
            },
            ImageNode::new(assets.load(hud::COIN_ICON)),
            // Its middle at the screen's corner, for its `UiTransform` to
            // move it from there.
            Node {
                position_type: PositionType::Absolute,
                left: Val::VMin(-COIN * 0.5),
                top: Val::VMin(-COIN * 0.5),
                width: Val::VMin(COIN),
                height: Val::VMin(COIN),
                ..default()
            },
            UiTransform::from_scale(Vec2::splat(SMALLEST)),
            GlobalZIndex(LAYER),
            Pickable::IGNORE,
        ));
    }
    plus(commands, sum, from);
}

/// Moves every coin on its way, and lands it: its share on the number top
/// left, and the coin there swells.
#[allow(clippy::too_many_arguments)]
fn fly(
    time: Res<Time>,
    targets: Query<(&UiGlobalTransform, &ComputedNode, &ComputedUiRenderTargetInfo, &InheritedVisibility), With<BalanceCoin>>,
    mut flying: Query<(Entity, &mut Flying, &mut UiTransform)>,
    mut last: Local<Option<Screen>>,
    coins: Res<Coins>,
    mut held: ResMut<Held>,
    mut swell: ResMut<Swell>,
    mut commands: Commands,
) {
    if flying.is_empty() {
        // Nothing in the air and nothing to come: nothing is held. (What
        // is held otherwise lands with its coins.)
        if coins.won == 0 && held.0 > 0 {
            held.0 = 0;
        }
        return;
    }
    // Where the coin top left is, or was last (taken down and put up again
    // as `ui.ron` changes on desktop).
    if let Some(now) = screen(&targets) {
        *last = Some(now);
    }
    let Some(screen) = *last else {
        return;
    };
    let dt = time.delta_secs();
    for (coin, mut flight, mut transform) in &mut flying {
        flight.age += dt;
        match flight.at(flight.age, &screen) {
            Some((at, size)) => {
                let wanted = UiTransform {
                    translation: Val2::px(at.x / screen.scale, at.y / screen.scale),
                    scale: Vec2::splat(size.max(SMALLEST)),
                    rotation: Rot2::IDENTITY,
                };
                if *transform != wanted {
                    *transform = wanted;
                }
            }
            None => {
                commands.entity(coin).despawn();
                held.0 = held.0.saturating_sub(flight.share);
                swell.0 = 1.0;
            }
        }
    }
}

/// The words over a burst, "+400", as they come up, rise and fade, and how
/// long they have been up.
#[derive(Component)]
struct Plus {
    age: f32,
    /// Where the burst was, as shares of the screen from its top left.
    from: Vec2,
}

/// One of the words of a [`Plus`] (the white, or one of the black copies
/// round them that are their stroke): whose, and its colour at its
/// strongest.
#[derive(Component)]
struct PlusPart {
    plus: Entity,
    colour: Color,
}

/// Puts "+400" up where a burst of `sum` is, white in a black stroke (eight
/// black copies round the white, as the headlines' and the chat's strokes
/// are made, thicker), over the whole screen and moved to where the burst
/// is, to come up from nothing there.
fn plus(commands: &mut Commands, sum: u32, from: Vec2) {
    let ui = ui();
    let colours = ui.colours.coins;
    let said = fill(&ui.words.coins.won, &[("coins", &hud::money(sum))]);
    let root = commands
        .spawn((
            Plus { age: 0.0, from },
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            UiTransform::from_scale(Vec2::splat(SMALLEST)),
            GlobalZIndex(LAYER + 1),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands.spawn((ChildOf(root), Node::default(), Pickable::IGNORE)).id();
    let off = PLUS_TEXT * PLUS_STROKE;
    for step in 0..8 {
        let way = Vec2::from_angle(step as f32 * TAU / 8.0) * off;
        commands.spawn((
            ChildOf(words),
            PlusPart {
                plus: root,
                colour: colours.stroke,
            },
            Text::new(said.clone()),
            crate::font::sized(PLUS_TEXT),
            TextColor(colours.stroke),
            TextLayout::no_wrap(),
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                ..default()
            },
            UiTransform::from_translation(Val2::new(Val::VMin(way.x), Val::VMin(way.y))),
            Pickable::IGNORE,
        ));
    }
    commands.spawn((
        ChildOf(words),
        PlusPart {
            plus: root,
            colour: colours.words,
        },
        Text::new(said),
        crate::font::sized(PLUS_TEXT),
        TextColor(colours.words),
        TextLayout::no_wrap(),
        Pickable::IGNORE,
    ));
}

/// Brings each "+400" up where its burst is, rises it and fades it, and
/// takes it away.
fn rise(
    time: Res<Time>,
    mut pluses: Query<(Entity, &mut Plus, &mut UiTransform, &ComputedUiRenderTargetInfo)>,
    mut parts: Query<(&PlusPart, &mut TextColor)>,
    mut commands: Commands,
) {
    if pluses.is_empty() {
        return;
    }
    let dt = time.delta_secs();
    let mut fades = Vec::new();
    for (entity, mut plus, mut transform, target) in &mut pluses {
        plus.age += dt;
        let age = plus.age;
        if age >= PLUS_GONE {
            commands.entity(entity).despawn();
            continue;
        }
        let size = target.physical_size().as_vec2();
        if size.min_element() <= 0.0 {
            continue;
        }
        let vmin = size.min_element() / 100.0;
        let up = PLUS_RISE * vmin * out_quad(age / PLUS_GONE);
        // From the middle of the screen, where it is laid out, to the burst.
        let at = plus.from * size - size * 0.5 - Vec2::new(0.0, up);
        let scale = target.scale_factor();
        let wanted = UiTransform {
            translation: Val2::px(at.x / scale, at.y / scale),
            scale: Vec2::splat(out_back(((age - PLUS_IN) / PLUS_POP).clamp(0.0, 1.0)).max(SMALLEST)),
            rotation: Rot2::IDENTITY,
        };
        if *transform != wanted {
            *transform = wanted;
        }
        fades.push((entity, 1.0 - ((age - PLUS_FADE) / (PLUS_GONE - PLUS_FADE)).clamp(0.0, 1.0)));
    }
    for (part, mut colour) in &mut parts {
        let Some(&(_, fade)) = fades.iter().find(|(plus, _)| *plus == part.plus) else {
            continue;
        };
        let wanted = part.colour.with_alpha(part.colour.alpha() * fade);
        if colour.0 != wanted {
            colour.0 = wanted;
        }
    }
}

/// Swells the coin top left as coins land in it, and its number a little,
/// back to its size as quickly as [`SWELL_SECS`]. Written only as it
/// changes.
fn swell(
    time: Res<Time>,
    mut swell: ResMut<Swell>,
    mut coin: Query<&mut UiTransform, (With<BalanceCoin>, Without<BalanceText>)>,
    mut number: Query<&mut UiTransform, (With<BalanceText>, Without<BalanceCoin>)>,
) {
    if swell.0 > 0.0 {
        swell.0 = (swell.0 - time.delta_secs() / SWELL_SECS).max(0.0);
    }
    let now = swell.0 * swell.0;
    let scale = Vec2::splat(1.0 + SWELL_COIN * now);
    for mut transform in &mut coin {
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
    let scale = Vec2::splat(1.0 + SWELL_NUMBER * now);
    for mut transform in &mut number {
        if transform.scale != scale {
            transform.scale = scale;
        }
    }
}

/// From 0 to 1, slowing to a stop.
fn out_cubic(x: f32) -> f32 {
    1.0 - (1.0 - x).powi(3)
}

fn out_quad(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    1.0 - (1.0 - x) * (1.0 - x)
}

/// From 0 to 1, a little past it and back: a pop.
fn out_back(x: f32) -> f32 {
    let (c1, c3) = (1.701_58, 2.701_58);
    1.0 + c3 * (x - 1.0).powi(3) + c1 * (x - 1.0).powi(2)
}

/// From 0 to 1, drawn back a little first and then quicker and quicker: a
/// coin setting off.
fn in_back(x: f32) -> f32 {
    let (c1, c3) = (1.2, 2.2);
    c3 * x.powi(3) - c1 * x.powi(2)
}

/// The point `t` of the way along the curve from `a` to `b` drawn toward
/// `bend`.
fn bezier(a: Vec2, bend: Vec2, b: Vec2, t: f32) -> Vec2 {
    let s = 1.0 - t;
    a * s * s + bend * 2.0 * s * t + b * t * t
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn more_coins_fly_for_more_and_their_shares_are_the_sum() {
        assert_eq!(count(400), MOST);
        assert_eq!(count(50), 6);
        assert_eq!(count(150), 10);
        assert_eq!(count(10_000), MOST);
        assert_eq!(count(3), 3, "never more coins than there are");
        for sum in [1, 3, 25, 50, 150, 200, 400, 1_234] {
            let shared = shares(sum, count(sum));
            assert_eq!(shared.iter().sum::<u32>(), sum, "{sum}");
            assert!(shared.iter().all(|&share| share > 0), "{sum}: {shared:?}");
            assert!(shared.iter().max().unwrap() - shared.iter().min().unwrap() <= 1, "{sum}: {shared:?}");
        }
    }

    #[test]
    fn the_curves_begin_and_end_where_they_should() {
        for curve in [out_cubic, out_quad, out_back, in_back] {
            assert!(curve(0.0).abs() < 1e-5 && (curve(1.0) - 1.0).abs() < 1e-5);
        }
        // A pop goes past and back; a coin setting off draws back a little.
        assert!((0..100).map(|n| out_back(n as f32 / 100.0)).fold(0.0, f32::max) > 1.05);
        assert!((0..100).map(|n| in_back(n as f32 / 100.0)).fold(1.0, f32::min) < -0.03);
        let (a, bend, b) = (Vec2::ZERO, Vec2::new(5.0, 9.0), Vec2::new(10.0, 0.0));
        assert_eq!(bezier(a, bend, b, 0.0), a);
        assert_eq!(bezier(a, bend, b, 1.0), b);
    }

    #[test]
    fn a_coin_comes_out_hangs_and_lands_in_the_coin_top_left() {
        let screen = Screen {
            to: Vec2::new(80.0, 70.0),
            wide: 54.0,
            size: Vec2::new(2400.0, 1080.0),
            scale: 2.5,
        };
        let coin = Flying {
            age: 0.0,
            from: MIDDLE,
            out: Vec2::new(10.0, 0.0),
            delay: 0.1,
            leave: 0.8,
            flight: 0.5,
            bend: 0.2,
            share: 25,
        };
        let middle = Vec2::new(1200.0, 540.0);
        // Not out yet: at the middle, not drawn.
        assert_eq!(coin.at(0.05, &screen), Some((middle, 0.0)));
        // Out, ten hundredths of the short side to the right, whole.
        let (out, size) = coin.at(0.1 + POP, &screen).unwrap();
        assert!((out - (middle + Vec2::new(108.0, 0.0))).length() < 0.5, "{out}");
        assert!((size - 1.0).abs() < 1e-3);
        // On its way, and in: drawn as big as the coin there, a little less.
        let (near, size) = coin.at(0.8 + 0.4999, &screen).unwrap();
        assert!((near - screen.to).length() < 6.0, "{near}");
        assert!((size - 54.0 * LANDS / (COIN * 10.8)).abs() < 0.01, "{size}");
        assert_eq!(coin.at(1.31, &screen), None, "landed");
    }

    #[test]
    fn a_game_s_prize_is_held_for_the_town_and_bursts_out_a_moment_after_you_come_back() {
        let mut coins = Coins::default();
        // In the town, then in a game: the fee comes off, nothing flies.
        assert_eq!(coins.moved(true, false), 0);
        assert_eq!(coins.moved(false, false), 0);
        // The game over, its prize: held.
        assert_eq!(coins.moved(false, true), 0);
        assert_eq!(coins.rose(400, false, true), Came::Won(400));
        coins.tick(0.5);
        assert_eq!(coins.due(), None, "not in the town");
        // Back in the town: a moment, and then it bursts out, once.
        assert_eq!(coins.moved(true, false), 0);
        coins.tick(ARRIVE_WAIT * 0.5);
        assert_eq!(coins.due(), None, "a moment first");
        coins.tick(ARRIVE_WAIT);
        assert_eq!(coins.due(), Some(400));
        assert_eq!(coins.due(), None);
    }

    #[test]
    fn a_fee_given_back_is_no_prize_and_a_prize_said_late_is_still_one() {
        let mut coins = Coins::default();
        coins.moved(true, false);
        // Left before the game began: the fee back, away from the town but
        // nothing over, is not held, and is forgotten.
        coins.moved(false, false);
        assert_eq!(coins.rose(100, false, false), Came::Nothing);
        coins.tick(UNSURE + 0.1);
        assert_eq!(coins.moved(false, true), 0, "a game over later is not its");
        coins.moved(true, false);
        coins.tick(1.0);
        assert_eq!(coins.due(), None);
        // A prize paid the frame before the game says it is over: held as it
        // does.
        coins.moved(false, false);
        assert_eq!(coins.rose(200, false, false), Came::Nothing);
        assert_eq!(coins.moved(false, true), 200);
        // A prize the database answers once you are back: still the game's,
        // for a while.
        assert_eq!(coins.moved(true, false), 0);
        assert_eq!(coins.rose(150, true, false), Came::Won(150));
        coins.tick(GRACE);
        assert_eq!(coins.rose(50, true, false), Came::Nothing, "the grace is over");
        assert_eq!(coins.due(), Some(350));
    }

    #[test]
    fn a_game_left_before_its_end_still_flies_its_prize_in_when_it_ends() {
        // Hajun: "coin animation need to show even when u press "leave"
        // after u lost if u got some coin".
        let mut coins = Coins::default();
        coins.moved(true, false);
        coins.moved(false, false);
        // Out of it and Leave pressed: back in the town, the game going on.
        assert_eq!(coins.moved(true, false), 0);
        coins.tick(60.0);
        // Something sold meanwhile: no prize, and nothing comes of it.
        assert_eq!(coins.rose(30, true, false), Came::Nothing);
        coins.tick(UNSURE + 0.1);
        // Minutes on, the game ends: the server says it rated it, and its
        // prize comes a moment after: held, and out at once.
        coins.tick(300.0);
        assert_eq!(coins.game_rated(true), 0);
        assert_eq!(coins.rose(150, true, false), Came::Won(150));
        assert_eq!(coins.due(), Some(150));
        // Or the prize a moment before the word: held as the word comes.
        coins.tick(GRACE);
        assert_eq!(coins.rose(200, true, false), Came::Nothing);
        coins.tick(UNSURE * 0.5);
        assert_eq!(coins.game_rated(true), 200);
        assert_eq!(coins.due(), Some(200));
        // A game rated with none left before its end: nothing of it.
        let mut stayed = Coins::default();
        stayed.moved(true, false);
        assert_eq!(stayed.game_rated(true), 0);
        assert_eq!(stayed.rose(50, true, false), Came::Nothing);
        // Nor once the longest game is long over.
        coins.tick(LEFT_MOST);
        assert_eq!(coins.game_rated(true), 0);
        assert_eq!(coins.rose(150, true, false), Came::Nothing);
        // Nor away from the town: a game there pays as any does.
        coins.moved(false, false);
        assert_eq!(coins.game_rated(false), 0);
    }

    #[test]
    fn coins_waited_for_burst_out_of_where_they_were_waited_for_once_and_not_for_long() {
        let mut coins = Coins::default();
        coins.moved(true, false);
        let submit = Vec2::new(0.7, 0.8);
        coins.expect(50, submit);
        // Something else first: not it.
        assert_eq!(coins.rose(100, true, false), Came::Nothing);
        assert_eq!(coins.rose(50, true, false), Came::Burst(50, submit));
        assert_eq!(coins.rose(50, true, false), Came::Nothing, "once");
        // Not for long.
        coins.expect(50, submit);
        coins.tick(EXPECT_SECS + 0.1);
        assert_eq!(coins.rose(50, true, false), Came::Nothing);
    }
}
