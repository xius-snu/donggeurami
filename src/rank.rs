//! Ranks on the device (since 2026-11-30; Hajun's
//! `assets/ranks/ranksystem.txt`, the rules both sides go by
//! `roundtown_net::rank`, the server's `server/src/rank.rs`).
//!
//! **Where you stand** in each game is the server's ([`Ranked`]): asked for
//! as the device comes online ([`rank::Ask::Watch`]), and told again
//! whenever it changes (a game played, a group come or gone, a season
//! over). The game selector shows it on each game's card (`games`), and the
//! board of a game is asked for as it is opened (`leaderboard`). Offline
//! nothing is rated, and nothing of it is known.
//!
//! **A tier's badge** is Hajun's picture of it ([`badge`]), the six that
//! were drawn on black cut out (`assets/badges`, made from `assets/ranks`,
//! which stays out of the APK); a Top 100 place is the blank Top 100 badge
//! with the place written over it.
//!
//! **After a game**, back in the town, a plate top centre says what it did
//! ([`Toast`]): "Placement 3/5", "Placed in Gold! 1180 SR", "Promoted to
//! Platinum! 1253 SR", or the SR and how far it moved, "1135 SR (+15)",
//! with the badge you have now. Five seconds, one game at a time. Of a game
//! of Bridge Wars you had left before its end (since 2026-12-03), it says
//! where your team came too, "Your team placed 3rd!", over the SR: the
//! server's word ([`rank::Tell::Placed`]), the game having gone on without
//! you (`arena::out`; mine, with what Hajun asked of an Exit). **A tap on
//! the plate opens the game selector** (since 2026-12-03, Hajun: "the small
//! notification it shows after a minigame that shows u ur SR loss/gain,
//! when u tap that it should open the minigame selctor"), as the gamepad
//! does and when it would (`games::Opens`).
//!
//! **A season is three days** (since 2026-12-06, Hajun's; two months until
//! then, none of which ever ended), and as one ends the server gives a
//! title for each game you played a game of in it, and pulls every SR part
//! of the way back to where everyone begins (`roundtown_net::rank`,
//! `Rating::roll_into`). The season is the server's word
//! ([`Ranked::season`]), so the selector's "Play (Season 2)" and "Season
//! ends in 3 days" turn with it, within a second or two of the server's
//! clock; in the moment between, by a device whose clock is ahead, it is
//! "Season ends soon" ([`season_ends`]). **A season that ends while the
//! app is open is said across the screen** once you are in the town
//! ([`say_season`], mine, [`SAYS_SEASON`]): "Season 1 is over!" over "New
//! title: S1 Gold Knock Off".

use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use roundtown_net::rank::{self, Board, Change, START_SR, Season, Standing, Standings, Tier, Title, Under};
use roundtown_net::{Ask, Minigame, Tell};

use crate::Player;
use crate::games;
use crate::hud::{DialogUp, TakesPress};
use crate::island::Venue;
use crate::net::Online;
use crate::search::Searching;
use crate::ui::{UiChanged, fill, ui};
use crate::window;

/// How far the black stroke round a place written on a Top 100 badge
/// reaches out, as a share of the place's size ([`stroked_place`]). Mine.
const PLACE_STROKE: f32 = 0.08;
/// How big the place written on a Top 100 badge is, and how far over the
/// badge's middle its own middle stands, both as shares of the badge's
/// size: **one rule for every size the badge is drawn at** (Hajun,
/// 2026-12-05: "the rank number on top of the top 100 icon need to be same
/// size and same location regardless of the icon size - i think the small
/// icon in the minigame leaderboard the text size looks right, just move
/// very slightly down a bit, and use that scale and position for the
/// minigame selector top100 icon's rank text as well, cuz rn the minigame
/// selsctor top100 icon's rank text is bit too up and too small."). The
/// size is the board's as it was, 2.2 on its badge of 5.6, so the
/// selector's badge of 16 has a number of 6.3 where it had 4.0. The place
/// is the badge's very middle, where the number on his own `top100.png`
/// stands (its digits' middle is 0.503 of the way down that picture):
/// until now the board's stood a twentieth of the badge over that, and the
/// selector's a little more (mine, how much lower: to his picture's).
pub(crate) const PLACE_SIZE: f32 = 2.2 / 5.6;
pub(crate) const PLACE_LIFT: f32 = 0.0;
/// How many figures a place has at its full size ([`PLACE_SIZE`]): **one
/// with more is drawn smaller, as wide as the ring round the badge's gem**
/// ([`RING`]; since 2026-12-06, the coordinator's call on a checker's
/// finding, "100" across the whole badge: three were drawn at full size
/// until then, "100" 0.69 of the badge across, nearly to the laurels' tips;
/// "1" and "25" keep their scale, two figures a little wider than the
/// ring, 0.43 to 0.46 of the badge, as they were).
const PLACE_DIGITS: usize = 2;
/// How wide the gold ring round the gem of the Top 100's badge is at its
/// widest, as a share of the badge (`top100_blank.png`: from 59 to 135 of
/// its 192 across): how wide a place of more than [`PLACE_DIGITS`] figures
/// is drawn. Hajun's own "100" on his `top100.png` is as wide (56 to 135).
const RING: f32 = 77.0 / 192.0;
/// How far apart Inter's figures are, as a share of the size they are
/// drawn at: each is as wide as the next (`tnum`, `font::sized`), 1,328 of
/// the font's 2,048 units; and how far in from either side of that each is
/// drawn, about (from 0.06 to 0.11 of the size). `n` of them are drawn
/// `n * FIGURE - 2 * FIGURE_IN` of their size across.
const FIGURE: f32 = 1328.0 / 2048.0;
const FIGURE_IN: f32 = 0.08;

/// The plate after a game: how long it is up, in seconds; how far down from
/// the top of the screen it stands, and while you search for a game (the
/// bar being there), how far; how tall it is, its badge, its words.
const TOAST_SECS: f32 = 5.0;
const TOAST_DOWN: f32 = 5.2;
const TOAST_DOWN_SEARCHING: f32 = 13.6;
const TOAST_HEIGHT: f32 = 8.0;
/// (And with where your team came on it, a line more.)
const TOAST_HEIGHT_PLACED: f32 = 11.6;
const TOAST_BADGE: f32 = 7.0;
const TOAST_GAME: f32 = 2.2;
const TOAST_SAID: f32 = 2.9;

/// Whether a season that ends while the app is open is said across the
/// screen ([`say_season`]). Mine: nobody asked for it, and without it a
/// title would come with no word said; one line to turn off.
const SAYS_SEASON: bool = true;
/// How long those words are up, in seconds.
const SEASON_SECS: f32 = 5.0;

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Ranked>().add_systems(Update, (watch, hear, toast, say_season).chain());
}

/// Where you stand in every game, as the server last said; each game's
/// board as it was last sent; and what games did to you that is still to
/// be shown ([`toast`]).
#[derive(Resource, Default)]
pub(crate) struct Ranked {
    pub(crate) standings: Option<Standings>,
    pub(crate) boards: HashMap<Minigame, Board>,
    /// (With each, where your team came in it, if the server said that of
    /// a game you had left: [`Ranked::placed`].)
    news: VecDeque<(Change, Option<u8>)>,
    /// Where your team came in a game of Bridge Wars you had left before
    /// its end, as the server has just said ([`rank::Tell::Placed`]): to
    /// go on the plate with what that game did to your rank, which is the
    /// next thing it says.
    placed: Option<rank::Placed>,
    /// How many games of yours the server has said it rated since the app
    /// opened ([`rank::Tell::Changed`]): each one over, a game you left
    /// before its end too, whose prize comes just after (`coins`).
    pub(crate) rated: u32,
    /// The latest season the server has said it is since the app opened,
    /// kept while the device is offline too (a phone lets go of the server
    /// whenever its app is put away): for knowing a season has ended
    /// since ([`turned`]).
    seen: Option<u16>,
    /// A season that has ended since, and the titles it gave you: still to
    /// be said ([`say_season`]).
    turned: Option<(u16, Vec<Title>)>,
}

impl Ranked {
    /// Where you stand in `game`, if the server has said.
    pub(crate) fn standing(&self, game: Minigame) -> Option<&Standing> {
        self.standings.as_ref()?.games.iter().find(|standing| standing.game == game)
    }

    /// The season now: as the server said, or by this device's clock.
    pub(crate) fn season(&self, now: u64) -> Season {
        self.standings.as_ref().map_or_else(|| rank::season_at(now), |standings| standings.season)
    }

    /// The tier of the last season's title you have in `game`: its badge
    /// is shown greyed while you place again.
    fn last_tier(&self, game: Minigame) -> Option<Tier> {
        let titles = &self.standings.as_ref()?.titles;
        titles.iter().filter(|title| title.game == game).max_by_key(|title| title.season).map(|title| title.tier)
    }
}

/// Seconds since 1970, by this device's clock.
pub(crate) fn unix_now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs())
}

/// `tier`'s badge, Hajun's picture of it.
pub(crate) fn badge(tier: Tier) -> &'static str {
    match tier {
        Tier::Bronze => "badges/bronze.png",
        Tier::Silver => "badges/silver.png",
        Tier::Gold => "badges/gold.png",
        Tier::Platinum => "badges/platinum.png",
        Tier::Diamond => "badges/diamond.png",
        Tier::Master => "badges/master.png",
        Tier::Grandmaster => "badges/grandmaster.png",
    }
}

/// `tier`'s badge, a small copy, for a row of the board.
pub(crate) fn small_badge(tier: Tier) -> &'static str {
    match tier {
        Tier::Bronze => "badges/small/bronze.png",
        Tier::Silver => "badges/small/silver.png",
        Tier::Gold => "badges/small/gold.png",
        Tier::Platinum => "badges/small/platinum.png",
        Tier::Diamond => "badges/small/diamond.png",
        Tier::Master => "badges/small/master.png",
        Tier::Grandmaster => "badges/small/grandmaster.png",
    }
}

/// How big `place` is written on a Top 100 badge `badge` across, and how
/// far over the badge's middle its middle stands (both shares of the short
/// side, as `badge` is): [`PLACE_SIZE`] and [`PLACE_LIFT`] of the badge,
/// whatever its size; a place of more than [`PLACE_DIGITS`] figures
/// smaller, so as to be as wide as the ring round the gem ([`RING`]).
pub(crate) fn place_on(badge: f32, place: u16) -> (f32, f32) {
    let figures = place.to_string().len();
    let size = if figures <= PLACE_DIGITS {
        PLACE_SIZE
    } else {
        PLACE_SIZE.min(RING / (figures as f32 * FIGURE - 2.0 * FIGURE_IN))
    };
    (badge * size, badge * PLACE_LIFT)
}

/// `place` written over a Top 100 badge (`badge`, its node, `across` shares
/// of the short side), on its gem, as big and as high as [`place_on`] has
/// it for a badge of that size: white in a black stroke, as the number on
/// Hajun's `top100.png` is (since later on 2026-11-30: the board's rows
/// first, `leaderboard`, Hajun: "the number on top of the top100 icon need
/// a black stroke so that it looks similar to top100.png"; and then the
/// selector's card, `games`, Hajun: "put the black stroke on the selector's
/// top 100 number too"; a soft shadow under it until then). Bevy draws no
/// stroke round words, so it is eight copies of them round them in the
/// stroke's colour (`colours.rank.stroke`), [`PLACE_STROKE`] of their size
/// off, as round the coins' "+400" (`coins`), and the white over them. The
/// badge's node has to stand its children in its middle.
pub(crate) fn stroked_place(commands: &mut Commands, badge: Entity, place: u16, across: f32) {
    let colours = ui().colours.rank;
    let said = place.to_string();
    let (size, lift) = place_on(across, place);
    let words = commands
        .spawn((
            ChildOf(badge),
            // (The badge stands the words in its middle with whatever room
            // is asked for round them, so room of twice the lift under
            // them puts their middle the lift over the badge's.)
            Node {
                margin: UiRect::bottom(Val::VMin(lift * 2.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let off = size * PLACE_STROKE;
    for step in 0..8 {
        let way = Vec2::from_angle(step as f32 * TAU / 8.0) * off;
        commands.spawn((
            ChildOf(words),
            window::words(said.clone(), size, colours.stroke),
            Node {
                position_type: PositionType::Absolute,
                left: Val::ZERO,
                top: Val::ZERO,
                ..default()
            },
            UiTransform::from_translation(Val2::new(Val::VMin(way.x), Val::VMin(way.y))),
        ));
    }
    commands.spawn((ChildOf(words), window::words(said, size, colours.words)));
}

/// The Top 100's badge with nothing written on it, for a place to be
/// written over, and a small copy.
pub(crate) const TOP_BADGE: &str = "badges/top100_blank.png";
pub(crate) const SMALL_TOP_BADGE: &str = "badges/small/top100_blank.png";

/// What `tier` is called, as the file has it.
pub(crate) fn tier_name(tier: Tier) -> String {
    let ui = ui();
    let words = &ui.words.rank;
    match tier {
        Tier::Bronze => words.bronze.clone(),
        Tier::Silver => words.silver.clone(),
        Tier::Gold => words.gold.clone(),
        Tier::Platinum => words.platinum.clone(),
        Tier::Diamond => words.diamond.clone(),
        Tier::Master => words.master.clone(),
        Tier::Grandmaster => words.grandmaster.clone(),
    }
}

/// The colour of a season's title plate of `tier`, or a Top 100's.
pub(crate) fn plate_colour(tier: Tier, top: bool) -> Color {
    let colours = ui().colours.rank;
    if top {
        return colours.top;
    }
    match tier {
        Tier::Bronze => colours.bronze,
        Tier::Silver => colours.silver,
        Tier::Gold => colours.gold,
        Tier::Platinum => colours.platinum,
        Tier::Diamond => colours.diamond,
        Tier::Master => colours.master,
        Tier::Grandmaster => colours.grandmaster,
    }
}

/// What a game's card shows of where you stand in it (`games`): the words
/// over the badge, the badge (and a Top 100 place to write on it), whether
/// it is greyed, what is under it, the smaller, fainter line under that
/// (since 2026-12-03, Hajun: "where it says SR. right below it i want a
/// smaller greyish text that says ("50 more to Diamond") so it shows how
/// much more sr u need for the next rank"; since 2026-12-06 how far you
/// are over your tier's line instead, where the next is a long way, and
/// in the Top 100 the place over yours: [`under_words`]; none offline),
/// and your group's average under that.
#[derive(Clone, PartialEq, Debug)]
pub(crate) struct Shown {
    pub(crate) heading: String,
    pub(crate) badge: &'static str,
    pub(crate) place: Option<u16>,
    pub(crate) greyed: bool,
    pub(crate) under: String,
    pub(crate) more: Option<String>,
    pub(crate) group: Option<String>,
}

/// The line under the SR on a card, in the file's words: "120 more to
/// Silver" within half a band of the tier over yours, and "110 above
/// Platinum" further off (Hajun, 2026-12-05: "show up to 125 more to next
/// rank, and if its more than that, it will instead show how much you are
/// above previous rank"); in the Top 100, "10 more to Top 1", and for the
/// first "10 above Top 2" (his, the same day). The rule is
/// `roundtown_net::rank::Under`, both sides'.
pub(crate) fn under_words(under: Under) -> String {
    let ui = ui();
    let words = &ui.words.rank;
    let top = |place: u16| fill(&words.top, &[("place", place.to_string().as_str())]);
    let (line, sr, what) = match under {
        Under::MoreTo(sr, tier) => (&words.more_to, sr, tier_name(tier)),
        Under::Above(sr, tier) => (&words.above, sr, tier_name(tier)),
        Under::MoreToTop(sr, place) => (&words.more_to, sr, top(place)),
        Under::AboveTop(sr, place) => (&words.above, sr, top(place)),
    };
    fill(line, &[("sr", sr.to_string().as_str()), ("tier", what.as_str())])
}

/// What `game`'s card shows, `online` or not: offline, Bronze's badge
/// greyed and that nothing is rated; online, your tier and SR, or, in the
/// Top 100, your place in it ("Top 2", since 2026-12-06; Hajun: "when u are
/// in top 100, instead of saying Top 100, put ur actual rank like "Top
/// 2""; "Top 100" for everyone in it until then), and the place again on
/// its badge. **Bronze and its SR before any game**
/// (since later on 2026-11-30; Hajun: "i dont like that at first your rank
/// starts at unranked. it should atleast visually start at bronze"), and
/// until the server has said, where until then it was "Unranked" over
/// Bronze's badge, last season's greyed, and the placements played.
pub(crate) fn shown(ranked: &Ranked, game: Minigame, online: bool) -> Shown {
    let ui = ui();
    let words = &ui.words.rank;
    if !online {
        return Shown {
            heading: words.unranked.clone(),
            badge: badge(Tier::Bronze),
            place: None,
            greyed: true,
            under: words.offline.clone(),
            more: None,
            group: None,
        };
    }
    let standing = ranked.standing(game);
    let group = standing.and_then(|standing| standing.group).map(|sr| fill(&words.group, &[("sr", sr.to_string().as_str())]));
    let sr = standing.and_then(|standing| standing.sr).unwrap_or(START_SR);
    let top = standing.and_then(|standing| standing.top);
    Shown {
        heading: top.map_or_else(|| tier_name(Tier::of(sr)), |place| fill(&words.top, &[("place", place.to_string().as_str())])),
        badge: if top.is_some() { TOP_BADGE } else { badge(Tier::of(sr)) },
        place: top,
        greyed: false,
        under: fill(&words.sr, &[("sr", sr.to_string().as_str())]),
        more: Some(under_words(standing.map_or_else(|| rank::under_sr(sr), Standing::under))),
        group,
    }
}

/// When the season ends, as the selector says it along its bottom: in so
/// many days, a day, hours, or soon.
pub(crate) fn season_ends(season: &Season, now: u64) -> String {
    let ui = ui();
    let words = &ui.words.rank;
    let left = season.ends.saturating_sub(now);
    let days = left / rank::DAY;
    let hours = left / 3600;
    if days >= 2 {
        fill(&words.ends_days, &[("count", days.to_string().as_str())])
    } else if days == 1 {
        words.ends_day.clone()
    } else if hours >= 1 {
        fill(&words.ends_hours, &[("count", hours.to_string().as_str())])
    } else {
        words.ends_soon.clone()
    }
}

/// The season that has ended, and the titles it gave you, if `now`, where
/// the server says you stand, is of a later season than the last it said
/// (`seen`): the one just before `now`'s, whichever others went by
/// meanwhile. None at the first thing it says since the app opened.
fn turned(seen: Option<u16>, now: &Standings) -> Option<(u16, Vec<Title>)> {
    let over = now.season.number.checked_sub(1)?;
    (seen? < now.season.number).then(|| (over, now.titles.iter().filter(|title| title.season == over).copied().collect()))
}

/// What is said across the screen of season `over`, ended, which gave you
/// `titles`: a line over a line. The title itself when it gave one, how
/// many when more, and with none (you played nothing in it) the season
/// begun.
fn season_said(over: u16, titles: &[Title]) -> (String, String) {
    let ui = ui();
    let words = &ui.words.rank;
    let caption = fill(&words.season_over, &[("season", over.to_string().as_str())]);
    let line = match titles {
        [] => fill(&words.season_begun, &[("season", over.saturating_add(1).to_string().as_str())]),
        [title] => fill(&words.season_title, &[("title", crate::profile::words(rank::Worn::Season(*title)).as_str())]),
        many => fill(&words.season_titles, &[("count", many.len().to_string().as_str())]),
    };
    (caption, line)
}

/// What a game did, said on the plate after it: up or down a tier, or the
/// SR moved and by how much; and whether it went the better way, the worse,
/// or neither. (A placement played, and placed in a tier, until later on
/// 2026-11-30, when the placements went.)
pub(crate) fn said_of(change: &Change) -> (String, Option<bool>) {
    let ui = ui();
    let words = &ui.words.rank;
    let sr = change.after.or(change.before).unwrap_or(START_SR);
    let tier = tier_name(Tier::of(sr));
    let sr_words = sr.to_string();
    let pairs = [("tier", tier.as_str()), ("sr", sr_words.as_str())];
    if change.promoted {
        return (fill(&words.promoted, &pairs), Some(true));
    }
    if change.demoted {
        return (fill(&words.demoted, &pairs), Some(false));
    }
    let delta = format!("{:+}", change.delta);
    let said = fill(&words.changed, &[("sr", sr_words.as_str()), ("delta", delta.as_str())]);
    (said, Some(change.delta >= 0))
}

/// Asks the server where you stand as the device comes online, and forgets
/// it all offline.
fn watch(online: Res<Online>, mut was: Local<bool>, mut ranked: ResMut<Ranked>, mut asks: MessageWriter<Ask>) {
    let now = online.is();
    if now == *was {
        return;
    }
    *was = now;
    if now {
        asks.write(Ask::Rank(rank::Ask::Watch));
        // And where your side came in each game rated (since 2026-12-03,
        // `arena::out`: "Your team placed 3rd!"): a server from before
        // drops it.
        asks.write(Ask::Rank(rank::Ask::Places));
    } else if ranked.standings.is_some() || !ranked.boards.is_empty() {
        ranked.standings = None;
        ranked.boards.clear();
    }
}

/// What the server says of ranks.
fn hear(mut tells: MessageReader<Tell>, mut ranked: ResMut<Ranked>) {
    for tell in tells.read() {
        let Tell::Rank(said) = tell else {
            continue;
        };
        match said {
            rank::Tell::Mine(standings) => {
                if let Some(over) = turned(ranked.seen, standings) {
                    info!("season {} is over: {} titles of it", over.0, over.1.len());
                    ranked.turned = Some(over);
                }
                if ranked.seen.is_none_or(|seen| seen < standings.season.number) {
                    ranked.seen = Some(standings.season.number);
                }
                if ranked.standings.as_ref() != Some(standings) {
                    ranked.standings = Some(standings.clone());
                }
            }
            rank::Tell::Changed(change) => {
                info!("{:?} rated: {:?} -> {:?} ({:+})", change.game, change.before, change.after, change.delta);
                let place = ranked.placed.take().filter(|placed| placed.game == change.game).map(|placed| placed.place);
                ranked.news.push_back((*change, place));
                ranked.rated = ranked.rated.wrapping_add(1);
            }
            rank::Tell::Board(board) => {
                ranked.boards.insert(board.game, board.clone());
            }
            // Where your team came in a game of Bridge Wars you had left
            // before its end: on the plate, with what the game did to your
            // rank. Of the game on your screen it is the game's own to say
            // (`arena::out`), and no other game has teams to say it of.
            rank::Tell::Placed(placed) => {
                if placed.left && placed.game == Minigame::BridgeWars {
                    info!("Bridge Wars, left before its end: your team came {}", placed.place);
                    ranked.placed = Some(*placed);
                }
            }
            // The titles everyone in your channel wears: the name tags'
            // (`profile::hear`).
            rank::Tell::Wears(_) => {}
        }
    }
}

/// A season that ended while the app was open, said across the screen once
/// you are in the town with nothing else up, as a game's headlines are:
/// "Season 1 is over!" over the title it gave you, both in gold **with a
/// dark stroke round them** (`hud::announce_stroked`, as Last Stand's are
/// on its sand): the town's ground round your plot is as light as the
/// gold by day, and the plain headline's gold line could hardly be read
/// on it (seen in a hidden run, 2026-12-06). Does nothing while there is
/// none to say.
fn say_season(me: Query<&Venue, With<Player>>, up: Res<DialogUp>, mut ranked: ResMut<Ranked>, mut commands: Commands) {
    if ranked.turned.is_none() {
        return;
    }
    let in_town = me.single().is_ok_and(|&here| here == Venue::Town);
    if !in_town || up.0 {
        return;
    }
    let Some((over, titles)) = ranked.turned.take() else {
        return;
    };
    if !SAYS_SEASON {
        return;
    }
    let (caption, line) = season_said(over, &titles);
    crate::hud::announce_stroked(&mut commands, &format!("{caption}\n{line}"), crate::hud::CAPTION, SEASON_SECS);
}

/// The plate up after a game, and how long it has been.
#[derive(Component)]
struct Toast(f32);

/// What a game did, shown on a plate top centre once you are back in the
/// town with nothing else up, one game at a time ([`TOAST_SECS`] each);
/// below the bar while you search for the next.
#[allow(clippy::too_many_arguments)]
fn toast(
    time: Res<Time>,
    changed: Res<UiChanged>,
    me: Query<&Venue, With<Player>>,
    up: Res<DialogUp>,
    searching: Res<Searching>,
    assets: Res<AssetServer>,
    mut ranked: ResMut<Ranked>,
    mut toasts: Query<(Entity, &mut Toast)>,
    mut commands: Commands,
) {
    let dt = time.delta_secs();
    for (plate, mut toast) in &mut toasts {
        toast.0 += dt;
        if toast.0 >= TOAST_SECS || (changed.is_changed() && !changed.is_added()) {
            commands.entity(plate).despawn();
        }
    }
    if !toasts.is_empty() || ranked.news.is_empty() {
        return;
    }
    let in_town = me.single().is_ok_and(|&here| here == Venue::Town);
    if !in_town || up.0 {
        return;
    }
    let Some((change, place)) = ranked.news.pop_front() else {
        return;
    };
    spawn_toast(&mut commands, &assets, &change, place, searching.on());
}

/// The plate that says what `change` did: the badge you have now on its
/// left, the game's name over what it did; and between the two where your
/// team came (`place`, from 0), of a game you had left before its end.
fn spawn_toast(commands: &mut Commands, assets: &AssetServer, change: &Change, place: Option<u8>, searching: bool) {
    let ui = ui();
    let colours = ui.colours.rank;
    let (said, better) = said_of(change);
    let tint = match better {
        Some(true) if change.delta > 0 || change.promoted || change.before.is_none() => colours.up,
        Some(false) => colours.down,
        _ => colours.words,
    };
    let tier = change.after.map(Tier::of);
    let row = commands
        .spawn((
            Toast(0.0),
            Node {
                position_type: PositionType::Absolute,
                top: Val::VMin(if searching { TOAST_DOWN_SEARCHING } else { TOAST_DOWN }),
                left: Val::ZERO,
                right: Val::ZERO,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    // A press on it is its own, and opens the game selector (`games`):
    // everything on it lets the press through to it.
    let plate = commands
        .spawn((
            ChildOf(row),
            games::Opens,
            TakesPress,
            Button,
            Node {
                height: Val::VMin(if place.is_some() { TOAST_HEIGHT_PLACED } else { TOAST_HEIGHT }),
                align_items: AlignItems::Center,
                column_gap: Val::VMin(1.2),
                padding: UiRect::new(Val::VMin(1.2), Val::VMin(2.6), Val::ZERO, Val::ZERO),
                border_radius: BorderRadius::all(Val::VMin(1.0)),
                ..default()
            },
            BackgroundColor(colours.plate),
        ))
        .id();
    commands.spawn((
        ChildOf(plate),
        ImageNode::new(assets.load(badge(tier.unwrap_or(Tier::Bronze)))),
        Node {
            width: Val::VMin(TOAST_BADGE),
            height: Val::VMin(TOAST_BADGE),
            ..default()
        },
        Pickable::IGNORE,
    ));
    let words = |text: String, size: f32, colour: Color| {
        (
            Text::new(text),
            crate::font::sized(size),
            TextColor(colour),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        )
    };
    let lines = commands
        .spawn((
            ChildOf(plate),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::VMin(0.2),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.spawn((ChildOf(lines), words(games::name_of(change.game), TOAST_GAME, colours.soft)));
    if let Some(place) = place {
        commands.spawn((ChildOf(lines), words(crate::arena::placed_line(place), TOAST_SAID, colours.words)));
    }
    commands.spawn((ChildOf(lines), words(said, TOAST_SAID, tint)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_season_that_ends_while_the_app_is_open_is_said_with_the_title_it_gave() {
        let title = |season, game, tier, top| Title { season, game, tier, top };
        let knock_off = title(1, Minigame::KnockOff, Tier::Gold, None);
        let wars = title(1, Minigame::BridgeWars, Tier::Master, Some(2));
        let standings = |number: u16, titles: Vec<Title>| Standings {
            season: Season {
                number,
                begins: rank::season_ends(number.saturating_sub(1)),
                ends: rank::season_ends(number),
            },
            games: Vec::new(),
            titles,
        };
        // The first thing the server says since the app opened ends
        // nothing; nor does the same season said again, nor an earlier.
        assert_eq!(turned(None, &standings(2, vec![knock_off])), None);
        assert_eq!(turned(Some(2), &standings(2, vec![knock_off])), None);
        assert_eq!(turned(Some(3), &standings(2, vec![knock_off])), None);
        assert_eq!(turned(Some(1), &standings(1, Vec::new())), None);
        // A later one: the season before it is over, with what it gave.
        assert_eq!(turned(Some(1), &standings(2, vec![knock_off, wars])), Some((1, vec![knock_off, wars])));
        // Away over several: the last of them, and its titles alone.
        let later = title(3, Minigame::KnockOff, Tier::Silver, None);
        assert_eq!(turned(Some(1), &standings(4, vec![knock_off, later])), Some((3, vec![later])));
        assert_eq!(turned(Some(1), &standings(3, vec![knock_off])), Some((2, Vec::new())));
        // Said in the file's words: the title, how many, or the season
        // begun for whoever played nothing of the one over.
        assert_eq!(season_said(1, &[knock_off]), ("Season 1 is over!".to_string(), "New title: S1 Gold Knock Off".to_string()));
        assert_eq!(season_said(1, &[wars]).1, "New title: S1 Top 2 Bridge Wars");
        assert_eq!(season_said(1, &[knock_off, wars]).1, "2 new titles on your profile");
        assert_eq!(season_said(7, &[]), ("Season 7 is over!".to_string(), "Season 8 has begun".to_string()));
    }

    fn standing(game: Minigame, sr: Option<u16>, placing: u8, top: Option<u16>, group: Option<u16>) -> Standing {
        Standing {
            game,
            sr,
            placing,
            games: 0,
            top,
            group,
            above: None,
            below: None,
        }
    }

    #[test]
    fn the_place_on_a_top_100_badge_is_as_big_for_the_badge_and_as_high_on_it_whatever_its_size() {
        // Hajun, 2026-12-05: "the rank number on top of the top 100 icon
        // need to be same size and same location regardless of the icon
        // size - i think the small icon in the minigame leaderboard the text
        // size looks right". The board's badge and its number, as they
        // were; the selector's, the same share of its own.
        let (board, selector) = (5.6, 16.0);
        let (size, lift) = place_on(board, 7);
        assert!((size - 2.2).abs() < 1e-5, "{size}");
        let (big, big_lift) = place_on(selector, 7);
        assert!((big / selector - size / board).abs() < 1e-6 && (big - 6.2857).abs() < 1e-3, "{big}");
        assert!((big_lift / selector - lift / board).abs() < 1e-6);
        // "just move very slightly down a bit": lower than the twentieth of
        // the badge over its middle the board had it at, and never under
        // the middle, which is where his own picture has it.
        assert!((0.0..0.05).contains(&PLACE_LIFT));
        // One and two figures are one size, as they were; three or more,
        // "100" and your own row far down a board, as wide as the ring
        // round the gem (the coordinator's, 2026-12-06: "cap the number's
        // width at the ring's, so "1" and "25" keep their scale and "100"
        // shrinks inside the ring"), on a badge of any size alike.
        for place in [1, 9, 25, 99] {
            assert_eq!(place_on(board, place), (size, lift), "{place}");
        }
        for place in [100, 999, 1000, u16::MAX] {
            let (small, small_lift) = place_on(board, place);
            let across = place.to_string().len() as f32 * FIGURE - 2.0 * FIGURE_IN;
            assert!((small * across - board * RING).abs() < 1e-4 && small_lift == lift, "{place}: {small}");
            let (big, _) = place_on(selector, place);
            assert!((big / selector - small / board).abs() < 1e-6, "{place}");
        }
        // "100" at not quite three fifths of the size of "25".
        let (hundred, _) = place_on(board, 100);
        assert!((hundred / size - 0.572).abs() < 0.005, "{}", hundred / size);
        // The ring is a little narrower than two figures at full size are,
        // which keep their size all the same; three would be far wider.
        let two = (2.0 * FIGURE - 2.0 * FIGURE_IN) * PLACE_SIZE;
        assert!(RING < two && two < RING * 1.15, "{two}");
        assert!((3.0 * FIGURE - 2.0 * FIGURE_IN) * PLACE_SIZE > RING * 1.7);
    }

    #[test]
    fn a_card_shows_your_tier_and_sr_from_bronze_or_your_top_100_place_as_hajun_drew_them() {
        let now = 1_796_040_000;
        let mut ranked = Ranked::default();
        // Offline: nothing rated.
        let offline = shown(&ranked, Minigame::BridgeWars, false);
        assert!(offline.greyed && offline.place.is_none());
        // Online before the server has said, or before any game: Bronze,
        // where everyone begins (no placements since later on 2026-11-30).
        let new = shown(&ranked, Minigame::BridgeWars, true);
        assert_eq!((new.heading.as_str(), new.badge, new.under.as_str(), new.greyed), ("Bronze", "badges/bronze.png", "600 SR", false));
        ranked.standings = Some(Standings {
            season: rank::season_at(now),
            games: vec![
                standing(Minigame::BridgeWars, Some(1120), 5, None, Some(1020)),
                standing(Minigame::KnockOff, Some(1641), 5, None, None),
                standing(Minigame::HouseBuilder, None, 0, None, None),
                standing(Minigame::BlendIn, Some(2300), 5, Some(12), None),
            ],
            titles: Vec::new(),
        });
        let gold = shown(&ranked, Minigame::BridgeWars, true);
        assert_eq!((gold.heading.as_str(), gold.badge, gold.under.as_str()), ("Gold", "badges/gold.png", "1120 SR"));
        assert_eq!(gold.group.as_deref(), Some("(Group: 1020 SR)"));
        // Under the SR, how much more the tier over yours wants (Hajun,
        // 2026-12-03: "("50 more to Diamond")") within half a band of it,
        // and further off how far over your own tier's line you are (his,
        // 2026-12-05: "like "110 above Platinum""); from the first, before
        // any game, what Silver wants; nothing offline.
        assert_eq!(gold.more.as_deref(), Some("120 above Gold"));
        assert_eq!(new.more.as_deref(), Some("150 more to Silver"));
        assert_eq!(shown(&ranked, Minigame::KnockOff, true).more.as_deref(), Some("109 more to Master"));
        assert_eq!(offline.more, None);
        let diamond = shown(&ranked, Minigame::KnockOff, true);
        assert_eq!((diamond.heading.as_str(), diamond.under.as_str(), diamond.group), ("Diamond", "1641 SR", None));
        let fresh = shown(&ranked, Minigame::HouseBuilder, true);
        assert_eq!((fresh.heading.as_str(), fresh.badge, fresh.under.as_str(), fresh.greyed), ("Bronze", "badges/bronze.png", "600 SR", false));
        // In the Top 100: your place over the badge and on it (his,
        // 2026-12-05: "instead of saying Top 100, put ur actual rank like
        // "Top 2""). With nothing said of who is over or under you (alone
        // in it, or a server from before): your tier's line.
        let top = shown(&ranked, Minigame::BlendIn, true);
        assert_eq!((top.heading.as_str(), top.badge, top.place), ("Top 12", TOP_BADGE, Some(12)));
        assert_eq!(top.more.as_deref(), Some("300 above Grandmaster"));
        // With them said: how much more to the place over yours ("10 more
        // to Top 1"), and for the first how far ahead of the second ("10
        // above Top 2").
        let mut placed = |top: u16, above: Option<u16>, below: Option<u16>| {
            let standings = ranked.standings.as_mut().unwrap();
            standings.games[3] = Standing {
                above,
                below,
                ..standing(Minigame::BlendIn, Some(2300), 5, Some(top), None)
            };
            let card = shown(&ranked, Minigame::BlendIn, true);
            (card.heading, card.place, card.more.expect("a line"))
        };
        assert_eq!(placed(2, Some(2310), Some(2250)), ("Top 2".to_string(), Some(2), "10 more to Top 1".to_string()));
        assert_eq!(placed(1, None, Some(2290)), ("Top 1".to_string(), Some(1), "10 above Top 2".to_string()));
        assert_eq!(placed(100, Some(2345), None), ("Top 100".to_string(), Some(100), "45 more to Top 99".to_string()));
        assert_eq!(placed(1, None, None).2, "300 above Grandmaster");
        // A new season: Bronze again, whatever last season's was.
        ranked.standings.as_mut().unwrap().titles.push(Title {
            season: 1,
            game: Minigame::HouseBuilder,
            tier: Tier::Platinum,
            top: None,
        });
        let again = shown(&ranked, Minigame::HouseBuilder, true);
        assert_eq!((again.badge, again.greyed), ("badges/bronze.png", false));
    }

    #[test]
    fn what_a_game_did_is_said_as_the_plan_has_it() {
        let change = |before: Option<u16>, after: Option<u16>, placing: u8, delta: i16, promoted: bool, demoted: bool| Change {
            game: Minigame::KnockOff,
            before,
            after,
            placing,
            delta,
            promoted,
            demoted,
        };
        assert_eq!(said_of(&change(Some(600), Some(760), 0, 160, true, false)), ("Promoted to Silver! 760 SR".to_string(), Some(true)));
        assert_eq!(said_of(&change(Some(760), Some(877), 0, 117, false, false)), ("877 SR (+117)".to_string(), Some(true)));
        assert_eq!(said_of(&change(Some(1245), Some(1253), 5, 8, true, false)), ("Promoted to Platinum! 1253 SR".to_string(), Some(true)));
        assert_eq!(said_of(&change(Some(1003), Some(995), 5, -8, false, true)), ("Down to Silver. 995 SR".to_string(), Some(false)));
        assert_eq!(said_of(&change(Some(1120), Some(1135), 5, 15, false, false)), ("1135 SR (+15)".to_string(), Some(true)));
        assert_eq!(said_of(&change(Some(1135), Some(1130), 5, -5, false, false)), ("1130 SR (-5)".to_string(), Some(false)));
        // The season's end, by the day, then hours: a season is three
        // days (since 2026-12-06), so "3 days" as it begins, "2 days" a
        // moment in and for a day, a day of "1 day", then hours.
        let season = rank::season_at(rank::season_ends(1) + 50);
        assert_eq!((season.number, season.ends - season.begins), (2, 3 * rank::DAY));
        assert_eq!(season_ends(&season, season.begins), "Season ends in 3 days");
        assert_eq!(season_ends(&season, season.begins + 50), "Season ends in 2 days");
        assert_eq!(season_ends(&season, season.ends - 2 * rank::DAY), "Season ends in 2 days");
        assert_eq!(season_ends(&season, season.ends - rank::DAY - 100), "Season ends in 1 day");
        assert_eq!(season_ends(&season, season.ends - rank::DAY + 1), "Season ends in 23 hours");
        assert_eq!(season_ends(&season, season.ends - 3 * 3600 - 5), "Season ends in 3 hours");
        assert_eq!(season_ends(&season, season.ends - 60), "Season ends soon");
        // In the moment it turns, before the server has said the next, and
        // on a device whose clock is ahead of the server's: soon, still.
        assert_eq!(season_ends(&season, season.ends), "Season ends soon");
        assert_eq!(season_ends(&season, season.ends + 600), "Season ends soon");
        // Every badge there is, for the APK's assets.
        for tier in Tier::ALL {
            assert!(std::path::Path::new("assets").join(badge(tier)).exists(), "{tier:?}");
            assert!(std::path::Path::new("assets").join(small_badge(tier)).exists(), "{tier:?}");
        }
        assert!(std::path::Path::new("assets").join(TOP_BADGE).exists());
        assert!(std::path::Path::new("assets").join(SMALL_TOP_BADGE).exists());
    }
}
