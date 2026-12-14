//! The tests of `summons` (Hajun's asks of 2026-12-14 about the computer's
//! players: the EMP, the Graveyard, the Knight and the Life Grip: when one of the computer's players uses each).
//!
//! Each of his cases is a moment set up for one bot, played on a frame at
//! a time over many seeds: it is taken in most of them, each in its own
//! time, and the same moment gives different answers over the seeds where
//! it is a matter of who the bot is; and the nevers are held over every
//! seed.

#[allow(unused_imports)]
use super::*;
use crate::bots::black::summons::{EMP, GRAVEYARD, GRIP, KNIGHT};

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
/// with nobody near enough, it is offered nothing of this.
#[test]
fn a_bot_with_its_knight_out_goes_after_whoever_it_sees() {
    let offered = |seed: u64, foe: Option<Vec2>, knighted: bool, health: f32, goal: Goal| -> Option<f32> {
        let (mut scene, mut squad, mut bot) = set(land(60.0, Region::Middle), seed, "ESTP", Vec2::ZERO, 0.5);
        if let Some(at) = foe {
            scene.stand(0, at);
        }
        if knighted {
            scene.outfits.kits[SEAT].knight_until = (scene.now + 40.0) as u16;
            squad.nerves(&mut bot);
        }
        scene.seen[SEAT].health = health;
        bot.goal = goal;
        let mut offers = Vec::new();
        squad.summons_offers(&mut bot, &scene.view(), &mut offers);
        offers.iter().find(|(_, goal)| *goal == Goal::Hunt).map(|(score, _)| *score)
    };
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

// ------------------------------------------------------------- Life Grip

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
