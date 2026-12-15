//! The tests of `situations` (task 5 of the Black Market's rework, later
//! on 2026-12-15; Hajun: "the ai should work with that 8 item version
//! rather than 4 random"): what one of the computer's players means to buy
//! at the stall, and how keen it is to go and buy it, answers the game as
//! it stands as well as who it is. Each case is shown as Hajun's rule has
//! everything shown: the game calling for a thing has it wished more often,
//! never always, and its leanings still have it wished now and then
//! without.

use super::super::situations::CASES;
use super::super::stall::paid_in;
use super::*;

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

/// A game on the town's map `now` seconds into the fight, the stall
/// selling all eight: `who` at the heart of its island, its teammate
/// beside it, and one of each other team at the heart of theirs.
fn town(nav: &Nav, seed: u64, who: &str, now: f32) -> (Scene, Squad, Bot) {
    let home = nav.heart(Region::Team(1));
    let (mut scene, mut squad, mut bot) = set(nav.clone(), seed, who, home, 0.5);
    scene.now = now;
    scene.outfits.stock = Some(crate::bridge_wars::black::every());
    scene.stand(MATE, home + Vec2::new(2.0, 0.0));
    for seat in [0usize, 2, 3] {
        scene.stand(seat, nav.heart(Region::Team(seat as u8)));
    }
    // (A keeper at home, as a team's begins: each test makes it otherwise.)
    bot.role = Role::Keeper;
    bot.out = false;
    bot.goal = Goal::Idle;
    squad.watch(&scene.view());
    (scene, squad, bot)
}

/// Over `seeds` lives of each of `kinds`, in the scene `make` makes, how
/// many lives wished each of the nine.
fn wishes(seeds: u64, kinds: &[&str], mut make: impl FnMut(u64, &str) -> (Scene, Squad, Bot)) -> [usize; 9] {
    let mut wished = [0; 9];
    for who in kinds {
        for seed in 0..seeds {
            let (scene, mut squad, mut bot) = make(seed, who);
            squad.black_room(&mut bot, &scene.view());
            for (kind, _) in bot.black.wish() {
                wished[place(*kind)] += 1;
            }
        }
    }
    wished
}

/// The kinds that lean to `kind` at all.
fn leaning_to(kind: Utility) -> Vec<&'static str> {
    PERSONAS.iter().filter(|persona| persona.carries[9 + place(kind)] > 0.0).map(|persona| persona.name).collect()
}

/// Another team's island guarded (two sentries of theirs on it, their
/// anchor's laser and a blindness trap) has the EMP wished more often than
/// with nothing of the kind anywhere, and that not always; nothing guarded,
/// it is still wished now and then.
#[test]
fn the_emp_is_wished_the_more_for_a_guarded_island() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds = leaning_to(Utility::Emp);
    let guarded = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, bot) = town(&nav, seed, who, 300.0);
        let theirs = nav.heart(Region::Team(2));
        scene.sentry(2, theirs + Vec2::new(3.0, 0.0));
        scene.sentry(6, theirs + Vec2::new(-3.0, 0.0));
        scene.outfits.teams[2].laser = 1;
        scene.outfits.teams[2].traps = 1;
        (scene, squad, bot)
    })[place(Utility::Emp)];
    let bare = wishes(30, &kinds, |seed, who| town(&nav, seed, who, 300.0))[place(Utility::Emp)];
    let lives = kinds.len() * 30;
    println!("the EMP wished in {guarded} of {lives} lives with an island guarded, {bare} with nothing guarded");
    assert!(guarded as f32 > 1.5 * bare as f32, "guarded {guarded}, bare {bare}");
    assert!(bare >= lives / 20 && guarded < lives * 9 / 10, "guarded {guarded}, bare {bare} of {lives}");
}

/// Someone of another team on its island has the Knight wished more often
/// than with nobody there; and with its own Knight guarding, never, the
/// stall selling none meanwhile.
#[test]
fn the_knight_is_wished_the_more_with_its_island_raided_and_never_while_its_own_guards() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds = leaning_to(Utility::Knight);
    let home = nav.heart(Region::Team(1));
    let raided = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, bot) = town(&nav, seed, who, 300.0);
        scene.stand(2, home + Vec2::new(-5.0, 1.0));
        (scene, squad, bot)
    })[place(Utility::Knight)];
    let quiet = wishes(30, &kinds, |seed, who| town(&nav, seed, who, 300.0))[place(Utility::Knight)];
    let guarding = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, bot) = town(&nav, seed, who, 300.0);
        scene.stand(2, home + Vec2::new(-5.0, 1.0));
        scene.outfits.kits[SEAT].knight_until = u16::MAX;
        (scene, squad, bot)
    })[place(Utility::Knight)];
    let lives = kinds.len() * 30;
    println!("the Knight wished in {raided} of {lives} lives raided, {quiet} quiet, {guarding} with its own guarding");
    assert!(raided as f32 > 1.3 * quiet as f32, "raided {raided}, quiet {quiet}");
    assert!(quiet >= lives / 20 && raided < lives * 9 / 10, "raided {raided}, quiet {quiet} of {lives}");
    assert_eq!(guarding, 0, "a Knight wished while its own guards");
}

/// Its teammate far off on another team's island in a fight has the
/// Lifeline wished more often than with them beside it and nobody about;
/// with its teammate out of the game, never (the Lifeline is refused
/// then).
#[test]
fn the_lifeline_is_wished_the_more_with_the_teammate_far_off_in_a_fight_and_never_with_them_out() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds = leaning_to(Utility::Grip);
    let far = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, bot) = town(&nav, seed, who, 300.0);
        let theirs = nav.heart(Region::Team(2));
        scene.stand(MATE, theirs + Vec2::new(4.0, 0.0));
        scene.stand(2, theirs + Vec2::new(1.0, 1.0));
        (scene, squad, bot)
    })[place(Utility::Grip)];
    let beside = wishes(30, &kinds, |seed, who| town(&nav, seed, who, 300.0))[place(Utility::Grip)];
    let out = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, bot) = town(&nav, seed, who, 300.0);
        scene.seen[MATE] = Seen::default();
        (scene, squad, bot)
    })[place(Utility::Grip)];
    let lives = kinds.len() * 30;
    println!("the Lifeline wished in {far} of {lives} lives with the teammate far off in a fight, {beside} beside it, {out} out");
    assert!(far as f32 > 1.5 * beside as f32, "far {far}, beside {beside}");
    assert!(beside >= lives / 20 && far < lives * 9 / 10, "far {far}, beside {beside} of {lives}");
    assert_eq!(out, 0, "a Lifeline wished with the teammate out of the game");
}

/// In a game of many deaths lately the kinds keen on a fight put the
/// Sleep Dart, the Ground Slam and the Giant Potion first in what they mean
/// to buy more often than in a quiet one. (Those keen on it but not the
/// keenest: the two keenest, ESTP and ISTP, put one of the three first in
/// four lives of five, quiet or not.)
#[test]
fn the_fight_keen_wish_the_fights_things_the_more_in_a_game_of_fights() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds = ["ENTJ", "ESTJ", "ENFP", "ENTP", "ESFP"];
    let fights = [Utility::Dart, Utility::Slam, Utility::Giant];
    let first = |make: &dyn Fn(u64, &str) -> (Scene, Squad, Bot)| -> (usize, usize) {
        let (mut of_the_three, mut lives) = (0, 0);
        for who in kinds {
            for seed in 0..60 {
                let (scene, mut squad, mut bot) = make(seed, who);
                squad.black_room(&mut bot, &scene.view());
                if let Some((kind, _)) = bot.black.wish().first() {
                    lives += 1;
                    of_the_three += usize::from(fights.contains(kind));
                }
            }
        }
        (of_the_three, lives)
    };
    let hot = first(&|seed, who| {
        let (mut scene, mut squad, bot) = town(&nav, seed, who, 280.0);
        // Twenty deaths in the twenty seconds before.
        for _ in 0..20 {
            scene.now += 0.5;
            scene.seen[0].alive = true;
            squad.watch(&scene.view());
            scene.now += 0.5;
            scene.seen[0].alive = false;
            squad.watch(&scene.view());
        }
        scene.seen[0].alive = true;
        (scene, squad, bot)
    });
    let quiet = first(&|seed, who| town(&nav, seed, who, 300.0));
    let share = |(of_the_three, lives): (usize, usize)| of_the_three as f32 / lives.max(1) as f32;
    println!("the fight's three first in {hot:?} lives in a game of fights, {quiet:?} in a quiet one");
    assert!(share(hot) > 1.2 * share(quiet) && share(quiet) > 0.2, "hot {hot:?}, quiet {quiet:?}");
}

/// Long bridges of other teams' about it have the RC Bomb wished more
/// often than with no bridge anywhere.
#[test]
fn the_rc_bomb_is_wished_the_more_with_long_bridges_of_other_teams_about() {
    let mut bridged = Nav::arena(ArenaMap::Town);
    let theirs = bridge(&mut bridged, 2, 0, Region::Team(2), Region::Middle);
    bridge(&mut bridged, 3, 0, Region::Team(3), Region::Middle);
    let bare = Nav::arena(ArenaMap::Town);
    // Out in the middle where the bridge of team 2's comes onto it.
    let at = bare.nearest_walkable(*theirs.last().expect("rungs")).expect("ground");
    let kinds = leaning_to(Utility::RcBomb);
    let in_the_middle = |nav: &Nav, seed: u64, who: &str| {
        let (mut scene, squad, mut bot) = town(nav, seed, who, 300.0);
        bot.body.at = Vec3::new(at.x, nav.ground(at).unwrap_or(0.25), at.y);
        scene.me(&bot);
        (scene, squad, bot)
    };
    let long = wishes(30, &kinds, |seed, who| in_the_middle(&bridged, seed, who))[place(Utility::RcBomb)];
    let none = wishes(30, &kinds, |seed, who| in_the_middle(&bare, seed, who))[place(Utility::RcBomb)];
    let lives = kinds.len() * 30;
    println!("the RC Bomb wished in {long} of {lives} lives with long bridges about, {none} with none");
    assert!(long as f32 > 1.5 * none as f32, "long {long}, none {none}");
    assert!(none >= lives / 20 && long < lives * 9 / 10, "long {long}, none {none} of {lives}");
}

/// On a raid without its teammate the Graveyard is wished more often than
/// by a keeper at home.
#[test]
fn the_graveyard_is_wished_the_more_on_a_raid_without_its_teammate() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds = leaning_to(Utility::Graveyard);
    let raiding = wishes(30, &kinds, |seed, who| {
        let (mut scene, squad, mut bot) = town(&nav, seed, who, 300.0);
        bot.role = Role::Runner;
        bot.goal = Goal::Raid(2);
        scene.seen[MATE].alive = false;
        (scene, squad, bot)
    })[place(Utility::Graveyard)];
    let home = wishes(30, &kinds, |seed, who| town(&nav, seed, who, 300.0))[place(Utility::Graveyard)];
    let lives = kinds.len() * 30;
    println!("the Graveyard wished in {raiding} of {lives} lives on a raid alone, {home} at home");
    assert!(raiding as f32 > 1.3 * home as f32, "raiding {raiding}, home {home}");
    assert!(home >= lives / 20 && raiding < lives * 9 / 10, "raiding {raiding}, home {home} of {lives}");
}

/// As the anchors' break comes the Sleep Dart, the Ground Slam and the
/// Giant Potion are wished more often, and the Knight less.
#[test]
fn as_the_end_comes_the_fights_things_are_wished_the_more_and_the_knight_the_less() {
    let nav = Nav::arena(ArenaMap::Town);
    let fights = |wished: &[usize; 9]| [Utility::Dart, Utility::Slam, Utility::Giant].iter().map(|kind| wished[place(*kind)]).sum::<usize>();
    let late = wishes(20, &EVERYONE, |seed, who| town(&nav, seed, who, 835.0));
    let early = wishes(20, &EVERYONE, |seed, who| town(&nav, seed, who, 300.0));
    println!(
        "the fight's three wished {} times late, {} at 5:00; the Knight {} and {}",
        fights(&late),
        fights(&early),
        late[place(Utility::Knight)],
        early[place(Utility::Knight)]
    );
    assert!(fights(&late) as f32 > 1.15 * fights(&early) as f32);
    assert!(late[place(Utility::Knight)] < early[place(Utility::Knight)]);
}

/// At the stall, once a visit, a bot that came for a Ground Slam may take
/// an EMP instead, which it can pay for too, while another team's island
/// is guarded: some do and most do not, each by its own throw; with nothing
/// guarded, none; and never twice in one visit.
#[test]
fn at_the_stall_what_the_game_calls_for_may_take_the_place_of_what_it_came_for() {
    let nav = Nav::arena(ArenaMap::Town);
    let kinds: Vec<&str> = leaning_to(Utility::Emp).into_iter().filter(|who| leaning_to(Utility::Slam).contains(who)).collect();
    let at_the_stall = |seed: u64, who: &str, guarded: bool| -> (Utility, Utility, u32) {
        let (mut scene, mut squad, mut bot) = town(&nav, seed, who, 300.0);
        if guarded {
            let theirs = nav.heart(Region::Team(2));
            scene.sentry(2, theirs + Vec2::new(3.0, 0.0));
            scene.sentry(6, theirs + Vec2::new(-3.0, 0.0));
            scene.outfits.teams[2].laser = 1;
            scene.outfits.teams[2].traps = 1;
        }
        scene.purses[SEAT][paid_in().index()] = 8;
        bot.black.wished = true;
        bot.black.wish = vec![(Utility::Slam, 1)];
        let first = squad.at_the_stall(&mut bot, &scene.view(), Ware::Utility(Utility::Slam));
        let second = squad.at_the_stall(&mut bot, &scene.view(), Ware::Utility(Utility::Slam));
        let kind = |ware: Ware| match ware {
            Ware::Utility(kind) => kind,
            _ => panic!("{ware:?}"),
        };
        (kind(first), kind(second), squad.situations_tally().at_the_stall)
    };
    let (mut changed, mut emp_unguarded, mut lives) = (0, 0, 0);
    for who in &kinds {
        for seed in 0..30 {
            lives += 1;
            let (first, second, visits) = at_the_stall(seed, who, true);
            assert_eq!(second, Utility::Slam, "{who}: thought again in the same visit");
            assert_eq!(visits, 1);
            changed += usize::from(first == Utility::Emp);
            let (first, _, _) = at_the_stall(seed, who, false);
            emp_unguarded += usize::from(first == Utility::Emp);
        }
    }
    println!("at the stall, an EMP taken in place of a Ground Slam in {changed} of {lives} visits with an island guarded, {emp_unguarded} with none");
    assert!(changed >= lives / 10 && changed <= lives * 7 / 10, "{changed} of {lives}");
    assert_eq!(emp_unguarded, 0);
}

/// It is keener to go to the stall for a thing the game calls for, by its
/// own throw, than for one it does not; and keener as the end comes,
/// whatever it goes for.
#[test]
fn it_is_keener_on_the_stall_for_what_the_game_calls_for_and_as_the_end_comes() {
    let nav = Nav::arena(ArenaMap::Town);
    let urge = |seed: u64, guarded: bool, now: f32| -> f32 {
        let (mut scene, mut squad, mut bot) = town(&nav, seed, "INTJ", now);
        if guarded {
            scene.sentry(2, nav.heart(Region::Team(2)) + Vec2::new(3.0, 0.0));
            scene.outfits.teams[2].laser = 1;
        }
        squad.throw_bars(&mut bot);
        squad.situation_urge(&bot, &scene.view(), Ware::Utility(Utility::Emp))
    };
    let called: Vec<f32> = (0..40).map(|seed| urge(seed, true, 300.0)).collect();
    let not: Vec<f32> = (0..40).map(|seed| urge(seed, false, 300.0)).collect();
    let late: Vec<f32> = (0..40).map(|seed| urge(seed, false, 835.0)).collect();
    assert!(called.iter().all(|urge| *urge > 0.0) && spread(&called, 0.03), "{called:?}");
    assert!(not.iter().all(|urge| *urge == 0.0), "{not:?}");
    assert!(late.iter().all(|urge| *urge > 0.0) && spread(&late, 0.03), "{late:?}");
}

/// What the whole games count names every case, and a row more.
#[test]
fn every_case_has_a_name() {
    assert_eq!(Squad::situation_cases(), &CASES);
    assert!(CASES.iter().all(|case| !case.is_empty()));
    assert_eq!(super::super::situations::LEANINGS, CASES.len());
}
