//! The tests of `combos` (Hajun's ask of 2026-12-16: "there should be some
//! combo plays as well sometimes, black market + blackmarket, or even
//! regular item + black market combos. sometimes."): one thing used for
//! another after it, by some lives and not others, each in its own time,
//! and never where the second would not pay.

use super::super::combos::Combo;
// (The brain's own, not the tests' modules of the same names.)
use super::super::fight::Why;
use super::super::summons as minds;
use super::*;
use crate::bridge_wars::black::dart::DART_SPEED;

/// The town's map with a bridge of whoever is in `seat` laid whole from
/// the land `from` to the land `to`, straight between their middles, as
/// that seat's chain `chain`: its rungs.
fn bridge(nav: &mut Nav, seat: u8, chain: u16, from: Region, to: Region) -> Vec<Vec2> {
    let span = nav.grid().span(from, to, 0.0).expect("a span");
    let rungs: Vec<Vec2> = (0..=span.planks()).map(|index| span.rung(index)).collect();
    for (index, at) in rungs.iter().enumerate() {
        nav.hear(seat, chain, index as u16, *at);
    }
    rungs
}

/// The town's map with the bot's island bridged to the middle, the bot
/// ashore a little back from the bridge's foot, a Sleep Dart on its
/// buttons and, if `fireball`, a fireball; and someone of another team, in
/// seat 0, out on the bridge `out` metres from it. Its teammate stands at
/// the heart of their island.
fn on_a_bridge(seed: u64, who: &str, out: f32, fireball: bool) -> (Scene, Squad, Bot) {
    let mut nav = Nav::arena(ArenaMap::Town);
    let rungs = bridge(&mut nav, 1, 0, Region::Team(1), Region::Middle);
    let ashore = rungs[0] + (rungs[0] - rungs[1]).normalize() * 1.5;
    let level = nav.ground(ashore).expect("ashore");
    let home = nav.heart(Region::Team(1));
    let (mut scene, mut squad, mut bot) = set(nav, seed, who, ashore, 0.6);
    bot.body.at = Vec3::new(ashore.x, level, ashore.y);
    bot.role = Role::Keeper;
    bot.out = false;
    bot.goal = Goal::Idle;
    scene.me(&bot);
    scene.stand(MATE, home);
    let there = *rungs.iter().min_by(|a, b| (a.distance(ashore) - out).abs().total_cmp(&(b.distance(ashore) - out).abs())).expect("rungs");
    scene.stand(0, there);
    scene.give(SEAT, Utility::Dart, 2);
    if fireball {
        scene.give(SEAT, Utility::Fireball, 1);
    }
    squad.watch(&scene.view());
    (scene, squad, bot)
}

/// The bot's darts at whoever is out on the bridge over `secs` seconds:
/// when the first came and why, if it threw one.
fn darts_at(scene: &mut Scene, squad: &mut Squad, bot: &mut Bot, secs: f32) -> Option<(f32, Why)> {
    let nerves = squad.nerves(bot);
    let (when, _) = used(scene, secs, |scene| {
        let facts = Facts::of(bot, &scene.view());
        squad.dart(bot, &scene.view(), &facts, &nerves, FRAME)
    })?;
    Some((when, Why::ALL[bot.black.fight.last.expect("a dart is told").why]))
}

/// Holding a fireball, a bot darts someone of another team out on a
/// bridge in a fireball's reach, for the ball after it: some lives soon,
/// some later, some not at all; never without a fireball, never at someone
/// on land, never at someone too near for the bot to be clear of the hole
/// or too far for the ball to come to them.
#[test]
fn a_dart_is_thrown_at_someone_out_on_a_bridge_for_the_fireball_after_it() {
    let strand = |seed: u64, out: f32, fireball: bool| -> Option<f32> {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, out, fireball);
        darts_at(&mut scene, &mut squad, &mut bot, 6.0).filter(|(_, why)| *why == Why::Strand).map(|(when, _)| when)
    };
    let thrown = times(64, |seed| strand(seed, 8.5, true));
    assert!((16..=58).contains(&thrown.len()), "darted for a fireball in {} lives of 64", thrown.len());
    assert!(spread(&thrown, 2.0), "all at once: {thrown:?}");
    assert!(times(64, |seed| strand(seed, 8.5, false)).is_empty(), "darted for a fireball it does not hold");
    assert!(times(64, |seed| strand(seed, 4.5, true)).is_empty(), "darted for a fireball whose hole it would be in");
    assert!(times(64, |seed| strand(seed, 13.0, true)).is_empty(), "darted for a fireball that would not come to them");
    // Someone as far off on land: no fireball takes the ground from under
    // anyone.
    let on_land = |seed: u64| -> Option<f32> {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, true);
        let home = scene.nav.heart(Region::Team(1));
        let ashore = bot.body.at.xz();
        scene.stand(0, ashore + (home - ashore).normalize() * 8.5);
        darts_at(&mut scene, &mut squad, &mut bot, 6.0).filter(|(_, why)| *why == Why::Strand).map(|(when, _)| when)
    };
    assert!(times(64, on_land).is_empty(), "darted someone on land for a fireball");
}

/// Darted for it, whoever sleeps out on the bridge has the fireball after
/// them within a moment, at them, by every bot that darted; nobody who did
/// not fall asleep has, nor anyone with the bot's teammate on the planks
/// that would go; and a dart that missed is let go of.
#[test]
fn the_fireball_follows_the_dart_while_they_sleep() {
    let follow = |seed: u64, asleep: bool, mate_by_them: bool| -> Option<Option<f32>> {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, true);
        let (_, why) = darts_at(&mut scene, &mut squad, &mut bot, 6.0)?;
        if why != Why::Strand {
            return None;
        }
        squad.combo_after(&mut bot, &scene.view(), Utility::Dart);
        let plan = bot.black.combos.plan.expect("a dart for a fireball begins its combo");
        assert_eq!((plan.combo, plan.on), (Combo::DartThenFire, Some(0)));
        let there = scene.seen[0].at;
        // (The dart's flight, and then they sleep, or not.)
        let flight = there.xz().distance(bot.body.at.xz()) / DART_SPEED;
        within(&mut scene, flight, |_| None::<()>);
        scene.seen[0].asleep = asleep;
        if mate_by_them {
            let by = there.xz() + (bot.body.at.xz() - there.xz()).normalize() * 2.0;
            scene.stand(MATE, by);
        }
        let thrown = within(&mut scene, 4.0, |scene| {
            squad.mind_combo(&mut bot, &scene.view(), FRAME);
            squad.combo_fire(&mut bot, &scene.view(), FRAME)
        });
        if let Some((_, (at, fire, on))) = thrown {
            assert_eq!((fire, on), (blasts::Fire::Engage, Some(0)));
            assert!(at.distance(there.xz()) < 0.01, "thrown at {at}, not at them");
            assert_eq!(squad.black_tally.combos.done[Combo::DartThenFire as usize], 1);
        } else if !asleep {
            assert!(bot.black.combos.plan.is_none(), "a missed dart's combo kept");
        }
        Some(thrown.map(|(when, _)| when))
    };
    let after: Vec<Option<f32>> = (0..64).filter_map(|seed| follow(seed, true, false)).collect();
    assert!(after.len() >= 16, "darted for a fireball in {} lives", after.len());
    let soon: Vec<f32> = after.iter().flatten().copied().collect();
    assert_eq!(soon.len(), after.len(), "the ball not thrown after a dart: {after:?}");
    assert!(soon.iter().all(|when| *when < 1.5) && spread(&soon, 0.1), "thrown at {soon:?}");
    assert!((0..64).filter_map(|seed| follow(seed, false, false)).all(|thrown| thrown.is_none()), "thrown at someone awake");
    assert!((0..64).filter_map(|seed| follow(seed, true, true)).all(|thrown| thrown.is_none()), "thrown with its teammate on the planks");
}

/// What a life means to hold now and then has the other half of a combo
/// with it, of what its kind leans to and the stall sells, never on more
/// buttons than a wish keeps; and a life that means to hold no half of any
/// throws nothing for combos.
#[test]
fn a_life_now_and_then_means_to_hold_both_halves() {
    let stock = crate::bridge_wars::black::every();
    let mut paired = [0u32; COMBO_COUNT];
    let mut lives = 0;
    for (index, who) in EVERYONE.into_iter().enumerate() {
        for seed in 0..60 {
            let seed = seed + 60 * index as u64 + 5_000;
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            scene.outfits.stock = Some(stock);
            // (Its teammate in play beside it: with them out, nobody wishes
            // a Lifeline, `situations`.)
            scene.stand(MATE, Vec2::new(2.0, 0.0));
            let dice = squad.combo_dice.0;
            squad.black_room(&mut bot, &scene.view());
            let wish = bot.black.wish().to_vec();
            assert!(wish.len() <= 3, "{who} wants {wish:?}");
            for &(kind, _) in &wish {
                assert!(bot.persona.carries[9 + place(kind)] > 0.0, "{who} does not lean to {kind:?}");
            }
            for &(kind, _) in bot.loadout() {
                let leaning = KINDS.iter().position(|other| *other == kind).map_or(0.0, |place| bot.persona.carries[place]);
                assert!(leaning > 0.0, "{who} carries {kind:?}, which it does not lean to");
            }
            let tally = squad.black_tally.combos;
            for (combo, count) in tally.paired.iter().enumerate() {
                paired[combo] += count;
            }
            let halves = [
                Utility::Dart,
                Utility::Fireball,
                Utility::RcBomb,
                Utility::Giant,
                Utility::Slam,
                Utility::Grip,
                Utility::Emp,
                Utility::Graveyard,
                Utility::Dynamite,
            ];
            let holds_a_half = wish.iter().any(|(kind, _)| halves.contains(kind)) || bot.loadout().iter().any(|(kind, _)| halves.contains(kind));
            if !holds_a_half {
                assert_eq!(squad.combo_dice.0, dice, "{who} threw for combos holding no half of one");
            }
            lives += 1;
        }
    }
    let total: u32 = paired.iter().sum();
    assert!((40..=400).contains(&total), "paired {total} times in {lives} lives: {paired:?}");
    // (Of those switched on: one off pairs nothing.)
    for (combo, count) in paired.iter().enumerate() {
        let on = Combo::ALL[combo].on();
        assert!(if on { *count >= 3 } else { *count == 0 }, "{:?}, on {on}, paired {count} times: {paired:?}", Combo::ALL[combo]);
    }
}

/// How many combos there are, for the tests.
const COMBO_COUNT: usize = super::super::combos::COMBOS;

/// A giant with a Ground Slam in hand now and then means a slam after the
/// potion, the slam readier while it is a giant and no readier after; and
/// with no slam in hand nothing is meant.
#[test]
fn a_giant_now_and_then_slams_the_readier() {
    let mut meant = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed, who, Vec2::ZERO, 0.6);
        scene.stand(0, Vec2::new(5.0, 0.0));
        bot.foe = Some(0);
        squad.combo_after(&mut bot, &scene.view(), Utility::Giant);
        assert!(bot.black.combos.plan.is_none(), "{who} means a slam it does not hold");
        scene.give(SEAT, Utility::Slam, 1);
        squad.combo_after(&mut bot, &scene.view(), Utility::Giant);
        let Some(plan) = bot.black.combos.plan else {
            continue;
        };
        meant += 1;
        assert_eq!(plan.combo, Combo::GiantThenSlam);
        // Drunk, and a giant: readier.
        scene.now += crate::bridge_wars::DRINK_SECS + 0.5;
        scene.outfits.kits[SEAT].giant_until = (scene.now + 5.0) as u16;
        let boost = squad.slam_boost(&bot, &scene.view(), Vec2::new(5.0, 0.0));
        assert!((3.0..=7.0).contains(&boost), "{who}: {boost}");
        // (And slams whoever it catches, whatever the slam's own cases say:
        // since later on 2026-12-16.)
        assert_eq!(squad.slam_after(&bot, &scene.view(), Vec2::new(5.0, 0.0)) > 0.0, super::super::combos::SLAMS_AFTER, "{who}");
        // No longer a giant: as ever.
        scene.now += 6.0;
        assert_eq!(squad.slam_boost(&bot, &scene.view(), Vec2::new(5.0, 0.0)), 1.0);
        assert_eq!(squad.slam_after(&bot, &scene.view(), Vec2::new(5.0, 0.0)), 0.0, "{who}");
    }
    assert!((12..=58).contains(&meant), "meant in {meant} of 64");
}

/// Carried by its Lifeline to its teammate's fight with a Ground Slam in
/// hand, a bot now and then means a slam as it comes down, readier onto
/// whoever is by its teammate and no readier onto anyone else; pressed for
/// a way home or out of trouble, nothing is meant.
#[test]
fn a_lifeline_to_a_fight_now_and_then_comes_down_in_a_slam() {
    let mut meant = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, who, Vec2::ZERO, 0.6);
        scene.stand(MATE, Vec2::new(20.0, 0.0));
        scene.give(SEAT, Utility::Slam, 1);
        let now = scene.now;
        // (Pressed to get away hurt: no fight there.)
        bot.black.summons.last[minds::GRIP] = Some((minds::AWAY_HURT as u8, now));
        squad.combo_after(&mut bot, &scene.view(), Utility::Grip);
        assert!(bot.black.combos.plan.is_none(), "{who} means a slam getting away");
        bot.black.summons.last[minds::GRIP] = Some((minds::TO_THEIR_FIGHT as u8, now));
        squad.combo_after(&mut bot, &scene.view(), Utility::Grip);
        let Some(plan) = bot.black.combos.plan else {
            continue;
        };
        meant += 1;
        assert_eq!(plan.combo, Combo::LifelineThenSlam);
        scene.now += 1.0;
        assert!(squad.slam_boost(&bot, &scene.view(), Vec2::new(24.0, 0.0)) >= 3.0, "{who}: not readier by its teammate");
        assert_eq!(squad.slam_boost(&bot, &scene.view(), Vec2::new(-10.0, 0.0)), 1.0, "{who}: readier far from its teammate");
        assert_eq!(squad.slam_after(&bot, &scene.view(), Vec2::new(24.0, 0.0)) > 0.0, super::super::combos::SLAMS_AFTER, "{who}");
        assert_eq!(squad.slam_after(&bot, &scene.view(), Vec2::new(-10.0, 0.0)), 0.0, "{who}: slams far from its teammate");
    }
    assert!((10..=56).contains(&meant), "meant in {meant} of 64");
}

/// An EMP pressed coming up to the island it raids, with a Graveyard in
/// hand, now and then has the Graveyard after it while the ring is on;
/// pressed for anything else, nothing is meant.
#[test]
fn an_emp_on_a_raid_now_and_then_has_the_graveyard_after_it() {
    let mut meant = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, who, Vec2::ZERO, 0.6);
        scene.give(SEAT, Utility::Graveyard, 1);
        let now = scene.now;
        bot.goal = Goal::Raid(2);
        bot.black.summons.last[minds::EMP] = Some((1, now));
        squad.combo_after(&mut bot, &scene.view(), Utility::Emp);
        assert!(bot.black.combos.plan.is_none(), "{who} means a graveyard after an EMP for something else");
        bot.black.summons.last[minds::EMP] = Some((0, now));
        squad.combo_after(&mut bot, &scene.view(), Utility::Emp);
        let Some(plan) = bot.black.combos.plan else {
            continue;
        };
        meant += 1;
        assert_eq!(plan.combo, Combo::EmpThenGraveyard);
        assert!(squad.graveyard_boost(&bot, now + 2.0) >= 3.0);
        assert_eq!(squad.graveyard_boost(&bot, now + 20.0), 1.0, "readier after the ring is off");
    }
    assert!((10..=56).contains(&meant), "meant in {meant} of 64");
}

/// A dart thrown for its own reasons by a bot with its RC Bomb in hand and
/// no fireball now and then has the car after it: the car sent for whoever
/// sleeps, where the car can get to them, and driven at them.
#[test]
fn a_dart_now_and_then_has_the_car_after_it() {
    let mut meant = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, false);
        scene.give(SEAT, Utility::RcBomb, 1);
        bot.foe = Some(0);
        let Some((_, why)) = darts_at(&mut scene, &mut squad, &mut bot, 10.0) else {
            continue;
        };
        assert_ne!(why, Why::Strand, "darted for a fireball it does not hold");
        squad.combo_after(&mut bot, &scene.view(), Utility::Dart);
        let Some(plan) = bot.black.combos.plan else {
            continue;
        };
        meant += 1;
        assert_eq!((plan.combo, plan.on), (Combo::DartThenCar, Some(0)));
        let flight = scene.seen[0].at.xz().distance(bot.body.at.xz()) / DART_SPEED;
        within(&mut scene, flight + 0.1, |_| None::<()>);
        scene.seen[0].asleep = true;
        let (on, at, boost) = squad.car_for_a_sleeper(&bot, &scene.view()).expect("a sleeper for the car");
        assert_eq!(on, 0);
        assert!(at.distance(scene.seen[0].at.xz()) < 0.01 && (3.0..=7.0).contains(&boost));
        scene.seen[0].asleep = false;
        assert!(squad.car_for_a_sleeper(&bot, &scene.view()).is_none(), "a car for someone awake");
    }
    assert!((4..=60).contains(&meant), "meant in {meant} of 64");
}

/// The moment a bot with a Sleep Dart in hand would throw a fireball at
/// someone out on a bridge, now and then it darts them first and holds the
/// ball while the dart flies, the combo begun; never without a dart, nor
/// at someone on land.
#[test]
fn a_fireball_at_someone_on_a_bridge_now_and_then_waits_for_a_dart() {
    let before = |seed: u64, dart: bool, on_land: bool| -> bool {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, true);
        if !dart {
            scene.outfits.kits[SEAT] = Kit::default().holding(Utility::Fireball, 1);
        }
        if on_land {
            let home = scene.nav.heart(Region::Team(1));
            let ashore = bot.body.at.xz();
            scene.stand(0, ashore + (home - ashore).normalize() * 8.5);
        }
        let mut order = Order::default();
        if !squad.dart_before_fire(&mut bot, &scene.view(), Some(0), &mut order) {
            assert!(order.black.is_none());
            return false;
        }
        assert!(matches!(order.black, Some(Use::Dart { .. })), "{who}: {:?}", order.black);
        let plan = bot.black.combos.plan.expect("the combo begun");
        assert_eq!((plan.combo, plan.on), (Combo::DartThenFire, Some(0)));
        // The ball held while the dart flies, and no second dart.
        scene.now += 0.1;
        let mut order = Order::default();
        assert!(squad.dart_before_fire(&mut bot, &scene.view(), Some(0), &mut order) && order.black.is_none());
        true
    };
    let darted = (0..64).filter(|&seed| before(seed, true, false)).count();
    assert!((20..=60).contains(&darted), "darted first in {darted} of 64");
    assert!(!(0..64).any(|seed| before(seed, false, false)), "darted with no dart");
    assert!(!(0..64).any(|seed| before(seed, true, true)), "darted for a fireball at someone on land");
}

/// A life keen on combos that means to hold both halves of one of the
/// stall's own keeps its skulls for both while it holds neither, so that
/// it buys both on one visit; holding one, it buys the other as soon as it
/// can pay for it.
#[test]
fn both_halves_of_the_stall_s_own_pairs_are_bought_together() {
    let skull = crate::Item::Skull.index();
    let mut pairs = 0;
    for (index, who) in EVERYONE.into_iter().enumerate() {
        for seed in 0..40 {
            let seed = seed + 40 * index as u64 + 9_000;
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            scene.outfits.stock = Some(crate::bridge_wars::black::every());
            scene.stand(MATE, Vec2::new(2.0, 0.0));
            squad.black_room(&mut bot, &scene.view());
            let Some((first, second)) = bot.black.combos.together[0] else {
                continue;
            };
            pairs += 1;
            assert!(bot.black.combos.lasting.keen.is_some_and(|keen| keen > 0.0));
            let cost = |scene: &Scene, kind: Utility| {
                crate::bridge_wars::price(Ware::Utility(kind), &scene.outfits.kit(SEAT), &scene.outfits.team(SEAT)).expect("sold").1
            };
            let (a, b) = (cost(&scene, first), cost(&scene, second));
            assert_eq!(super::super::combos::held_back_for(&bot, &scene.view(), first), b);
            assert_eq!(super::super::combos::held_back_for(&bot, &scene.view(), second), a);
            // Enough for either alone: neither bought.
            scene.purses[SEAT][skull] = a.max(b);
            let half = |ware: Option<Ware>| ware.is_some_and(|ware| ware == Ware::Utility(first) || ware == Ware::Utility(second));
            assert!(!half(black_buys(&bot, &scene.view())), "{who}: one of {first:?} and {second:?} bought alone");
            // Holding one, the other as soon as it can be paid for.
            scene.give(SEAT, first, 1);
            scene.purses[SEAT][skull] = b;
            assert_eq!(super::super::combos::held_back_for(&bot, &scene.view(), second), 0);
        }
    }
    assert!(pairs >= 10, "a pair to buy together in {pairs} lives of 640");
}

/// Since 2026-12-16: a bot keen on combos that meant to buy both halves of
/// one of the stall's own pairs together, and died holding neither, means
/// to buy both in its next life too, first, keeping its skulls for both;
/// its keenness is its own over its deaths; and once it holds both, it
/// saves for them no more.
#[test]
fn a_pair_saved_for_is_saved_for_over_a_death() {
    let mut saved = 0;
    let mut lived = [0u32; 3];
    for (index, who) in EVERYONE.into_iter().enumerate() {
        for seed in 0..40 {
            let seed = seed + 40 * index as u64 + 9_000;
            let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Team(1)), seed, who, Vec2::ZERO, 0.5);
            scene.outfits.stock = Some(crate::bridge_wars::black::every());
            scene.stand(MATE, Vec2::new(2.0, 0.0));
            squad.black_room(&mut bot, &scene.view());
            let Some(pair) = bot.black.combos.together[0] else {
                continue;
            };
            assert_eq!(bot.black.combos.lasting.saving, Some(pair), "{who}");
            let keen = bot.black.combos.lasting.keen;
            // (Saved for in none to two more lives: here, one at least.)
            let lives = bot.black.combos.lasting.lives;
            assert!(lives <= 2, "{who}: {lives}");
            lived[usize::from(lives)] += 1;
            if lives == 0 {
                assert_eq!(bot.black.reborn().combos.lasting.saving, None, "{who}: saved for past its lives");
                continue;
            }
            // Dead, and up again: the pair first in what it means to buy.
            bot.black = bot.black.reborn();
            assert_eq!(bot.black.combos.lasting.lives, lives - 1, "{who}");
            assert_eq!(bot.black.combos.lasting.keen, keen, "{who}: keen thrown again");
            assert!(bot.black.combos.together[0].is_none() && bot.black.wish.is_empty());
            squad.black_room(&mut bot, &scene.view());
            assert_eq!(bot.black.combos.together[0], Some(pair), "{who}");
            let first: Vec<Utility> = bot.black.wish.iter().map(|&(kind, _)| kind).take(2).collect();
            assert_eq!(first, vec![pair.0, pair.1], "{who}");
            assert!(super::super::combos::held_back_for(&bot, &scene.view(), pair.0) > 0, "{who}: nothing kept back");
            // Holding both: saved for no more.
            scene.give(SEAT, pair.0, 1);
            scene.give(SEAT, pair.1, 1);
            squad.mind_combo(&mut bot, &scene.view(), FRAME);
            assert_eq!(bot.black.combos.lasting.saving, None, "{who}");
            saved += 1;
        }
    }
    assert!(saved >= 10, "saved for in {saved} lives of 640");
    assert!(lived.iter().all(|&lives| lives * 6 >= lived.iter().sum::<u32>()), "lives more saved for: {lived:?}");
}

/// Since 2026-12-16: holding a Ground Slam and a Giant Potion, a bot keen
/// on combos going in at someone of another team in the slam's reach
/// drinks the potion for the slam, and the combo is under way at once; it
/// slams the less readily before it has. With no slam in hand, nothing is
/// drunk for one.
#[test]
fn a_slam_in_hand_has_the_giant_drunk_for_it_first() {
    let mut drunk = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed, who, Vec2::ZERO, 0.6);
        scene.stand(0, Vec2::new(7.0, 0.0));
        bot.foe = Some(0);
        scene.give(SEAT, Utility::Giant, 1);
        let facts = Facts::of(&bot, &scene.view());
        assert_eq!(squad.giant_for_the_slam(&mut bot, &scene.view(), &facts), 0.0, "{who}: for a slam it does not hold");
        scene.give(SEAT, Utility::Slam, 1);
        let rate = squad.giant_for_the_slam(&mut bot, &scene.view(), &facts);
        let keen = squad.combo_keen(&mut bot);
        assert_eq!(rate > 0.0, keen > 0.0, "{who}: {rate} at {keen}");
        let waits = squad.waits_for(&mut bot, &scene.view(), Utility::Slam, false);
        assert!(waits <= 1.0 && (keen <= 0.0 || waits < 1.0), "{who}: {waits} at {keen}");
        if rate <= 0.0 {
            continue;
        }
        let nerves = squad.nerves(&mut bot);
        let mut drank = false;
        for _ in 0..(10.0 / FRAME) as usize {
            scene.now += FRAME;
            let facts = Facts::of(&bot, &scene.view());
            if squad.giant(&mut bot, &scene.view(), &facts, &nerves, FRAME) {
                drank = true;
                break;
            }
        }
        if !drank {
            assert!(rate < 0.5, "{who}: not drunk in 10 s at {rate} a second");
            continue;
        }
        assert!(bot.black.fight.last.is_some_and(|used| used.why == super::super::fight::Why::ForTheSlam as usize), "{who}");
        squad.combo_after(&mut bot, &scene.view(), Utility::Giant);
        assert!(bot.black.combos.plan.is_some_and(|plan| plan.combo == Combo::GiantThenSlam), "{who}: drunk for the slam and no combo");
        drunk += 1;
    }
    assert!((20..=60).contains(&drunk), "drunk for the slam in {drunk} of 64");
}

/// Since later on 2026-12-16: a bot keen on combos uses the second half of
/// one of the stall's other pairs the less readily while it holds the
/// first ready, as its slam waits for its Giant Potion: the slam for its
/// Lifeline (and not with its teammate down), the RC Bomb for its dart,
/// the Graveyard for its EMP; never at home, nor with nothing of the first
/// in hand, nor one not keen on combos.
#[test]
fn the_second_half_waits_for_the_first_but_at_home() {
    let mut keen_ones = 0;
    for seed in 0..64 {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed + 7_000, who, Vec2::ZERO, 0.6);
        scene.stand(MATE, Vec2::new(3.0, 0.0));
        let keen = squad.combo_keen(&mut bot);
        keen_ones += usize::from(keen > 0.0);
        for (first, second) in [(Utility::Grip, Utility::Slam), (Utility::Dart, Utility::RcBomb), (Utility::Emp, Utility::Graveyard)] {
            assert_eq!(squad.waits_for(&mut bot, &scene.view(), second, false), 1.0, "{who}: {second:?} waits with nothing to wait for");
            scene.give(SEAT, first, 1);
            let waits = squad.waits_for(&mut bot, &scene.view(), second, false);
            assert_eq!(waits < 1.0, keen > 0.0, "{who}: {second:?} at {keen}: {waits}");
            assert!(waits >= 0.15 - 1e-4, "{who}: {second:?} at {keen}: {waits}");
            assert_eq!(squad.waits_for(&mut bot, &scene.view(), second, true), 1.0, "{who}: {second:?} at home");
            if first == Utility::Grip {
                scene.seen[MATE].alive = false;
                assert_eq!(squad.waits_for(&mut bot, &scene.view(), second, false), 1.0, "{who}: a Lifeline to nobody");
                scene.stand(MATE, Vec2::new(3.0, 0.0));
            }
            scene.give(SEAT, first, 0);
        }
    }
    assert!((16..=56).contains(&keen_ones), "{keen_ones} of 64 keen on combos");
}

/// Since later on 2026-12-16: holding a stick and a Sleep Dart, the moment
/// a bot would throw the stick at someone of another team out on a
/// bridge, it now and then darts them first, and holds the stick while
/// the dart flies; never without a stick or a dart, at someone on land,
/// at a teammate, or one not keen on combos.
#[test]
fn a_dart_now_and_then_goes_before_a_stick_at_someone_out_on_a_bridge() {
    let before = |seed: u64, stick: bool, dart: bool, on_land: bool, mate: bool| -> bool {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, false);
        if stick {
            scene.give(SEAT, Utility::Dynamite, 1);
        }
        if !dart {
            scene.give(SEAT, Utility::Dart, 0);
        }
        if on_land {
            let home = scene.nav.heart(Region::Team(1));
            let ashore = bot.body.at.xz();
            scene.stand(0, ashore + (home - ashore).normalize() * 8.5);
        }
        let whom = if mate { MATE } else { 0 };
        if mate {
            let there = scene.seen[0].at.xz();
            scene.stand(MATE, there);
        }
        let mut order = Order::default();
        let keen = squad.combo_keen(&mut bot);
        if !squad.dart_before_stick(&mut bot, &scene.view(), Some(whom), &mut order) {
            assert!(order.black.is_none());
            return false;
        }
        assert!(keen > 0.0, "{who}: darted for a stick at {keen}");
        assert!(matches!(order.black, Some(Use::Dart { .. })), "{who}: {:?}", order.black);
        assert_eq!(bot.black.fight.last.map(|used| Why::ALL[used.why]), Some(Why::ForAStick));
        let plan = bot.black.combos.plan.expect("the combo begun");
        assert_eq!((plan.combo, plan.on), (Combo::DartThenDynamite, Some(0)));
        // The stick held while the dart flies, and no second dart.
        assert!(Squad::stick_waits(&bot, scene.now + 0.1));
        assert!(!Squad::stick_waits(&bot, plan.from + 0.31));
        scene.now += 0.1;
        let mut order = Order::default();
        assert!(!squad.dart_before_stick(&mut bot, &scene.view(), Some(0), &mut order) && order.black.is_none());
        true
    };
    let darted = (0..64).filter(|&seed| before(seed, true, true, false, false)).count();
    // (Off since later on 2026-12-16, never played in whole games: then
    // never.)
    if !super::super::combos::DART_THEN_DYNAMITE {
        assert_eq!(darted, 0, "darted for a stick with the combo off");
        return;
    }
    assert!((16..=58).contains(&darted), "darted first in {darted} of 64");
    assert!(!(0..64).any(|seed| before(seed, false, true, false, false)), "darted for a stick it does not hold");
    assert!(!(0..64).any(|seed| before(seed, true, false, false, false)), "darted with no dart");
    assert!(!(0..64).any(|seed| before(seed, true, true, true, false)), "darted for a stick at someone on land");
    assert!(!(0..64).any(|seed| before(seed, true, true, false, true)), "darted its teammate");
}

/// Darted for it, whoever sleeps out on the bridge is whom the stick is
/// for, where they lie, the readier; nobody who did not fall asleep is,
/// and a dart that missed is let go of.
#[test]
fn the_stick_is_for_whoever_the_dart_put_to_sleep() {
    let follow = |seed: u64, asleep: bool| -> Option<bool> {
        let who = EVERYONE[seed as usize % EVERYONE.len()];
        let (mut scene, mut squad, mut bot) = on_a_bridge(seed, who, 8.5, false);
        scene.give(SEAT, Utility::Dynamite, 1);
        let mut order = Order::default();
        if !squad.dart_before_stick(&mut bot, &scene.view(), Some(0), &mut order) {
            return None;
        }
        let there = scene.seen[0].at.xz();
        assert!(squad.stick_for_a_sleeper(&bot, &scene.view()).is_none(), "{who}: for them before the dart came");
        let flight = there.distance(bot.body.at.xz()) / DART_SPEED;
        within(&mut scene, flight + 0.05, |_| None::<()>);
        scene.seen[0].asleep = asleep;
        squad.mind_combo(&mut bot, &scene.view(), FRAME);
        let found = squad.stick_for_a_sleeper(&bot, &scene.view());
        if asleep {
            let (on, at, boost) = found.expect("the sleeper the stick is for");
            assert_eq!(on, 0);
            assert!(at.distance(there) < 0.01 && (3.0..7.0).contains(&boost), "{who}: at {at}, {boost}");
        } else {
            assert!(found.is_none(), "{who}: for someone awake");
            within(&mut scene, 0.4, |_| None::<()>);
            squad.mind_combo(&mut bot, &scene.view(), FRAME);
            assert!(bot.black.combos.plan.is_none(), "{who}: a missed dart's combo kept");
        }
        Some(found.is_some())
    };
    let slept = (0..64).filter_map(|seed| follow(seed, true)).count();
    if !super::super::combos::DART_THEN_DYNAMITE {
        assert_eq!(slept, 0, "darted for a stick with the combo off");
        return;
    }
    assert!(slept >= 16, "darted for a stick in {slept} lives of 64");
    assert!((0..64).filter_map(|seed| follow(seed, false)).all(|found| !found));
}
