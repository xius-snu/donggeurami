//! Skulls (since 2026-12-15, Hajun's: what the Black Market is paid in,
//! earned by kills; `roundtown_net::bridge_wars::black::skulls`): what
//! came of them in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and their whole-flow tests, each way of earning
//! one in a real [`Game`].
//!
//! Read off what the game keeps (`Game::skulls`, which counts what each
//! seat earned by each way and spent, and `Game::skull_buys`), so that
//! nothing of the rules is touched to count it.

use roundtown_net::Item;
use roundtown_net::bridge_wars::black::skulls::{self as rules, Earned, HALVES, WAYS};

use super::*;

/// What came of skulls in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// What each of the eight earned, in halves, by how ([`Earned`]'s
    /// order: kills, assists, anchors, anchor assists, Knights).
    pub(super) earned: [[u16; WAYS]; ARENA_SEATS],
    /// What each spent at the stall, in halves, and held as it ended.
    pub(super) spent: [u16; ARENA_SEATS],
    pub(super) held: [u16; ARENA_SEATS],
    /// What was bought with them: when, by whom, what.
    pub(super) buys: Vec<(f32, usize, Utility)>,
    /// When each first had a whole skull earned.
    pub(super) first_skull: [Option<f32>; ARENA_SEATS],
    /// How long the game went.
    pub(super) over: f32,
}

/// Watches a game for [`Told`].
pub(super) struct Watch;

impl Watch {
    /// As the game begins.
    pub(super) fn new(_game: &Game, _told: &mut Told) -> Self {
        Self
    }

    /// After every step of the game.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        for seat in 0..ARENA_SEATS {
            if told.first_skull[seat].is_none() && game.skulls.earned_by(seat) >= HALVES {
                told.first_skull[seat] = Some(game.elapsed);
            }
        }
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        told.over = game.elapsed;
        told.earned = game.skulls.earned;
        told.spent = game.skulls.spent;
        told.held = std::array::from_fn(|seat| game.purses.get(seat).map_or(0, |purse| purse[Item::Skull.index()]));
        told.buys = game.skull_buys.clone();
    }
}

/// What each of the stall's things is called, in [`Utility::BLACK`]'s
/// order.
const NAMES: [&str; 9] = ["slam", "rc bomb", "dart", "emp", "graveyard", "knight", "giant", "lucky box", "lifeline"];

/// Says what came of it over `games`: in whole skulls, a player's share
/// of a game (the eight's sum over eight).
pub(super) fn tell(games: &[&Told]) {
    if games.is_empty() {
        return;
    }
    let players = (games.len() * ARENA_SEATS) as f32;
    let skulls = |halves: u32| halves as f32 / f32::from(HALVES) / players;
    let earned_by = |way: usize| -> u32 { games.iter().map(|told| told.earned.iter().map(|seat| u32::from(seat[way])).sum::<u32>()).sum() };
    let earned: u32 = (0..WAYS).map(earned_by).sum();
    let spent: u32 = games.iter().map(|told| told.spent.iter().map(|halves| u32::from(*halves)).sum::<u32>()).sum();
    let held: u32 = games.iter().map(|told| told.held.iter().map(|halves| u32::from(*halves)).sum::<u32>()).sum();
    let ways: Vec<String> = Earned::ALL
        .iter()
        .enumerate()
        .map(|(way, how)| format!("{how:?} {:.2}", skulls(earned_by(way))))
        .collect();
    println!(
        "skulls, a player's a game: earned {:.2} ({}); spent {:.2}, {:.0}% of what came; held at the end {:.2}",
        skulls(earned),
        ways.join(", "),
        skulls(spent),
        100.0 * spent as f32 / earned.max(1) as f32,
        skulls(held),
    );
    // How it is spread among the eight: none, under one, one to under
    // three, three to under six, six and more.
    let mut spread = [0u32; 5];
    for told in games {
        for seat in 0..ARENA_SEATS {
            let whole = told.earned[seat].iter().map(|halves| u32::from(*halves)).sum::<u32>() as f32 / f32::from(HALVES);
            let place = if whole == 0.0 {
                0
            } else if whole < 1.0 {
                1
            } else if whole < 3.0 {
                2
            } else if whole < 6.0 {
                3
            } else {
                4
            };
            spread[place] += 1;
        }
    }
    let share = |count: u32| 100.0 * count as f32 / players;
    let mut firsts: Vec<f32> = games.iter().flat_map(|told| told.first_skull.iter().flatten().copied()).collect();
    firsts.sort_by(f32::total_cmp);
    let by = |secs: f32| firsts.iter().filter(|at| **at <= secs).count() as f32 / players * 100.0;
    println!(
        "skulls: of the players, earned none {:.0}%, under one {:.0}%, one to three {:.0}%, three to six {:.0}%, six and more {:.0}%; a whole one by 3:00 {:.0}%, by 6:00 {:.0}%, by 10:00 {:.0}%, by 14:00 {:.0}%, the first at {:.0} s at the middling of those who had one",
        share(spread[0]),
        share(spread[1]),
        share(spread[2]),
        share(spread[3]),
        share(spread[4]),
        by(180.0),
        by(360.0),
        by(600.0),
        by(ANCHORS_BREAK),
        firsts.get(firsts.len() / 2).copied().unwrap_or(f32::NAN),
    );
    // What was bought, a game, and when at the middling; and in which
    // part of the game.
    let mut bought: Vec<String> = Vec::new();
    for (place, kind) in Utility::BLACK.into_iter().enumerate() {
        let mut when: Vec<f32> = games.iter().flat_map(|told| told.buys.iter().filter(|buy| buy.2 == kind).map(|buy| buy.0)).collect();
        if when.is_empty() {
            continue;
        }
        when.sort_by(f32::total_cmp);
        bought.push(format!("{} {:.2} (at {:.0} s)", NAMES[place], when.len() as f32 / games.len() as f32, when[when.len() / 2]));
    }
    let all: Vec<f32> = games.iter().flat_map(|told| told.buys.iter().map(|buy| buy.0)).collect();
    let within = |from: f32, to: f32| all.iter().filter(|at| **at >= from && **at < to).count() as f32 / games.len() as f32;
    let buyers = games.iter().map(|told| (0..ARENA_SEATS).filter(|seat| told.buys.iter().any(|buy| buy.1 == *seat)).count()).sum::<usize>() as f32 / games.len() as f32;
    println!(
        "skulls: bought a game {:.2}, by {:.1} of the eight: {}; before 5:00 {:.2}, 5:00 to 10:00 {:.2}, 10:00 to 14:00 {:.2}, from 14:00 {:.2}",
        all.len() as f32 / games.len() as f32,
        buyers,
        bought.join(", "),
        within(0.0, 300.0),
        within(300.0, 600.0),
        within(600.0, ANCHORS_BREAK),
        within(ANCHORS_BREAK, f32::MAX),
    );
    let mut over: Vec<f32> = games.iter().map(|told| told.over).collect();
    over.sort_by(f32::total_cmp);
    println!(
        "skulls: the games over at {:.0} s on average, {:.0} s at the middling",
        over.iter().sum::<f32>() / over.len() as f32,
        over[over.len() / 2],
    );
}

/// Each way of earning one, in a real game: the server's own functions,
/// with the computer's seats standing where they are put.
mod flow {
    use super::*;

    /// Halves of a skull in `seat`'s purse.
    fn skulls(game: &Game, seat: usize) -> u16 {
        game.purses[seat][Item::Skull.index()]
    }

    /// What each way pays, as the switches have it now.
    const KILL: u16 = if rules::SKULLS { rules::KILL } else { 0 };
    const ASSIST: u16 = if rules::SKULLS && rules::FOR_ASSISTS { rules::ASSIST } else { 0 };
    const HELD: u16 = if rules::HELD_COUNTS { ASSIST } else { 0 };
    const ANCHOR: u16 = if rules::SKULLS && rules::FOR_ANCHORS { rules::ANCHOR } else { 0 };
    const ANCHOR_ASSIST: u16 = if ANCHOR > 0 && rules::ANCHOR_ASSISTS { rules::ANCHOR_ASSIST } else { 0 };
    const KNIGHT: u16 = if rules::SKULLS && rules::FOR_A_KNIGHT { rules::KNIGHT } else { 0 };

    #[test]
    fn a_kill_pays_its_killer_a_skull_whoever_else_hurt_them_in_ten_seconds_half_of_one_and_nobody_twice() {
        let mut game = full_game();
        // (Seats 0 and 4 are one team, 1 and 5 another, 2 and 6 a third.)
        // Seat 1 is hurt by seat 2, then by seat 4, then killed by seat 0,
        // nine seconds after seat 2's blow.
        game.elapsed = 100.0;
        assert!(game.hurt_by(1, 2, 5.0, Weapon::Fists));
        game.elapsed = 103.0;
        assert!(game.hurt_by(1, 4, 5.0, Weapon::Fists));
        game.elapsed = 105.0;
        assert!(game.hurt_by(1, 0, 5.0, Weapon::Fists), "the killer's own blows before");
        game.elapsed = 109.0;
        game.health[1] = 5.0;
        assert!(!game.hurt_by(1, 0, 20.0, Weapon::Fists));
        assert_eq!(
            [skulls(&game, 0), skulls(&game, 2), skulls(&game, 4), skulls(&game, 1)],
            [KILL, ASSIST, ASSIST, 0],
            "the kill alone to its killer, half to each other hand"
        );
        assert_eq!(game.skulls.earned[0][Earned::Kill as usize], KILL);
        // A blow more than ten seconds before is nothing.
        game.elapsed = 200.0;
        assert!(game.hurt_by(3, 2, 5.0, Weapon::Fists));
        game.elapsed = 210.5;
        game.health[3] = 5.0;
        assert!(!game.hurt_by(3, 0, 20.0, Weapon::Fists));
        assert_eq!([skulls(&game, 0), skulls(&game, 2)], [2 * KILL, ASSIST], "too long ago");
        // A teammate's death pays nothing: a team's own blast.
        game.dead_for[4] = None;
        game.health[4] = 5.0;
        assert!(!game.hurt_by(4, 0, 20.0, Weapon::Dynamite));
        assert_eq!(skulls(&game, 0), 2 * KILL);
    }

    #[test]
    fn a_fall_put_down_to_someone_pays_them_and_one_put_down_to_nobody_pays_nobody() {
        let mut game = full_game();
        let void = Vec3::new(0.0, PLANK_TOP, 100.0);
        for at in game.at.iter_mut() {
            *at = void;
        }
        let from = Spot::of(game.at[0], Quat::IDENTITY);
        game.elapsed = 50.0;
        assert!(game.hurt_by(2, 3, 5.0, Weapon::Fists));
        game.elapsed = 52.0;
        game.wound(2, 0, from, true);
        game.elapsed += CREDIT_SECS - 0.5;
        game.fall(2);
        assert_eq!([skulls(&game, 0), skulls(&game, 3)], [KILL, ASSIST]);
        // Fallen long after the last blow: nobody's doing, and a blow
        // more than ten seconds before is nothing either.
        game.elapsed = 80.0;
        game.wound(5, 0, from, true);
        game.elapsed = 95.0;
        game.fall(5);
        assert_eq!(skulls(&game, 0), KILL);
    }

    #[test]
    fn skulls_are_kept_through_a_death_and_handed_to_nobody() {
        let mut game = full_game();
        game.purses[1] = [3, 2, 4, 5, 7];
        game.health[1] = 5.0;
        game.elapsed = 30.0;
        assert!(!game.hurt_by(1, 0, 20.0, Weapon::Fists));
        assert_eq!(skulls(&game, 1), 7, "kept");
        assert_eq!(skulls(&game, 0), KILL, "nothing of the dead's skulls");
        // And a seat let go of keeps nothing.
        game.vacate(1);
        assert_eq!(skulls(&game, 1), 0);
    }

    #[test]
    fn whoever_s_trap_held_them_has_half_a_skull_of_their_death() {
        let mut game = full_game();
        // As the trap's own test: seat 0 on its island throws one where
        // seat 1 stands, which shuts on them.
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 1);
        let from = Vec3::new(-6.0, ISLAND_TOP, 127.0);
        let away = from + Vec3::new(12.0, 0.0, 2.0);
        game.at[0] = from;
        for seat in 1..ARENA_SEATS {
            game.at[seat] = away;
            game.squad.stand(seat, away, 0.0, 0.0);
        }
        game.elapsed = 300.0;
        assert!(game.lay(0, from, 0.0, 6.0));
        let down = game.snares.get(0).expect("thrown").at();
        game.at[1] = down;
        let mut seconds = 0.0;
        while game.snares.hold(1).is_none() {
            game.snare(1.0 / 60.0);
            game.elapsed += 1.0 / 60.0;
            seconds += 1.0 / 60.0;
            assert!(seconds < 4.0, "it never shut");
        }
        // Seat 2 kills them where they are held, nine seconds on: the
        // kill seat 2's, and half a skull seat 0's, who never hit them.
        game.elapsed += 9.0;
        game.health[1] = 5.0;
        assert!(!game.hurt_by(1, 2, 20.0, Weapon::Fists));
        assert_eq!([skulls(&game, 2), skulls(&game, 0)], [KILL, HELD]);
    }

    #[test]
    fn an_anchor_broken_pays_its_breaker_two_skulls_and_whoever_else_hit_it_lately_half_of_one_but_not_at_fourteen_minutes() {
        let mut game = full_game();
        let anchor = game.layout().anchors[1];
        // Seat 2 hits team 1's anchor; eight seconds later seat 0 breaks it.
        game.elapsed = 400.0;
        game.anchors[1] = 30.0;
        game.anchor_hurt = [0.0; ARENA_TEAMS];
        assert!(game.strike_anchor(2, 1, anchor, REACH));
        game.elapsed = 408.0;
        game.anchors[1] = 1.0;
        game.anchor_hurt = [0.0; ARENA_TEAMS];
        assert!(game.strike_anchor(0, 1, anchor, REACH));
        assert_eq!(game.anchors[1], 0.0);
        assert_eq!([skulls(&game, 0), skulls(&game, 2), skulls(&game, 1), skulls(&game, 5)], [ANCHOR, ANCHOR_ASSIST, 0, 0]);
        // A hit more than ten seconds before its break is nothing.
        game.elapsed = 500.0;
        game.anchor_hurt = [0.0; ARENA_TEAMS];
        assert!(game.strike_anchor(3, 2, game.layout().anchors[2], REACH));
        game.elapsed = 511.0;
        game.anchors[2] = 1.0;
        game.anchor_hurt = [0.0; ARENA_TEAMS];
        assert!(game.strike_anchor(0, 2, game.layout().anchors[2], REACH));
        assert_eq!([skulls(&game, 0), skulls(&game, 3)], [2 * ANCHOR, 0]);
        // At 14:00 every anchor breaks by nobody's hand: nothing is paid,
        // whoever hit one just before.
        game.elapsed = ANCHORS_BREAK - 2.0;
        game.anchor_hurt = [0.0; ARENA_TEAMS];
        assert!(game.strike_anchor(1, 3, game.layout().anchors[3], REACH));
        let before: Vec<u16> = (0..ARENA_SEATS).map(|seat| skulls(&game, seat)).collect();
        game.happen(Happening::AnchorsBreak);
        assert_eq!(game.anchors, [0.0; ARENA_TEAMS]);
        assert_eq!((0..ARENA_SEATS).map(|seat| skulls(&game, seat)).collect::<Vec<_>>(), before);
    }

    #[test]
    fn a_knight_of_another_team_killed_pays_its_killer_a_skull_and_nothing_else_of_theirs_does() {
        use roundtown_net::bridge_wars::units::UnitKind;
        let mut game = full_game();
        let at = Vec3::new(-300.0, 0.0, 300.0);
        let knight = game.make_unit(UnitKind::Knight, 1, at, 0.0, 80.0);
        game.hurt_unit(knight, 200.0, Some(0));
        game.unit_ends();
        assert_eq!(skulls(&game, 0), KNIGHT);
        // A Graveyard's zombie is nothing.
        let ghoul = game.make_unit(UnitKind::Ghoul, 1, at, 0.0, 60.0);
        game.hurt_unit(ghoul, 200.0, Some(0));
        game.unit_ends();
        assert_eq!(skulls(&game, 0), KNIGHT);
        // Nor is one ended by its time, or by nobody.
        let other = game.make_unit(UnitKind::Knight, 2, at, 0.0, 80.0);
        game.hurt_unit(other, 200.0, None);
        game.unit_ends();
        assert_eq!(skulls(&game, 0), KNIGHT);
    }

    #[test]
    fn the_stall_takes_skulls_and_leaves_the_amethyst_and_the_half_over() {
        let mut game = full_game();
        let stall = game.layout().black_market;
        game.outfits.stock = Some(roundtown_net::bridge_wars::black::Stock::of(&[Utility::Slam, Utility::Dart, Utility::Knight, Utility::Grip]));
        game.purses[0] = [0, 0, 0, 9, 5];
        let paid = |utility: Utility| price(Ware::Utility(utility), &Kit::default(), &Upgrades::default()).expect("sold");
        if !rules::SKULLS {
            assert_eq!(paid(Utility::Grip).0, Item::Amethyst);
            return;
        }
        // Two and a half skulls: the Lifeline (one) and the Ground Slam
        // (two) cannot both be had; the Lifeline and then nothing of two.
        // (The Sleep Dart was the two until 2026-12-16, when Hajun made it
        // one.)
        assert_eq!((paid(Utility::Grip), paid(Utility::Slam), paid(Utility::Dart)), ((Item::Skull, HALVES), (Item::Skull, 2 * HALVES), (Item::Skull, HALVES)));
        assert!(game.buy(0, Ware::Utility(Utility::Grip), stall));
        assert!(!game.buy(0, Ware::Utility(Utility::Slam), stall), "one and a half left");
        assert_eq!(game.purses[0], [0, 0, 0, 9, 3], "the amethyst left be, the half over kept");
        assert_eq!((game.skulls.spent[0], game.skull_buys.len()), (HALVES, 1));
        // Nothing of the red stand's is for skulls.
        for utility in [Utility::Speed, Utility::Dynamite, Utility::Snare, Utility::Sentry, Utility::Fireball] {
            assert_ne!(paid(utility).0, Item::Skull, "{utility:?}");
        }
    }
}
