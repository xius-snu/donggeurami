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

use std::collections::{HashMap, VecDeque};
use std::f32::consts::TAU;
use std::time::{SystemTime, UNIX_EPOCH};

use bevy::prelude::*;
use roundtown_net::rank::{self, Board, Change, START_SR, Season, Standing, Standings, Tier};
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

pub(crate) fn plugin(app: &mut App) {
    app.init_resource::<Ranked>().add_systems(Update, (watch, hear, toast).chain());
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

/// `place` written over a Top 100 badge (`badge`, its node), `size` big
/// and `lift` over its middle (shares of the short side), on its gem: white
/// in a black stroke, as the number on Hajun's `top100.png` is (since later
/// on 2026-11-30: the board's rows first, `leaderboard`, Hajun: "the number
/// on top of the top100 icon need a black stroke so that it looks similar
/// to top100.png"; and then the selector's card, `games`, Hajun: "put the
/// black stroke on the selector's top 100 number too"; a soft shadow under
/// it until then). Bevy draws no stroke round words, so it is eight copies
/// of them round them in the stroke's colour (`colours.rank.stroke`),
/// [`PLACE_STROKE`] of their size off, as round the coins' "+400"
/// (`coins`), and the white over them.
pub(crate) fn stroked_place(commands: &mut Commands, badge: Entity, place: u16, size: f32, lift: f32) {
    let colours = ui().colours.rank;
    let said = place.to_string();
    let words = commands
        .spawn((
            ChildOf(badge),
            Node {
                margin: UiRect::bottom(Val::VMin(lift)),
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
/// it is greyed, what is under it, how much more SR the tier over yours
/// wants under that (since 2026-12-03, Hajun: "where it says SR. right
/// below it i want a smaller greyish text that says ("50 more to Diamond")
/// so it shows how much more sr u need for the next rank"; none at the
/// highest, nor offline), and your group's average under that.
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

/// What `game`'s card shows, `online` or not: offline, Bronze's badge
/// greyed and that nothing is rated; online, your tier and SR, or "Top 100"
/// and your place on its badge. **Bronze and its SR before any game**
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
        heading: if top.is_some() { words.top.clone() } else { tier_name(Tier::of(sr)) },
        badge: if top.is_some() { TOP_BADGE } else { badge(Tier::of(sr)) },
        place: top,
        greyed: false,
        under: fill(&words.sr, &[("sr", sr.to_string().as_str())]),
        more: rank::more_to(sr).map(|(more, next)| fill(&words.more_to, &[("sr", more.to_string().as_str()), ("tier", tier_name(next).as_str())])),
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
    use roundtown_net::rank::Title;

    fn standing(game: Minigame, sr: Option<u16>, placing: u8, top: Option<u16>, group: Option<u16>) -> Standing {
        Standing {
            game,
            sr,
            placing,
            games: 0,
            top,
            group,
        }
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
        // 2026-12-03: "("50 more to Diamond")"); from the first, before any
        // game; none at the highest, whatever the Top 100 place, nor
        // offline.
        assert_eq!(gold.more.as_deref(), Some("130 more to Platinum"));
        assert_eq!(new.more.as_deref(), Some("150 more to Silver"));
        assert_eq!(shown(&ranked, Minigame::KnockOff, true).more.as_deref(), Some("109 more to Master"));
        assert_eq!(shown(&ranked, Minigame::BlendIn, true).more, None);
        assert_eq!(offline.more, None);
        let diamond = shown(&ranked, Minigame::KnockOff, true);
        assert_eq!((diamond.heading.as_str(), diamond.under.as_str(), diamond.group), ("Diamond", "1641 SR", None));
        let fresh = shown(&ranked, Minigame::HouseBuilder, true);
        assert_eq!((fresh.heading.as_str(), fresh.badge, fresh.under.as_str(), fresh.greyed), ("Bronze", "badges/bronze.png", "600 SR", false));
        let top = shown(&ranked, Minigame::BlendIn, true);
        assert_eq!((top.heading.as_str(), top.badge, top.place), ("Top 100", TOP_BADGE, Some(12)));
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
        // The season's end, by the day, then hours.
        let season = rank::season_at(1_796_040_000);
        assert_eq!(season_ends(&season, season.ends - 5 * rank::DAY - 100), "Season ends in 5 days");
        assert_eq!(season_ends(&season, season.ends - rank::DAY - 100), "Season ends in 1 day");
        assert_eq!(season_ends(&season, season.ends - 3 * 3600 - 5), "Season ends in 3 hours");
        assert_eq!(season_ends(&season, season.ends - 60), "Season ends soon");
        // Every badge there is, for the APK's assets.
        for tier in Tier::ALL {
            assert!(std::path::Path::new("assets").join(badge(tier)).exists(), "{tier:?}");
            assert!(std::path::Path::new("assets").join(small_badge(tier)).exists(), "{tier:?}");
        }
        assert!(std::path::Path::new("assets").join(TOP_BADGE).exists());
        assert!(std::path::Path::new("assets").join(SMALL_TOP_BADGE).exists());
    }
}
