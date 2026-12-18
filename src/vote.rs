//! The map vote before a game of Bridge Wars, as Hajun drew it (since
//! 2026-12-18: `votemapselectiondesign.png` to `3`; the rules are
//! `roundtown_net::vote`'s): on the black screen a game found goes in
//! under, "Vote for a map" and the seconds left over three cards, each a
//! map's picture (Hajun's renders, `assets/vote/`), its name and its votes
//! in small white bars, and Random Map under them. A press on a card or on
//! Random Map is your vote, its edge white. As the vote closes it says
//! "Selecting map" and a stroke ticks over the bars one by one, slowing, to
//! stop on the one drawn, the white edge going with it from card to card
//! ([`EDGE_FOLLOWS_TICK`]); the winner glides to the middle as the rest
//! fade, "Vote result" over it and "Winner" under its name; and a moment
//! later the black screen lifts on the waiting room of that map.
//!
//! On each picture, a black from nothing at its top to 30% at its bottom,
//! under the words, and not over the card's edge (Hajun's "on top of each
//! map image, there is a black box that is 0%~30%transparent gradient from
//! top to bottom ... also the outline of each image box is unaffected by
//! the transparent gradient overlay"). Random Map winning, its map's card
//! comes up in the middle as the rest fade (mine: his designs have none).
//!
//! Online the server holds the vote and tells it as it changes
//! (`Tell::Ballot`), a vote asked of it (`Ask::Vote`); offline it is held
//! here ([`Local`]), you and the computer's seven. While it is up the black
//! screen stays down (`games::load`, [`Shown::holds`]).
//!
//! Every size is Hajun's picture's (820 by 377, so 3.77 of its pixels to a
//! hundredth of the short side), all of it smaller on a screen too narrow
//! for the three cards ([`fit`]). The words and colours are
//! `assets/ui.ron`'s (`words.vote`, `colours.vote`).

use bevy::prelude::*;
use roundtown_net::vote::{self, Ballot, Choice, Poll, SHOWN, Step, Voter};
use roundtown_net::{ArenaMap, Ask as NetAsk, Tell};

use crate::builder::DIALOG_LAYER;
use crate::font;
use crate::games::Loading;
use crate::hud::TakesPress;
use crate::net::Online;
use crate::ui::{VoteColours, fill, ui};

/// Whether a game of Bridge Wars begins with the vote offline (Hajun's,
/// since 2026-12-18; the server has its own, `VOTES`): with it off, the
/// map is thrown as before. Never for a map given (`RT_ARENA_MAP`), nor a
/// game the computer plays alone to be watched (`RT_ARENA_WATCH`).
pub(crate) const BEFORE_THE_GAME: bool = true;

/// Hajun's picture's pixels to a hundredth of the short side.
const PER_VMIN: f32 = 3.77;
/// Where its things stand, in its pixels: the title's middle and size, the
/// seconds' under it; the cards' left edges, their top, size, edge and
/// corners; and where on a card, as shares of its height, the middle of
/// its name, its bars, its votes and "Winner", and their sizes. (Each word
/// measured off his pictures against the game's own drawing of it: its
/// width for its size, and where its letters stand, which the game draws
/// a pixel higher in its line than his drawing program does.)
const TITLE: (f32, f32) = (59.7, 20.1);
const COUNT: (f32, f32) = (83.7, 17.9);
const CARDS_X: [f32; SHOWN] = [81.0, 315.0, 549.0];
const CARD_Y: f32 = 122.0;
const CARD: Vec2 = Vec2::new(190.0, 136.0);
const CARD_EDGE: f32 = 3.0;
const CARD_ROUNDED: f32 = 10.0;
const NAME: (f32, f32) = (0.641, 16.1);
const BARS: f32 = 0.776;
const VOTES: (f32, f32) = (0.897, 12.4);
const WINNER: (f32, f32) = (0.8115, 11.9);
/// As his third picture has it: the winner's name a little higher on its
/// card, and the title lower, with no seconds under it.
const RESULT_NAME: f32 = 0.619;
const RESULT_TITLE_DROP: f32 = 4.0;
/// A vote's bar, the room between two, and the stroke round the one the
/// tick is on: twice his picture's since later on 2026-12-18, his one
/// pixel of grey being too faint to be seen on a phone (Hajun: "where is
/// the random selecting animation? ... the small rectangle tick, one has
/// the blackish stroke"; mine, and the stroke blacker, `colours.vote`).
const BAR: Vec2 = Vec2::new(6.0, 11.0);
const BAR_GAP: f32 = 4.0;
const TICK: f32 = 2.0;
/// Whether, as the vote closes, the white edge goes round with the tick,
/// on the card (or Random Map) whose bar it is on, and so stops on the
/// winner's (since later on 2026-12-18, Hajun: "that should be how to
/// indicate the tick cycling during selection, starting fast going through
/// every rectangle in order then slowing down and stopping on one map.
/// LIKE OVERWATCH"; mine, his second picture having the white edge on the
/// card the tick is on): with it off, your vote's edge stays white until
/// the winner's is.
const EDGE_FOLLOWS_TICK: bool = true;
/// Random Map: where it stands, its edge and corners; the middle of its
/// round "?" from its left, how wide it is, its line and its mark's size;
/// where "Random Map" begins and its size; and how far in from its right
/// its votes end.
const RANDOM: Rect = Rect {
    min: Vec2::new(231.0, 284.0),
    max: Vec2::new(589.0, 330.0),
};
const RANDOM_EDGE: f32 = 3.0;
const RANDOM_ROUNDED: f32 = 9.0;
const ICON: (f32, f32) = (24.5, 16.0);
const ICON_LINE: f32 = 1.5;
const ICON_MARK: f32 = 11.0;
const LABEL: (f32, f32) = (45.0, 13.8);
const RANDOM_VOTES: f32 = 17.0;
/// Hajun's picture, and how wide what is drawn on it is, from the first
/// card's left to the last's right, with the least room kept either side.
const PICTURE: Vec2 = Vec2::new(820.0, 377.0);
const CONTENT: f32 = 658.0;
const SIDES: f32 = 4.0;
/// Over everything, the black screen too.
const LAYER: i32 = DIALOG_LAYER + 6;
/// How long past its time the vote may stand with no word of what came of
/// it, before it lets the black screen go its own way, in seconds.
const STRANDED: f32 = 8.0;

pub(crate) fn plugin(app: &mut App) {
    app.add_systems(Update, (hear, host, draw).chain()).add_observer(press);
}

/// How much smaller than Hajun drew it the vote is drawn on a screen
/// `aspect` wide to its height: not at all on a phone, or on any screen
/// with room for the three cards and a little either side.
pub(crate) fn fit(aspect: f32) -> f32 {
    ((aspect * 100.0 - 2.0 * SIDES) / (CONTENT / PER_VMIN)).clamp(0.4, 1.0)
}

/// The vote up: as it was last told, and when, by the app's clock; what
/// the tick goes over once it is drawn; and what is drawn of it.
#[derive(Resource)]
pub(crate) struct Shown {
    ballot: Ballot,
    told: f32,
    /// Held here, offline ([`Local`]), not told by the server.
    here: bool,
    drawn_at: Option<f32>,
    times: Vec<f32>,
    built: Option<f32>,
    fit: f32,
    bars: Vec<Choice>,
    title: Option<Title>,
    count: Option<Option<u32>>,
    fourth: bool,
}

impl Shown {
    fn new(ballot: Ballot, now: f32, here: bool) -> Self {
        let mut shown = Self {
            ballot: ballot.clone(),
            told: now,
            here,
            drawn_at: None,
            times: Vec::new(),
            built: None,
            fit: 1.0,
            bars: Vec::new(),
            title: None,
            count: None,
            fourth: false,
        };
        shown.tell(ballot, now);
        shown
    }

    /// What has been told of it, `now`.
    fn tell(&mut self, ballot: Ballot, now: f32) {
        // Your own vote as you made it, until the word of it comes.
        let mine = ballot.mine.or(self.ballot.mine);
        if ballot.drawn.is_some() && self.drawn_at.is_none() {
            self.drawn_at = Some(now);
            self.times = ballot.landing().map_or_else(Vec::new, |landing| vote::roulette(ballot.cast.len(), landing));
        }
        self.ballot = Ballot { mine, ..ballot };
        self.told = now;
    }

    /// Where it stands `now`.
    fn phase(&self, now: f32) -> Phase {
        let (Some(at), Some(drawn)) = (self.drawn_at, self.ballot.drawn) else {
            return Phase::Open {
                left: (self.ballot.left - (now - self.told)).max(0.0),
            };
        };
        let since = now - at;
        let rolled = drawn.rolls() + vote::LANDED_SECS;
        if since < rolled {
            Phase::Rolling
        } else if since < rolled + vote::GLIDE_SECS {
            Phase::Glide {
                along: (since - rolled) / vote::GLIDE_SECS,
            }
        } else {
            Phase::Result
        }
    }

    /// Whether it holds the black screen down `now`: until its result has
    /// stood its while, everyone going in then; or, no word of what came
    /// of it, until well past its time.
    pub(crate) fn holds(&self, now: f32) -> bool {
        match (self.drawn_at, self.ballot.drawn) {
            (Some(at), Some(drawn)) => now - at < drawn.settles(),
            _ => !self.stranded(now),
        }
    }

    /// Whether it has stood well past its time with nothing come of it.
    fn stranded(&self, now: f32) -> bool {
        match (self.drawn_at, self.ballot.drawn) {
            (Some(at), Some(drawn)) => now - at > drawn.settles() + STRANDED,
            _ => now - self.told > self.ballot.left + STRANDED,
        }
    }
}

/// Where the vote stands.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Phase {
    /// Open, so many seconds left.
    Open { left: f32 },
    /// Closed, the tick going round, and resting on the one drawn.
    Rolling,
    /// The winner gliding to the middle, so far along, 0 to 1.
    Glide { along: f32 },
    /// "Vote result".
    Result,
}

/// What the title says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Title {
    Vote,
    Selecting,
    Result,
}

/// The vote held here, offline: you in its first seat, the computer in the
/// rest.
#[derive(Resource)]
pub(crate) struct Local(Poll);

impl Local {
    pub(crate) fn open() -> Self {
        Self(Poll::open(
            fastrand::u64(..),
            std::array::from_fn(|seat| if seat == 0 { Voter::Person } else { Voter::Computer }),
        ))
    }
}

/// The map the vote held here came to, for the game to begin on (`arena`),
/// which takes it.
#[derive(Resource)]
pub(crate) struct Chosen(pub ArenaMap);

/// Whether a game begun here begins with the vote: unless it is off, a map
/// is given, or the computer plays the game alone to be watched.
pub(crate) fn wanted(watching: bool) -> bool {
    BEFORE_THE_GAME && !watching && std::env::var("RT_ARENA_MAP").ok().and_then(|name| ArenaMap::named(&name)).is_none()
}

/// Parts of it that show and fade together: a card (its picture, the black
/// on it, its edge and its name: the three shown, and a fourth, Random
/// Map's map, as it wins), the votes (the bars and how many), Random Map
/// itself, and "Winner" on each card.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Group {
    Card(usize),
    Votes,
    Random,
    Winner(usize),
}

/// How much of `group` shows, `winner` (by its place in `Choice::ALL`)
/// having won and gliding `along` to the middle: the winner's card whole,
/// the rest going; the votes gone by half way, and "Winner" on the
/// winner's card coming from there, so that the two are never over each
/// other.
fn shows(group: Group, winner: Option<usize>, along: f32) -> f32 {
    match group {
        Group::Card(SHOWN) => {
            if winner == Some(SHOWN) {
                along
            } else {
                0.0
            }
        }
        Group::Card(at) => {
            if winner == Some(at) {
                1.0
            } else {
                1.0 - along
            }
        }
        Group::Random => 1.0 - along,
        Group::Votes => (1.0 - 2.0 * along).max(0.0),
        Group::Winner(at) => {
            if winner == Some(at) {
                (2.0 * along - 1.0).max(0.0)
            } else {
                0.0
            }
        }
    }
}

/// The edge of choice `at`'s card, or Random Map's: white for the one lit
/// ([`lit_edge`]), and for the winner as it glides to the middle; dark
/// otherwise.
fn edge_of(at: usize, lit: Option<usize>, winner: Option<usize>, along: f32, colours: &VoteColours) -> Color {
    let base = if lit == Some(at) { colours.chosen } else { colours.edge };
    if winner == Some(at) { base.mix(&colours.chosen, along) } else { base }
}

/// Whether `map`'s picture is dark where its card's votes stand, so that
/// the tick's stroke is drawn there light, as on Random Map's fill: the
/// volcano's, its black rock behind them (a test measures each picture).
fn dark_under_the_votes(map: ArenaMap) -> bool {
    matches!(map, ArenaMap::Volcano)
}

/// Which choice's edge is white, by its place in `Choice::ALL`: while the
/// vote is open, your vote's; once it is closed, that of the bar the tick
/// is on (`ticked`), and so at last the winner's; nobody having voted, the
/// winner's ([`EDGE_FOLLOWS_TICK`]; with it off, your vote's).
fn lit_edge(open: bool, mine: Option<usize>, ticked: Option<usize>, winner: Option<usize>) -> Option<usize> {
    if open || !EDGE_FOLLOWS_TICK { mine } else { ticked.or(winner) }
}

/// What of a part fades: its picture, its fill, its edge (`Some` the
/// choice whose edge it is), its words, or its black from top to bottom.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Kind {
    Image,
    Fill,
    Edge(Option<usize>),
    Words,
    Shade,
}

/// A part that fades with its group, its colour at full.
#[derive(Component)]
struct Fades {
    group: Group,
    kind: Kind,
    full: Color,
}

/// How strong the black on a picture was last drawn.
#[derive(Component)]
struct ShadeAt(f32);

#[derive(Component)]
struct Root;
#[derive(Component)]
struct Stage;
#[derive(Component)]
struct TitleText;
/// The title's line, which goes a little lower for the result.
#[derive(Component)]
struct TitleLine;
/// The line of a card's name, by its place, which goes a little higher on
/// the winner's.
#[derive(Component)]
struct NameLine(usize);
#[derive(Component)]
struct Count;
/// A card, by its place (the fourth, Random Map's map's).
#[derive(Component)]
struct Card(usize);
/// Where a choice's bars stand, and its votes said.
#[derive(Component)]
struct BarsOf(Choice);
#[derive(Component)]
struct VotesOf(Choice);
/// A vote's bar, by its place among all of them as they stand.
#[derive(Component)]
struct Bar(usize);
/// What a press votes for.
#[derive(Component, Clone, Copy)]
struct Pick(Choice);

/// Hajun's picture's pixels, on this screen.
fn px(pixels: f32, fit: f32) -> Val {
    Val::VMin(pixels / PER_VMIN * fit)
}

/// `colour` at `share` of its strength.
fn at_share(colour: Color, share: f32) -> Color {
    colour.with_alpha(colour.alpha() * share)
}

/// A map's picture.
fn picture(map: ArenaMap) -> &'static str {
    match map {
        ArenaMap::Town => "vote/town.jpg",
        ArenaMap::Mars => "vote/mars.jpg",
        ArenaMap::Volcano => "vote/volcano.jpg",
        ArenaMap::Atoll => "vote/atoll.jpg",
        ArenaMap::City => "vote/city.jpg",
    }
}

/// What a map is called on its card.
fn called(map: ArenaMap) -> String {
    let ui = ui();
    let words = &ui.words.vote;
    match map {
        ArenaMap::Town => words.town.clone(),
        ArenaMap::Mars => words.mars.clone(),
        ArenaMap::Volcano => words.volcano.clone(),
        ArenaMap::Atoll => words.atoll.clone(),
        ArenaMap::City => words.city.clone(),
    }
}

/// How many votes, said: "3 Votes", "1 Vote", or nothing.
fn votes_said(count: usize) -> String {
    let ui = ui();
    let words = &ui.words.vote;
    match count {
        0 => String::new(),
        1 => words.one_vote.clone(),
        _ => {
            let count = count.to_string();
            fill(&words.votes, &[("count", count.as_str())])
        }
    }
}

/// The vote told online, as it opens and changes.
fn hear(time: Res<Time>, mut tells: MessageReader<Tell>, mut shown: Option<ResMut<Shown>>, mut commands: Commands) {
    let now = time.elapsed_secs();
    for tell in tells.read() {
        let Tell::Ballot(ballot) = tell else {
            continue;
        };
        match shown.as_deref_mut() {
            Some(shown) => shown.tell(ballot.clone(), now),
            None => {
                info!("the map vote, of {:?}", ballot.shown);
                commands.insert_resource(Shown::new(ballot.clone(), now, false));
            }
        }
    }
}

/// The vote held here, offline: stepped, drawn as it changes, and its map
/// given to the game as it is over.
fn host(time: Res<Time>, local: Option<ResMut<Local>>, shown: Option<ResMut<Shown>>, mut commands: Commands) {
    let Some(mut local) = local else {
        return;
    };
    let now = time.elapsed_secs();
    match (local.0.step(time.delta_secs()), shown) {
        (Step::Over(map), _) => {
            info!("the map vote came to {map:?}");
            commands.insert_resource(Chosen(map));
            commands.remove_resource::<Local>();
        }
        (_, None) => {
            info!("the map vote, of {:?}", local.0.shown());
            commands.insert_resource(Shown::new(local.0.ballot(0), now, true));
        }
        (Step::Changed, Some(mut shown)) => shown.tell(local.0.ballot(0), now),
        (Step::Same, Some(_)) => {}
    }
}

/// A press on a card or on Random Map: your vote, while it is open and you
/// have not voted.
fn press(
    click: On<Pointer<Click>>,
    picks: Query<&Pick>,
    time: Res<Time>,
    shown: Option<ResMut<Shown>>,
    local: Option<ResMut<Local>>,
    mut asks: MessageWriter<NetAsk>,
) {
    if click.button != PointerButton::Primary || click.original_event_target() != click.entity {
        return;
    }
    let (Ok(&Pick(choice)), Some(mut shown)) = (picks.get(click.entity), shown) else {
        return;
    };
    let now = time.elapsed_secs();
    if shown.ballot.mine.is_some() || !matches!(shown.phase(now), Phase::Open { .. }) {
        return;
    }
    match local {
        Some(mut local) => {
            if !local.0.cast(0, choice) {
                return;
            }
            shown.tell(local.0.ballot(0), now);
        }
        None => {
            asks.write(NetAsk::Vote(choice));
            shown.ballot.mine = Some(choice);
        }
    }
    info!("the map vote: voted for {choice:?}");
}

/// Draws it as it stands, writing only what has changed; and takes it down
/// as the black screen lifts, with the connection it was told over, or
/// once it has stood long past its time with nothing come of it.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn draw(
    time: Res<Time>,
    online: Res<Online>,
    shown: Option<ResMut<Shown>>,
    loading: Option<Res<Loading>>,
    windows: Query<&Window>,
    (roots, stages): (Query<Entity, With<Root>>, Query<Entity, With<Stage>>),
    assets: Res<AssetServer>,
    mut texts: ParamSet<(
        Query<&mut Text, With<TitleText>>,
        Query<(&mut Text, &mut Node), With<Count>>,
        Query<(&VotesOf, &mut Text)>,
    )>,
    rows: Query<(Entity, &BarsOf)>,
    mut bars: Query<(&Bar, &mut BackgroundColor, &mut Outline), Without<Fades>>,
    mut cards: Query<(&Card, &mut Node, &mut ZIndex), (Without<Count>, Without<NameLine>, Without<TitleLine>)>,
    mut lines: ParamSet<(
        Query<(&NameLine, &mut Node), (Without<Card>, Without<Count>, Without<TitleLine>)>,
        Query<&mut Node, (With<TitleLine>, Without<Card>, Without<Count>, Without<NameLine>)>,
    )>,
    mut parts: Query<(
        &Fades,
        Option<&mut ImageNode>,
        Option<&mut BackgroundColor>,
        Option<&mut BorderColor>,
        Option<&mut TextColor>,
        Option<(&mut BackgroundGradient, &mut ShadeAt)>,
    )>,
    mut commands: Commands,
) {
    let Some(mut shown) = shown else {
        for root in &roots {
            commands.entity(root).despawn();
        }
        return;
    };
    let now = time.elapsed_secs();
    let covered = loading.as_deref().is_some_and(|loading| !loading.lifting());
    let built_long = shown.built.is_some_and(|at| now - at > 1.0);
    let cut_off = !shown.here && !online.is();
    if (!covered && built_long) || cut_off || shown.stranded(now) {
        for root in &roots {
            commands.entity(root).despawn();
        }
        commands.remove_resource::<Shown>();
        return;
    }
    if shown.built.is_none() {
        let fit = windows.iter().next().map_or(1.0, |window| fit(window.width() / window.height().max(1.0)));
        spawn(&mut commands, &assets, &shown.ballot, fit);
        shown.built = Some(now);
        shown.fit = fit;
        return;
    }
    let fit = shown.fit;
    let colours = ui().colours.vote;
    let ui = ui();
    let words = &ui.words.vote;
    let phase = shown.phase(now);

    // The title, and the seconds left while it is open.
    let title = match phase {
        Phase::Open { .. } => Title::Vote,
        Phase::Rolling => Title::Selecting,
        Phase::Glide { .. } | Phase::Result => Title::Result,
    };
    if shown.title != Some(title) {
        shown.title = Some(title);
        let said = match title {
            Title::Vote => &words.title,
            Title::Selecting => &words.selecting,
            Title::Result => &words.result,
        };
        for mut text in &mut texts.p0() {
            text.0.clone_from(said);
        }
    }
    let count = match phase {
        Phase::Open { left } => Some(left.ceil() as u32),
        _ => None,
    };
    if shown.count != Some(count) {
        shown.count = Some(count);
        for (mut text, mut node) in &mut texts.p1() {
            match count {
                Some(count) => {
                    text.0 = count.to_string();
                    node.display = Display::Flex;
                }
                None => node.display = Display::None,
            }
        }
    }

    // The bars as they stand, a vote's coming in, and how many each has.
    let order = shown.ballot.in_order();
    if order != shown.bars {
        for (row, &BarsOf(choice)) in &rows {
            let before = order.iter().filter(|bar| bar.index() < choice.index()).count();
            let many = order.iter().filter(|bar| **bar == choice).count();
            commands.entity(row).despawn_children();
            commands.entity(row).with_children(|row| {
                for nth in 0..many {
                    row.spawn((
                        Bar(before + nth),
                        Node {
                            width: px(BAR.x, fit),
                            height: px(BAR.y, fit),
                            flex_shrink: 0.0,
                            ..default()
                        },
                        BackgroundColor(Color::NONE),
                        Outline {
                            width: px(TICK, fit),
                            offset: Val::ZERO,
                            color: Color::NONE,
                        },
                        Pickable::IGNORE,
                    ));
                }
            });
        }
        for (&VotesOf(choice), mut text) in &mut texts.p2() {
            let said = votes_said(order.iter().filter(|bar| **bar == choice).count());
            if text.0 != said {
                text.0 = said;
            }
        }
        shown.bars = order;
    }

    // Who won, and how far the winner has glided.
    let winner = shown.ballot.won().map(Choice::index);
    let mine = shown.ballot.mine.map(Choice::index);
    let along = match phase {
        Phase::Open { .. } | Phase::Rolling => 0.0,
        Phase::Glide { along } => along * along * (3.0 - 2.0 * along),
        Phase::Result => 1.0,
    };
    let ticked = shown.drawn_at.and_then(|at| vote::ticked(&shown.times, shown.bars.len(), now - at));
    let lit = lit_edge(
        matches!(phase, Phase::Open { .. }),
        mine,
        ticked.and_then(|bar| shown.bars.get(bar)).map(|choice| choice.index()),
        winner,
    );
    let votes_show = shows(Group::Votes, winner, along);
    for (bar, mut fill, mut outline) in &mut bars {
        let colour = at_share(colours.bar, votes_show);
        if fill.0 != colour {
            fill.0 = colour;
        }
        // A dark stroke is not seen on Random Map's dark fill, nor on a
        // picture dark where its votes stand: there it is light.
        let on_dark = match shown.bars.get(bar.0) {
            Some(Choice::Shown(at)) => shown.ballot.shown.get(usize::from(*at)).copied().is_some_and(dark_under_the_votes),
            Some(Choice::Random) => true,
            None => false,
        };
        let tick = if on_dark { colours.tick_on_dark } else { colours.tick };
        let stroke = if Some(bar.0) == ticked { at_share(tick, votes_show) } else { Color::NONE };
        if outline.color != stroke {
            outline.color = stroke;
        }
    }
    // The winner to the middle, over the cards going; Random Map's map's
    // card come up there; and the winner's name and the title to where his
    // third picture has them.
    if let Some(winner) = winner
        && along > 0.0
    {
        let name_top = row_top(NAME.0 + (RESULT_NAME - NAME.0) * along, CARD.y, NAME.1, fit);
        for (line, mut node) in &mut lines.p0() {
            if line.0 == winner && node.top != name_top {
                node.top = name_top;
            }
        }
        let title_top = px(TITLE.0 + RESULT_TITLE_DROP * along - TITLE.1 * 0.7, fit);
        for mut node in &mut lines.p1() {
            if node.top != title_top {
                node.top = title_top;
            }
        }
        if winner < SHOWN {
            let left = px(CARDS_X[winner] + (CARDS_X[1] - CARDS_X[winner]) * along, fit);
            for (card, mut node, mut over) in &mut cards {
                if card.0 == winner {
                    if node.left != left {
                        node.left = left;
                    }
                    if over.0 != 1 {
                        over.0 = 1;
                    }
                }
            }
        } else if !shown.fourth
            && let Some(drawn) = shown.ballot.drawn
            && let Some(stage) = stages.iter().next()
        {
            shown.fourth = true;
            commands.entity(stage).with_children(|stage| {
                spawn_card(stage, &assets, SHOWN, drawn.map, None, CARDS_X[1], fit, 0.0);
            });
        }
    }
    // Every part's colour as it stands.
    for (fades, image, fill, edge, words, shade) in &mut parts {
        let share = shows(fades.group, winner, along);
        match fades.kind {
            Kind::Image => {
                if let Some(mut image) = image {
                    let colour = at_share(fades.full, share);
                    if image.color != colour {
                        image.color = colour;
                    }
                }
            }
            Kind::Fill => {
                if let Some(mut fill) = fill {
                    let colour = at_share(fades.full, share);
                    if fill.0 != colour {
                        fill.0 = colour;
                    }
                }
            }
            Kind::Edge(of) => {
                if let Some(mut edge) = edge {
                    let full = of.map_or(fades.full, |at| edge_of(at, lit, winner, along, &colours));
                    let colour = at_share(full, share);
                    if edge.top != colour || edge.left != colour {
                        *edge = BorderColor::all(colour);
                    }
                }
            }
            Kind::Words => {
                if let Some(mut words) = words {
                    let colour = at_share(fades.full, share);
                    if words.0 != colour {
                        words.0 = colour;
                    }
                }
            }
            Kind::Shade => {
                if let Some((mut gradient, mut drawn_at)) = shade
                    && drawn_at.0 != share
                {
                    drawn_at.0 = share;
                    *gradient = shade_of(share, &colours);
                }
            }
        }
    }
}

/// The black from the top of a picture to its bottom, at `share` of its
/// strength.
fn shade_of(share: f32, colours: &VoteColours) -> BackgroundGradient {
    BackgroundGradient(vec![Gradient::Linear(LinearGradient::to_bottom(vec![
        ColorStop::percent(at_share(colours.shade_top, share), 0.0),
        ColorStop::percent(at_share(colours.shade_bottom, share), 100.0),
    ]))])
}

/// A row across a card or Random Map, its middle `middle` of `height`
/// down, for words of `size`.
fn row(middle: f32, height: f32, size: f32, fit: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::ZERO,
        right: Val::ZERO,
        top: row_top(middle, height, size, fit),
        height: px(size * 1.4, fit),
        justify_content: JustifyContent::Center,
        align_items: AlignItems::Center,
        ..default()
    }
}

/// Where the top of a [`row`] stands.
fn row_top(middle: f32, height: f32, size: f32, fit: f32) -> Val {
    px(middle * height - size * 0.7, fit)
}

/// Words of `size`, fading with `group`, drawn at `share` of their
/// strength to begin with.
fn label(said: String, size: f32, colour: Color, group: Group, fit: f32, share: f32) -> impl Bundle {
    (
        Text::new(said),
        font::sized(size / PER_VMIN * fit),
        TextColor(at_share(colour, share)),
        TextLayout::justify(Justify::Center),
        Fades {
            group,
            kind: Kind::Words,
            full: colour,
        },
        Pickable::IGNORE,
    )
}

/// A layer over the whole of its parent, its corners rounded `rounded`.
fn over_all(rounded: Val) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: Val::ZERO,
        right: Val::ZERO,
        top: Val::ZERO,
        bottom: Val::ZERO,
        border_radius: BorderRadius::all(rounded),
        ..default()
    }
}

/// The vote, as it opens.
fn spawn(commands: &mut Commands, assets: &AssetServer, ballot: &Ballot, fit: f32) {
    let colours = ui().colours.vote;
    let ui = ui();
    let words = &ui.words.vote;
    commands
        .spawn((
            Root,
            TakesPress,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(colours.background),
            GlobalZIndex(LAYER),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Stage,
                    Node {
                        width: px(PICTURE.x, fit),
                        height: px(PICTURE.y, fit),
                        flex_shrink: 0.0,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|stage| {
                    let line = |(middle, size): (f32, f32)| Node {
                        position_type: PositionType::Absolute,
                        left: Val::ZERO,
                        right: Val::ZERO,
                        top: px(middle - size * 0.7, fit),
                        height: px(size * 1.4, fit),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    };
                    stage.spawn((TitleLine, line(TITLE), Pickable::IGNORE)).with_child((
                        TitleText,
                        Text::new(words.title.clone()),
                        font::sized(TITLE.1 / PER_VMIN * fit),
                        TextColor(colours.title),
                        TextLayout::justify(Justify::Center),
                        Pickable::IGNORE,
                    ));
                    stage.spawn((line(COUNT), Pickable::IGNORE)).with_child((
                        Count,
                        Text::new(format!("{}", vote::VOTE_SECS.ceil() as u32)),
                        font::sized(COUNT.1 / PER_VMIN * fit),
                        TextColor(colours.countdown),
                        TextLayout::justify(Justify::Center),
                        Pickable::IGNORE,
                    ));
                    for (at, map) in ballot.shown.into_iter().enumerate() {
                        spawn_card(stage, assets, at, map, Some(Choice::Shown(at as u8)), CARDS_X[at], fit, 1.0);
                    }
                    spawn_random(stage, fit);
                });
        });
}

/// A card: `map`'s picture with its black over it, its name, its votes'
/// bars and how many, "Winner" (hidden till it wins), and its edge over
/// all of it; pressed, a vote for `choice`. Drawn at `share` of its
/// strength to begin with.
#[allow(clippy::too_many_arguments)]
fn spawn_card(
    parent: &mut ChildSpawnerCommands,
    assets: &AssetServer,
    at: usize,
    map: ArenaMap,
    choice: Option<Choice>,
    left: f32,
    fit: f32,
    share: f32,
) {
    let colours = ui().colours.vote;
    let ui = ui();
    let words = &ui.words.vote;
    let rounded = px(CARD_ROUNDED, fit);
    let mut card = parent.spawn((
        Card(at),
        Node {
            position_type: PositionType::Absolute,
            left: px(left, fit),
            top: px(CARD_Y, fit),
            width: px(CARD.x, fit),
            height: px(CARD.y, fit),
            border_radius: BorderRadius::all(rounded),
            ..default()
        },
        ImageNode {
            color: at_share(Color::WHITE, share),
            image_mode: NodeImageMode::Stretch,
            ..ImageNode::new(assets.load(picture(map)))
        },
        Fades {
            group: Group::Card(at),
            kind: Kind::Image,
            full: Color::WHITE,
        },
    ));
    match choice {
        Some(choice) => {
            card.insert((Pick(choice), TakesPress));
        }
        None => {
            card.insert(Pickable::IGNORE);
        }
    }
    card.with_children(|card| {
        card.spawn((
            over_all(rounded),
            shade_of(share, &colours),
            ShadeAt(share),
            Fades {
                group: Group::Card(at),
                kind: Kind::Shade,
                full: Color::BLACK,
            },
            Pickable::IGNORE,
        ));
        card.spawn((NameLine(at), row(NAME.0, CARD.y, NAME.1, fit), Pickable::IGNORE))
            .with_child(label(called(map), NAME.1, colours.name, Group::Card(at), fit, share));
        if let Some(choice) = choice {
            card.spawn((
                BarsOf(choice),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    right: Val::ZERO,
                    top: px(BARS * CARD.y - BAR.y / 2.0, fit),
                    height: px(BAR.y, fit),
                    justify_content: JustifyContent::Center,
                    column_gap: px(BAR_GAP, fit),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            card.spawn((row(VOTES.0, CARD.y, VOTES.1, fit), Pickable::IGNORE))
                .with_child((VotesOf(choice), label(String::new(), VOTES.1, colours.votes, Group::Votes, fit, 1.0)));
        }
        card.spawn((row(WINNER.0, CARD.y, WINNER.1, fit), Pickable::IGNORE))
            .with_child(label(words.winner.clone(), WINNER.1, colours.votes, Group::Winner(at), fit, 0.0));
        card.spawn((
            Node {
                border: UiRect::all(px(CARD_EDGE, fit)),
                ..over_all(rounded)
            },
            BorderColor::all(at_share(colours.edge, share)),
            Fades {
                group: Group::Card(at),
                kind: Kind::Edge(Some(at)),
                full: colours.edge,
            },
            Pickable::IGNORE,
        ));
    });
}

/// Random Map, under the cards.
fn spawn_random(stage: &mut ChildSpawnerCommands, fit: f32) {
    let colours = ui().colours.vote;
    let ui = ui();
    let words = &ui.words.vote;
    let size = RANDOM.size();
    let rounded = px(RANDOM_ROUNDED, fit);
    stage
        .spawn((
            Pick(Choice::Random),
            TakesPress,
            Node {
                position_type: PositionType::Absolute,
                left: px(RANDOM.min.x, fit),
                top: px(RANDOM.min.y, fit),
                width: px(size.x, fit),
                height: px(size.y, fit),
                border_radius: BorderRadius::all(rounded),
                ..default()
            },
            BackgroundColor(colours.random),
            Fades {
                group: Group::Random,
                kind: Kind::Fill,
                full: colours.random,
            },
        ))
        .with_children(|bar| {
            bar.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(ICON.0 - ICON.1 / 2.0, fit),
                    top: px((size.y - ICON.1) / 2.0, fit),
                    width: px(ICON.1, fit),
                    height: px(ICON.1, fit),
                    border: UiRect::all(px(ICON_LINE, fit)),
                    border_radius: BorderRadius::all(Val::Percent(50.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BorderColor::all(colours.icon),
                Fades {
                    group: Group::Random,
                    kind: Kind::Edge(None),
                    full: colours.icon,
                },
                Pickable::IGNORE,
            ))
            .with_child(label("?".into(), ICON_MARK, colours.icon, Group::Random, fit, 1.0));
            bar.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    left: px(LABEL.0, fit),
                    top: Val::ZERO,
                    bottom: Val::ZERO,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(words.random.clone(), LABEL.1, colours.name, Group::Random, fit, 1.0));
            bar.spawn((
                BarsOf(Choice::Random),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    right: Val::ZERO,
                    top: px((size.y - BAR.y) / 2.0, fit),
                    height: px(BAR.y, fit),
                    justify_content: JustifyContent::Center,
                    column_gap: px(BAR_GAP, fit),
                    ..default()
                },
                Pickable::IGNORE,
            ));
            bar.spawn((
                Node {
                    position_type: PositionType::Absolute,
                    right: px(RANDOM_VOTES, fit),
                    top: Val::ZERO,
                    bottom: Val::ZERO,
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child((VotesOf(Choice::Random), label(String::new(), VOTES.1, colours.votes, Group::Votes, fit, 1.0)));
            bar.spawn((
                Node {
                    border: UiRect::all(px(RANDOM_EDGE, fit)),
                    ..over_all(rounded)
                },
                BorderColor::all(colours.edge),
                Fades {
                    group: Group::Random,
                    kind: Kind::Edge(Some(SHOWN)),
                    full: colours.edge,
                },
                Pickable::IGNORE,
            ));
        });
}

#[cfg(test)]
mod tests {
    use super::*;
    use roundtown_net::ARENA_SEATS;

    #[test]
    fn the_vote_fits_a_phone_as_hajun_drew_it_and_a_tablet_smaller() {
        // A phone lying on its side, as wide as his picture or wider: as he
        // drew it. A tablet and an iPad: smaller, the three cards and a
        // little either side still on the screen.
        for aspect in [PICTURE.x / PICTURE.y, 19.5 / 9.0, 20.0 / 9.0] {
            assert_eq!(fit(aspect), 1.0, "{aspect}");
        }
        for aspect in [16.0 / 9.0, 16.0 / 10.0, 4.0 / 3.0] {
            let fit = fit(aspect);
            assert!(fit < 1.0 && fit > 0.6, "{aspect}: {fit}");
            assert!(CONTENT / PER_VMIN * fit <= aspect * 100.0 - 2.0 * SIDES + 0.01);
        }
        // The cards as he drew them: the middle one in the middle of his
        // picture, as far apart either side; Random Map in the middle too.
        assert!((CARDS_X[1] + CARD.x / 2.0 - PICTURE.x / 2.0).abs() < 1.0);
        assert!(((CARDS_X[1] - CARDS_X[0]) - (CARDS_X[2] - CARDS_X[1])).abs() < 0.5);
        assert!(((RANDOM.min.x + RANDOM.max.x) / 2.0 - PICTURE.x / 2.0).abs() < 1.0);
        assert!((CARDS_X[2] + CARD.x - CARDS_X[0] - CONTENT).abs() < 0.5);
    }

    /// The town's map has no picture while it is not thrown: should it be
    /// thrown again, this says so before its card is empty.
    #[test]
    fn every_map_voted_on_has_its_picture_and_its_name() {
        for map in ArenaMap::thrown_among() {
            let path = format!("{}/assets/{}", env!("CARGO_MANIFEST_DIR"), picture(*map));
            assert!(std::path::Path::new(&path).is_file(), "{path}");
            assert!(!called(*map).is_empty());
        }
        assert_eq!(votes_said(0), "");
        assert_eq!(votes_said(1), ui().words.vote.one_vote);
        assert_eq!(votes_said(3), fill(&ui().words.vote.votes, &[("count", "3")]));
    }

    #[test]
    fn the_tick_is_light_on_the_pictures_dark_behind_the_votes_and_dark_on_the_rest() {
        use bevy::asset::RenderAssetUsages;
        use bevy::image::{CompressedImageFormats, ImageSampler, ImageType};
        // Linear light, as the screen blends: the black on a picture as
        // strong as it is where the votes stand.
        let linear = |byte: u8| {
            let c = f32::from(byte) / 255.0;
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        let colours = ui().colours.vote;
        let shade = 1.0 - BARS * colours.shade_bottom.alpha();
        let (from, to) = ((BARS * CARD.y - BAR.y / 2.0 - TICK) / CARD.y, (BARS * CARD.y + BAR.y / 2.0 + TICK) / CARD.y);
        let wide = (8.0 * BAR.x + 7.0 * BAR_GAP + 2.0 * TICK) / CARD.x;
        for map in ArenaMap::thrown_among() {
            let path = format!("{}/assets/{}", env!("CARGO_MANIFEST_DIR"), picture(*map));
            let bytes = std::fs::read(&path).expect("the picture");
            let image = Image::from_buffer(&bytes, ImageType::Extension("jpg"), CompressedImageFormats::NONE, true, ImageSampler::Default, RenderAssetUsages::default())
                .expect("the picture reads");
            let (w, h) = (image.width() as usize, image.height() as usize);
            let data = image.data.as_ref().expect("a picture's bytes");
            let (mut sum, mut many) = (0.0, 0.0);
            for row in (from * h as f32) as usize..(to * h as f32) as usize {
                for column in ((0.5 - wide / 2.0) * w as f32) as usize..((0.5 + wide / 2.0) * w as f32) as usize {
                    let dot = &data[(row * w + column) * 4..][..3];
                    sum += 0.2126 * linear(dot[0]) + 0.7152 * linear(dot[1]) + 0.0722 * linear(dot[2]);
                    many += 1.0;
                }
            }
            let light = sum / many * shade;
            // Clear of the line between, either way (2026-12-18: the
            // volcano 0.04, the city 0.16, Mars 0.26, the atoll 0.29).
            if dark_under_the_votes(*map) {
                assert!(light < 0.08, "{map:?}: {light}");
            } else {
                assert!(light > 0.12, "{map:?}: {light}");
            }
        }
    }

    #[test]
    fn the_winner_stays_whole_and_the_rest_go_as_it_glides() {
        for along in [0.0, 0.3, 1.0] {
            assert_eq!(shows(Group::Card(2), Some(2), along), 1.0);
            assert_eq!(shows(Group::Card(0), Some(2), along), 1.0 - along);
            assert_eq!(shows(Group::Winner(0), Some(2), along), 0.0);
            assert_eq!(shows(Group::Random, Some(2), along), 1.0 - along);
            // Random Map winning: its map's card comes up as the rest go.
            assert_eq!(shows(Group::Card(SHOWN), Some(SHOWN), along), along);
            assert_eq!(shows(Group::Card(1), Some(SHOWN), along), 1.0 - along);
        }
        // The votes gone by half way, and "Winner" coming from there: never
        // the one over the other.
        for step in 0..=20 {
            let along = step as f32 / 20.0;
            let (votes, winner) = (shows(Group::Votes, Some(2), along), shows(Group::Winner(2), Some(2), along));
            assert!(votes == 0.0 || winner == 0.0, "{along}: {votes} {winner}");
        }
        assert_eq!(shows(Group::Votes, Some(2), 0.0), 1.0);
        assert_eq!(shows(Group::Votes, Some(2), 0.25), 0.5);
        assert_eq!(shows(Group::Winner(2), Some(2), 0.75), 0.5);
        assert_eq!(shows(Group::Winner(2), Some(2), 1.0), 1.0);
        // Before anything is drawn, all three cards whole, no fourth.
        for at in 0..SHOWN {
            assert_eq!(shows(Group::Card(at), None, 0.0), 1.0);
        }
        assert_eq!(shows(Group::Card(SHOWN), None, 0.0), 0.0);
        // Your vote's edge white, and the winner's as it glides there.
        let colours = ui().colours.vote;
        assert_eq!(edge_of(0, Some(0), None, 0.0, &colours), colours.chosen);
        assert_eq!(edge_of(1, Some(0), Some(1), 0.0, &colours), colours.edge);
        assert_eq!(edge_of(1, Some(0), Some(1), 1.0, &colours), colours.chosen);
        // The edge lit: your vote's while it is open; then the one the
        // tick is on, whoever you voted for, coming to the winner's; and
        // the winner's, nobody having voted.
        assert_eq!(lit_edge(true, Some(0), None, None), Some(0));
        assert_eq!(lit_edge(true, None, None, None), None);
        if EDGE_FOLLOWS_TICK {
            assert_eq!(lit_edge(false, Some(0), Some(2), Some(1)), Some(2));
            assert_eq!(lit_edge(false, Some(0), Some(1), Some(1)), Some(1));
            assert_eq!(lit_edge(false, None, None, Some(3)), Some(3));
        }
    }

    #[test]
    fn the_vote_held_here_comes_to_a_map_with_you_voting_and_holds_the_screen_till_then() {
        let mut local = Local::open();
        assert!(local.0.cast(0, Choice::Shown(1)));
        let mut shown = Shown::new(local.0.ballot(0), 0.0, true);
        let (dt, mut now, mut over) = (0.05, 0.0, None);
        while now < 30.0 && over.is_none() {
            now += dt;
            match local.0.step(dt) {
                Step::Over(map) => over = Some(map),
                Step::Changed => shown.tell(local.0.ballot(0), now),
                Step::Same => {}
            }
            if over.is_none() {
                assert!(shown.holds(now - dt / 2.0), "{now}: {:?}", shown.phase(now));
            }
        }
        // Everyone of the computer's voted as you did, and the map is the
        // one you voted for.
        assert_eq!(over, Some(local.0.shown()[1]));
        assert_eq!(local.0.ballot(0).votes_for(Choice::Shown(1)), ARENA_SEATS);
        assert_eq!(shown.phase(now), Phase::Result);
        assert!(!shown.holds(now + dt));
        assert!(!shown.stranded(now + dt));
        assert!(shown.stranded(now + STRANDED + 1.0));
    }

    #[test]
    fn no_picture_the_vote_may_show_is_left_out_of_the_apk() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let list = std::fs::read_to_string(root.join("mobile/android/app/assets-left-out.txt"))
            .expect("the APK's list of what it leaves out");
        let patterns: Vec<&str> = list
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty() && !line.starts_with('#'))
            .collect();
        // As aapt matches them (`build::tests::no_piece_is_left_out_of_the_apk`).
        let matches = |pattern: &str, name: &str| {
            let pattern = pattern.trim_start_matches("<dir>").trim_start_matches("<file>");
            if let Some(end) = pattern.strip_prefix('*') {
                name.ends_with(end)
            } else if let Some(start) = pattern.strip_suffix('*') {
                name.starts_with(start)
            } else {
                name == pattern
            }
        };
        for &map in ArenaMap::thrown_among() {
            let path = picture(map);
            for name in path.split('/') {
                if let Some(pattern) = patterns.iter().find(|pattern| matches(pattern, name)) {
                    panic!("{path} is shown in the vote, but `{pattern}` in assets-left-out.txt leaves it out of the APK");
                }
            }
        }
    }
}
