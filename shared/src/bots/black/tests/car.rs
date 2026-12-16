//! The tests of `car` (Hajun's ask of 2026-12-14 about the RC Bomb: "use
//! it when in a safe place like behind the rock in the mars map or in their
//! home base and ride the car towards the center and chase anyone u see, or
//! if not go around with the car looking for a bridge that connects to
//! someones island, and explode it at their anchor + sentries together or
//! anchor + enemy defenders or just enemy defenders, especially explode at
//! someone who is on a bridge"): from where a car is sent, where it is
//! driven, and what it is blown up at.

use super::super::car::{sent_from, shelters};
use super::*;
use crate::bridge_wars::black::rc::{RC_AHEAD, RC_RADIUS, RC_SECS, RC_SPEED};

/// A bridge of seat 1's laid whole on `scene`'s map from the land `from`
/// to the land `to`, straight between their middles, as chain `chain`:
/// its rungs.
fn bridge(scene: &mut Scene, chain: u16, from: Region, to: Region) -> Vec<Vec2> {
    let span = scene.nav.grid().span(from, to, 0.0).expect("a span");
    let rungs: Vec<Vec2> = (0..=span.planks()).map(|index| span.rung(index)).collect();
    for (index, at) in rungs.iter().enumerate() {
        scene.nav.hear(1, chain, index as u16, *at);
    }
    rungs
}

/// The town's map with team 1's island (the test's bot's) bridged to the
/// middle, and team 2's to the middle: each bridge's rungs.
fn town_bridged() -> (Scene, [Vec<Vec2>; 2]) {
    let mut scene = Scene::new(Nav::arena(ArenaMap::Town));
    let ours = bridge(&mut scene, 0, Region::Team(1), Region::Middle);
    let theirs = bridge(&mut scene, 1, Region::Team(2), Region::Middle);
    (scene, [ours, theirs])
}

/// The bot stood `at`, on the ground there.
fn stand_at(scene: &mut Scene, bot: &mut Bot, at: Vec2) {
    bot.body.at = Vec3::new(at.x, scene.nav.ground(at).unwrap_or(0.25), at.y);
    scene.me(bot);
}

/// Where `car_offers` offers the bot to go this moment, if anywhere.
fn offered(squad: &mut Squad, bot: &mut Bot, scene: &Scene) -> Option<Vec2> {
    let mut offers = Vec::new();
    squad.car_offers(bot, &scene.view(), &mut offers);
    offers.into_iter().find_map(|(_, goal)| match goal {
        Goal::Scout(to) => Some(to),
        _ => None,
    })
}

/// Out in the middle of the town's map with a car on its button and its
/// island bridged to the middle, a bot means to take it home to send it
/// from there, by its own reckoning of the way and its own patience; once
/// home, it sends it in its own time, every one within a while, each
/// sooner or later than the next; and it is counted as sent from home.
#[test]
fn a_car_is_taken_home_and_sent_from_there() {
    let mut home_spots = 0;
    let mut sent = Vec::new();
    for seed in 0..30u64 {
        let (mut scene, _) = town_bridged();
        let middle = scene.nav.heart(Region::Middle);
        let (mut squad, mut bot) = cast(seed, "INTP", middle, 0.6);
        stand_at(&mut scene, &mut bot, middle);
        scene.give(SEAT, Utility::RcBomb, 1);
        assert!(scene.nav.connected(middle, scene.nav.heart(Region::Team(1))), "the bridge home");
        if let Some(to) = offered(&mut squad, &mut bot, &scene) {
            assert_eq!(scene.nav.grid().region(to), Some(Region::Team(1)), "seed {seed}: to {to}");
            home_spots += 1;
        }
        // At home: sent from there.
        let home = scene.nav.heart(Region::Team(1));
        stand_at(&mut scene, &mut bot, home);
        assert_eq!(offered(&mut squad, &mut bot, &scene), None, "seed {seed}: home already");
        let nerves = squad.nerves(&mut bot);
        if let Some((when, Use::Rc)) = used(&mut scene, 20.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.rc(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        }) {
            sent.push(when);
            assert_eq!(squad.car_tally().sent[0], 1, "seed {seed}: counted as from home");
        }
    }
    assert!(home_spots >= 15, "{home_spots} of 30 meant to go home");
    assert!(sent.len() >= 27, "sent from home in {} of 30", sent.len());
    assert!(spread(&sent, 1.0), "each in its own time: {sent:?}");
}

/// **Never** sent with someone of another team who can get at it right by
/// it, at any level; and in the open, a poor player sends one now and then,
/// a good one less often.
#[test]
fn a_car_is_never_sent_beside_someone_and_seldomer_in_the_open_by_a_good_player() {
    let sent_within = |seed: u64, competence: f32, foe_off: f32| -> bool {
        let (mut scene, _) = town_bridged();
        let here = scene.nav.heart(Region::Middle);
        let (mut squad, mut bot) = cast(seed, "INTP", here, competence);
        stand_at(&mut scene, &mut bot, here);
        // Facing where there is ground for the car.
        bot.body.yaw = (0..36)
            .map(|step| std::f32::consts::TAU * step as f32 / 36.0)
            .find(|yaw| scene.nav.stays_at(here + ahead(*yaw) * RC_AHEAD))
            .expect("ground about");
        scene.give(SEAT, Utility::RcBomb, 1);
        // Someone of another team as far off as that, on the ground it
        // stands on.
        let there = (0..72)
            .map(|step| here + Vec2::from_angle(std::f32::consts::TAU * step as f32 / 72.0) * foe_off)
            .find(|at| scene.nav.walkable_at(*at) && scene.nav.connected(here, *at))
            .expect("ground as far off");
        scene.stand(2, there);
        let nerves = squad.nerves(&mut bot);
        used(&mut scene, 10.0, |scene| {
            let facts = Facts::of(&bot, &scene.view());
            squad.rc(&mut bot, &scene.view(), &facts, &nerves, FRAME)
        })
        .is_some()
    };
    for seed in 0..20 {
        for competence in [0.0, 0.5, 1.0] {
            assert!(!sent_within(seed, competence, 2.5), "seed {seed}, level {competence}: sent with someone beside it");
        }
    }
    let poor = (0..40).filter(|seed| sent_within(*seed, 0.0, 15.0)).count();
    let good = (0..40).filter(|seed| sent_within(*seed, 1.0, 15.0)).count();
    assert!(poor > good, "in the open: poor {poor}, good {good} of 40");
    assert!(poor > 0, "never even a poor player");
}

/// On Mars, from the middle with a bridge to a landing with a rock on it,
/// one of the places a bot might send its car from is the side of that
/// rock away from the middle; and from there it is counted as behind cover.
#[test]
fn on_mars_behind_the_rock_is_a_place_to_send_from() {
    let mut scene = Scene::new(Nav::arena(ArenaMap::Mars));
    let middle = scene.nav.heart(Region::Middle);
    let stone = scene.nav.layout().stones[0];
    let rungs = bridge(&mut scene, 0, Region::Middle, Region::Stone(0));
    assert!(scene.nav.connected(middle, rungs[rungs.len() - 1]), "the bridge to the landing");
    let places = shelters(&scene.nav, 1, middle, &[]);
    let behind = places.iter().find(|(_, kind, _)| *kind == 1).copied().expect("behind the rock");
    assert_eq!(scene.nav.grid().region(behind.0), Some(Region::Stone(0)));
    assert!((behind.0 - stone).dot(stone) > 0.0, "{} is not past the rock from the middle", behind.0);
    assert_eq!(sent_from(&scene.nav, 1, behind.0, &[]), 1);
}

/// Steps the car `car` of the bot `squad` drives in `scene` a frame on, as
/// the host would: toward where its driver says, at its speed, along the
/// ground. Whether it was blown up, and where it stood then; `None` with no
/// drive this frame.
fn step_car(squad: &mut Squad, bot: &mut Bot, scene: &mut Scene, car: u32) -> Option<Option<Vec2>> {
    let mut order = Order::default();
    let walk = squad.mind_black(bot, &scene.view(), FRAME, &mut order);
    let drive = order.rc?;
    let unit = scene.units.iter_mut().find(|unit| unit.id == car).expect("the car");
    if drive.blow {
        return Some(Some(unit.body.at.xz()));
    }
    assert_eq!(walk, Some(Vec2::ZERO), "it stands and drives");
    let at = unit.body.at.xz();
    let step = (drive.to.unwrap_or(at) - at).clamp_length_max(RC_SPEED * FRAME);
    unit.was = unit.body.at;
    let ground = scene.nav.ground(at + step).unwrap_or(unit.body.at.y);
    unit.body.at = Vec3::new(at.x + step.x, ground, at.y + step.y);
    Some(None)
}

/// With nobody of another team about, a car sent from the end of its
/// team's bridge goes out to the middle of the map, and on over another
/// bridge onto that team's island, to their anchor, and is blown up there.
#[test]
fn with_nobody_to_chase_the_car_goes_to_the_middle_and_onto_someone_s_island() {
    let mut onto = 0;
    for seed in 0..8u64 {
        let (mut scene, [ours, _]) = town_bridged();
        let end = ours[0];
        let (mut squad, mut bot) = cast(seed, "INTP", end, 0.7);
        stand_at(&mut scene, &mut bot, end);
        let out = ours[2];
        let car = scene.unit(UnitKind::Car, SEAT, out);
        let (mut middled, mut island, mut blown) = (false, false, None);
        within(&mut scene, RC_SECS, |scene| {
            let got = step_car(&mut squad, &mut bot, scene, car)?;
            let at = scene.units.iter().find(|unit| unit.id == car).expect("the car").body.at.xz();
            middled |= scene.nav.grid().region(at) == Some(Region::Middle);
            island |= scene.nav.grid().region(at) == Some(Region::Team(2));
            got.map(|there| blown = Some(there))
        });
        assert!(middled, "seed {seed}: never to the middle");
        if island {
            onto += 1;
            if let Some(there) = blown {
                assert!(there.distance(scene.nav.layout().anchors[2]) < 6.0, "seed {seed}: blown up at {there}, away from their anchor");
            }
        }
    }
    assert!(onto >= 6, "onto team 2's island in {onto} of 8");
}

/// Someone of another team out on a bridge is driven at before someone as
/// near on land (Hajun: "especially explode at someone who is on a
/// bridge").
#[test]
fn someone_on_a_bridge_is_driven_at_before_anyone_on_land() {
    let mut bridge_first = 0;
    for seed in 0..30u64 {
        let (mut scene, [_, theirs]) = town_bridged();
        // Someone out on team 2's bridge over the void, a third of the way
        // from the middle; the car on the middle, and someone else on the
        // middle as far from it the other way.
        let out = theirs[theirs.len() * 2 / 3];
        assert!(scene.nav.on_plank(out), "the bridge");
        let shore = theirs[theirs.len() - 1];
        let car_at = scene.nav.nearest_walkable_within(shore + (shore - out).normalize() * 3.0, 2.0).expect("the middle");
        let far = car_at.distance(out);
        // Somewhere on the middle as far from the car, the first round from
        // straight out.
        let land = (1..72)
            .map(|step| {
                let turn = std::f32::consts::TAU * step as f32 / 72.0;
                car_at + Vec2::from_angle(turn).rotate(out - car_at).normalize() * far
            })
            .find(|at| scene.nav.walkable_at(*at) && !scene.nav.on_plank(*at) && scene.nav.grid().region(*at) == Some(Region::Middle))
            .expect("land as far off");
        let driver = scene.nav.nearest_walkable_within(car_at - (out - car_at).normalize() * 3.0, 3.0).expect("ground");
        let (mut squad, mut bot) = cast(seed, "INTP", driver, 0.7);
        stand_at(&mut scene, &mut bot, driver);
        let car = scene.unit(UnitKind::Car, SEAT, car_at);
        scene.stand(2, out);
        scene.stand(4, land);
        step_car(&mut squad, &mut bot, &mut scene, car);
        bridge_first += usize::from(bot.black.wheel.as_ref().and_then(|wheel| wheel.mark) == Some(Mark::Seat(2)));
    }
    assert!(bridge_first >= 24, "the one on the bridge first in {bridge_first} of 30");
}

/// Beside one of another team its blast would kill, with their anchor and
/// another of theirs by it a little way on, one driver blows its car up
/// where it is and another drives on for the better blast, by what it waits
/// for; and **never** with its own teammate in the blast.
#[test]
fn it_waits_for_the_better_blast_by_a_throw_and_never_blows_up_its_own() {
    let run = |seed: u64, mate_there: bool| -> (bool, bool) {
        let mut scene = Scene::new(Nav::arena(ArenaMap::Town));
        let layout = scene.nav.layout();
        let anchor = layout.anchors[2];
        let inland = (layout.islands[2] - anchor).normalize();
        let home = scene.nav.heart(Region::Team(1));
        let (mut squad, mut bot) = cast(seed, "INTP", home, 0.7);
        stand_at(&mut scene, &mut bot, home);
        // Team 2's anchor with one of theirs beside it, and the car 9 m on
        // with another of theirs right by it.
        let by_anchor = scene.nav.nearest_walkable_within(anchor + inland.perp() * 2.0, 2.0).expect("ground by the anchor");
        scene.stand(2, by_anchor);
        let car_at = scene.nav.nearest_walkable_within(anchor + inland * 9.0, 2.0).expect("ground");
        let car = scene.unit(UnitKind::Car, SEAT, car_at);
        let lone = scene.nav.nearest_walkable_within(car_at + inland.perp() * 1.2, 1.5).expect("ground");
        // (Hurt: its blast would kill them.)
        scene.stand(6, lone).health = 0.4;
        if mate_there {
            scene.stand(MATE, lone + inland * 0.8);
        }
        let mut first = true;
        let (mut blew_now, mut blew_own) = (false, false);
        within(&mut scene, 4.0, |scene| {
            let got = step_car(&mut squad, &mut bot, scene, car)?;
            if let Some(there) = got {
                blew_now = first;
                let blast = Vec3::new(there.x, scene.seen[MATE].at.y + 1.0, there.y);
                blew_own = scene.seen[MATE].alive && crate::bridge_wars::units::in_reach_of(blast, RC_RADIUS, scene.seen[MATE].at);
                return Some(());
            }
            first = false;
            None
        });
        (blew_now, blew_own)
    };
    let now = (0..40).filter(|seed| run(*seed, false).0).count();
    assert!(now > 0 && now < 40, "blown up at once in {now} of 40");
    for seed in 0..40 {
        assert!(!run(seed, true).1, "seed {seed}: blown up on its own teammate");
    }
}

/// Since 2026-12-16 (Hajun, of his teammate's car on the volcano: "it
/// should always be moving around trying to find a person or road not just
/// stay still like that"): a car with nobody to chase on a land of its own
/// with no way off it, as a piece of the volcano's middle cut off by its
/// lava is, nowhere 6 m off to go to, driven as the host drives it, is
/// never told to stand: it goes about the ground round it, here and there,
/// each car its own way.
#[test]
fn a_car_cut_off_on_a_small_land_goes_about_it() {
    let mut everywhere = Vec::new();
    for seed in 0..20 {
        let (mut scene, mut squad, mut bot) = set(land(6.0, Region::Middle), seed, "INTP", Vec2::new(-4.5, 0.0), 0.5);
        let car = scene.unit(UnitKind::Car, SEAT, Vec2::new(1.0, 0.0));
        let (mut frames, mut told, mut standing, mut longest) = (0, 0, 0, 0);
        let mut spots: Vec<Vec2> = Vec::new();
        for _ in 0..360 {
            scene.now += FRAME;
            let mut order = Order::default();
            squad.mind_black(&mut bot, &scene.view(), FRAME, &mut order);
            let Some(drive) = order.rc else {
                continue;
            };
            assert!(!drive.blow, "seed {seed}: blown up with its driver in the blast");
            frames += 1;
            let unit = scene.units.iter_mut().find(|unit| unit.id == car).expect("the car");
            let at = unit.body.at.xz();
            standing = if drive.to.is_some() { 0 } else { standing + 1 };
            longest = longest.max(standing);
            if let Some(to) = drive.to {
                told += 1;
                assert!(scene.nav.ground(to).is_some(), "seed {seed}: driven off the land to {to}");
                if spots.iter().all(|spot| spot.distance(to) > 1.0) {
                    spots.push(to);
                }
                let step = (to - at).clamp_length_max(RC_SPEED * FRAME);
                unit.was = unit.body.at;
                let ground = scene.nav.ground(at + step).unwrap_or(unit.body.at.y);
                unit.body.at = Vec3::new(at.x + step.x, ground, at.y + step.y);
            }
        }
        assert!(frames >= 300, "seed {seed}: the stick let go of, {frames} frames");
        assert!(told * 20 >= frames * 19, "seed {seed}: told to stand {} frames of {frames}", frames - told);
        assert!(longest <= 2, "seed {seed}: told to stand {longest} frames on end");
        assert!(spots.len() >= 3, "seed {seed}: driven to few places, {spots:?}");
        everywhere.extend(spots);
    }
    let first = everywhere[0];
    assert!(everywhere.iter().any(|spot| spot.distance(first) > 3.0), "every car to the same places");
}
