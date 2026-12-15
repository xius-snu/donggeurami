//! The tests of `summons` (Hajun's asks of 2026-12-14 about the computer's
//! players: the EMP, the Graveyard, the Knight and the Life Grip: when one of the computer's players uses each).
//! Since 2026-12-15 the Life Grip is the Lifeline, which carries whoever
//! uses it to their teammate: its tests are at the end, and the Life
//! Grip's are kept, of the mechanism kept behind `grip::LIFELINE`. And
//! since later that day the Knight guards its owner's anchor, pressed for
//! what the island wants: its tests follow the Knight's, which are kept, of
//! the mind kept behind `knight::GUARDS`.
//!
//! Each of his cases is a moment set up for one bot, played on a frame at
//! a time over many seeds: it is taken in most of them, each in its own
//! time, and the same moment gives different answers over the seeds where
//! it is a matter of who the bot is; and the nevers are held over every
//! seed.

#[allow(unused_imports)]
use super::*;
use crate::bots::black::summons::{EMP, GRAVEYARD, GRIP, KNIGHT};
use crate::bridge_wars::black::knight::{GUARDING, GUARDS};

/// The mean of some times.
fn mean(times: &[f32]) -> f32 {
    times.iter().sum::<f32>() / times.len().max(1) as f32
}

/// Why the bot's last use of `thing` was, as it noted it.
fn why(bot: &Bot, thing: usize) -> Option<u8> {
    bot.black.summons.last[thing].map(|(case, _)| case)
}

// ------------------------------------------------------------------- EMP

/// Coming up to the island it raids, with their anchor's laser or a sentry
/// of theirs by where it is going: pressed from a little further than its
/// ring, each bot from its own distance; from far off, or with nothing
/// there for the ring, not.
#[test]
fn an_emp_is_pressed_coming_up_to_an_island_it_raids_with_their_laser_or_a_sentry() {
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let theirs = layout.anchors[2];
    let home = layout.islands[1];
    let way = (home - theirs).normalize_or(Vec2::X);
    let pressed = |seed: u64, far: f32, laser: bool, sentry: bool| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, "ENTJ", theirs + way * far, 0.6);
        if laser {
            scene.outfits.teams[2].laser = 1;
        }
        if sentry {
            scene.sentry(2, theirs + way.perp() * 4.0);
        }
        bot.goal = Goal::Raid(2);
        let nerves = squad.nerves(&mut bot);
        let got = used(&mut scene, 4.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.emp(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        });
        got.map(|(when, _)| (when, why(&bot, EMP).expect("noted")))
    };
    for (laser, sentry) in [(true, false), (false, true)] {
        let near: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, 15.0, laser, sentry)).collect();
        let half = (0..40).filter_map(|seed| pressed(seed, 20.0, laser, sentry)).count();
        let far = (0..40).filter_map(|seed| pressed(seed, 45.0, laser, sentry)).count();
        assert!(near.len() >= 30, "laser {laser}, sentry {sentry}: 15 m out, pressed in {} of 40", near.len());
        assert!(near.iter().all(|(_, case)| *case == 0), "as a raid's: {near:?}");
        assert!(spread(&near.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.3), "each in its own time");
        assert!((3..=37).contains(&half), "20 m out, some and not all: {half} of 40");
        assert_eq!(far, 0, "45 m out: pressed in {far} of 40");
    }
    // Nothing there for its ring: not as a raid's (a good player's slip
    // all but never).
    let bare: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, 15.0, false, false)).collect();
    assert!(bare.iter().all(|(_, case)| *case != 0), "a raid's ring with nothing for it: {bare:?}");
    assert!(bare.len() <= 3, "for nothing in {} of 40", bare.len());
}

/// Among three sentries of another team's with someone of theirs about:
/// pressed at once nearly, as many; by one sentry alone with nobody about,
/// which it could break by hand, later than by one with someone there.
#[test]
fn an_emp_is_pressed_among_many_sentries_with_someone_about_and_later_by_one_it_could_break() {
    let pressed = |seed: u64, sentries: &[Vec2], someone: bool| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed, "INTJ", Vec2::ZERO, 0.5);
        for at in sentries {
            scene.sentry(0, *at);
        }
        if someone {
            scene.stand(0, Vec2::new(-9.0, 4.0));
        }
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 12.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.emp(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| (when, why(&bot, EMP).expect("noted")))
    };
    let four = [Vec2::new(5.0, 0.0), Vec2::new(-4.0, 3.0), Vec2::new(0.0, -6.0), Vec2::new(3.0, 5.0)];
    let many: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, &four, true)).collect();
    assert_eq!(many.len(), 40, "among four sentries and someone of theirs");
    assert!(many.iter().filter(|(_, case)| *case == 1).count() >= 30, "as many: {many:?}");
    assert!(mean(&many.iter().map(|(when, _)| *when).collect::<Vec<_>>()) < 1.0);
    // (Three, Hajun's "like more than 2": "a lot" to most, not to all.
    // The checker's, 2026-12-14.)
    let three: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, &four[..3], true)).collect();
    let as_many = three.iter().filter(|(_, case)| *case == 1).count();
    assert!((28..40).contains(&as_many), "among three, as many in {as_many} of 40: {three:?}");
    let one = [Vec2::new(5.0, 0.0)];
    let guarded: Vec<f32> = (0..40).filter_map(|seed| pressed(seed, &one, true)).map(|(when, _)| when).collect();
    let alone: Vec<f32> = (0..40).filter_map(|seed| pressed(seed, &one, false)).map(|(when, _)| when).collect();
    assert!(guarded.len() >= 34 && alone.len() >= 20, "one sentry: with someone {}, alone {} of 40", guarded.len(), alone.len());
    assert!(mean(&alone) > 1.4 * mean(&guarded), "by one it could break, no later: {} s and {} s", mean(&alone), mean(&guarded));
    assert!(spread(&alone, 1.0));
}

// ------------------------------------------------------------- Graveyard

/// In a fight anywhere: thrown at whoever it fights with its health
/// whole, each bot in its own time; with under a third of it, never as a
/// fight's (as getting away, by those that count that hurt, between it
/// and them).
#[test]
fn a_graveyard_is_thrown_in_a_fight_whole_and_not_as_one_hurt() {
    let thrown = |seed: u64, health: f32| -> Option<(f32, u8, Vec2)> {
        let (mut scene, mut squad, mut bot) = set(land(20.0, Region::Middle), seed, "ESTP", Vec2::ZERO, 0.5);
        scene.seen[SEAT].health = health;
        scene.stand(0, Vec2::new(5.0, 0.0));
        bot.foe = Some(0);
        let nerves = squad.nerves(&mut bot);
        let got = used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.graveyard(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        });
        got.map(|(when, yard)| {
            let Use::Graveyard { heading, far } = yard else { panic!("{yard:?}") };
            (when, why(&bot, GRAVEYARD).expect("noted"), ahead(heading) * far)
        })
    };
    let whole: Vec<(f32, u8, Vec2)> = (0..40).filter_map(|seed| thrown(seed, 1.0)).collect();
    assert!(whole.len() >= 28, "whole, thrown in {} of 40", whole.len());
    assert!(spread(&whole.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 1.0));
    for (_, case, to) in &whole {
        assert_eq!(*case, 3, "a fight's");
        assert!(to.distance(Vec2::new(5.0, 0.0)) < 1.0, "on whoever it fights: {to}");
    }
    let hurt: Vec<(f32, u8, Vec2)> = (0..40).filter_map(|seed| thrown(seed, 0.3)).collect();
    assert!(hurt.iter().all(|(_, case, _)| *case != 3), "a fight's, hurt: {hurt:?}");
    for (_, _, to) in &hurt {
        assert!(to.length() < 5.0, "getting away, between: {to}");
    }
}

/// On a raid, on their island: at whoever of theirs is by their anchor,
/// and with nobody of theirs there, only as a slip.
#[test]
fn a_graveyard_on_a_raid_goes_at_whoever_is_by_their_anchor() {
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let anchor = layout.anchors[2];
    let inland = (layout.islands[2] - anchor).normalize_or(Vec2::X);
    let stood = nav.nearest_walkable(anchor + inland * 7.0).expect("land by their anchor");
    let defender = nav.nearest_walkable(anchor + inland.perp() * 3.0).expect("land by their anchor");
    let thrown = |seed: u64, someone: bool| -> Option<(f32, u8, Vec2)> {
        let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, "ENTJ", stood, 0.5);
        bot.body.at.y = scene.nav.ground(stood).expect("ground");
        scene.me(&bot);
        if someone {
            scene.stand(2, defender);
        }
        bot.goal = Goal::Raid(2);
        bot.aim = Aim::Anchor;
        bot.raiding_since = Some(scene.now);
        let nerves = squad.nerves(&mut bot);
        let got = used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.graveyard(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        });
        got.map(|(when, yard)| {
            let Use::Graveyard { heading, far } = yard else { panic!("{yard:?}") };
            (when, why(&bot, GRAVEYARD).expect("noted"), stood + ahead(heading) * far)
        })
    };
    let there: Vec<(f32, u8, Vec2)> = (0..40).filter_map(|seed| thrown(seed, true)).collect();
    assert!(there.len() >= 30, "thrown in {} of 40", there.len());
    for (_, case, to) in &there {
        assert_eq!(*case, 2, "a raid's");
        assert!(to.distance(defender) < 1.5, "at the one by their anchor: {to}, they are at {defender}");
    }
    let nobody = (0..40).filter_map(|seed| thrown(seed, false)).count();
    assert!(nobody <= 12, "with nobody there, a slip, thrown in {nobody} of 40");
}

// ---------------------------------------------------------------- Knight

/// On its way to a pad, a sapphire island's or its own, or to a shop or a
/// bridge to lay, with nobody of another team's about: never, at any level
/// and by any kind (the careful one's Knight far from home is gone).
#[test]
fn a_knight_is_never_called_on_the_way_for_resources() {
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let far_out = layout.sapphire_pads[0];
    for who in ["ISTJ", "ESTP", "INFP"] {
        for goal in [Goal::Fetch(far_out, Item::Sapphire), Goal::Collect, Goal::Lay(Region::Team(1), Region::Middle)] {
            for competence in [0.0, 0.5, 1.0] {
                let called = times(20, |seed| {
                    let at = nav.nearest_walkable(far_out + Vec2::new(3.0, 0.0)).expect("land");
                    let (mut scene, mut squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, who, at, competence);
                    bot.body.at.y = scene.nav.ground(at).unwrap_or(0.25);
                    scene.me(&bot);
                    bot.goal = goal;
                    let nerves = squad.nerves(&mut bot);
                    used(&mut scene, 20.0, |scene| {
                        let facts = Facts::of(&bot, &scene.view());
                        squad.knight(&mut bot, &scene.view(), &facts, &nerves, FRAME)
                    })
                    .map(|(when, _)| when)
                });
                assert!(called.is_empty(), "{who} at {competence}, {goal:?}: a Knight called in {} of 20", called.len());
            }
        }
    }
}

/// At home with someone of another team's on its island, one of them to
/// one of it: called, soon.
#[test]
fn a_knight_is_called_at_home_with_a_raider_on_its_island() {
    let called = |seed: u64, raider: bool| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(land(16.0, Region::Team(1)), seed, "ISFJ", Vec2::ZERO, 0.5);
        if raider {
            scene.stand(0, Vec2::new(11.0, 3.0));
        }
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.knight(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| (when, why(&bot, KNIGHT).expect("noted")))
    };
    let raided: Vec<(f32, u8)> = (0..40).filter_map(|seed| called(seed, true)).collect();
    assert!(raided.len() >= 34, "called in {} of 40", raided.len());
    assert!(raided.iter().all(|(_, case)| *case == 2), "{raided:?}");
    assert!(spread(&raided.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.5));
    assert!((0..40).filter_map(|seed| called(seed, false)).count() <= 2);
}

/// With its Knight out and its health, a bot goes after whoever of another
/// team it sees and can get at, over what else it might be doing; from
/// further off by some and not others; hurt, on a raid, with none out, or
/// with nobody near enough, it is offered nothing of this. (Since later on
/// 2026-12-15 a Knight that guards, `knight::GUARDS`, is at home, and no
/// reason to go after anyone: offered nothing.)
#[test]
fn a_bot_with_its_knight_out_goes_after_whoever_it_sees() {
    let offered = |seed: u64, foe: Option<Vec2>, knighted: bool, health: f32, goal: Goal| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(60.0, Region::Middle), seed, "ESTP", Vec2::ZERO, 0.5);
        if let Some(at) = foe {
            scene.stand(0, at);
        }
        if knighted {
            scene.outfits.kits[SEAT].knight_until = if GUARDS { GUARDING } else { (scene.now + 40.0) as u16 };
            squad.nerves(&mut bot);
        }
        scene.seen[SEAT].health = health;
        bot.goal = goal;
        let mut offers = Vec::new();
        squad.summons_offers(&mut bot, &scene.view(), &mut offers);
        offers.iter().find(|(_, goal)| *goal == Goal::Hunt).map(|(score, _)| *score)
    };
    if GUARDS {
        for goal in [Goal::Collect, Goal::Idle] {
            assert!(times(40, |seed| offered(seed, Some(Vec2::new(12.0, 0.0)), true, 1.0, goal)).is_empty(), "{goal:?}");
        }
        return;
    }
    let near = times(40, |seed| offered(seed, Some(Vec2::new(12.0, 0.0)), true, 1.0, Goal::Collect));
    assert_eq!(near.len(), 40, "12 m off");
    assert!(near.iter().all(|score| *score > 0.8 && *score < 0.95), "over a pad, under getting away: {near:?}");
    let further = times(40, |seed| offered(seed, Some(Vec2::new(50.0, 0.0)), true, 1.0, Goal::Idle)).len();
    assert!((4..=36).contains(&further), "50 m off, some and not all: {further}");
    for (foe, knighted, health, goal) in [
        (Some(Vec2::new(12.0, 0.0)), false, 1.0, Goal::Idle),
        (Some(Vec2::new(12.0, 0.0)), true, 0.15, Goal::Idle),
        (Some(Vec2::new(12.0, 0.0)), true, 1.0, Goal::Raid(0)),
        (Some(Vec2::new(12.0, 0.0)), true, 1.0, Goal::Retreat),
        (None, true, 1.0, Goal::Idle),
    ] {
        assert!(
            times(40, |seed| offered(seed, foe, knighted, health, goal)).is_empty(),
            "offered with a Knight {knighted}, health {health}, {goal:?}"
        );
    }
}

// ------------------------------------------------- a Knight that guards
// (Since later on 2026-12-15, `knight::GUARDS`: wherever it is pressed it
// comes by its owner's anchor, and a bot presses it for what its island
// wants, `Squad::guard_knight`. Team 1's, the bot's, on the town's map.)

/// When the bot presses its Knight that guards within `secs`, and for
/// which of `GUARD_CASES`.
fn guards(scene: &mut Scene, squad: &mut Squad, bot: &mut Bot, secs: f32) -> Option<(f32, u8)> {
    used(scene, secs, |scene| squad.guard_knight(bot, &scene.view(), FRAME)).map(|(when, _)| (when, why(bot, KNIGHT).expect("noted")))
}

/// The bot standing `at` on the town's map, its teammate standing `mate`
/// if anywhere, and the scene told of each.
fn guard_scene(seed: u64, at: Vec2, mate: Option<Vec2>, competence: f32) -> (Scene, Squad, Bot) {
    let (mut scene, squad, mut bot) = set(Nav::arena(ArenaMap::Town), seed, "ISFJ", at, competence);
    bot.body.at.y = scene.nav.ground(at).unwrap_or(0.25);
    scene.me(&bot);
    if let Some(mate) = mate {
        scene.stand(MATE, mate);
    }
    (scene, squad, bot)
}

/// Someone of another team's on its island: pressed soon, wherever the
/// bot is, its teammate home or not, its anchor standing or broken; and
/// never while one of its lives.
#[test]
fn a_knight_that_guards_is_pressed_soon_from_anywhere_with_someone_on_its_island_and_never_a_second() {
    if !GUARDS {
        return;
    }
    let nav = Nav::arena(ArenaMap::Town);
    let home = nav.layout().islands[1];
    let (middle, theirs) = (nav.heart(Region::Middle), nav.heart(Region::Team(3)));
    let pressed = |seed: u64, at: Vec2, mate: Option<Vec2>, broken: bool, living: bool| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = guard_scene(seed, at, mate, 0.5);
        scene.stand(0, home + Vec2::new(4.0, 2.0));
        if broken {
            scene.anchors[1] = 0.0;
        }
        if living {
            scene.outfits.kits[SEAT].knight_until = GUARDING;
        }
        guards(&mut scene, &mut squad, &mut bot, 3.0)
    };
    for (at, mate, broken) in [(middle, Some(home), false), (theirs, None, false), (home, Some(home), false), (middle, None, true)] {
        let went: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, at, mate, broken, false)).collect();
        assert!(went.len() >= 38, "from {at}, broken {broken}: {} of 40", went.len());
        assert!(went.iter().all(|(_, case)| *case == 0), "{went:?}");
        let when: Vec<f32> = went.iter().map(|(when, _)| *when).collect();
        assert!(mean(&when) < 0.8 && spread(&when, 0.5), "{when:?}");
        assert!((0..40).all(|seed| pressed(seed, at, mate, broken, true).is_none()), "a second Knight");
    }
}

/// Someone of another team's on a bridge to its island and near it: a
/// raid coming, pressed; further out along it, not for that.
#[test]
fn a_knight_that_guards_is_pressed_for_a_raid_coming_over_a_bridge() {
    if !GUARDS {
        return;
    }
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let home = layout.islands[1];
    let out = |far: f32| home + (-home).normalize() * (layout.island_radius + far);
    let pressed = |seed: u64, foe: Vec2| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = guard_scene(seed, home, Some(home + Vec2::new(2.0, 0.0)), 0.5);
        let (from, to) = (out(-1.0), out(50.0));
        let rungs = (from.distance(to) / 1.5).ceil() as u16;
        for index in 0..=rungs {
            scene.nav.hear(0, 0, index, from.lerp(to, f32::from(index) / f32::from(rungs)));
        }
        scene.stand(0, foe);
        guards(&mut scene, &mut squad, &mut bot, 4.0)
    };
    let coming: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, out(14.0))).collect();
    assert!(coming.len() >= 34 && coming.iter().all(|(_, case)| *case == 1), "{coming:?}");
    let far: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, out(45.0))).collect();
    assert!(far.iter().all(|(_, case)| *case == 3), "{far:?}");
    let when = |went: &[(f32, u8)]| mean(&went.iter().map(|(when, _)| *when).collect::<Vec<_>>());
    assert!(when(&coming) < when(&far), "coming {} s, far {} s", when(&coming), when(&far));
}

/// Its island unwatched, the bot and its teammate both away: pressed in a
/// few seconds; with its anchor broken, a tenth as readily. Home with
/// nothing pressing: in a while all the same, a Knight held being no
/// guard.
#[test]
fn a_knight_that_guards_is_pressed_for_an_island_unwatched_and_in_the_end_with_nothing_pressing() {
    if !GUARDS {
        return;
    }
    let nav = Nav::arena(ArenaMap::Town);
    let home = nav.layout().islands[1];
    let middle = nav.heart(Region::Middle);
    let pressed = |seed: u64, at: Vec2, mate: Option<Vec2>, broken: bool, secs: f32| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = guard_scene(seed, at, mate, 0.5);
        if broken {
            scene.anchors[1] = 0.0;
        }
        guards(&mut scene, &mut squad, &mut bot, secs)
    };
    let unwatched: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, middle, Some(middle + Vec2::new(3.0, 0.0)), false, 4.0)).collect();
    assert!(unwatched.len() >= 36 && unwatched.iter().all(|(_, case)| *case == 2), "{unwatched:?}");
    let broken = (0..40).filter_map(|seed| pressed(seed, middle, None, true, 4.0)).count();
    assert!(broken <= 20, "with its anchor broken, {broken} of 40");
    let idle: Vec<(f32, u8)> = (0..40).filter_map(|seed| pressed(seed, home, Some(home), false, 30.0)).collect();
    assert!(idle.len() >= 36 && idle.iter().all(|(_, case)| *case == 3), "{idle:?}");
    let when: Vec<f32> = idle.iter().map(|(when, _)| *when).collect();
    assert!(mean(&when) > 1.0 && spread(&when, 3.0), "{when:?}");
}

// ------------------------------------------------------------- Life Grip
// (Not played since 2026-12-15, `grip::LIFELINE`: what it did is kept, and
// so are its tests.)

/// The bot in a fight, its teammate whole and some way off in no fight of
/// their own: pulled to it, by most and each in its own time. Never a
/// teammate in a fight of their own, nor one that is hurt into anyone
/// waiting where they would come down.
#[test]
fn a_grip_pulls_a_whole_teammate_to_its_fight_and_none_from_a_fight_of_their_own() {
    let grips = |seed: u64, fix: &dyn Fn(&mut Scene)| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "ENFJ", Vec2::ZERO, 0.6);
        // (Facing east, to where it fights.)
        scene.stand(0, Vec2::new(4.0, 1.0));
        fix(&mut scene);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 8.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.grip(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| (when, why(&bot, GRIP).expect("noted")))
    };
    let away = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-27.0, 0.0));
    };
    let pulled: Vec<(f32, u8)> = (0..40).filter_map(|seed| grips(seed, &away)).collect();
    assert!(pulled.len() >= 28, "pulled to its fight in {} of 40", pulled.len());
    assert!(pulled.iter().all(|(_, case)| *case == 3), "{pulled:?}");
    assert!(spread(&pulled.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 1.0));
    // In a fight of their own: never.
    let busy = |scene: &mut Scene| {
        away(scene);
        scene.stand(2, Vec2::new(-25.0, 2.0));
    };
    assert!(times(40, |seed| grips(seed, &busy).map(|(when, _)| when)).is_empty(), "pulled out of a fight of their own");
    // Hurt, into the one it fights: never.
    let hurt = |scene: &mut Scene| {
        away(scene);
        scene.seen[MATE].health = 0.25;
    };
    assert!(times(40, |seed| grips(seed, &hurt).map(|(when, _)| when)).is_empty(), "a hurt teammate pulled into a fight");
    // Near enough to come of themselves: not.
    let near = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-7.0, 0.0));
    };
    assert!(times(40, |seed| grips(seed, &near).map(|(when, _)| when)).is_empty());
}

/// The only one at home, with someone of another team's on its island and
/// its teammate away: its teammate brought home, soon.
#[test]
fn a_grip_brings_a_teammate_home_to_a_lone_defender() {
    let grips = |seed: u64, mate: Vec2| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(land(16.0, Region::Team(1)), seed, "ISFJ", Vec2::new(-4.0, 0.0), 0.5);
        // (Facing east, inland; whoever raids it 10 m off, no fight yet.)
        scene.stand(0, Vec2::new(6.0, 4.0));
        scene.stand(MATE, mate);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 6.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.grip(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| (when, why(&bot, GRIP).expect("noted")))
    };
    let home: Vec<(f32, u8)> = (0..40).filter_map(|seed| grips(seed, Vec2::new(60.0, 0.0))).collect();
    assert!(home.len() >= 34, "brought home in {} of 40", home.len());
    assert!(home.iter().all(|(_, case)| *case == 4), "{home:?}");
    assert!(spread(&home.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 0.5));
    // Its teammate home already: not.
    assert!(times(40, |seed| grips(seed, Vec2::new(-12.0, 6.0)).map(|(when, _)| when)).is_empty());
}

/// On a raid, come ashore on their island: its teammate, whole and away,
/// brought to raid with it, a moment after; not a teammate that is hurt,
/// nor before it has come ashore.
#[test]
fn a_grip_brings_a_teammate_to_a_raid_as_it_comes_ashore() {
    let grips = |seed: u64, ashore: bool, health: f32| -> Option<(f32, u8)> {
        let (mut scene, mut squad, mut bot) = set(land(16.0, Region::Team(2)), seed, "ENTP", Vec2::new(-4.0, 0.0), 0.5);
        scene.stand(MATE, Vec2::new(-70.0, 0.0)).health = health;
        bot.goal = Goal::Raid(2);
        bot.raiding_since = ashore.then_some(scene.now);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 10.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.grip(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, _)| (when, why(&bot, GRIP).expect("noted")))
    };
    let pulled: Vec<(f32, u8)> = (0..40).filter_map(|seed| grips(seed, true, 1.0)).collect();
    assert!(pulled.len() >= 34, "brought to the raid in {} of 40", pulled.len());
    assert!(pulled.iter().all(|(_, case)| *case == 5), "{pulled:?}");
    assert!(spread(&pulled.iter().map(|(when, _)| *when).collect::<Vec<_>>(), 1.0));
    assert!(times(40, |seed| grips(seed, true, 0.4).map(|(when, _)| when)).is_empty(), "a hurt teammate to a raid");
    assert!(times(40, |seed| grips(seed, false, 1.0).map(|(when, _)| when)).is_empty(), "before coming ashore");
}

// -------------------------------------------------------------- Lifeline

use crate::bots::black::summons::{A_SLIP, AWAY_HURT, HOME_TO_DEFEND, NO_WAY_HOME, OUT_OF_A_TRAP, TO_THEIR_FIGHT, TO_THEIR_RAID};

/// Two round lands 8 m across from their middles, `west`'s at the origin
/// and `east`'s `apart` to its east, with nothing between them.
fn lands_of(west: Region, east: Region, apart: f32) -> Nav {
    let mut grid = Grid::blank(220, 80, Vec2::new(-15.0, -20.0));
    for row in 0..80 {
        for column in 0..220 {
            let at = grid.centre_of(column, row);
            let (near, far) = (at.length(), at.distance(Vec2::new(apart, 0.0)));
            if near <= 8.0 {
                grid.set(column, row, Some(0.25), near <= 7.5, Some(west));
            } else if far <= 8.0 {
                grid.set(column, row, Some(0.25), far <= 7.5, Some(east));
            }
        }
    }
    grid.place_land(west, Vec2::ZERO);
    grid.place_land(east, Vec2::new(apart, 0.0));
    Nav::new(Arc::new(grid))
}

/// When the bot begins its Lifeline's wait within `secs`, and what for.
fn waits(scene: &mut Scene, squad: &mut Squad, bot: &mut Bot, secs: f32) -> Option<(f32, usize)> {
    let nerves = squad.nerves(bot);
    within(scene, secs, |scene| {
        let facts = Facts::of(bot, &scene.view());
        squad.lifeline(bot, &scene.view(), &facts, &nerves, FRAME).map(|(case, _)| case)
    })
}

/// Those of `went` that went for `case`, and that they were all of them.
fn all_for(went: &[(f32, usize)], case: usize) -> Vec<f32> {
    assert!(went.iter().all(|(_, why)| *why == case), "{went:?}");
    went.iter().map(|(when, _)| *when).collect()
}

/// Its teammate some way off with someone of another team's on them, and
/// the bot whole and in no fight of its own: it has its Lifeline carry it
/// to them, most of them and each in its own time, the sooner with its
/// teammate in trouble there (Hajun, of the Life Grip, from the other of
/// the two: "use it when ur in a fight and u want teammate support to
/// fight the battle"). Never out of a fight of its own, nor hurt into
/// theirs, nor to a teammate near enough to walk to, nor to one with
/// nothing under them.
#[test]
fn a_lifeline_takes_a_whole_bot_to_its_teammate_s_fight_and_none_out_of_a_fight_of_its_own() {
    let goes = |seed: u64, fix: &dyn Fn(&mut Scene)| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(land(34.0, Region::Middle), seed, "ENFJ", Vec2::new(4.0, 0.0), 0.6);
        scene.stand(MATE, Vec2::new(-27.0, 0.0));
        scene.stand(0, Vec2::new(-24.0, 2.0));
        fix(&mut scene);
        waits(&mut scene, &mut squad, &mut bot, 8.0)
    };
    let went: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, &|_| {})).collect();
    assert!(went.len() >= 28, "to its teammate's fight in {} of 40", went.len());
    let plain = all_for(&went, TO_THEIR_FIGHT);
    assert!(spread(&plain, 1.0), "each in its own time: {plain:?}");
    // Its teammate lying flat with them there: sooner.
    let flat = |scene: &mut Scene| scene.seen[MATE].flat = true;
    let troubled: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, &flat)).collect();
    let troubled = all_for(&troubled, TO_THEIR_FIGHT);
    assert!(troubled.len() >= plain.len() && mean(&troubled) < mean(&plain), "in trouble {} s, not {} s", mean(&troubled), mean(&plain));
    // In a fight of its own: never.
    let busy = |scene: &mut Scene| {
        scene.stand(2, Vec2::new(10.5, 2.0));
    };
    assert!((0..40).all(|seed| goes(seed, &busy).is_none()), "out of a fight of its own");
    // Someone on it: the wait would be spilt, never.
    let pressed = |scene: &mut Scene| {
        scene.stand(2, Vec2::new(6.5, 1.0));
    };
    assert!((0..40).all(|seed| goes(seed, &pressed).is_none()), "with someone on it");
    // Hurt, into a fight: never.
    let hurt = |scene: &mut Scene| scene.seen[SEAT].health = 0.25;
    assert!((0..40).all(|seed| goes(seed, &hurt).is_none()), "hurt, into a fight");
    // Near enough to walk over: not.
    let near = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-4.0, 0.0));
        scene.stand(0, Vec2::new(-5.5, 3.0));
    };
    assert!((0..40).all(|seed| goes(seed, &near).is_none()), "to a teammate 8 m off");
    // Its teammate knocked off the land, in the air over nothing: never.
    let falling = |scene: &mut Scene| {
        scene.stand(MATE, Vec2::new(-36.5, 0.0)).at.y = -2.0;
        scene.stand(0, Vec2::new(-31.0, 2.0));
    };
    assert!((0..40).all(|seed| goes(seed, &falling).is_none()), "to a teammate with nothing under them");
}

/// Its teammate at home with an invader on their island and the bot out on
/// the map: home to them, soon (Hajun, of the Life Grip: "use it when u
/// are the only defender in ur base and there is an invader and u need
/// help to neutralize the enemy raider and ur in ur base"). Not one that
/// is home already, in a fight of its own, or at another team's anchor.
#[test]
fn a_lifeline_takes_a_bot_home_to_its_teammate_who_defends() {
    let goes = |seed: u64, me: Vec2, fix: &dyn Fn(&mut Scene)| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(lands_of(Region::Team(1), Region::Middle, 60.0), seed, "ISFJ", me, 0.5);
        scene.stand(MATE, Vec2::new(-3.0, 0.0));
        scene.stand(0, Vec2::new(3.0, 3.0));
        fix(&mut scene);
        waits(&mut scene, &mut squad, &mut bot, 6.0)
    };
    let out = Vec2::new(60.0, 0.0);
    let went: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, out, &|_| {})).collect();
    assert!(went.len() >= 34, "home in {} of 40", went.len());
    let times = all_for(&went, HOME_TO_DEFEND);
    assert!(spread(&times, 0.5), "each in its own time: {times:?}");
    // With nobody on their island: not home to defend (a slip, hardly
    // ever).
    let quiet = |scene: &mut Scene| scene.seen[0] = Seen::default();
    let none: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, out, &quiet)).collect();
    assert!(none.iter().all(|(_, why)| *why == A_SLIP) && none.len() <= 3, "home to nobody: {none:?}");
    // Home already, across the island from them: not.
    assert!((0..40).all(|seed| goes(seed, Vec2::new(5.0, -4.0), &|_| {}).is_none()), "home already");
    // In a fight of its own out there: not.
    let busy = |scene: &mut Scene| {
        scene.stand(2, Vec2::new(66.0, 4.0));
    };
    assert!((0..40).all(|seed| goes(seed, out, &busy).is_none()), "out of a fight of its own");
    // At another team's standing anchor, hitting it: it stays at that.
    let theirs = Nav::arena(ArenaMap::Town).layout().anchors[2];
    assert!((0..40).all(|seed| goes(seed, theirs + Vec2::new(2.0, 1.0), &|_| {}).is_none()), "away from an anchor it is at");
}

/// Its teammate ashore on another team's island and the bot whole, armed
/// and elsewhere: onto the raid with them (Hajun, of the Life Grip: "use
/// it offensively too to bring ur teammate to go on the raid with u").
/// Not one with no sword, nor hurt, nor onto the island of a team that is
/// out of the game, nor one that is on that island already.
#[test]
fn a_lifeline_takes_a_whole_bot_onto_its_teammate_s_raid() {
    let goes = |seed: u64, me: Vec2, fix: &dyn Fn(&mut Scene)| -> Option<(f32, usize, Option<u8>)> {
        let (mut scene, mut squad, mut bot) = set(lands_of(Region::Team(1), Region::Team(2), 60.0), seed, "ENTP", me, 0.5);
        scene.stand(MATE, Vec2::new(58.0, 0.0));
        scene.outfits.kits[SEAT].sword = 1;
        fix(&mut scene);
        let nerves = squad.nerves(&mut bot);
        within(&mut scene, 10.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.lifeline(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .map(|(when, (case, victim))| (when, case, victim))
    };
    let home = Vec2::new(-2.0, 1.0);
    let went: Vec<(f32, usize, Option<u8>)> = (0..40).filter_map(|seed| goes(seed, home, &|_| {})).collect();
    assert!(went.len() >= 34, "onto the raid in {} of 40", went.len());
    assert!(went.iter().all(|(_, case, victim)| *case == TO_THEIR_RAID && *victim == Some(2)), "{went:?}");
    assert!(spread(&went.iter().map(|(when, ..)| *when).collect::<Vec<_>>(), 1.0));
    let as_a_raid = |fix: &dyn Fn(&mut Scene), me: Vec2| (0..40).filter_map(|seed| goes(seed, me, fix)).filter(|(_, case, _)| *case == TO_THEIR_RAID).count();
    assert_eq!(as_a_raid(&|scene| scene.outfits.kits[SEAT].sword = 0, home), 0, "onto a raid with its fists");
    assert_eq!(as_a_raid(&|scene| scene.seen[SEAT].health = 0.4, home), 0, "hurt, onto a raid");
    assert_eq!(as_a_raid(&|scene| scene.anchors[2] = 0.0, home), 0, "onto the island of a team that is out");
    assert_eq!(as_a_raid(&|_| {}, Vec2::new(64.0, -5.0)), 0, "on that island already");
}

/// Held by a trap with its teammate some way off: out of it to them, soon,
/// by most. Never with someone of another team's in reach of it, who
/// would spill the wait, nor within a moment of a blow; nor, hurt, to a
/// teammate with one of them on them; nor from its own island with an
/// invader on it while its anchor stands and its teammate is away.
#[test]
fn a_lifeline_takes_a_bot_out_of_a_trap_to_its_teammate() {
    let goes = |seed: u64, fix: &dyn Fn(&mut Scene, &mut Bot)| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(land(30.0, Region::Middle), seed, "INTJ", Vec2::new(8.0, 0.0), 0.6);
        scene.seen[SEAT].held = Some(bot.body.at);
        scene.stand(MATE, Vec2::new(-14.0, 3.0));
        fix(&mut scene, &mut bot);
        waits(&mut scene, &mut squad, &mut bot, 5.0)
    };
    let went: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, &|_, _| {})).collect();
    assert!(went.len() >= 34, "out of the trap in {} of 40", went.len());
    let times = all_for(&went, OUT_OF_A_TRAP);
    assert!(spread(&times, 0.5), "each in its own time: {times:?}");
    // Whoever laid it standing over it: never.
    let watched = |scene: &mut Scene, _: &mut Bot| {
        scene.stand(0, Vec2::new(11.5, 1.0));
    };
    assert!((0..40).all(|seed| goes(seed, &watched).is_none()), "with someone in reach of it");
    // Hit this moment (a sentry's shot, a laser's): not in the same breath.
    let shot = |scene: &mut Scene, bot: &mut Bot| bot.hurt_at = scene.now + 4.8;
    assert!((0..40).all(|seed| goes(seed, &shot).is_none()), "within a moment of a blow");
    // Hurt, to a teammate with one of them on them: never.
    let worse = |scene: &mut Scene, _: &mut Bot| {
        scene.seen[SEAT].health = 0.2;
        scene.stand(0, Vec2::new(-16.0, 6.0));
    };
    assert!((0..40).all(|seed| goes(seed, &worse).is_none()), "hurt, to a teammate in a fight");
    // On its own island with an invader, its anchor standing, its
    // teammate away: it stays, held or not.
    let keeps = |seed: u64| {
        let (mut scene, mut squad, mut bot) = set(lands_of(Region::Team(1), Region::Middle, 60.0), seed, "INTJ", Vec2::new(-2.0, 0.0), 0.6);
        scene.seen[SEAT].held = Some(bot.body.at);
        scene.stand(MATE, Vec2::new(60.0, 0.0));
        scene.stand(0, Vec2::new(5.0, 3.5));
        waits(&mut scene, &mut squad, &mut bot, 5.0)
    };
    assert!((0..40).all(|seed| keeps(seed).is_none()), "away from its own island with an invader on it");
}

/// Hurt, with someone of another team's about and its teammate a way off
/// with nobody by them: away to them, by most, each in its own time.
/// Never with whoever it is near enough to spill the wait; and not with
/// nobody about, nor to a teammate who has someone on them.
#[test]
fn a_lifeline_takes_a_hurt_bot_away_to_a_teammate_with_nobody_by_them() {
    let goes = |seed: u64, foe: Option<Vec2>, fix: &dyn Fn(&mut Scene)| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(land(34.0, Region::Middle), seed, "ISFP", Vec2::new(10.0, 0.0), 0.6);
        scene.seen[SEAT].health = 0.15;
        scene.stand(MATE, Vec2::new(-24.0, 0.0));
        if let Some(foe) = foe {
            scene.stand(0, foe);
        }
        fix(&mut scene);
        waits(&mut scene, &mut squad, &mut bot, 6.0)
    };
    let went: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, Some(Vec2::new(24.0, 4.0)), &|_| {})).collect();
    assert!(went.len() >= 32, "away in {} of 40", went.len());
    let times = all_for(&went, AWAY_HURT);
    assert!(spread(&times, 0.6), "each in its own time: {times:?}");
    assert!((0..40).all(|seed| goes(seed, Some(Vec2::new(13.0, 1.0)), &|_| {}).is_none()), "with someone on it");
    assert!((0..40).all(|seed| goes(seed, None, &|_| {}).is_none()), "with nobody about");
    let met = |scene: &mut Scene| {
        scene.stand(2, Vec2::new(-27.0, 3.0));
    };
    assert!((0..40).all(|seed| goes(seed, Some(Vec2::new(24.0, 4.0)), &met).is_none()), "to a teammate with someone on them");
}

/// Left where it has no way home ([`Bot::marooned`]) with its teammate at
/// home: to them, before it would step off the edge. Not with a jump home
/// of its own from where it stands, nor to a teammate as cut off as it
/// is.
#[test]
fn a_lifeline_takes_a_bot_with_no_way_home_to_its_teammate() {
    let goes = |seed: u64, apart: f32, mate: Vec2| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(lands_of(Region::Team(1), Region::Middle, apart), seed, "ISTJ", Vec2::new(apart - 3.0, 0.0), 0.6);
        scene.stand(MATE, mate);
        bot.marooned = Some(scene.now + 12.0);
        waits(&mut scene, &mut squad, &mut bot, 8.0)
    };
    let went: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, 60.0, Vec2::new(-2.0, 2.0))).collect();
    assert!(went.len() >= 34, "to its teammate in {} of 40", went.len());
    let times = all_for(&went, NO_WAY_HOME);
    assert!(spread(&times, 0.8), "each in its own time: {times:?}");
    // The two lands a jump apart (3 m of nothing between them): it has a
    // jump home, and keeps its Lifeline.
    let jumps: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, 19.0, Vec2::new(-2.0, 2.0))).collect();
    assert!(jumps.iter().all(|(_, why)| *why != NO_WAY_HOME), "with a jump home of its own: {jumps:?}");
    // Its teammate on the same land, cut off as it is: nowhere to go.
    let both: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, 60.0, Vec2::new(65.0, 2.0))).collect();
    assert!(both.iter().all(|(_, why)| *why != NO_WAY_HOME), "to a teammate with no way home either: {both:?}");
}

/// With nothing going on by either of them, a Lifeline is kept: by a good
/// player all but always, and by a poor one mostly, over half a minute.
#[test]
fn a_lifeline_is_kept_with_nothing_going_on() {
    let goes = |seed: u64, competence: f32| -> Option<(f32, usize)> {
        let (mut scene, mut squad, mut bot) = set(lands_of(Region::Team(1), Region::Middle, 60.0), seed, "ESFP", Vec2::new(1.0, 0.0), competence);
        scene.stand(MATE, Vec2::new(60.0, 0.0));
        waits(&mut scene, &mut squad, &mut bot, 30.0)
    };
    let good: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, 1.0)).collect();
    let poor: Vec<(f32, usize)> = (0..40).filter_map(|seed| goes(seed, 0.0)).collect();
    assert!(good.len() <= 2, "a good player's, for nothing: {good:?}");
    assert!(poor.len() <= 14, "even a poor one mostly keeps it: {}", poor.len());
    assert!(good.iter().chain(&poor).all(|(_, why)| *why == A_SLIP));
}
