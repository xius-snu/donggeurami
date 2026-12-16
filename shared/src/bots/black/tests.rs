//! Each decision of the computer's players about the Black Market's
//! things, shown two ways (since 2026-12-13): **its spread**, that over
//! many throws one bot does it soon, another late and another not at all;
//! and **its good sense**, that none does what no player would, and a
//! good one hardly ever what a poor one sometimes does.

use std::sync::Arc;

use super::super::*;
use super::*;
use crate::bridge_wars::Lying;
use crate::bridge_wars::black::Stock;
use crate::bridge_wars::{Lob, Mint, Outfits, at_a_shop, sold_at};
use crate::nav::Grid;
use crate::{Kit, Purse};

// The tests of each part of what Hajun asked on 2026-12-14, a file to each
// (`black/tests/`).
mod car;
mod fight;
mod stall;
mod summons;
// And of the stall by the game as it stands (2026-12-15).
mod situations;
// And of combos, one thing used for another after it (2026-12-16).
mod combos;

/// The seat every test's bot sits in: team 1, its teammate in seat 1, and
/// everyone in seats 0, 2, 3, 4, 6 and 7 of another team.
const SEAT: usize = 5;
const MATE: usize = 1;
const FRAME: f32 = 1.0 / 60.0;

/// Round land `radius` across from its middle at the origin, its top 0.25
/// m up, `region`'s.
fn land(radius: f32, region: Region) -> Nav {
    let side = ((radius + 4.0) * 4.0) as usize;
    let mut grid = Grid::blank(side, side, Vec2::splat(-(radius + 4.0)));
    for row in 0..side {
        for column in 0..side {
            let away = grid.centre_of(column, row).length();
            if away <= radius {
                grid.set(column, row, Some(0.25), away <= radius - 0.5, Some(region));
            }
        }
    }
    grid.place_land(region, Vec2::ZERO);
    Nav::new(Arc::new(grid))
}

/// Two round lands 5 m across from their middles, one at the origin and
/// one `apart` to its east, with nothing between them.
fn two_lands(apart: f32) -> Nav {
    let mut grid = Grid::blank(160, 80, Vec2::new(-10.0, -10.0));
    for row in 0..80 {
        for column in 0..160 {
            let at = grid.centre_of(column, row);
            let (near, far) = (at.length(), at.distance(Vec2::new(apart, 0.0)));
            if near <= 5.0 {
                grid.set(column, row, Some(0.25), near <= 4.5, Some(Region::Team(1)));
            } else if far <= 5.0 {
                grid.set(column, row, Some(0.25), far <= 4.5, Some(Region::Middle));
            }
        }
    }
    grid.place_land(Region::Team(1), Vec2::ZERO);
    grid.place_land(Region::Middle, Vec2::new(apart, 0.0));
    Nav::new(Arc::new(grid))
}

/// Everything a bot sees, for a test to fill in.
struct Scene {
    nav: Nav,
    outfits: Outfits,
    mint: Mint,
    seen: Vec<Seen>,
    purses: [Purse; ARENA_SEATS],
    anchors: [f32; ARENA_TEAMS],
    sentries: Vec<Placed>,
    units: Vec<Unit>,
    pulses: Vec<Pulse>,
    now: f32,
}

impl Scene {
    fn new(nav: Nav) -> Self {
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        Self {
            nav,
            outfits,
            mint: Mint::new(ArenaMap::Town, 0.0, &mut || 0.5),
            seen: vec![Seen::default(); ARENA_SEATS],
            purses: [[0; 5]; ARENA_SEATS],
            anchors: [120.0; ARENA_TEAMS],
            sentries: Vec::new(),
            units: Vec::new(),
            pulses: Vec::new(),
            now: 100.0,
        }
    }

    /// Someone standing `at`, whole, in `seat`.
    fn stand(&mut self, seat: usize, at: Vec2) -> &mut Seen {
        let level = self.nav.ground(at).unwrap_or(0.25);
        self.seen[seat] = Seen {
            at: Vec3::new(at.x, level, at.y),
            alive: true,
            in_play: true,
            health: 1.0,
            ..Seen::default()
        };
        &mut self.seen[seat]
    }

    /// The bot's own seat, as it stands.
    fn me(&mut self, bot: &Bot) {
        self.seen[SEAT] = Seen {
            at: bot.body.at,
            alive: true,
            in_play: true,
            health: self.seen[SEAT].health.max(if self.seen[SEAT].alive { 0.0 } else { 1.0 }),
            ..Seen::default()
        };
    }

    /// `count` of `kind` on the buttons of whoever is in `seat`.
    fn give(&mut self, seat: usize, kind: Utility, count: u8) {
        self.outfits.kits[seat] = self.outfits.kits[seat].holding(kind, count);
    }

    /// A unit of `kind`, whoever is in `owner`'s, standing `at`: its
    /// number.
    fn unit(&mut self, kind: UnitKind, owner: usize, at: Vec2) -> u32 {
        let id = self.units.len() as u32 + 1;
        let at = Vec3::new(at.x, 0.25, at.y);
        self.units.push(Unit {
            id,
            kind,
            owner: owner as u8,
            body: Body::standing(at, 0.0),
            was: at,
            health: 60.0,
            full: 60.0,
            reel: 0.0,
            lying: Lying::default(),
            until: 0.0,
            unseen: false,
            giant: false,
            last_hit: None,
            ends: None,
            lasts: None,
        });
        id
    }

    /// A sentry of whoever is in `by`, standing `at`.
    fn sentry(&mut self, by: usize, at: Vec2) {
        let foot = Vec3::new(at.x, 0.25, at.y);
        self.sentries.push(Placed {
            id: self.sentries.len() as u32 + 1,
            by: by as u8,
            lob: Lob { from: foot, to: foot, age: 9.0 },
            standing: true,
            health: 50.0,
            reload: 0.0,
            hurt: 0.0,
        });
    }

    fn view(&self) -> View<'_> {
        View {
            elapsed: self.now,
            nav: &self.nav,
            seats: &self.seen,
            purses: &self.purses,
            outfits: &self.outfits,
            mint: &self.mint,
            anchors: self.anchors,
            sticks: &[],
            traffic: None,
            snares: &[],
            sentries: &self.sentries,
            stock: self.outfits.stock,
            units: &self.units,
            pulses: &self.pulses,
        }
    }
}

/// `who`, playing as well as `competence`, standing `at` facing east,
/// taken out of its squad as a frame takes it.
fn cast(seed: u64, who: &str, at: Vec2, competence: f32) -> (Squad, Bot) {
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    squad.seat_at(SEAT, Vec3::new(at.x, 0.25, at.y), -std::f32::consts::FRAC_PI_2, competence);
    assert!(squad.cast(SEAT, who), "nobody is called {who}");
    let bot = squad.bots[SEAT].take().expect("seated");
    (squad, bot)
}

/// A scene on `nav` with `who` in it `at`, seen by itself.
fn set(nav: Nav, seed: u64, who: &str, at: Vec2, competence: f32) -> (Scene, Squad, Bot) {
    let (squad, bot) = cast(seed, who, at, competence);
    let mut scene = Scene::new(nav);
    scene.me(&bot);
    (scene, squad, bot)
}

/// How long until `each` gives something, a frame at a time for `secs` at
/// the most: when, and what.
fn within<T>(scene: &mut Scene, secs: f32, mut each: impl FnMut(&mut Scene) -> Option<T>) -> Option<(f32, T)> {
    let from = scene.now;
    while scene.now - from < secs {
        scene.now += FRAME;
        if let Some(got) = each(scene) {
            return Some((scene.now - from, got));
        }
    }
    None
}

/// Over `seeds` throws, the times `each` gave for those that gave one.
fn times(seeds: u64, mut each: impl FnMut(u64) -> Option<f32>) -> Vec<f32> {
    (0..seeds).filter_map(|seed| each(seed)).collect()
}

/// That the times are spread: not all within `apart` of each other.
fn spread(times: &[f32], apart: f32) -> bool {
    let (low, high) = times.iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(low, high), time| (low.min(*time), high.max(*time)));
    high - low > apart
}

const EVERYONE: [&str; 16] = [
    "ESTP", "ESFP", "ENTJ", "ENTP", "ENFJ", "ENFP", "ESTJ", "ESFJ", "INTJ", "INTP", "INFJ", "INFP", "ISTJ", "ISFJ", "ISTP", "ISFP",
];

// ------------------------------------------------------------------ buying

/// Hajun's sixteen kinds each lean to the nine their own way: no two
/// alike, none to all nine, every one to a few; and every one of the nine
/// is somebody's.
#[test]
fn no_two_kinds_lean_to_the_nine_alike_and_none_to_all() {
    for (index, persona) in PERSONAS.iter().enumerate() {
        let black = &persona.carries[9..];
        assert!(black.iter().any(|leaning| *leaning == 0.0), "{} carries all nine", persona.name);
        assert!(black.iter().filter(|leaning| **leaning >= 0.2).count() >= 3, "{} leans to too few", persona.name);
        for other in &PERSONAS[index + 1..] {
            assert_ne!(black, &other.carries[9..], "{} and {} lean alike", persona.name, other.name);
        }
    }
    for (place, kind) in Utility::BLACK.iter().enumerate() {
        let keen = PERSONAS.iter().filter(|persona| persona.carries[9 + place] >= 0.5).count();
        assert!(keen >= 2, "{kind:?} is hardly anybody's: {keen}");
    }
    // Who each is: a raider's knight and slam, a keeper's grip, a
    // schemer's car and EMP, a sneak's dart.
    let leaning = |who: &str, kind: Utility| PERSONAS.iter().find(|persona| persona.name == who).expect("one of them").carries[9 + place(kind)];
    assert!(leaning("ESTJ", Utility::Knight) > leaning("ISTP", Utility::Knight));
    assert!(leaning("ISTP", Utility::Slam) > leaning("ISFJ", Utility::Slam));
    assert!(leaning("ISFJ", Utility::Grip) > leaning("ESTP", Utility::Grip));
    assert!(leaning("INTP", Utility::RcBomb) > leaning("ISTJ", Utility::RcBomb));
    assert!(leaning("INTJ", Utility::Emp) > leaning("ENFP", Utility::Emp));
    assert!(leaning("INFP", Utility::Dart) > leaning("ESTJ", Utility::Dart));
}

/// What a bot means to buy at the stall is of the game's four alone, on
/// three buttons at the most (two until 2026-12-14), and thrown: the same
/// kind in the same game means to buy nothing in one life, one thing in
/// another, two in a third and three in a fourth, and most lives something
/// (since 2026-12-14, Hajun: "make them buy black market items (right now
/// they rarely do)"; `stall::wished_buttons`); and what it keeps back for
/// the Aura Sword is anything from nothing to the sword's whole price.
#[test]
fn a_wish_is_of_the_games_four_and_thrown_each_life() {
    let stock = [Utility::Slam, Utility::Dart, Utility::Knight, Utility::LuckyBox];
    let mut sizes = [0usize; 4];
    let mut kept = [0usize; 5];
    for who in EVERYONE {
        for seed in 0..60 {
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            scene.outfits.stock = Some(Stock::of(&stock));
            let room = squad.black_room(&mut bot, &scene.view());
            let wish = bot.black.wish().to_vec();
            let buttons: usize = wish.iter().map(|&(kind, many)| if kind == Utility::LuckyBox { usize::from(many) } else { 1 }).sum();
            assert!(buttons <= 3 && room >= crate::UTILITY_SLOTS - buttons, "{who} wants {wish:?}");
            for &(kind, many) in &wish {
                assert!(stock.contains(&kind), "{who} wants {kind:?}, which is not sold");
                assert!((1..=crate::bridge_wars::most_held(kind).max(1)).contains(&many), "{who} wants {many} of {kind:?}");
                assert!(bot.persona.carries[9 + place(kind)] > 0.0, "{who} does not lean to {kind:?}");
            }
            sizes[wish.len()] += 1;
            kept[usize::from(bot.black.keeps)] += 1;
            // Once a life: thrown again only in the next.
            squad.black_room(&mut bot, &scene.view());
            assert_eq!(bot.black.wish(), wish.as_slice());
        }
    }
    // (Of 960 lives, nothing in 100 or more and two things in 12 or more
    // until 2026-12-14; since then nothing in under a third of them.)
    assert!(
        (20..320).contains(&sizes[0]) && sizes[1] >= 100 && sizes[2] >= 100 && sizes[3] >= 12,
        "nothing, one thing, two and three: {sizes:?}"
    );
    assert!(kept.iter().all(|count| *count >= 40), "from none of the sword's price to all of it: {kept:?}");
}

/// With all eight sold in every game (since 2026-12-15, Hajun: "ok lets
/// change it so every game all 8 items are sold."; `black::ALL_SOLD`), a
/// wish is of any of the eight, nothing in it counting on four: each of
/// them wished in some lives, by kinds that lean to it, on three buttons
/// at the most as before, and the Lucky Box, not sold, by nobody. Of the
/// 960 lives (a middling player's, as written) 96 wish nothing, 384 one
/// thing, 290 two and 190 three, 1.60 things a life, where the same lives
/// with four thrown for each wished 109, 434, 321 and 96, 1.42 a life: more
/// of them have something they lean to sold. Each of the eight is wished
/// in 119 to 226 of them (of four thrown, in 145 to 208 of the 470 to 490
/// whose stall sold it). (Those were the sixteen kinds each over the same
/// sixty seeds, and so the same sixty throws of the dice: since later on
/// 2026-12-15 each kind has sixty of its own, and the threes are judged by
/// what 9,600 lives of each kind's own seeds give, below.)
#[test]
fn a_wish_is_of_all_eight_when_the_stall_sells_all_eight() {
    let stock = crate::bridge_wars::black::every();
    assert_eq!(stock.len(), 8);
    let mut sizes = [0usize; 4];
    let mut wished = [0usize; 9];
    for (index, who) in EVERYONE.into_iter().enumerate() {
        for seed in 0..60 {
            let seed = seed + 60 * index as u64;
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            scene.outfits.stock = Some(stock);
            // (Its teammate in play beside it, since later on 2026-12-15:
            // one out of the game rules the Lifeline out, `situations`.)
            scene.stand(MATE, Vec2::new(2.0, 0.0));
            let room = squad.black_room(&mut bot, &scene.view());
            let wish = bot.black.wish().to_vec();
            assert!(wish.len() <= 3 && room >= crate::UTILITY_SLOTS - wish.len(), "{who} wants {wish:?}");
            for &(kind, many) in &wish {
                assert!(stock.contains(&kind), "{who} wants {kind:?}, which is not sold");
                assert!((1..=crate::bridge_wars::most_held(kind).max(1)).contains(&many), "{who} wants {many} of {kind:?}");
                assert!(bot.persona.carries[9 + place(kind)] > 0.0, "{who} does not lean to {kind:?}");
                wished[place(kind)] += 1;
            }
            sizes[wish.len()] += 1;
        }
    }
    println!("of 960 lives with all eight sold, nothing, one thing, two and three: {sizes:?}; each of the nine wished: {wished:?}");
    // (Three things in 100 or more until later on 2026-12-15, which the
    // same sixty throws for all sixteen kinds gave as 190 by their luck:
    // over 9,600 lives, sixteen kinds each over 600 seeds of their own,
    // three things are wished in 97 of each 960 as the stall was, and in
    // 89 since what the game calls for weighs what is wished
    // (`situations`); and nothing in 107 and 96, one in 411 and 397, two in
    // 345 and 378.)
    assert!((40..200).contains(&sizes[0]) && sizes[1] >= 200 && sizes[2] >= 150 && sizes[3] >= 50, "nothing, one thing, two and three: {sizes:?}");
    for kind in stock.iter() {
        assert!(!joined(*kind) || wished[place(*kind)] >= 60, "{kind:?} wished in {} lives of 960", wished[place(*kind)]);
    }
    assert_eq!(wished[place(Utility::LuckyBox)], 0);
}

/// With a way to the stall, a bot keeps a button for each thing it means
/// to buy there and has not yet, and fills the rest at its island's stand
/// as it always did; in a game whose bots are told to keep from the stall
/// ([`Squad::shun_the_stall`]), nobody means to buy anything.
#[test]
fn buttons_are_kept_for_the_stall_while_there_is_a_way_to_it() {
    let nav = Nav::arena(ArenaMap::Mars);
    let near = nav.nearest_walkable(nav.layout().black_market + Vec2::new(0.0, 8.0)).expect("land");
    let stock = [Utility::Slam, Utility::Dart, Utility::Knight, Utility::LuckyBox];
    let mut kept = 0;
    for seed in 0..40 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Mars), seed, who, near, 0.8);
        scene.outfits.stock = Some(Stock::of(&stock));
        let room = squad.black_room(&mut bot, &scene.view());
        let wish = bot.black.wish().to_vec();
        let buttons: usize = wish.iter().map(|&(kind, many)| if kind == Utility::LuckyBox { usize::from(many) } else { 1 }).sum();
        assert_eq!(room, crate::UTILITY_SLOTS - buttons, "{who} keeps the wrong buttons for {wish:?}");
        kept += buttons;
        // Each bought, its button is its own and no longer kept.
        for &(kind, many) in &wish {
            scene.give(SEAT, kind, many);
        }
        assert!(wish.iter().any(|(kind, _)| *kind == Utility::LuckyBox) || squad.black_room(&mut bot, &scene.view()) == crate::UTILITY_SLOTS);
        // Told to keep from the stall: nothing.
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Mars), seed, who, near, 0.8);
        scene.outfits.stock = Some(Stock::of(&stock));
        squad.shun_the_stall();
        assert_eq!(squad.black_room(&mut bot, &scene.view()), crate::UTILITY_SLOTS);
        assert!(bot.black.wish().is_empty());
    }
    assert!(kept >= 20, "buttons kept in 40 lives: {kept}");
}

/// The better a bot plays the more it carries of the stall's, as of
/// everything else.
#[test]
fn a_better_bot_means_to_buy_more_at_the_stall() {
    let stock = [Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip];
    let wished = |competence: f32| -> usize {
        EVERYONE
            .iter()
            .flat_map(|who| (0..40).map(move |seed| (*who, seed)))
            .map(|(who, seed)| {
                let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, competence);
                scene.outfits.stock = Some(Stock::of(&stock));
                // (Its teammate in play beside it: as above.)
                scene.stand(MATE, Vec2::new(2.0, 0.0));
                squad.black_room(&mut bot, &scene.view());
                bot.black.wish().len()
            })
            .sum()
    };
    let (bronze, master) = (wished(0.0), wished(1.0));
    assert!(master as f32 > bronze as f32 * 1.4, "Bronze {bronze}, Grandmaster {master}");
    assert!(bronze > 60, "Bronze buys there too: {bronze}");
}

/// In a game whose stall sells nothing, or before the bot is told what it
/// sells, nothing is wished and none of these dice are thrown.
#[test]
fn with_no_stall_nothing_is_wished_and_nothing_thrown() {
    let (scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 3, "ESTP", Vec2::ZERO, 0.5);
    let before = squad.black_dice.0;
    assert_eq!(squad.black_room(&mut bot, &scene.view()), crate::UTILITY_SLOTS);
    assert_eq!(squad.black_pull(&bot, &scene.view()), 0.0);
    let mut offers = Vec::new();
    squad.black_offers(&mut bot, &scene.view(), true, &mut offers);
    assert!(offers.is_empty() && bot.black.wish().is_empty());
    assert_eq!(squad.black_dice.0, before, "dice were thrown for a stall that sells nothing");
}

/// On both of Hajun's maps there is somewhere to stand at the stall where
/// it sells, on the stall's own land, with a way to it from the amethyst
/// pad beside it.
#[test]
fn the_stall_has_somewhere_to_stand_on_both_maps() {
    for (map, region) in [(ArenaMap::Town, Region::Core), (ArenaMap::Mars, Region::Middle)] {
        let nav = Nav::arena(map);
        let layout = nav.layout();
        let pad = nav.nearest_walkable(layout.amethyst_pads[MIDDLE_PAD]).expect("the pad is on land");
        let mut squad = Squad::new(1, Skill::MODERATE, map);
        let stand = squad.black_stand(&nav, pad).unwrap_or_else(|| panic!("{map:?}: no way from the pad to the stall"));
        assert_eq!(nav.grid().region(stand), Some(region), "{map:?}");
        // Wherever a bot stops, a step short of it, the stall still sells.
        for turn in 0..8 {
            let stopped = stand + Vec2::from_angle(turn as f32 * std::f32::consts::FRAC_PI_4) * 1.2;
            assert!(at_a_shop(layout, stopped, sold_at(Ware::Utility(Utility::Dart))), "{map:?}: {stopped} is too far from the stall");
        }
        // And none from a team's island, with nothing built.
        assert_eq!(squad.black_stand(&nav, nav.heart(Region::Team(0))).is_some(), nav.connected(nav.heart(Region::Team(0)), stand), "{map:?}");
    }
}

/// With something it means to buy and the amethyst for it, a bot near the
/// stall goes over and buys it, each in its own time; without the
/// amethyst it never asks; nor while it keeps what it has for the Aura
/// Sword.
#[test]
fn a_bot_buys_at_the_stall_what_it_means_to_and_can_pay_for() {
    let dart = crate::bridge_wars::price(Ware::Utility(Utility::Dart), &Kit::default(), &crate::Upgrades::default()).map_or(1, |(_, cost)| cost);
    let buys = |seed: u64, amethyst: u16, keeps: u16| -> Option<f32> {
        let nav = Nav::arena(ArenaMap::Mars);
        let stall = nav.layout().black_market;
        let from = nav.nearest_walkable(stall + Vec2::new(0.0, 9.0)).expect("the middle is land");
        let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Mars);
        let level = nav.ground(from).expect("ground");
        squad.seat(SEAT, Vec3::new(from.x, level, from.y), 0.0);
        let mut scene = Scene::new(nav);
        scene.outfits.stock = Some(Stock::of(&[Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip]));
        // (Its teammate at home, since later on 2026-12-15: with its island
        // unwatched the game calls for a Knight, which may take the Dart's
        // place at the stall; here the game calls for nothing,
        // `situations`.)
        let home = scene.nav.heart(Region::Team(1));
        scene.stand(MATE, home);
        // (In what the stall is paid in: skulls since 2026-12-15.)
        scene.purses[SEAT][super::stall::paid_in().index()] = amethyst;
        {
            let bot = squad.bots[SEAT].as_mut().expect("seated");
            bot.black.wished = true;
            bot.black.wish = vec![(Utility::Dart, 2)];
            bot.black.keeps = keeps;
        }
        let mut asked = false;
        let bought = within(&mut scene, 25.0, |scene| {
            let body = squad.bot(SEAT).expect("seated").body;
            scene.seen[SEAT] = Seen { at: body.at, alive: true, in_play: true, health: 1.0, ..Seen::default() };
            let order = squad.step(SEAT, &scene.view(), FRAME);
            let ware = order.buy?;
            asked = true;
            assert_eq!(ware, Ware::Utility(Utility::Dart), "it buys what it meant to");
            let at = squad.bot(SEAT).expect("seated").body.at.xz();
            assert!(at_a_shop(scene.nav.layout(), at, sold_at(ware)), "asked for {at} from the stall");
            let mut purse = scene.purses[SEAT];
            let sold = scene.outfits.buy(SEAT, ware, &mut purse);
            scene.purses[SEAT] = purse;
            sold.then(|| squad.bought(SEAT, ware, scene.now))
        });
        let kept = if super::stall::paid_in() == Item::Amethyst { keeps } else { 0 };
        assert!(amethyst >= dart + kept || !asked, "asked with nothing to pay with");
        bought.map(|(when, ())| when)
    };
    let paid = times(24, |seed| buys(seed, dart + 2, 0));
    assert!(paid.len() >= 20, "bought in {} games of 24", paid.len());
    assert!(spread(&paid, 1.0), "each in its own time: {paid:?}");
    assert!(times(12, |seed| buys(seed, 0, 0)).is_empty(), "bought with nothing");
    if super::stall::paid_in() == Item::Amethyst {
        assert!(times(12, |seed| buys(seed, 3, 4)).is_empty(), "bought with the sword's amethyst");
    } else {
        // Skulls are nothing of the sword's: kept back or not, it buys.
        assert!(times(12, |seed| buys(seed, dart + 2, 4)).len() >= 10, "skulls kept for the sword");
    }
}

/// What a bot means to buy at the stall has it the keener on the middle's
/// amethyst, by a little, thrown; and it goes to the stall from far off
/// only as one that is out for amethyst anyway.
#[test]
fn what_it_means_to_buy_draws_it_to_the_middle() {
    let nav = Nav::arena(ArenaMap::Mars);
    let stall = nav.layout().black_market;
    let near = nav.nearest_walkable(stall + Vec2::new(0.0, 8.0)).expect("land");
    let mut pulls = Vec::new();
    for seed in 0..40 {
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Mars), seed, "ISTP", near, 0.5);
        scene.outfits.stock = Some(Stock::of(&[Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip]));
        bot.black.wished = true;
        bot.black.wish = vec![(Utility::Slam, 1)];
        // Not yet paid for: the pull alone, and no going to the stall.
        pulls.push(squad.black_pull(&bot, &scene.view()));
        let mut offers = Vec::new();
        squad.black_offers(&mut bot, &scene.view(), true, &mut offers);
        assert!(offers.is_empty(), "to the stall with nothing to pay with");
        // Paid for, and near: across to it, whatever it is about.
        let slam = crate::bridge_wars::price(Ware::Utility(Utility::Slam), &Kit::default(), &crate::Upgrades::default()).map_or(2, |(_, cost)| cost);
        scene.purses[SEAT][super::stall::paid_in().index()] = slam;
        squad.black_offers(&mut bot, &scene.view(), false, &mut offers);
        assert!(matches!(offers.as_slice(), [(score, Goal::Shop(Ware::Utility(Utility::Slam)))] if *score >= 0.68), "{offers:?}");
        // Holding it, nothing more is wanted.
        scene.give(SEAT, Utility::Slam, 1);
        assert_eq!(squad.black_pull(&bot, &scene.view()), 0.0);
    }
    assert!(pulls.iter().all(|pull| (PULL.0..=PULL.1).contains(pull)) && spread(&pulls, 0.03), "{pulls:?}");
}

/// A Lucky Box is opened so long after it is bought, by the throw, and
/// never while the bot is being hit.
#[test]
fn a_lucky_box_is_opened_after_a_while_and_not_while_it_is_hit() {
    let opened = |seed: u64, hit: bool| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, "ENFP", Vec2::ZERO, 0.5);
        scene.give(SEAT, Utility::LuckyBox, 1);
        within(&mut scene, 14.0, |scene| {
            if hit {
                bot.hurt_at = scene.now - 0.2;
            }
            let mut order = Order::default();
            squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
            matches!(order.black, Some(Use::LuckyBox { slot: 0 })).then_some(())
        })
        .map(|(when, ())| when)
    };
    let calm = times(40, |seed| opened(seed, false));
    assert_eq!(calm.len(), 40, "every box is opened");
    assert!(calm.iter().all(|when| (BOX_AFTER.0..=BOX_AFTER.1 + 0.1).contains(when)), "{calm:?}");
    assert!(spread(&calm, 3.0), "each in its own time: {calm:?}");
    assert!(times(40, |seed| opened(seed, true)).is_empty(), "opened while being hit");
}

/// A use that is refused (the thing still on its button a frame later) is
/// not asked for again for a few seconds.
#[test]
fn a_use_refused_is_left_be_a_while() {
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 1, "INTJ", Vec2::ZERO, 1.0);
    scene.give(SEAT, Utility::Emp, 1);
    scene.sentry(0, Vec2::new(5.0, 0.0));
    let mut asked = Vec::new();
    within(&mut scene, 30.0, |scene| -> Option<()> {
        let mut order = Order::default();
        squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
        if order.black == Some(Use::Emp) {
            asked.push(scene.now);
        }
        None
    });
    assert!(asked.len() >= 2, "it asks again in the end: {asked:?}");
    assert!(asked.windows(2).all(|pair| pair[1] - pair[0] >= REFUSED.0), "asked again at once: {asked:?}");
}

// ------------------------------------------------------------------- using

/// The frames of `secs` seconds in which `each` gives a use: when the
/// first came, if any did.
fn used(scene: &mut Scene, secs: f32, mut each: impl FnMut(&Scene) -> Option<Use>) -> Option<(f32, Use)> {
    within(scene, secs, |scene| each(scene))
}

/// A Ground Slam goes onto two who stand together, each bot in its own
/// time, and comes down between them; onto one alone a fighter goes far
/// oftener than a keeper; and it never comes down where there is no
/// ground.
#[test]
fn a_slam_goes_onto_a_group_and_never_onto_nothing() {
    let slams_from = |seed: u64, who: &str, from: Vec2, foes: &[Vec2], secs: f32| -> Option<(f32, Use)> {
        let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Team(1)), seed, who, from, 0.3);
        for (index, at) in foes.iter().enumerate() {
            scene.stand([0, 2, 3][index], *at);
        }
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.slam(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
    };
    let slams = |seed: u64, who: &str, foes: &[Vec2], secs: f32| slams_from(seed, who, Vec2::new(-4.0, 0.0), foes, secs);
    let pair = [Vec2::new(2.0, 0.6), Vec2::new(2.6, -0.8)];
    let onto: Vec<(f32, Use)> = (0..40).filter_map(|seed| slams(seed, "ENTJ", &pair, 6.0)).collect();
    assert!(onto.len() >= 34, "onto two together in {} of 40", onto.len());
    assert!(spread(&onto.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 1.0));
    for (_, slam) in &onto {
        let Use::Slam { heading, far } = *slam else { panic!("{slam:?}") };
        let to = Vec2::new(-4.0, 0.0) + ahead(heading) * far;
        assert!(pair.iter().all(|foe| foe.distance(to) < SLAM_RADIUS), "it comes down at {to}, not on them");
        assert!((SLAM_NEAREST..=SLAM_FURTHEST).contains(&far));
    }
    // One alone, whole, with nobody by to follow it up: a fighter's now
    // and then, hardly a keeper's.
    let alone = [Vec2::new(2.0, 0.0)];
    let fighter = (0..40).filter(|seed| slams(*seed, "ISTP", &alone, 8.0).is_some()).count();
    let keeper = (0..40).filter(|seed| slams(*seed, "ISFJ", &alone, 8.0).is_some()).count();
    assert!(fighter > keeper + 8 && (12..=36).contains(&fighter), "the fighter {fighter}, the keeper {keeper}");
    // Out past the shore, over nothing: never.
    let over = [Vec2::new(0.0, 13.5), Vec2::new(0.6, 14.0)];
    assert!((0..40).all(|seed| slams_from(seed, "ENTJ", Vec2::new(0.0, 7.0), &over, 6.0).is_none()), "a slam onto no ground");
    // Nor at anyone lying flat already.
    let flat = (0..20).all(|seed| {
        let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Team(1)), seed, "ENTJ", Vec2::new(-4.0, 0.0), 0.6);
        scene.stand(0, pair[0]).flat = true;
        scene.stand(2, pair[1]).flat = true;
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.slam(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .is_none()
    });
    assert!(flat, "a slam onto people lying flat");
}

/// Cut off on planks with no land it can get to, a bot with a Ground Slam
/// goes across the hole to land that is in a slam's reach; and one that
/// is not cut off does not.
#[test]
fn a_slam_takes_a_cut_off_bot_across_the_hole() {
    let across = |seed: u64, marooned: bool| -> Option<Use> {
        let (mut scene, mut squad, mut bot) = set(two_lands(13.0), seed, "ISTJ", Vec2::new(3.5, 0.0), 0.5);
        bot.marooned = marooned.then_some(scene.now);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 3.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.slam(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(_, slam)| slam)
    };
    for seed in 0..20 {
        let Some(Use::Slam { heading, far }) = across(seed, true) else { panic!("seed {seed}: it stays cut off") };
        let nav = two_lands(13.0);
        let to = Vec2::new(3.5, 0.0) + ahead(heading) * far;
        assert_eq!(nav.grid().region(to), Some(Region::Middle), "seed {seed}: it comes down at {to}");
        assert!(nav.stays_at(to));
        assert!(across(seed, false).is_none(), "seed {seed}: across a hole with a way round");
    }
}

/// A Sleep Dart is thrown at whoever is after a bot that is getting away,
/// each in its own time and along the line to them; never at someone
/// lying down already; and at someone a blow from dead only by a poor
/// player, hardly ever by a good one.
#[test]
fn a_dart_is_for_getting_away_and_not_for_the_dying() {
    let darts = |seed: u64, competence: f32, fix: &dyn Fn(&mut Scene, &mut Bot), secs: f32| -> Option<(f32, Use)> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, "INFP", Vec2::ZERO, competence);
        fix(&mut scene, &mut bot);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.dart(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
    };
    let chased = |scene: &mut Scene, bot: &mut Bot| {
        scene.stand(0, Vec2::new(5.0, 3.0));
        bot.goal = Goal::Retreat;
    };
    let thrown: Vec<(f32, Use)> = (0..40).filter_map(|seed| darts(seed, 0.9, &chased, 4.0)).collect();
    assert!(thrown.len() >= 36, "thrown in {} of 40", thrown.len());
    assert!(spread(&thrown.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.8));
    let straight = heading(Vec2::new(5.0, 3.0));
    for (_, dart) in &thrown {
        let Use::Dart { heading } = *dart else { panic!("{dart:?}") };
        assert!((heading - straight).abs() < 0.08, "a good player's dart goes {heading}, they are {straight}");
    }
    // A poor player's is off by more, some of them by enough to miss.
    let poor: Vec<f32> = (0..40)
        .filter_map(|seed| darts(seed, 0.0, &chased, 6.0))
        .map(|(_, dart)| match dart {
            Use::Dart { heading } => (heading - straight).abs(),
            other => panic!("{other:?}"),
        })
        .collect();
    assert!(poor.iter().any(|off| *off > 0.05) && poor.iter().any(|off| *off < 0.02), "{poor:?}");
    // Laying its bridge with someone coming at it: thrown too; with
    // nothing on and someone merely about, not.
    let laying = |scene: &mut Scene, _: &mut Bot| {
        scene.stand(0, Vec2::new(5.0, 3.0));
        scene.seen[SEAT].health = 0.25;
    };
    let idle = |scene: &mut Scene, _: &mut Bot| {
        scene.stand(0, Vec2::new(9.0, 3.0));
    };
    assert!((0..40).filter(|seed| darts(*seed, 0.9, &laying, 4.0).is_some()).count() >= 30, "hurt, with someone on it");
    assert!((0..40).all(|seed| darts(seed, 0.9, &idle, 4.0).is_none()), "a dart at someone merely about");
    // Lying down already: never.
    let down = |scene: &mut Scene, bot: &mut Bot| {
        scene.stand(0, Vec2::new(5.0, 3.0)).flat = true;
        bot.goal = Goal::Retreat;
    };
    assert!((0..40).all(|seed| darts(seed, 0.0, &down, 4.0).is_none()), "a dart at someone lying down");
    // A blow from dead, in its reach, in a fight it is losing.
    let dying = |scene: &mut Scene, bot: &mut Bot| {
        scene.stand(0, Vec2::new(2.0, 0.0)).health = 0.05;
        scene.seen[SEAT].health = 0.2;
        bot.foe = Some(0);
    };
    let wasted = |competence: f32| (0..60).filter(|seed| darts(*seed, competence, &dying, 5.0).is_some()).count();
    let (bronze, master) = (wasted(0.0), wasted(1.0));
    assert!(bronze >= 15 && master <= 12 && bronze > master * 2, "Bronze wastes {bronze} of 60, Grandmaster {master}");
}

/// An EMP is pressed where another team's sentries stand in its ring, the
/// sooner the more of them; with nothing in the ring a good player all
/// but never presses it, and a poor one now and then.
#[test]
fn an_emp_is_for_what_stands_in_its_ring() {
    let pressed = |seed: u64, who: &str, competence: f32, sentries: &[Vec2], busy: bool, secs: f32| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed, who, Vec2::ZERO, competence);
        for at in sentries {
            scene.sentry(0, *at);
        }
        if busy {
            scene.stand(2, Vec2::new(6.0, 0.0));
            bot.foe = Some(2);
        }
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.emp(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| when)
    };
    let one = times(40, |seed| pressed(seed, "INTJ", 0.8, &[Vec2::new(5.0, 0.0)], false, 8.0));
    let three = times(40, |seed| pressed(seed, "INTJ", 0.8, &[Vec2::new(5.0, 0.0), Vec2::new(-4.0, 3.0), Vec2::new(0.0, -6.0)], false, 8.0));
    assert!(one.len() >= 36 && three.len() == 40, "pressed with one in {} of 40, with three in {}", one.len(), three.len());
    assert!(spread(&one, 1.0), "each in its own time: {one:?}");
    let mean = |times: &[f32]| times.iter().sum::<f32>() / times.len() as f32;
    assert!(mean(&three) < mean(&one) * 0.6, "three are no sooner than one: {} and {}", mean(&three), mean(&one));
    // A sentry out of the ring is nothing in it; nor is its own team's.
    assert!(times(40, |seed| pressed(seed, "INTJ", 1.0, &[Vec2::new(14.0, 0.0)], false, 8.0)).is_empty());
    // With nothing in the ring: in a fight, a poor player's slip.
    let bronze = times(80, |seed| pressed(seed, "INTJ", 0.0, &[], true, 12.0)).len();
    let master = times(80, |seed| pressed(seed, "INTJ", 1.0, &[], true, 12.0)).len();
    assert!((8..=45).contains(&bronze) && master <= 6, "for nothing: Bronze {bronze} of 80, Grandmaster {master}");
    // And with nothing in the ring and nothing on, nobody's.
    assert!(times(40, |seed| pressed(seed, "INTJ", 0.0, &[], false, 12.0)).is_empty());
}

/// A Graveyard is thrown at whoever is at the bot's own anchor (beside the
/// anchor toward them until 2026-12-14), on ground, in a throw's reach;
/// between itself and whoever is after
/// it as it gets away; and with nobody about, not at all.
#[test]
fn a_graveyard_goes_by_the_anchor_or_between_it_and_its_chaser() {
    let nav = Nav::arena(ArenaMap::Town);
    let anchor = nav.layout().anchors[1];
    let inland = (nav.layout().islands[1] - anchor).normalize_or(Vec2::X);
    let stood = nav.nearest_walkable(anchor + inland * 5.0).expect("land by the anchor");
    let raider = nav.nearest_walkable(anchor + inland.perp() * 4.0).expect("land by the anchor");
    let thrown = |seed: u64, fix: &dyn Fn(&mut Scene, &mut Bot)| -> Option<(f32, Use)> {
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, "INFJ", stood, 0.7);
        bot.body.at.y = scene.nav.ground(stood).expect("ground");
        scene.me(&bot);
        fix(&mut scene, &mut bot);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.graveyard(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
    };
    let at_home: Vec<(f32, Use)> = (0..40)
        .filter_map(|seed| {
            thrown(seed, &|scene, _| {
                scene.stand(0, raider);
            })
        })
        .collect();
    assert!(at_home.len() >= 34, "thrown in {} of 40", at_home.len());
    assert!(spread(&at_home.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.8));
    for (_, yard) in &at_home {
        let Use::Graveyard { heading, far } = *yard else { panic!("{yard:?}") };
        let to = stood + ahead(heading) * far;
        // (Beside the anchor, within 3.5 m of it, until 2026-12-14; at
        // whoever raids its base since, Hajun: "defensively when someone
        // raiding ur base".)
        assert!(nav.walkable_at(to) && to.distance(raider) < crate::bridge_wars::black::graveyard::GRAVEYARD_RADIUS, "it goes down at {to}, the raider is at {raider}");
        assert!(to.distance(raider) < to.distance(stood) + 3.0);
    }
    // Getting away: between it and whoever is after it.
    for seed in 0..20 {
        let chaser = nav.nearest_walkable(stood + inland * 7.0).expect("land");
        let fled = thrown(seed, &|scene, bot| {
            scene.stand(0, chaser);
            scene.anchors[1] = 0.0;
            bot.goal = Goal::Retreat;
        });
        if let Some((_, Use::Graveyard { heading, far })) = fled {
            let to = stood + ahead(heading) * far;
            assert!(to.distance(chaser) < stood.distance(chaser) && to.distance(stood) < stood.distance(chaser), "seed {seed}: {to}");
        }
    }
    // Nobody about: none.
    assert!((0..40).all(|seed| thrown(seed, &|_, _| {}).is_none()), "a graveyard with nobody about");
}

/// A Knight is called as a raid comes up to their island with someone of
/// theirs home, each from as far off as it likes; at once, nearly, by one
/// outnumbered at home;
/// never while one lives; and with nobody anywhere about, by a good
/// player not at all.
#[test]
fn a_knight_is_called_for_a_raid_or_when_outnumbered() {
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let home = nav.heart(Region::Team(1));
    let called = |seed: u64, competence: f32, at: Vec2, fix: &dyn Fn(&mut Scene, &mut Bot), secs: f32| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, "ESTJ", at, competence);
        fix(&mut scene, &mut bot);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.knight(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| when)
    };
    // On a raid: by where it is, some call it 30 m out and some do not.
    let theirs = layout.islands[2];
    let out = |far: f32| theirs + (home - theirs).normalize_or(Vec2::X) * (layout.island_radius + far);
    // (Over a bridge, as a raid comes: a Knight comes on ground, and one
    // asked for over the void is refused, since 2026-12-14.)
    let bridge = |scene: &mut Scene| {
        let (from, to) = (out(72.0), out(-1.0));
        let rungs = (from.distance(to) / 1.5).ceil() as u16;
        for index in 0..=rungs {
            scene.nav.hear(1, 0, index, from.lerp(to, f32::from(index) / f32::from(rungs)));
        }
    };
    // (Someone of theirs home: since 2026-12-14 a Knight is not called for
    // a raid on an island with nobody of another team's within 40 m.)
    let raid = |scene: &mut Scene, bot: &mut Bot| {
        bridge(scene);
        scene.stand(2, theirs);
        bot.goal = Goal::Raid(2);
    };
    let void = |_: &mut Scene, bot: &mut Bot| bot.goal = Goal::Raid(2);
    assert!(times(40, |seed| called(seed, 0.5, out(2.0), &void, 8.0)).is_empty(), "a Knight called over the void");
    let near = times(40, |seed| called(seed, 0.5, out(2.0), &raid, 8.0));
    let half = times(40, |seed| called(seed, 0.5, out(22.0), &raid, 8.0));
    let far = times(40, |seed| called(seed, 0.5, out(70.0), &raid, 8.0));
    assert!(near.len() >= 34 && far.is_empty(), "at their shore {} of 40, far off {}", near.len(), far.len());
    assert!((6..=34).contains(&half.len()), "22 m out, some and not all: {}", half.len());
    assert!(spread(&near, 1.5));
    // Outnumbered at home: soon.
    let pressed = |scene: &mut Scene, _: &mut Bot| {
        scene.stand(0, home + Vec2::new(5.0, 0.0));
        scene.stand(2, home + Vec2::new(4.0, 3.0));
    };
    let soon = times(40, |seed| called(seed, 0.5, home, &pressed, 5.0));
    assert!(soon.len() >= 38 && soon.iter().sum::<f32>() / (soon.len() as f32) < 1.5, "{soon:?}");
    // With one living: never.
    let has_one = |scene: &mut Scene, bot: &mut Bot| {
        pressed(scene, bot);
        scene.outfits.kits[SEAT].knight_until = 400;
    };
    assert!(times(40, |seed| called(seed, 0.5, home, &has_one, 5.0)).is_empty(), "a second Knight");
    // Alone at home with nothing on: a good player keeps it.
    assert!(times(40, |seed| called(seed, 1.0, home, &|_, _| {}, 30.0)).len() <= 3, "a Knight for nobody");
}

/// A Giant Potion is drunk going in to fight, with whoever it goes at
/// near and yet far enough off for it to be drunk; never with them on it;
/// and by a good player never alone.
#[test]
fn a_giant_potion_is_drunk_going_in_and_not_alone() {
    // (Out in the middle since 2026-12-14, and away from the very middle's
    // amethyst pad, which the land is round: on its own island someone of
    // another team is an invader, and by the middle's pads someone coming
    // is coming for them, each a case of its own drunk for from further
    // off: `fight::a_giant_is_drunk_at_home_against_an_invader`,
    // `fight::a_giant_is_drunk_holding_the_middle`.)
    let drunk = |seed: u64, competence: f32, foe: Option<Vec2>, secs: f32| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "ESTP", Vec2::new(-10.0, 20.0), competence);
        if let Some(at) = foe {
            scene.stand(0, at);
            bot.foe = Some(0);
        }
        let nerves = squad.nerves(&mut bot);
        within(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.giant(&mut bot, &scene.view(), &facts, &nerves, FRAME).then_some(())
        })
        .map(|(when, ())| when)
    };
    let going_in = times(40, |seed| drunk(seed, 0.5, Some(Vec2::new(-0.5, 20.0)), 5.0));
    assert!(going_in.len() >= 36, "drunk in {} of 40", going_in.len());
    assert!(spread(&going_in, 0.8));
    // 12 m off: near enough for some and not for others (15.5 m until
    // 2026-12-14, when they thought of it from 11 to 20 m off; from 8.5
    // to 15 now).
    let further = times(40, |seed| drunk(seed, 0.5, Some(Vec2::new(2.0, 20.0)), 5.0)).len();
    assert!((6..=34).contains(&further), "12 m off: {further} of 40");
    assert!(times(40, |seed| drunk(seed, 0.5, Some(Vec2::new(5.5, 20.0)), 5.0)).is_empty(), "drunk at someone 15.5 m off");
    assert!(times(40, |seed| drunk(seed, 0.5, Some(Vec2::new(-7.0, 20.0)), 5.0)).is_empty(), "drunk with them on it");
    assert!(times(40, |seed| drunk(seed, 1.0, None, 30.0)).len() <= 3, "a good player's, alone");
    assert!(times(40, |seed| drunk(seed, 0.0, None, 30.0)).len() < 20, "even a poor one mostly keeps it");
    // Nor to get away on.
    let fleeing = (0..40).all(|seed| {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "ESTP", Vec2::new(-10.0, 20.0), 0.5);
        scene.stand(0, Vec2::new(-0.5, 20.0));
        bot.foe = Some(0);
        bot.goal = Goal::Retreat;
        let nerves = squad.nerves(&mut bot);
        within(&mut scene, 5.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.giant(&mut bot, &scene.view(), &facts, &nerves, FRAME).then_some(())
        })
        .is_none()
    });
    assert!(fleeing, "a Giant Potion to run on");
}

/// A Life Grip is for a teammate falling, as fast as the bot is; for one
/// lying flat with another team on them; never with no ground in front of
/// the bot to put them on, and never to where more of the other teams
/// stand than where they are. (Not played since 2026-12-15, when it
/// became the Lifeline, `grip::LIFELINE`: what it did is kept behind that,
/// and this with it; the Lifeline's own are below and in
/// `tests/summons.rs`.)
#[test]
fn a_grip_saves_a_teammate_and_never_pulls_them_into_worse() {
    let grips = |seed: u64, competence: f32, yaw: f32, fix: &dyn Fn(&mut Scene), secs: f32| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Team(1)), seed, "ISFJ", Vec2::new(11.0, 0.0), competence);
        bot.body.yaw = yaw;
        fix(&mut scene);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, secs, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.grip(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| when)
    };
    let (inland, seaward) = (std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2);
    let falling = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(16.0, 2.0)).at.y = -4.0;
    };
    let good = times(40, |seed| grips(seed, 1.0, inland, &falling, 3.0));
    let poor = times(40, |seed| grips(seed, 0.0, inland, &falling, 3.0));
    assert_eq!(good.len(), 40, "a good player always catches them");
    let mean = |times: &[f32]| times.iter().sum::<f32>() / times.len().max(1) as f32;
    assert!(mean(&good) < 0.4 && mean(&poor) > mean(&good) * 1.5, "good {} s, poor {} s", mean(&good), mean(&poor));
    assert!(spread(&poor, 0.3));
    // Facing the void: nowhere to put them, never.
    assert!(times(40, |seed| grips(seed, 1.0, seaward, &falling, 3.0)).is_empty(), "a grip to over the void");
    // Flat with someone on them, and nobody by the bot.
    let flat = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-6.0, 0.0)).flat = true;
        scene.stand(0, Vec2::new(-6.0, 2.0));
    };
    assert!(times(40, |seed| grips(seed, 0.6, inland, &flat, 6.0)).len() >= 34);
    // The same, with two of them by the bot: into worse, never.
    let worse = |scene: &mut Scene| {
        flat(scene);
        scene.stand(2, Vec2::new(8.0, 3.0));
        scene.stand(3, Vec2::new(7.0, -2.0));
    };
    assert!(times(40, |seed| grips(seed, 0.0, inland, &worse, 6.0)).is_empty(), "a grip into worse");
    // A teammate in no trouble, by themselves: left where they are.
    let fine = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-6.0, 0.0));
    };
    assert!(times(40, |seed| grips(seed, 0.0, inland, &fine, 10.0)).is_empty(), "a grip for nothing");
}

/// A whole game's frames for a bot with a Lifeline on its button, its
/// teammate 40 m off with someone of another team's on them: when its
/// wait began, when it asked to be carried, and whether it was at its
/// mouth, at half its pace, every frame between; with a blow `hit`
/// seconds into the wait, if any, or with `shot`, a sentry's shot or an
/// anchor's laser's there, its host telling the squad of it as it takes
/// the health ([`Squad::shot`]).
fn lifeline_played(seed: u64, hit: Option<f32>, shot: bool) -> (Option<f32>, Option<f32>, bool, Squad) {
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    squad.seat(SEAT, Vec3::new(22.0, 0.25, 0.0), 0.0);
    let mut scene = Scene::new(land(34.0, Region::Middle));
    scene.stand(MATE, Vec2::new(-22.0, 0.0));
    scene.stand(0, Vec2::new(-19.0, 2.0));
    scene.give(SEAT, Utility::Grip, 1);
    scene.outfits.stock = Some(Stock::of(&[Utility::Grip, Utility::Dart, Utility::Emp, Utility::Knight]));
    let (mut began, mut asked, mut waited) = (None, None, true);
    let (mut health, mut told) = (1.0, false);
    within(&mut scene, 14.0, |scene| -> Option<()> {
        let body = squad.bot(SEAT).expect("seated").body;
        if let (Some(began), Some(hit)) = (began, hit)
            && scene.now >= began + hit
        {
            health = 0.8;
            if shot && !told {
                squad.shot(SEAT, 0.2, scene.now);
                told = true;
            }
        }
        scene.seen[SEAT] = Seen { at: body.at, alive: true, in_play: true, health, ..Seen::default() };
        let order = squad.step(SEAT, &scene.view(), FRAME);
        let waiting = squad.bot(SEAT).expect("seated").drinking.is_some_and(|(_, potion)| potion == Utility::Grip);
        if waiting && began.is_none() {
            began = Some(scene.now);
        }
        // (From the frame after the one it began in: it is put to its
        // mouth after that frame's pace was settled, as a potion is.)
        if began.is_some_and(|began| scene.now > began + 0.5 * FRAME) && asked.is_none() && waiting {
            waited &= order.drinking && order.drink.is_none();
        }
        if order.black == Some(Use::Grip) && asked.is_none() {
            asked = Some(scene.now);
        }
        // (Carried off, as the game would have it: nothing more to see.)
        asked.map(|_| ())
    });
    (began, asked, waited, squad)
}

/// The Lifeline is waited for as a potion is drunk (since 2026-12-15,
/// Hajun: "after a shrinking timer effect like the potion effect"): a
/// bot that means to be carried to its teammate has it at its mouth for
/// the potion's 1.6 s, at half its pace, and asks as that runs out, not a
/// frame before; and a blow meanwhile spills it, nothing asked and the
/// thing still its own.
#[test]
fn a_lifeline_is_waited_for_as_a_potion_is_drunk_and_a_blow_spills_it() {
    let mut waits = Vec::new();
    for seed in 0..24 {
        let (began, asked, waited, squad) = lifeline_played(seed, None, false);
        let Some(began) = began else {
            continue;
        };
        let asked = asked.unwrap_or_else(|| panic!("seed {seed}: a wait begun at {began} and never asked for"));
        assert!((asked - began - DRINK_SECS).abs() < 2.5 * FRAME, "seed {seed}: asked {} s after its wait began", asked - began);
        assert!(waited, "seed {seed}: not at its mouth the whole of the wait");
        assert_eq!(squad.black_tally().asked[place(Utility::Grip)], 1, "seed {seed}");
        assert_eq!((squad.summons_tally().waits, squad.summons_tally().spilt), (1, 0), "seed {seed}");
        waits.push(began - 100.0);
        // The same game with a blow half a second into the wait.
        let (again, asked, _, squad) = lifeline_played(seed, Some(0.5), false);
        assert_eq!(again, Some(began), "seed {seed}: the same game");
        assert!(asked.is_none_or(|asked| asked > began + DRINK_SECS + 1.0), "seed {seed}: asked for at {asked:?}, its wait spilt at {}", began + 0.5);
        assert!(squad.summons_tally().spilt >= 1, "seed {seed}: a blow and nothing spilt");
    }
    assert!(waits.len() >= 16, "a wait begun in {} of 24", waits.len());
    assert!(spread(&waits, 1.0), "each in its own time: {waits:?}");
}

/// Since 2026-12-16 (Hajun: "also any item like potion drinking kind of
/// thing should not be canceled by a sentry attack or anchor laser
/// attack"): the same wait, with what a sentry's shot or an anchor's
/// laser's took half a second into it in the blow's place, is not spilt:
/// it is asked for as it runs out, as with nothing taken. With
/// [`SHOTS_SPILL_NOTHING`] off it was spilt as by a blow.
#[test]
fn a_shot_spills_no_lifeline_s_wait() {
    let mut shot = 0;
    for seed in 0..24 {
        let (Some(began), Some(_), _, _) = lifeline_played(seed, None, false) else {
            continue;
        };
        let (again, asked, waited, squad) = lifeline_played(seed, Some(0.5), true);
        assert_eq!(again, Some(began), "seed {seed}: the same game");
        let asked = asked.unwrap_or_else(|| panic!("seed {seed}: shot in its wait at {} and never asked for", began + 0.5));
        assert!((asked - began - DRINK_SECS).abs() < 2.5 * FRAME, "seed {seed}: shot, and asked {} s after its wait began", asked - began);
        assert!(waited, "seed {seed}: shot, and not at its mouth the whole of the wait");
        assert_eq!(squad.summons_tally().spilt, 0, "seed {seed}: spilt by a shot");
        shot += 1;
    }
    assert!(shot >= 16, "a wait shot in {shot} of 24");
}

/// An RC car is sent off from where nobody is near at people a way off,
/// driven along its way to them and blown up among them; never sent with
/// someone of another team beside the bot; and never blown up with its
/// own teammate in the blast.
#[test]
fn an_rc_car_is_driven_at_a_group_and_never_blown_up_under_its_own() {
    let run = |seed: u64, mate_by_them: bool| -> (Option<f32>, bool, Vec2) {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "INTP", Vec2::new(-20.0, 0.0), 0.7);
        scene.give(SEAT, Utility::RcBomb, 1);
        let group = [Vec2::new(14.0, 3.0), Vec2::new(15.0, 4.2)];
        scene.stand(0, group[0]);
        scene.stand(2, group[1]);
        let nerves = squad.nerves(&mut bot);
        let sent = used(&mut scene, 30.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.rc(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        });
        let Some((when, Use::Rc)) = sent else { return (None, false, Vec2::ZERO) };
        // The car comes, in front of it; and is driven as it says.
        let car = scene.unit(UnitKind::Car, SEAT, Vec2::new(-20.0 + RC_AHEAD, 0.0));
        if mate_by_them {
            scene.stand(MATE, Vec2::new(14.6, 2.4));
        }
        let mut blown = None;
        within(&mut scene, RC_SECS, |scene| {
            let mut order = Order::default();
            let walk = squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
            assert_eq!(walk, Some(Vec2::ZERO), "it stands and drives");
            let drive = order.rc.expect("driving");
            let unit = scene.units.iter_mut().find(|unit| unit.id == car).expect("the car");
            if drive.blow {
                blown = Some(unit.body.at.xz());
                return Some(());
            }
            let at = unit.body.at.xz();
            let step = (drive.to.unwrap_or(at) - at).clamp_length_max(RC_SPEED * FRAME);
            unit.was = unit.body.at;
            unit.body.at += Vec3::new(step.x, 0.0, step.y);
            None
        });
        let at = scene.units[0].body.at.xz();
        (Some(when), blown.is_some(), blown.unwrap_or(at))
    };
    let runs: Vec<(Option<f32>, bool, Vec2)> = (0..24).map(|seed| run(seed, false)).collect();
    let sent: Vec<f32> = runs.iter().filter_map(|(when, _, _)| *when).collect();
    assert!(sent.len() >= 20, "sent in {} of 24", sent.len());
    assert!(spread(&sent, 2.0), "each in its own time: {sent:?}");
    for (_, blown, at) in runs.iter().filter(|(when, _, _)| when.is_some()) {
        assert!(*blown, "it never blew up: the car is at {at}");
        assert!(at.distance(Vec2::new(14.0, 3.0)) < RC_RADIUS, "it blew up at {at}, short of them");
    }
    // With its teammate among them, it is driven there and not blown up
    // where the blast would reach them.
    let mut held = 0;
    for (when, blown, at) in (0..24).map(|seed| run(seed, true)) {
        assert!(when.is_none() || !blown || at.distance(Vec2::new(14.6, 2.4)) > RC_RADIUS, "blown up at {at} with its teammate in the blast");
        held += usize::from(when.is_some() && !blown);
    }
    assert!(held >= 12, "held in {held} of 24");
    // With someone of another team beside it: it has other things to do.
    let beside = (0..24).all(|seed| {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "INTP", Vec2::new(-20.0, 0.0), 0.7);
        scene.stand(0, Vec2::new(-15.0, 0.0));
        scene.stand(2, Vec2::new(14.0, 3.0));
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 20.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.rc(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .is_none()
    });
    assert!(beside, "a car sent off with someone on it");
}

/// Hit with the stick in its hand, a bot blows its car up where it is or
/// drives it on, by the throw, the better player the likelier to blow it
/// up; driving on, it is at the stick still, the car driven, and thinks
/// no more of that blow, but again at a fresh one (since 2026-12-16,
/// `car::DRIVES_ON`, Hajun's: "it should always be moving around trying
/// to find a person or road not just stay still like that"; until then it
/// blew the car up or let go of it, the car left standing, as the throw
/// had it).
#[test]
fn a_driver_that_is_hit_blows_the_car_up_or_drives_on() {
    let (mut blew, mut drove, mut again) = (0, 0, 0);
    for seed in 0..60 {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "INTP", Vec2::new(-20.0, 0.0), 0.5);
        scene.stand(0, Vec2::new(14.0, 3.0));
        scene.unit(UnitKind::Car, SEAT, Vec2::new(-5.0, 0.0));
        let mut order = Order::default();
        assert_eq!(squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order), Some(Vec2::ZERO));
        assert!(order.rc.is_some_and(|drive| !drive.blow));
        scene.now += 1.0;
        bot.hurt_at = scene.now;
        let mut order = Order::default();
        let held = squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
        if order.rc.is_some_and(|drive| drive.blow) {
            blew += 1;
            assert_eq!(held, None, "at the stick of a car it blew up");
            continue;
        }
        drove += 1;
        assert_eq!(held, Some(Vec2::ZERO), "the stick let go of");
        assert!(order.rc.is_some_and(|drive| !drive.blow), "the car not driven on");
        // That blow is not thought of again: driven on, frame after frame.
        for _ in 0..30 {
            scene.now += FRAME;
            let mut order = Order::default();
            assert_eq!(squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order), Some(Vec2::ZERO));
            assert!(order.rc.is_some_and(|drive| !drive.blow), "blown up for a blow it drove on through");
        }
        // A fresh one is.
        scene.now += FRAME;
        bot.hurt_at = scene.now;
        let mut order = Order::default();
        squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
        again += usize::from(order.rc.is_some_and(|drive| drive.blow));
    }
    assert!((12..=48).contains(&blew), "blown up where it was in {blew} of 60");
    assert_eq!(blew + drove, 60);
    assert!(again >= 3 && again < drove, "blown up at the next blow in {again} of {drove}");
}

// --------------------------------------------------------------- answering

/// Another team's Knight that comes at a bot is fought by some, gone past
/// by some and run from by some, the bold fighting it far oftener than
/// the wary; fought, it is hit when in reach, no oftener than a body
/// takes a blow; and its own team's is nothing to it.
#[test]
fn a_knight_is_fought_left_or_run_from_by_who_the_bot_is() {
    let stances = |who: &str, owner: usize| -> [usize; 3] {
        let mut counts = [0usize; 3];
        for seed in 0..60 {
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            let id = scene.unit(UnitKind::Knight, owner, Vec2::new(4.0, 0.0));
            let mut order = Order::default();
            let walk = squad.mind_units(&mut bot, &scene.view(), RUN_SPEED, None, &mut order);
            match bot.black.units.iter().find(|&&(minded, _, _)| minded == id).map(|&(_, stance, _)| stance) {
                Some(Regard::Fights) => {
                    counts[0] += 1;
                    assert!(walk.is_some_and(|walk| walk.x > 0.0), "{who} fights it by walking {walk:?}");
                }
                Some(Regard::Leaves) => {
                    counts[1] += 1;
                    assert_eq!(walk, None);
                }
                Some(Regard::Runs) => {
                    counts[2] += 1;
                    assert!(walk.is_some_and(|walk| walk.x < 0.0), "{who} runs from it by walking {walk:?}");
                }
                None => assert_eq!(walk, None),
            }
        }
        counts
    };
    let (bold, wary) = (stances("ESTP", 0), stances("ISFJ", 0));
    assert!(bold.iter().all(|count| *count >= 3) || bold[0] >= 40, "the bold: {bold:?}");
    assert!(wary.iter().all(|count| *count >= 5), "the wary: {wary:?}");
    assert!(bold[0] > wary[0] + 10, "the bold fight it {} times of 60, the wary {}", bold[0], wary[0]);
    assert_eq!(stances("ESTP", MATE), [0, 0, 0], "its own team's Knight");
    // Fought: its blows, in reach, at a body's pace.
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 2, "ESTP", Vec2::ZERO, 0.5);
    let id = scene.unit(UnitKind::Knight, 0, Vec2::new(1.8, 0.0));
    bot.black.units.push((id, Regard::Fights, f32::INFINITY));
    let mut blows = Vec::new();
    within(&mut scene, 5.0, |scene| -> Option<()> {
        let mut order = Order::default();
        squad.mind_units(&mut bot, &scene.view(), RUN_SPEED, None, &mut order);
        if order.unit == Some(id) {
            blows.push(scene.now);
        }
        None
    });
    assert!(blows.len() >= 4, "{blows:?}");
    assert!(blows.windows(2).all(|pair| pair[1] - pair[0] >= HURT_TIME), "oftener than a body takes a blow: {blows:?}");
    // And whoever it fights, nearer than the Knight, comes first.
    let mut order = Order::default();
    assert_eq!(squad.mind_units(&mut bot, &scene.view(), RUN_SPEED, Some(1.0), &mut order), None);
}

/// Another team's RC car that comes at a bot is hit by some, run from by
/// some and not seen by others; run from, it is away from the car and
/// over ground; its own team's is let by, with no dice thrown.
#[test]
fn an_rc_car_is_hit_or_run_from_and_its_own_is_let_by() {
    let mut counts = [0usize; 3];
    for seed in 0..90 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.6);
        let id = scene.unit(UnitKind::Car, 0, Vec2::new(4.0, 0.0));
        let mut order = Order::default();
        let was = Vec2::new(0.0, 3.0);
        let walk = squad.mind_cars(&mut bot, &scene.view(), was, &mut order);
        match bot.black.units.iter().find(|&&(minded, _, _)| minded == id).map(|&(_, stance, _)| stance) {
            Some(Regard::Fights) => {
                counts[0] += 1;
                assert!(walk.x > 0.0, "{who} goes at it by walking {walk}");
            }
            Some(Regard::Leaves) => {
                counts[1] += 1;
                assert_eq!(walk, was);
            }
            Some(Regard::Runs) => {
                counts[2] += 1;
                assert!(walk.x < 0.0 && scene.nav.walkable_at(walk.normalize() * 1.5), "{who} runs {walk}");
            }
            // (Further off than this one looks.)
            None => assert_eq!(walk, was),
        }
    }
    assert!(counts.iter().all(|count| *count >= 8), "hit, not seen, run from: {counts:?}");
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 1, "ESTP", Vec2::ZERO, 0.6);
    scene.unit(UnitKind::Car, MATE, Vec2::new(3.0, 0.0));
    let before = squad.black_dice.0;
    let mut order = Order::default();
    assert_eq!(squad.mind_cars(&mut bot, &scene.view(), Vec2::X, &mut order), Vec2::X);
    assert!(order.unit.is_none() && squad.black_dice.0 == before);
}

/// Someone asleep is left to sleep by a bot with something to get past
/// them for, mostly, and about as often as not by one with nothing else
/// to do; one a blow from dead is woken by it; and whoever is left is
/// nobody to fight until they wake.
#[test]
fn a_sleeper_is_left_by_one_with_something_better_to_do() {
    let spared = |who: &str, competence: f32, health: f32, fix: &dyn Fn(&mut Bot)| -> usize {
        (0..80)
            .filter(|&seed| {
                let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, competence);
                let sleeper = scene.stand(0, Vec2::new(4.0, 0.0));
                (sleeper.flat, sleeper.asleep, sleeper.up_in, sleeper.health) = (true, true, 4.0, health);
                fix(&mut bot);
                squad.mind_others(&mut bot, &scene.view());
                assert_eq!(bot.black.sleepers.len(), 1);
                let spares = bot.black.spares(0, scene.now);
                // Kept to until they are up.
                squad.mind_others(&mut bot, &scene.view());
                assert_eq!(bot.black.spares(0, scene.now), spares);
                assert!(!bot.black.spares(0, scene.now + 5.0));
                // Whoever it leaves, it does not fight.
                if spares {
                    assert_eq!(squad.foe(&bot, &scene.view()), None, "it fights someone it leaves asleep");
                }
                spares
            })
            .count()
    };
    let raiding = |bot: &mut Bot| {
        bot.goal = Goal::Raid(0);
        bot.aim = Aim::Anchor;
    };
    let busy = spared("ENTJ", 1.0, 1.0, &raiding);
    let idle = spared("ENTJ", 1.0, 1.0, &|_| {});
    let dying = spared("ENTJ", 1.0, 0.05, &raiding);
    let poor = spared("ENTJ", 0.0, 1.0, &raiding);
    assert!(busy >= 66, "on a raid for the anchor: left asleep {busy} of 80");
    assert!((25..=55).contains(&idle), "with nothing else to do: {idle} of 80");
    assert!(dying <= 14, "a blow from dead: left {dying} of 80");
    assert!(poor < busy && poor >= 40, "a poor player's mind is nearer a coin's: {poor}");
}

/// Whoever carries an EMP's ring onto a bot's island is gone for, before
/// anyone else, by one that is for it, a fighter oftener than a dreamer;
/// a ring anywhere else is nobody's business; and with no ring there are
/// no dice.
#[test]
fn an_emp_ring_on_its_island_is_gone_for_by_some() {
    let hunts = |who: &str, presser_at: Vec2| -> usize {
        (0..80)
            .filter(|&seed| {
                let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.6);
                scene.stand(0, presser_at);
                scene.stand(2, Vec2::new(-3.0, 0.0));
                scene.pulses.push(Pulse { seat: 0, left: 6.0 });
                squad.mind_others(&mut bot, &scene.view());
                let goes = presser(&bot, &scene.view()) == Some(0);
                if goes {
                    assert_eq!(squad.foe(&bot, &scene.view()), Some(0), "the nearer one comes first");
                    scene.now += 7.0;
                    assert_eq!(presser(&bot, &scene.view()), None, "the ring is over");
                }
                goes
            })
            .count()
    };
    let (fighter, dreamer) = (hunts("ISTP", Vec2::new(10.0, 0.0)), hunts("INFP", Vec2::new(10.0, 0.0)));
    assert!(fighter > dreamer + 8 && dreamer >= 6 && fighter <= 76, "the fighter {fighter} of 80, the dreamer {dreamer}");
    // Its own team's ring is not gone for.
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 1, "ISTP", Vec2::ZERO, 0.6);
    scene.stand(MATE, Vec2::new(6.0, 0.0));
    scene.pulses.push(Pulse { seat: MATE as u8, left: 6.0 });
    let before = squad.black_dice.0;
    squad.mind_others(&mut bot, &scene.view());
    assert!(presser(&bot, &scene.view()).is_none() && squad.black_dice.0 == before);
}

/// With a giant coming at it by the shore, a bold bot fights on as it
/// was and a wary one makes for the middle of the land, each by the
/// throw; away from the shore and the giant not on it, both fight on.
#[test]
fn a_wary_bot_keeps_from_the_edges_with_a_giant() {
    let inland = |who: &str, at: Vec2| -> usize {
        (0..60)
            .filter(|&seed| {
                let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Team(1)), seed, who, at, 0.5);
                scene.stand(0, at - Vec2::new(4.5, 0.0));
                scene.outfits.kits[0].giant_until = 400;
                let fight = Vec2::new(-RUN_SPEED, 0.0);
                let walk = squad.mind_giant(&mut bot, &scene.view(), 0, fight);
                let kept = squad.mind_giant(&mut bot, &scene.view(), 0, fight);
                assert_eq!(walk, kept, "its mind of a giant is made up once");
                if walk != fight {
                    assert!(scene.nav.walkable_at(at + walk.normalize()) && (at + walk.normalize()).length() < at.length(), "{who} walks {walk}");
                }
                walk != fight
            })
            .count()
    };
    let shore = Vec2::new(10.5, 0.0);
    let (bold, wary) = (inland("ESTP", shore), inland("ISFJ", shore));
    assert!(wary > bold + 15 && bold >= 1 && wary <= 58, "inland: the bold {bold} of 60, the wary {wary}");
    assert_eq!(inland("ISFJ", Vec2::new(1.0, 0.0)), 0, "in the middle of the land there is no edge to keep from");
    // Nobody a giant: the fight is as it was, and no dice.
    let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Team(1)), 1, "ISFJ", shore, 0.5);
    scene.stand(0, shore - Vec2::new(3.0, 0.0));
    let before = squad.black_dice.0;
    assert_eq!(squad.mind_giant(&mut bot, &scene.view(), 0, Vec2::X), Vec2::X);
    assert_eq!(squad.black_dice.0, before);
}

/// A game in which the stall sells nothing and nobody has any of the
/// nine out throws none of these dice, whatever the bots are about: the
/// game's own dice go as they went before there was a stall.
#[test]
fn a_game_with_none_of_the_nine_throws_none_of_these_dice() {
    for seed in 0..6 {
        let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
        squad.seat(SEAT, Vec3::new(0.0, 0.25, 0.0), 0.0);
        let mut scene = Scene::new(land(20.0, Region::Team(1)));
        scene.stand(0, Vec2::new(8.0, 0.0));
        scene.stand(MATE, Vec2::new(-5.0, 2.0));
        let before = squad.black_dice.0;
        within(&mut scene, 20.0, |scene| -> Option<()> {
            let body = squad.bot(SEAT).expect("seated").body;
            scene.seen[SEAT] = Seen { at: body.at, alive: true, in_play: true, health: 1.0, ..Seen::default() };
            // (Someone asleep is of the nine: nobody is.)
            scene.seen[0].at.x = 8.0 - (scene.now - 100.0) * 0.3;
            squad.step(SEAT, &scene.view(), FRAME);
            None
        });
        assert_eq!(squad.black_dice.0, before, "seed {seed}");
    }
}

/// What a kit of nothing costs: a bot holding none of the nine asks for
/// none, whatever stands about it.
#[test]
fn nothing_held_is_nothing_used() {
    let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), 1, "ENTJ", Vec2::ZERO, 0.5);
    scene.stand(0, Vec2::new(5.0, 0.0));
    scene.stand(2, Vec2::new(5.5, 1.0));
    scene.sentry(0, Vec2::new(4.0, 2.0));
    assert_eq!(scene.outfits.kit(SEAT), Kit::default());
    let before = squad.black_dice.0;
    within(&mut scene, 5.0, |scene| -> Option<()> {
        let mut order = Order::default();
        assert_eq!(squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order), None);
        assert!(order.black.is_none() && order.rc.is_none() && bot.drinking.is_none());
        None
    });
    assert_eq!(squad.black_dice.0, before);
}
