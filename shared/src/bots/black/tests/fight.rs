//! The tests of `fight` (Hajun's asks of 2026-12-14 about the computer's
//! players: the Ground Slam, the Sleep Dart and the Giant Potion: when one
//! of the computer's players uses each). Each case of his shown two ways,
//! as the rest of these tests show theirs: **its spread**, that over many
//! throws one bot does it soon, another late and another not at all; and
//! **its good sense**, that none does what no player would, over every seed
//! and every kind, and a good one hardly ever what a poor one sometimes
//! does.

#[allow(unused_imports)]
use super::*;
use crate::bots::black::fight::{GIANT_REACH, Why};

/// Land round `centre`: `region`'s out to `inner` metres, `ring`'s from
/// there out to `outer`, its top 0.25 m up; on the town's map, whose
/// islands and anchors stand where they stand.
fn land_at(centre: Vec2, inner: f32, region: Region, outer: f32, ring: Region) -> Nav {
    let side = ((outer + 4.0) * 4.0) as usize;
    let mut grid = Grid::blank(side, side, centre - Vec2::splat(outer + 4.0));
    for row in 0..side {
        for column in 0..side {
            let away = grid.centre_of(column, row).distance(centre);
            if away <= outer {
                let here = if away <= inner { region } else { ring };
                grid.set(column, row, Some(0.25), away <= outer - 0.5, Some(here));
            }
        }
    }
    Nav::new(Arc::new(grid))
}

/// That whoever is in `seat` is going `velocity`, as the bot's squad has
/// seen them go.
fn going(squad: &mut Squad, scene: &Scene, seat: usize, velocity: Vec2) {
    if squad.tracks.len() < ARENA_SEATS {
        squad.tracks.resize(ARENA_SEATS, Track::default());
    }
    squad.tracks[seat] = Track {
        known: true,
        at: scene.seen[seat].at.xz(),
        since: scene.now,
        velocity,
        last: velocity,
        turning: 0.0,
    };
}

/// The bot's slams over `secs` seconds as `fix` sets the scene: when the
/// first came, and why, if it slammed.
fn slams(seed: u64, who: &str, competence: f32, nav: Nav, from: Vec2, fix: &dyn Fn(&mut Scene, &mut Squad, &mut Bot), secs: f32) -> Option<(f32, Use, Why)> {
    let (mut scene, mut squad, mut bot) = set(nav, seed, who, from, competence);
    fix(&mut scene, &mut squad, &mut bot);
    let nerves = squad.nerves(&mut bot);
    let (when, slam) = used(&mut scene, secs, |scene| {
        let facts = Facts::of(&bot, &scene.view());
        squad.slam(&mut bot, &scene.view(), &facts, &nerves, FRAME)
    })?;
    let why = Why::ALL[bot.black.fight.last.expect("a slam is told").why];
    Some((when, slam, why))
}

/// Where a slam that went `slam` from `from` comes down.
fn down_at(from: Vec2, slam: &Use) -> Vec2 {
    let Use::Slam { heading, far } = *slam else { panic!("{slam:?}") };
    from + ahead(heading) * far
}

/// Hajun: "use to engage in a fight". A bot going at someone, one alone,
/// slams them from the slam's reach before it is on them: a fighter oftener
/// than a keeper, each in its own time, and onto them.
#[test]
fn a_slam_opens_a_fight_it_goes_into() {
    let from = Vec2::new(-4.0, 0.0);
    let them = Vec2::new(3.0, 0.0);
    let goes_at = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(0, them);
        bot.foe = Some(0);
        bot.goal = Goal::Hunt;
    };
    let fighter: Vec<(f32, Use, Why)> = (0..40).filter_map(|seed| slams(seed, "ISTP", 0.6, land(12.0, Region::Middle), from, &goes_at, 3.0)).collect();
    let keeper = (0..40).filter(|seed| slams(*seed, "ISFJ", 0.6, land(12.0, Region::Middle), from, &goes_at, 3.0).is_some()).count();
    assert!((16..=38).contains(&fighter.len()) && fighter.len() > keeper + 5, "the fighter {}, the keeper {keeper}", fighter.len());
    assert!(spread(&fighter.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 1.0));
    for (_, slam, why) in &fighter {
        assert_eq!(*why, Why::Engage);
        assert!(down_at(from, slam).distance(them) < SLAM_RADIUS * 0.85, "it comes down at {}", down_at(from, slam));
    }
    // Someone it is not going at, merely about, whole: hardly ever.
    let about = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(0, them);
        bot.goal = Goal::Collect;
    };
    let idle = (0..40).filter(|seed| slams(*seed, "ISTP", 0.6, land(12.0, Region::Middle), from, &about, 3.0).is_some()).count();
    assert!(idle < fighter.len(), "at someone merely about {idle} of 40, going at them {}", fighter.len());
}

/// Hajun: "or to engage in a raid". On a raid, at whoever stands on the
/// island it raids, the bolder the readier.
#[test]
fn a_slam_opens_a_raid_onto_whoever_is_home() {
    let layout = ArenaMap::Town.layout();
    let island = layout.islands[2];
    let toward = (Vec2::ZERO - island).normalize();
    let nav = || land_at(island, layout.island_radius, Region::Team(2), layout.island_radius + 20.0, Region::Middle);
    let from = island + toward * (layout.island_radius + 4.0);
    let home = island + toward * (layout.island_radius - 3.0);
    let raids = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(2, home);
        bot.goal = Goal::Raid(2);
    };
    let bold: Vec<(f32, Use, Why)> = (0..40).filter_map(|seed| slams(seed, "ESTP", 0.6, nav(), from, &raids, 1.5)).collect();
    let wary = (0..40).filter(|seed| slams(*seed, "ISFJ", 0.6, nav(), from, &raids, 1.5).is_some()).count();
    assert!((14..=38).contains(&bold.len()) && bold.len() > wary, "the bold {}, the wary {wary}", bold.len());
    assert!(spread(&bold.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 1.0));
    assert!(bold.iter().all(|(_, _, why)| *why == Why::Raid));
}

/// Hajun: "use like a bait like run away and then turn back and then use it
/// at the chaser and kill them". Getting away with one after it, it turns
/// and slams them, the readier the more of its health it has; and then it
/// is in the fight with them: on them before anyone while they lie flat,
/// and not getting away again meanwhile ([`Squad::fight_stays`]). With
/// others after it too, only a poor player does.
#[test]
fn a_bait_turns_on_the_one_after_it_and_stays_in_the_fight() {
    let from = Vec2::new(-2.0, 0.0);
    let chaser = Vec2::new(4.5, 0.0);
    let chased = |health: f32, others: bool| {
        move |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
            scene.stand(0, chaser);
            going(squad, scene, 0, Vec2::new(-8.0, 0.0));
            if others {
                // (Coming at it from another side, not where the slam
                // would come down: that would be a slam onto two.)
                scene.stand(2, Vec2::new(1.0, -8.0));
                going(squad, scene, 2, Vec2::new(-3.0, 4.0));
            }
            scene.seen[SEAT].health = health;
            bot.goal = Goal::Retreat;
        }
    };
    let baits: Vec<(f32, Use, Why)> = (0..40).filter_map(|seed| slams(seed, "ISTP", 0.6, land(12.0, Region::Middle), from, &chased(0.4, false), 2.0)).collect();
    assert!(baits.len() >= 20, "a bait in {} of 40", baits.len());
    assert!(spread(&baits.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 0.6));
    assert!(baits.iter().all(|(_, _, why)| *why == Why::Bait));
    // The more of its health, the readier.
    let low = (0..40).filter(|seed| slams(*seed, "ISTP", 0.6, land(12.0, Region::Middle), from, &chased(0.15, false), 2.0).is_some()).count();
    assert!(low < baits.len(), "at 15% {low}, at 40% {}", baits.len());
    // Two after it: a poor player now and then, a good one hardly ever.
    let two = |competence: f32| {
        (0..60)
            .filter(|seed| {
                slams(*seed, "ISTP", competence, land(12.0, Region::Middle), from, &chased(0.4, true), 2.0).is_some_and(|(_, _, why)| why == Why::Bait)
            })
            .count()
    };
    let (bronze, master) = (two(0.0), two(1.0));
    assert!(bronze > master && master <= 4, "with two after it: Bronze {bronze} of 60, Grandmaster {master}");
    // Having turned: on them, staying over them, and in the fight.
    for seed in 0..20 {
        let (mut scene, mut squad, mut bot) = set(land(12.0, Region::Middle), seed, "ISTP", from, 0.6);
        chased(0.4, false)(&mut scene, &mut squad, &mut bot);
        let nerves = squad.nerves(&mut bot);
        let Some(_) = used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.slam(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        }) else {
            continue;
        };
        assert_eq!(bot.prey, Some(0), "seed {seed}");
        assert_eq!(bot.downed, Some((0, None)), "seed {seed}");
        assert!(squad.fight_stays(&bot, &scene.view()), "seed {seed}: back to getting away");
        // Their health gone, or they gone off: no longer.
        scene.seen[0].alive = false;
        assert!(!squad.fight_stays(&bot, &scene.view()), "seed {seed}: staying for nobody");
    }
}

/// Hajun: "or use it when there is multiple ppl fighting". Onto three
/// together a bot is readier than onto two, and onto two than onto one.
#[test]
fn a_slam_goes_readier_onto_more() {
    let from = Vec2::new(-4.0, 0.0);
    let bunch = |many: usize| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            for (index, at) in [Vec2::new(2.0, 0.6), Vec2::new(2.6, -0.8), Vec2::new(3.2, 0.2)].iter().take(many).enumerate() {
                scene.stand([0, 2, 3][index], *at);
            }
            bot.goal = Goal::Collect;
        }
    };
    let soon = |many: usize| -> Vec<f32> { times(40, |seed| slams(seed, "ENTJ", 0.6, land(12.0, Region::Middle), from, &bunch(many), 4.0).map(|(when, ..)| when)) };
    let (one, two, three) = (soon(1), soon(2), soon(3));
    let mean = |times: &[f32]| times.iter().sum::<f32>() / times.len().max(1) as f32;
    assert!(two.len() > one.len() && three.len() >= two.len(), "onto one {}, two {}, three {}", one.len(), two.len(), three.len());
    assert!(mean(&three) < mean(&two), "three in {:.2} s, two in {:.2} s", mean(&three), mean(&two));
}

/// A slam never comes down where there is nothing under it, nor on a
/// bridge that is coming down; never at someone lying flat; and someone on
/// a plain jump is not out of its way, as the slam's own rule has it
/// (`slam::escapes`): only a Leap Potion takes them out of it. Over every
/// kind and every case.
#[test]
fn a_slam_never_goes_onto_nothing_whatever_the_case() {
    let from = Vec2::new(0.0, 7.0);
    for (index, who) in EVERYONE.iter().enumerate() {
        for seed in 0..6 {
            let seed = seed + 10 * index as u64;
            for goal in [Goal::Retreat, Goal::Hunt, Goal::Collect] {
                let over = |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
                    scene.stand(0, Vec2::new(0.0, 13.5));
                    going(squad, scene, 0, Vec2::new(0.0, -6.0));
                    bot.foe = Some(0);
                    bot.goal = goal;
                };
                assert!(slams(seed, who, 0.0, land(12.0, Region::Middle), from, &over, 3.0).is_none(), "{who}, seed {seed}: onto no ground, {goal:?}");
                let flat = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
                    scene.stand(0, Vec2::new(0.0, 2.0)).flat = true;
                    bot.foe = Some(0);
                    bot.goal = goal;
                };
                assert!(slams(seed, who, 0.0, land(12.0, Region::Middle), from, &flat, 3.0).is_none(), "{who}, seed {seed}: onto someone flat");
            }
        }
    }
    // Someone a hop up is slammed as anyone is; on a Leap Potion, as a
    // slip only.
    let hop = |leap: bool| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            scene.stand(0, Vec2::new(3.0, 0.0)).at.y += 0.9;
            if leap {
                scene.outfits.kits[0].leap_until = 400;
            }
            bot.foe = Some(0);
            bot.goal = Goal::Hunt;
        }
    };
    let hops = (0..40).filter(|seed| slams(*seed, "ISTP", 1.0, land(12.0, Region::Middle), Vec2::new(-4.0, 0.0), &hop(false), 3.0).is_some()).count();
    let leaps = (0..40).filter(|seed| slams(*seed, "ISTP", 1.0, land(12.0, Region::Middle), Vec2::new(-4.0, 0.0), &hop(true), 3.0).is_some()).count();
    assert!(hops >= 12 && leaps <= 3, "a hop {hops} of 40, a leap {leaps}");
}

/// The bot's darts over `secs` seconds as `fix` sets the scene: when the
/// first came, and why, if it threw one.
fn darts(seed: u64, who: &str, competence: f32, nav: Nav, from: Vec2, fix: &dyn Fn(&mut Scene, &mut Squad, &mut Bot), secs: f32) -> Option<(f32, Use, Why, Bot, f32)> {
    let (mut scene, mut squad, mut bot) = set(nav, seed, who, from, competence);
    fix(&mut scene, &mut squad, &mut bot);
    let nerves = squad.nerves(&mut bot);
    let (when, dart) = used(&mut scene, secs, |scene| {
        let facts = Facts::of(&bot, &scene.view());
        squad.dart(&mut bot, &scene.view(), &facts, &nerves, FRAME)
    })?;
    let why = Why::ALL[bot.black.fight.last.expect("a dart is told").why];
    let now = scene.now;
    Some((when, dart, why, bot, now))
}

/// Hajun: "use it to sleep the defender when raiding so that u can break
/// the anchor". On a raid for the anchor, ashore or on its way in near, a
/// bot darts whoever stands by it, each in its own time, and leaves them
/// asleep (`Mind::spares`) for the anchor.
#[test]
fn a_dart_sleeps_the_defender_for_the_anchor() {
    let layout = ArenaMap::Town.layout();
    let island = layout.islands[2];
    let anchor = layout.anchors[2];
    let toward = (Vec2::ZERO - island).normalize();
    let nav = || land_at(island, layout.island_radius, Region::Team(2), layout.island_radius + 20.0, Region::Middle);
    let defender = anchor + toward.perp() * 2.0;
    let ashore = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(2, defender);
        bot.goal = Goal::Raid(2);
        bot.raiding_since = Some(scene.now - 1.0);
        bot.aim = Aim::Anchor;
    };
    let ashore_from = island + toward * (layout.island_radius - 1.0);
    let thrown: Vec<(f32, Use, Why, Bot, f32)> = (0..40).filter_map(|seed| darts(seed, "INTJ", 0.6, nav(), ashore_from, &ashore, 3.0)).collect();
    assert!(thrown.len() >= 30, "ashore: {} of 40", thrown.len());
    assert!(spread(&thrown.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 0.6));
    for (_, _, why, bot, now) in &thrown {
        assert_eq!(*why, Why::Defender);
        assert!(bot.black.spares(2, *now + 4.0), "the defender woken at once");
        assert!(!bot.black.spares(2, *now + 7.0), "left asleep for good");
    }
    // On its way in, near, with anchors fair game to it: too.
    let coming = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(2, defender);
        bot.goal = Goal::Raid(2);
        bot.anchors_from = 0.0;
    };
    let way_in = island + toward * (layout.island_radius + 6.0);
    let on_the_way = times(40, |seed| darts(seed, "INTJ", 0.6, nav(), way_in, &coming, 3.0).map(|(when, ..)| when));
    assert!(on_the_way.len() >= 24, "on its way in: {} of 40", on_the_way.len());
    // And ashore, there for their anchor while they sleep, whatever it
    // would have gone for (`DART_THEN_THE_ANCHOR`); not with a teammate of
    // its own at it, and not once they are up. A poor player now and then
    // forgets.
    let then = |seed: u64, competence: f32, mate_at_it: bool, later: f32| -> Option<Aim> {
        let (_, _, why, mut bot, now) = darts(seed, "INTJ", competence, nav(), way_in, &coming, 3.0)?;
        assert_eq!(why, Why::Defender);
        let (mut scene, mut squad, _) = set(nav(), seed, "INTJ", ashore_from, competence);
        scene.now = now + later;
        scene.stand(2, defender);
        bot.body.at = Vec3::new(ashore_from.x, 0.0, ashore_from.y);
        bot.raiding_since = Some(scene.now);
        bot.aim = Aim::Loot;
        if mate_at_it {
            squad.strikers[2] = Some(MATE);
        }
        squad.mind_darted(&mut bot, &scene.view());
        Some(bot.aim)
    };
    let good: Vec<Aim> = (0..40).filter_map(|seed| then(seed, 1.0, false, 1.0)).collect();
    let forgot = good.iter().filter(|aim| **aim != Aim::Anchor).count();
    assert!(good.len() >= 24 && forgot <= 2, "a good player forgot {forgot} of {}", good.len());
    let poor = (0..40).filter_map(|seed| then(seed, 0.0, false, 1.0)).filter(|aim| *aim != Aim::Anchor).count();
    assert!((1..=24).contains(&poor) && poor > forgot, "a poor player forgot {poor} times");
    assert!((0..40).filter_map(|seed| then(seed, 1.0, true, 1.0)).all(|aim| aim == Aim::Loot), "two at an anchor");
    assert!((0..40).filter_map(|seed| then(seed, 1.0, false, 9.0)).all(|aim| aim == Aim::Loot), "for the anchor long after");
    // With anchors not yet fair game to it, on its way in: not for that.
    let early = |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
        coming(scene, squad, bot);
        bot.anchors_from = 900.0;
    };
    let not_yet = (0..40).filter(|seed| darts(*seed, "INTJ", 0.6, nav(), way_in, &early, 3.0).is_some_and(|(_, _, why, ..)| why == Why::Defender)).count();
    assert_eq!(not_yet, 0, "a defender darted for an anchor it is not there for");
}

/// A Knight that guards the anchor a bot raids for (since later on
/// 2026-12-15, mine: `fight::DART_THE_GUARD`, the Knight guarding its
/// owner's anchor since then): darted ashore, each bot in its own time; a
/// Knight of a team it does not raid, or one far from the anchor, not for
/// that; and asleep there, left be while the bot is about the anchor
/// (`fight::LET_THE_GUARD_SLEEP`), and minded as ever awake.
#[test]
fn a_dart_sleeps_a_knight_that_guards_the_anchor_it_raids_for_and_leaves_it_asleep() {
    use crate::bridge_wars::black::knight::GUARDS;
    use crate::bridge_wars::{Down, Lying};
    if !GUARDS {
        return;
    }
    let layout = ArenaMap::Town.layout();
    let island = layout.islands[2];
    let anchor = layout.anchors[2];
    let toward = (Vec2::ZERO - island).normalize();
    let nav = || land_at(island, layout.island_radius, Region::Team(2), layout.island_radius + 20.0, Region::Middle);
    let ashore_from = island + toward * (layout.island_radius - 1.0);
    let raid = |owner: usize, at: Vec2| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            scene.unit(UnitKind::Knight, owner, at);
            bot.goal = Goal::Raid(2);
            bot.raiding_since = Some(scene.now - 1.0);
            bot.aim = Aim::Anchor;
        }
    };
    let guard = anchor + toward.perp() * 2.0;
    let thrown: Vec<(f32, Use, Why, Bot, f32)> = (0..40).filter_map(|seed| darts(seed, "INTJ", 0.6, nav(), ashore_from, &raid(2, guard), 3.0)).collect();
    assert!(thrown.len() >= 28, "ashore: {} of 40", thrown.len());
    assert!(thrown.iter().all(|(_, _, why, ..)| *why == Why::Guard));
    assert!(spread(&thrown.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 0.6));
    for (seed, owner, at) in (0..40).flat_map(|seed| [(seed, 3, guard), (seed, 2, island - toward * (layout.island_radius - 1.0))]) {
        assert!(
            darts(seed, "INTJ", 0.6, nav(), ashore_from, &raid(owner, at), 3.0).is_none_or(|(_, _, why, ..)| why != Why::Guard),
            "a Knight of seat {owner}'s at {at}"
        );
    }
    // Asleep by the anchor: left be; awake, minded.
    let minded = |seed: u64, asleep: bool| -> Option<(Option<Vec2>, Option<u32>)> {
        let (mut scene, mut squad, mut bot) = set(nav(), seed, "ESTP", anchor - toward.perp() * 1.5, 0.5);
        let id = scene.unit(UnitKind::Knight, 2, guard);
        if asleep {
            scene.units[0].lying = Lying { kind: Down::Asleep, left: 4.0 };
        }
        bot.goal = Goal::Raid(2);
        bot.raiding_since = Some(scene.now - 1.0);
        bot.aim = Aim::Anchor;
        let mut order = Order::default();
        let walk = squad.mind_units(&mut bot, &scene.view(), RUN_SPEED, None, &mut order);
        let minded = bot.black.units.iter().any(|&(unit, ..)| unit == id);
        minded.then_some((walk, order.unit))
    };
    assert!((0..40).all(|seed| minded(seed, true).is_none()), "a guard asleep minded");
    assert!((0..40).filter_map(|seed| minded(seed, false)).count() >= 30, "a guard awake let be");
}

/// Hajun: "or use it when its 1v2 so u sleep one and just focus on one".
/// Two of another team on it and its teammate not by: it darts the one it
/// is not fighting, leaves them asleep until the sleep is nearly out, and
/// fights the other. Not with its teammate by, nor with three.
#[test]
fn a_dart_sleeps_one_of_two() {
    let two = |mate: bool, three: bool| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            scene.stand(0, Vec2::new(3.0, 1.0));
            scene.stand(2, Vec2::new(4.5, -2.5));
            if three {
                scene.stand(3, Vec2::new(5.0, 3.0));
            }
            if mate {
                scene.stand(MATE, Vec2::new(-2.0, 1.0));
            }
            bot.foe = Some(0);
            bot.goal = Goal::Guard;
        }
    };
    let thrown: Vec<(f32, Use, Why, Bot, f32)> = (0..40).filter_map(|seed| darts(seed, "INTJ", 0.6, land(20.0, Region::Middle), Vec2::ZERO, &two(false, false), 3.0)).collect();
    assert!(thrown.len() >= 26, "one of two: {} of 40", thrown.len());
    assert!(spread(&thrown.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 0.6));
    let straight = heading(Vec2::new(4.5, -2.5));
    for (_, dart, why, bot, now) in &thrown {
        assert_eq!(*why, Why::Pair);
        let Use::Dart { heading } = *dart else { panic!("{dart:?}") };
        assert!((heading - straight).abs() < 0.2, "thrown at the one it fights");
        assert!(bot.black.spares(2, *now + 2.0) && !bot.black.spares(0, *now + 2.0));
        assert!(!bot.black.spares(2, *now + 5.6), "left asleep past its waking");
        assert_eq!(bot.black.fight.pair.map(|(sleeper, other, _)| (sleeper, other)), Some((2, 0)));
    }
    let with_mate = (0..40).filter(|seed| darts(*seed, "INTJ", 0.6, land(20.0, Region::Middle), Vec2::ZERO, &two(true, false), 3.0).is_some_and(|(_, _, why, ..)| why == Why::Pair)).count();
    let with_three = (0..40).filter(|seed| darts(*seed, "INTJ", 0.6, land(20.0, Region::Middle), Vec2::ZERO, &two(false, true), 3.0).is_some_and(|(_, _, why, ..)| why == Why::Pair)).count();
    assert_eq!((with_mate, with_three), (0, 0), "one of two with its teammate by, or of three");
}

/// Hajun: "or use it when someone is chasing u and ur low hp". Hurt, with
/// someone coming at it, readier than with someone merely by; and never at
/// anyone lying down, whatever the case, by any kind.
#[test]
fn a_dart_for_the_hurt_and_chased_and_never_at_the_flat() {
    let hurt = |coming: bool| {
        move |scene: &mut Scene, squad: &mut Squad, _: &mut Bot| {
            scene.stand(0, Vec2::new(4.0, 2.0));
            going(squad, scene, 0, if coming { Vec2::new(-6.0, -3.0) } else { Vec2::new(6.0, 3.0) });
            scene.seen[SEAT].health = 0.2;
        }
    };
    let coming = (0..40).filter(|seed| darts(*seed, "INFP", 0.6, land(20.0, Region::Middle), Vec2::ZERO, &hurt(true), 3.0).is_some()).count();
    let by = (0..40).filter(|seed| darts(*seed, "INFP", 0.6, land(20.0, Region::Middle), Vec2::ZERO, &hurt(false), 3.0).is_some()).count();
    assert!(coming >= 24 && coming > by, "coming at it {coming}, going by {by}");
    for (index, who) in EVERYONE.iter().enumerate() {
        for seed in 0..4 {
            let seed = seed + 10 * index as u64;
            let flat = |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
                scene.stand(0, Vec2::new(3.0, 1.0)).flat = true;
                scene.stand(2, Vec2::new(4.5, -2.5)).asleep = true;
                scene.seen[2].flat = true;
                going(squad, scene, 0, Vec2::new(-6.0, 0.0));
                scene.seen[SEAT].health = 0.2;
                bot.goal = Goal::Retreat;
            };
            assert!(darts(seed, who, 0.0, land(20.0, Region::Middle), Vec2::ZERO, &flat, 3.0).is_none(), "{who}, seed {seed}: a dart at someone lying down");
        }
    }
}

/// Whether the bot puts its Giant Potion to its mouth within `secs`
/// seconds as `fix` sets the scene: when, and why.
fn drinks(seed: u64, who: &str, competence: f32, nav: Nav, from: Vec2, fix: &dyn Fn(&mut Scene, &mut Squad, &mut Bot), secs: f32) -> Option<(f32, Why)> {
    let (mut scene, mut squad, mut bot) = set(nav, seed, who, from, competence);
    fix(&mut scene, &mut squad, &mut bot);
    let nerves = squad.nerves(&mut bot);
    let (when, ()) = within(&mut scene, secs, |scene| {
        let facts = Facts::of(&bot, &scene.view());
        squad.giant(&mut bot, &scene.view(), &facts, &nerves, FRAME).then_some(())
    })?;
    Some((when, Why::ALL[bot.black.fight.last.expect("a potion is told").why]))
}

/// Hajun: "when ur defending ur anchor from an invader". At home, someone
/// of another team come onto its island: drunk, each in its own time, the
/// bolder the readier; never with them on top of it, nor at one passing
/// over on their way off.
#[test]
fn a_giant_is_drunk_at_home_against_an_invader() {
    // (On its own island of the town's map, since the check of 2026-12-14:
    // round the map's very middle, as it stood until then, the middle's
    // amethyst pad is 7 m off, and a bot whose own "near" for an invader
    // fell short of them was holding the middle.)
    let island = ArenaMap::Town.layout().islands[1];
    let invaded = |at: Vec2| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            scene.stand(0, island + at);
            bot.goal = Goal::Defend;
        }
    };
    let home = || land_at(island, 20.0, Region::Team(1), 20.0, Region::Team(1));
    let from = island + Vec2::new(-10.0, 0.0);
    let bold: Vec<(f32, Why)> = (0..40).filter_map(|seed| drinks(seed, "ESTP", 0.5, home(), from, &invaded(Vec2::new(1.0, 0.0)), 4.0)).collect();
    assert!(bold.len() >= 32, "the bold {}", bold.len());
    let soon = |who: &str| (0..40).filter(|seed| drinks(*seed, who, 0.5, home(), from, &invaded(Vec2::new(1.0, 0.0)), 0.8).is_some()).count();
    let (bolder, wary) = (soon("ESTP"), soon("ISFJ"));
    assert!(bolder > wary, "within 0.8 s: the bold {bolder}, the wary {wary}");
    assert!(spread(&bold.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.8));
    assert!(bold.iter().all(|(_, why)| *why == Why::Invaded));
    for (index, who) in EVERYONE.iter().enumerate() {
        for seed in 0..4 {
            let seed = seed + 10 * index as u64;
            assert!(drinks(seed, who, 0.0, home(), from, &invaded(Vec2::new(-8.0, 0.5)), 4.0).is_none(), "{who}, seed {seed}: drunk with them on it");
        }
    }
    // Nor is one passing over, across it and toward neither its anchor nor
    // it, an invader to it (`Squad::giant_case`). (Going in to fight them
    // as it defends, it may yet drink, as it may going at anyone, the first
    // session's case, which is counted as against an invader too. Said so
    // since the check of 2026-12-14: round the map's very middle, where
    // this stood until then, the middle's pad took those drinks for its own
    // case, and none was counted against an invader.)
    let passing = |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
        scene.stand(0, island + Vec2::new(1.0, 0.0));
        going(squad, scene, 0, Vec2::new(0.0, 8.0));
        bot.goal = Goal::Defend;
    };
    let off = (0..40)
        .filter(|&seed| {
            let (mut scene, mut squad, mut bot) = set(home(), seed, "ESTP", from, 0.5);
            passing(&mut scene, &mut squad, &mut bot);
            let nerves = squad.nerves(&mut bot);
            let facts = Facts::of(&bot, &scene.view());
            squad.giant_case(&mut bot, &scene.view(), &facts, &nerves).is_some_and(|(_, why)| why == Why::Invaded)
        })
        .count();
    assert_eq!(off, 0, "one on their way off counted an invader");
    let standing = (0..40)
        .filter(|&seed| {
            let (mut scene, mut squad, mut bot) = set(home(), seed, "ESTP", from, 0.5);
            invaded(Vec2::new(1.0, 0.0))(&mut scene, &mut squad, &mut bot);
            let nerves = squad.nerves(&mut bot);
            let facts = Facts::of(&bot, &scene.view());
            squad.giant_case(&mut bot, &scene.view(), &facts, &nerves).is_some_and(|(_, why)| why == Why::Invaded)
        })
        .count();
    assert!(standing >= 36, "one standing on it counted an invader {standing} of 40");
}

/// Hajun: "when ur trying to defend ur position near the center of the map
/// to horde ur amethyst gens". At the very middle's amethyst pad, someone
/// coming for it: drunk; with them standing off, not coming, hardly.
#[test]
fn a_giant_is_drunk_holding_the_middle() {
    let layout = ArenaMap::Town.layout();
    let pad = layout.amethyst_pads[MIDDLE_PAD];
    let nav = || land_at(pad, 30.0, Region::Middle, 30.0, Region::Middle);
    let held = |coming: bool| {
        move |scene: &mut Scene, squad: &mut Squad, bot: &mut Bot| {
            scene.stand(0, pad + Vec2::new(15.0, 0.0));
            going(squad, scene, 0, if coming { Vec2::new(-7.0, 0.0) } else { Vec2::ZERO });
            bot.goal = Goal::Fetch(pad, Item::Amethyst);
        }
    };
    let coming: Vec<(f32, Why)> = (0..40).filter_map(|seed| drinks(seed, "ESTJ", 0.5, nav(), pad + Vec2::new(-1.5, 0.0), &held(true), 3.0)).collect();
    let standing = (0..40).filter(|seed| drinks(*seed, "ESTJ", 0.5, nav(), pad + Vec2::new(-1.5, 0.0), &held(false), 3.0).is_some()).count();
    assert!(coming.len() >= 22 && coming.len() > standing + 10, "coming {}, standing off {standing}", coming.len());
    assert!(coming.iter().all(|(_, why)| *why == Why::Hold));
    assert!(spread(&coming.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.6));
}

/// Hajun: "or right before u engage in a raid, safe enough time and
/// distance before engaging so u can drink it safely". On its way to the
/// island it raids, near its shore: drunk; from far out, as at its own end
/// of a long bridge, never.
#[test]
fn a_giant_is_drunk_before_a_raid_and_not_from_far() {
    let layout = ArenaMap::Town.layout();
    let island = layout.islands[2];
    let toward = (Vec2::ZERO - island).normalize();
    let nav = || land_at(island, layout.island_radius, Region::Team(2), layout.island_radius + 70.0, Region::Middle);
    let raid = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(2, island);
        bot.goal = Goal::Raid(2);
    };
    let near: Vec<(f32, Why)> = (0..40).filter_map(|seed| drinks(seed, "ESTP", 0.5, nav(), island + toward * (layout.island_radius + 9.0), &raid, 3.0)).collect();
    assert!(near.len() >= 28, "near their shore: {} of 40", near.len());
    assert!(near.iter().all(|(_, why)| *why == Why::Before));
    assert!(spread(&near.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.6));
    let far = (0..40).filter(|seed| drinks(*seed, "ESTP", 0.5, nav(), island + toward * (layout.island_radius + 60.0), &raid, 3.0).is_some()).count();
    assert_eq!(far, 0, "drunk 60 m out");
}

/// A giant goes at whoever of another team is near ([`Squad::fight_offers`]):
/// a fight offered over what it was about, at home too; not on a raid, nor
/// getting away, nor at someone further off than a giant goes.
#[test]
fn a_giant_goes_at_whoever_is_near() {
    let offered = |goal: Goal, giant: bool| {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), 1, "ESTP", Vec2::ZERO, 0.5);
        scene.stand(0, Vec2::new(9.0, 0.0));
        if giant {
            scene.outfits.kits[SEAT].giant_until = 400;
        }
        bot.goal = goal;
        let mut offers = Vec::new();
        squad.fight_offers(&mut bot, &scene.view(), &mut offers);
        offers.iter().any(|(_, goal)| *goal == Goal::Hunt)
    };
    assert!(offered(Goal::Collect, true));
    assert!(offered(Goal::Defend, true));
    assert!(!offered(Goal::Collect, false));
    assert!(!offered(Goal::Retreat, true));
    assert!(!offered(Goal::Raid(2), true));
    let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), 1, "ESTP", Vec2::ZERO, 0.5);
    scene.stand(0, Vec2::new(GIANT_REACH.1 + 1.0, 0.0));
    scene.outfits.kits[SEAT].giant_until = 400;
    bot.goal = Goal::Collect;
    let mut offers = Vec::new();
    squad.fight_offers(&mut bot, &scene.view(), &mut offers);
    assert!(offers.is_empty(), "after someone {} m off", GIANT_REACH.1 + 1.0);
    // Each giant's own reach, thrown a life (since the check of
    // 2026-12-14): at someone 20 m off one goes and another does not; and
    // the more of a fighter, the oftener.
    let goes = |who: &str| {
        (0..40)
            .filter(|&seed| {
                let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, who, Vec2::ZERO, 0.5);
                scene.stand(0, Vec2::new(20.0, 0.0));
                scene.outfits.kits[SEAT].giant_until = 400;
                bot.goal = Goal::Collect;
                let mut offers = Vec::new();
                squad.fight_offers(&mut bot, &scene.view(), &mut offers);
                offers.iter().any(|(_, goal)| *goal == Goal::Hunt)
            })
            .count()
    };
    let (fighter, keeper) = (goes("ISTP"), goes("ISFJ"));
    assert!((4..=36).contains(&fighter) && (4..=36).contains(&keeper), "at 20 m: the fighter {fighter} of 40, the keeper {keeper}");
    assert!(fighter > keeper, "at 20 m: the fighter {fighter}, the keeper {keeper}");
}

/// A slam leaves be one its teammate is finishing, who will be dead before
/// it comes down (`Squad::slam_not_theirs`): a good player seldom, a
/// poor one oftener (a slip, so often a second); and slams them as ever
/// with its teammate not on them.
#[test]
fn a_slam_leaves_one_its_teammate_is_finishing() {
    let from = Vec2::new(-4.0, 0.0);
    let them = Vec2::new(3.0, 0.0);
    let finishing = |mate: bool| {
        move |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
            scene.stand(0, them);
            scene.seen[0].health = 0.08;
            if mate {
                scene.stand(MATE, them + Vec2::new(1.2, 0.5));
            }
            bot.foe = Some(0);
            bot.goal = Goal::Hunt;
        }
    };
    let count = |competence: f32, mate: bool| (0..40).filter(|seed| slams(*seed, "ISTP", competence, land(12.0, Region::Middle), from, &finishing(mate), 3.0).is_some()).count();
    let (alone, good, poor) = (count(0.9, false), count(0.9, true), count(0.0, true));
    assert!(alone >= 16, "with nobody on them {alone} of 40");
    assert!(good * 3 <= alone && poor > good, "with nobody on them {alone}; with its teammate on them: the good {good}, the poor {poor}");
}

/// A giant is drunk going into a fight only for someone it can get at on
/// foot (`GIANT_FOR_WHOM_IT_CAN_REACH`): never for whoever stands nearest
/// across a gap of the void, as readily as ever for them on its own ground.
#[test]
fn a_giant_is_drunk_only_for_whom_it_can_reach() {
    // Two bits of land 4 m apart, the bot on the one and them on the other.
    let apart = || {
        let side = 120;
        let mut grid = Grid::blank(side, side, Vec2::new(-15.0, -15.0));
        for row in 0..side {
            for column in 0..side {
                let at = grid.centre_of(column, row);
                if at.distance(Vec2::ZERO) <= 6.0 || at.distance(Vec2::new(16.0, 0.0)) <= 6.0 {
                    grid.set(column, row, Some(0.25), true, Some(Region::Middle));
                }
            }
        }
        Nav::new(Arc::new(grid))
    };
    let going_at = |scene: &mut Scene, _: &mut Squad, bot: &mut Bot| {
        scene.stand(0, Vec2::new(12.5, 0.0));
        bot.foe = Some(0);
        bot.goal = Goal::Hunt;
    };
    let across = (0..40).filter(|seed| drinks(*seed, "ESTP", 0.5, apart(), Vec2::new(3.0, 0.0), &going_at, 3.0).is_some()).count();
    let together = (0..40).filter(|seed| drinks(*seed, "ESTP", 0.5, land(20.0, Region::Middle), Vec2::new(3.0, 0.0), &going_at, 3.0).is_some()).count();
    assert_eq!(across, 0, "drunk for someone across the void");
    assert!(together >= 20, "drunk for someone on its own ground {together} of 40");
}
