//! The computer's players and the Black Market's things, whole (since
//! 2026-12-14, the `bots` lane's second session; Hajun, 2026-12-13: "and
//! also update the bots to use these accordingly too"): a seat of the
//! computer's in a real [`Game`], holding a thing where its brain
//! (`roundtown_net::bots::black`) would use it, played on frame by frame,
//! and the thing has happened by its own rule and one was spent; a state
//! where it should not, and it has not; and what one makes of other
//! people's things, against the things themselves.
//!
//! Every game here has the computer in one seat alone, [`BOT`], and a
//! person in each of the others, who stands where the test puts them and
//! does nothing but what the test has them do: so that whatever the bot
//! does is its own brain's doing. The same state is played over several
//! seeds, each another game's dice: by Hajun's rule for the computer's
//! players nothing is a definite if-then, so one bot does a thing in the
//! first second, another in the sixth, and now and then one not at all;
//! each test says how many must, and that they do not all do it alike.

use roundtown_net::bridge_wars::Down;
use roundtown_net::bridge_wars::black::knight::GUARDS;
use roundtown_net::bridge_wars::units::UnitKind;

use super::*;

/// The seat the computer plays in every game here: team 1's first. Its
/// teammate is whoever is in seat 5, a person, standing where they arrive.
const BOT: usize = 1;
const TEAM: usize = 1;
/// A person of another team, team 0's first, whom the tests bring over;
/// and one of a third team's, team 2's first.
const FOE: usize = 0;
const THIRD: usize = 2;
const FRAME: f32 = 1.0 / 30.0;

/// A game on `map`, the fight just begun, with the computer in [`BOT`]
/// alone and a person in every other seat, each where they arrive on
/// their island: the game, and where each person stands, by seat, for
/// [`run`] to put them back as they stand again.
fn alone(seed: u64, map: ArenaMap) -> (Game, Vec<Vec3>) {
    // (Seeds far apart: dice seeded 1, 2, 3 throw much alike at first.)
    let mut game = Game::new(4, Entity::PLACEHOLDER, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), map);
    for seat in (0..ARENA_SEATS).filter(|seat| *seat != BOT) {
        game.put(seat, Entity::from_bits(seat as u64 + 1), person(seat as u64 + 1), false);
    }
    fill_with_bots(&mut game);
    assert!(game.bot[BOT] && game.bot.iter().filter(|bot| **bot).count() == 1);
    for seat in 0..ARENA_SEATS {
        game.stand(seat);
    }
    game.events.clear();
    game.stage = ArenaStage::Playing;
    game.left = PLAY_SECS;
    let stands = game.at.clone();
    (game, stands)
}

/// Somewhere on team [`TEAM`]'s island on `game`'s map, by its anchor:
/// `along` metres from the anchor toward the island's own middle, away
/// from the map's, and `aside` to the left of that. Ground a body walks
/// on, or the test is wrong about the map (on both, the island is ground
/// from 3 m before the anchor to 15 m past it and 9 m to either side, but
/// for its two stands, 5 to 9 m past the anchor and 5 and 6 m aside).
fn by_anchor(game: &Game, along: f32, aside: f32) -> Vec3 {
    let layout = game.layout();
    let anchor = layout.anchors[TEAM];
    let out = (layout.islands[TEAM] - anchor).normalize();
    let at = anchor + out * along + out.perp() * aside;
    let ground = game.nav.ground(at).unwrap_or_else(|| panic!("{:?}: no ground {along} along and {aside} aside of the anchor", game.map));
    assert!(game.nav.walkable_at(at), "{:?}: nowhere to stand {along} along and {aside} aside of the anchor", game.map);
    Vec3::new(at.x, ground, at.y)
}

/// The computer's player stood `at`, as it stands again after a death.
fn put_bot(game: &mut Game, at: Vec3) {
    game.at[BOT] = at;
    game.squad.stand(BOT, at, 0.0, game.elapsed);
}

/// The person in `seat` stood `at`, from now on.
fn put(game: &mut Game, stands: &mut [Vec3], seat: usize, at: Vec3) {
    game.at[seat] = at;
    stands[seat] = at;
}

/// The heading that looks from `from` to `to`, as a plank heads.
fn toward(from: Vec3, to: Vec3) -> f32 {
    let off = to.xz() - from.xz();
    (-off.x).atan2(-off.y)
}

/// Plays `game` on for `secs` at the most, a thirtieth of a second at a
/// time, each person put back where `stands` has them as they stand again
/// after a death, until `each` says it has seen what it looks for: how
/// long that took, or nothing if it never did.
fn run(game: &mut Game, stands: &[Vec3], secs: f32, mut each: impl FnMut(&mut Game) -> bool) -> Option<f32> {
    let from = game.elapsed;
    while game.playing() && game.elapsed < from + secs {
        game.step(FRAME);
        for event in std::mem::take(&mut game.events) {
            if let Event::Land(seat) = event {
                game.at[seat] = stands[seat];
            }
        }
        if each(game) {
            return Some(game.elapsed - from);
        }
    }
    None
}

/// Whether the times a thing took over several seeds are spread: not all
/// of the seeds, or the soonest and the latest at least `apart` seconds
/// apart.
fn spread(times: &[f32], seeds: usize, apart: f32) -> bool {
    let (soonest, latest) = times.iter().fold((f32::INFINITY, 0.0f32), |(low, high), time| (low.min(*time), high.max(*time)));
    times.len() < seeds || latest - soonest >= apart
}

const SEEDS: std::ops::RangeInclusive<u64> = 1..=10;

#[test]
fn a_bot_presses_its_emp_by_another_team_s_sentry_and_not_with_nothing_in_its_ring() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut pressed = Vec::new();
        // (Twenty seeds, and three in ten of them at the least, since the
        // seven parts of 2026-12-14 were put together: seven of ten until
        // then, which the part that taught them the EMP met by one. Over
        // forty seeds 19 press it in the twelve seconds on each map: by
        // one sentry with nobody about, which it can as well break by
        // hand, about half do. Hajun's cases for it are a raid on a base
        // with sentries and lasers and "a lot of sentries ... more than
        // 2": `lane_summons`' tests.)
        let seeds = 1..=20u64;
        for seed in seeds.clone() {
            // A sentry of team 0's thrown to stand five metres from it, on
            // its own island; and the same game with none.
            for sentry in [true, false] {
                let (mut game, stands) = alone(seed, map);
                let bot = by_anchor(&game, 4.0, 4.0);
                put_bot(&mut game, bot);
                game.outfits.kits[BOT] = Kit::default().holding(Utility::Emp, 1);
                if sentry {
                    let from = by_anchor(&game, 4.0, -4.0);
                    game.outfits.kits[FOE] = Kit::default().holding(Utility::Sentry, 1);
                    assert!(game.place(FOE, from, toward(from, bot), 3.0));
                }
                let took = run(&mut game, &stands, 12.0, |game| game.pulses_seen().iter().any(|pulse| usize::from(pulse.seat) == BOT));
                match (sentry, took) {
                    (true, Some(took)) => {
                        // The ring is there, its own, one spent, and the
                        // sentry is off.
                        assert_eq!(game.outfits.kit(BOT).held(Utility::Emp), 0, "{map:?} seed {seed}");
                        let id = game.sentries.placed().first().map(|sentry| sentry.id);
                        assert!(id.is_none_or(|id| game.jams.sentry_off(id)), "{map:?} seed {seed}: the sentry in its ring is off");
                        pressed.push(took);
                    }
                    (true, None) => {}
                    (false, took) => {
                        assert_eq!(took, None, "{map:?} seed {seed}: an EMP pressed with nothing to switch off and nobody about");
                        assert_eq!(game.outfits.kit(BOT).held(Utility::Emp), 1);
                    }
                }
            }
        }
        println!("{map:?}: EMP pressed by a sentry after {pressed:.1?} s");
        assert!(pressed.len() >= 6, "{map:?}: {pressed:?}");
        assert!(spread(&pressed, seeds.count(), 1.0), "{map:?}: all alike, {pressed:?}");
    }
}

#[test]
fn a_bot_calls_its_knight_with_another_team_at_its_anchor_and_never_a_second() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut called = Vec::new();
        for seed in SEEDS {
            let (mut game, mut stands) = alone(seed, map);
            let bot = by_anchor(&game, 4.0, 5.0);
            put_bot(&mut game, bot);
            let foe = by_anchor(&game, 0.0, -3.0);
            put(&mut game, &mut stands, FOE, foe);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Knight, 1);
            let took = run(&mut game, &stands, 12.0, |game| !game.units.owned(BOT, UnitKind::Knight).is_empty());
            let Some(took) = took else {
                continue;
            };
            // It stands by it, its own, and the one it held is spent (a
            // Knight that guards, since later on 2026-12-15: by its anchor).
            let knight = game.units.owned(BOT, UnitKind::Knight)[0];
            let unit = *game.units.get(knight).expect("just seen");
            if GUARDS {
                let anchor = game.layout().anchors[TEAM];
                assert!(unit.at().xz().distance(anchor) < 3.5, "{map:?} seed {seed}: the Knight comes by its anchor");
            } else {
                assert!(unit.at().distance(game.at[BOT]) < 4.0, "{map:?} seed {seed}: the Knight comes beside it");
            }
            assert_eq!(game.outfits.kit(BOT).held(Utility::Knight), 0);
            assert!(game.outfits.kit(BOT).knighted(game.elapsed));
            called.push(took);
            // Handed another while its Knight lives, it asks for none (it
            // would be refused): the one it holds stays held.
            game.outfits.kits[BOT] = game.outfits.kits[BOT].holding(Utility::Knight, 1);
            let asked = game.squad.black_tally().asked[5];
            run(&mut game, &stands, 8.0, |game| game.units.owned(BOT, UnitKind::Knight).is_empty());
            if !game.units.owned(BOT, UnitKind::Knight).is_empty() {
                assert_eq!(game.squad.black_tally().asked[5], asked, "{map:?} seed {seed}: a second Knight asked for");
                assert_eq!(game.outfits.kit(BOT).held(Utility::Knight), 1);
            }
        }
        println!("{map:?}: a Knight called after {called:.1?} s");
        assert!(called.len() >= 7, "{map:?}: {called:?}");
        // (A Knight that guards, since later on 2026-12-15, is pressed the
        // soonest of all with someone on the island, three times a second,
        // a third of a second on average: spread over half a second.)
        let apart = if GUARDS { 0.5 } else { 0.8 };
        assert!(spread(&called, SEEDS.count(), apart), "{map:?}: all alike, {called:?}");
    }
}

#[test]
fn a_bot_throws_its_graveyard_at_whoever_is_at_its_anchor_and_not_with_nobody_there() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut thrown = Vec::new();
        for seed in SEEDS {
            for someone in [true, false] {
                let (mut game, mut stands) = alone(seed, map);
                let bot = by_anchor(&game, 4.0, 5.0);
                put_bot(&mut game, bot);
                if someone {
                    let foe = by_anchor(&game, 0.0, -3.0);
                    put(&mut game, &mut stands, FOE, foe);
                }
                game.outfits.kits[BOT] = Kit::default().holding(Utility::Graveyard, 1);
                let took = run(&mut game, &stands, 12.0, |game| game.outfits.kit(BOT).held(Utility::Graveyard) == 0);
                if !someone {
                    assert_eq!(took, None, "{map:?} seed {seed}: a Graveyard thrown at nobody");
                    assert!(game.units.owned(BOT, UnitKind::Ghoul).is_empty());
                    continue;
                }
                let Some(took) = took else {
                    continue;
                };
                // Its zombies rise, four of them, and go for whoever is
                // there: the person is hit by one within a few seconds.
                let mut most = 0;
                let bitten = run(&mut game, &stands, 6.0, |game| {
                    most = most.max(game.units.owned(BOT, UnitKind::Ghoul).len());
                    matches!(game.last_hit[FOE], Some((BOT, _, Weapon::Ghoul)))
                });
                run(&mut game, &stands, 2.5, |game| {
                    most = most.max(game.units.owned(BOT, UnitKind::Ghoul).len());
                    false
                });
                assert_eq!(most, 4, "{map:?} seed {seed}: its four zombies rise");
                assert!(bitten.is_some(), "{map:?} seed {seed}: a zombie of its Graveyard hits whoever it was thrown at");
                thrown.push(took);
            }
        }
        println!("{map:?}: a Graveyard thrown at whoever is at its anchor after {thrown:.1?} s");
        assert!(thrown.len() >= 6, "{map:?}: {thrown:?}");
        assert!(spread(&thrown, SEEDS.count(), 0.8), "{map:?}: all alike, {thrown:?}");
    }
}

#[test]
fn a_bot_s_sleep_dart_puts_whoever_is_at_its_anchor_to_sleep_and_none_is_thrown_at_someone_lying_flat() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let (mut slept, mut threw) = (Vec::new(), 0);
        for seed in SEEDS {
            for lying in [false, true] {
                let (mut game, mut stands) = alone(seed, map);
                let bot = by_anchor(&game, 3.0, 6.0);
                put_bot(&mut game, bot);
                let foe = by_anchor(&game, 1.0, -3.5);
                put(&mut game, &mut stands, FOE, foe);
                game.outfits.kits[BOT] = Kit::default().holding(Utility::Dart, 3);
                let took = run(&mut game, &stands, 14.0, |game| {
                    // (Lying flat from first to last, however often they
                    // die there and stand again.)
                    if lying && game.alive(FOE) && game.down(FOE).is_none() {
                        game.lay_down(FOE, Down::RunOver, 30.0);
                    }
                    game.down(FOE) == Some(Down::Asleep)
                });
                let left = game.outfits.kit(BOT).held(Utility::Dart);
                if lying {
                    assert_eq!(left, 3, "{map:?} seed {seed}: a dart thrown at someone lying flat");
                    assert_eq!(game.black.dart.counts[0], 0);
                    continue;
                }
                threw += u32::from(left < 3);
                if let Some(took) = took {
                    assert!(left < 3, "{map:?} seed {seed}: asleep, and no dart spent");
                    slept.push(took);
                }
            }
        }
        println!("{map:?}: a dart thrown in {threw} games of {}, and whoever it was thrown at asleep after {slept:.1?} s", SEEDS.count());
        assert!(slept.len() >= 4, "{map:?}: {slept:?}");
        assert!(spread(&slept, SEEDS.count(), 1.0), "{map:?}: all alike, {slept:?}");
    }
}

#[test]
fn a_bot_drinks_its_giant_potion_going_in_to_fight_and_never_with_someone_on_it() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut drunk = Vec::new();
        for seed in 1..=16 {
            // Someone of another team at its anchor, a way off: and the
            // same game with them at its side from first to last.
            for on_it in [false, true] {
                let (mut game, mut stands) = alone(seed, map);
                let bot = by_anchor(&game, 6.0, 9.0);
                put_bot(&mut game, bot);
                let foe = by_anchor(&game, 0.0, -4.0);
                put(&mut game, &mut stands, FOE, foe);
                game.outfits.kits[BOT] = Kit::default().holding(Utility::Giant, 1);
                let took = run(&mut game, &stands, 12.0, |game| {
                    // (At its side whatever it does, and never dead of it:
                    // with nobody about at all, a poor player drinks one
                    // now and then.)
                    if on_it {
                        game.at[FOE] = game.at[BOT] + Vec3::new(1.6, 0.0, 0.0);
                        game.health[FOE] = HEALTH;
                    }
                    game.outfits.kit(BOT).giant(game.elapsed)
                });
                if on_it {
                    assert_eq!(took, None, "{map:?} seed {seed}: a Giant Potion drunk with someone at its side");
                    assert_eq!(game.outfits.kit(BOT).held(Utility::Giant), 1);
                    continue;
                }
                if let Some(took) = took {
                    // A giant: the one it held spent, and the fifty more.
                    assert_eq!(game.outfits.kit(BOT).held(Utility::Giant), 0);
                    run(&mut game, &stands, 0.2, |_| false);
                    assert!(game.health[BOT] > HEALTH, "{map:?} seed {seed}: {} of a giant's health", game.health[BOT]);
                    drunk.push(took);
                }
            }
        }
        println!("{map:?}: a Giant Potion drunk going in after {drunk:.1?} s, in {} games of 16", drunk.len());
        assert!((3..16).contains(&drunk.len()), "{map:?}: {drunk:?}");
    }
}

#[test]
fn a_bot_opens_its_lucky_box_after_a_while_and_holds_what_it_gave() {
    let mut opened = Vec::new();
    for seed in SEEDS {
        let (mut game, stands) = alone(seed, ArenaMap::Town);
        game.outfits.kits[BOT] = Kit::default().holding(Utility::LuckyBox, 1);
        let took = run(&mut game, &stands, 12.0, |game| game.outfits.kit(BOT).held(Utility::LuckyBox) == 0).expect("a box is opened");
        assert!(took >= 1.5, "seed {seed}: opened after {took} s, sooner than any bot opens one");
        // One of the other eight is on its buttons in the box's place.
        let got: u32 = Utility::BLACK.iter().filter(|kind| **kind != Utility::LuckyBox).map(|kind| u32::from(game.outfits.kit(BOT).held(*kind))).sum();
        assert_eq!(got, 1, "seed {seed}");
        opened.push(took);
    }
    println!("a Lucky Box opened after {opened:.1?} s");
    assert!(spread(&opened, SEEDS.count() + 1, 2.0), "all alike, {opened:?}");
}

#[test]
fn a_real_knight_and_real_zombies_are_struck_by_some_bots_and_run_from_by_others() {
    for kind in [UnitKind::Knight, UnitKind::Ghoul] {
        // How many of the games had the bot land a blow on one, break one,
        // and get more than 15 m away from where it stood.
        let (mut struck, mut broke, mut ran) = (0, 0, 0);
        for seed in 1..=16 {
            let (mut game, mut stands) = alone(seed, ArenaMap::Town);
            // (A Knight that guards, since later on 2026-12-15, comes by its
            // owner's anchor: the bot is on their island, by it, a raider.)
            let (bot, foe) = if kind == UnitKind::Knight && GUARDS {
                let layout = game.layout();
                let anchor = layout.anchors[FOE % ARENA_TEAMS];
                let out = (layout.islands[FOE % ARENA_TEAMS] - anchor).normalize();
                let spot = |along: f32, aside: f32| {
                    let at = anchor + out * along + out.perp() * aside;
                    Vec3::new(at.x, game.nav.ground(at).expect("their island"), at.y)
                };
                (spot(3.0, 6.0), spot(3.0, -2.0))
            } else {
                (by_anchor(&game, 3.0, 6.0), by_anchor(&game, 3.0, -2.0))
            };
            put_bot(&mut game, bot);
            put(&mut game, &mut stands, FOE, foe);
            game.yaw[FOE] = toward(foe, bot);
            if kind == UnitKind::Knight {
                game.outfits.kits[FOE] = Kit::default().holding(Utility::Knight, 1);
                assert!(game.use_black(FOE, foe, Use::Knight));
            } else {
                game.outfits.kits[FOE] = Kit::default().holding(Utility::Graveyard, 1);
                assert!(game.use_black(FOE, foe, Use::Graveyard { heading: toward(foe, bot), far: 4.0 }));
            }
            let mut seen: Vec<u32> = Vec::new();
            let mut furthest = 0.0f32;
            let mut least = f32::INFINITY;
            run(&mut game, &stands, 10.0, |game| {
                for unit in game.units.all().iter().filter(|unit| unit.kind == kind) {
                    if !seen.contains(&unit.id) {
                        seen.push(unit.id);
                    }
                    least = least.min(unit.health / unit.full);
                }
                if game.alive(BOT) {
                    furthest = furthest.max(game.at[BOT].xz().distance(bot.xz()));
                }
                false
            });
            assert!(!seen.is_empty(), "seed {seed}: no {kind:?} came");
            let gone = seen.iter().filter(|id| game.units.get(**id).is_none()).count();
            struck += u32::from(least < 0.999 || gone > 0);
            broke += u32::from(gone > 0);
            ran += u32::from(furthest > 15.0);
        }
        println!("{kind:?}: struck in {struck} games of 16, one broken in {broke}, run from in {ran}");
        // Fought by some, and not by every one alike: some break one, and
        // some neither break one nor stay.
        assert!(struck >= 6, "{kind:?}: struck in {struck}");
        assert!(broke >= 2, "{kind:?}: broken in {broke}");
        assert!(broke < 16, "{kind:?}: every bot breaks one");
    }
}

#[test]
fn whoever_carries_an_emp_s_ring_onto_its_island_is_gone_for_by_some_bots() {
    // One of another team at its side, whom any bot fights; and one of a
    // third team further off, who in half the games presses an EMP there.
    // How many games had the bot hit the further one first.
    let mut first = [0u32; 2];
    for seed in 1..=16 {
        for ring in [false, true] {
            let (mut game, mut stands) = alone(seed, ArenaMap::Town);
            let bot = by_anchor(&game, 5.0, 2.0);
            put_bot(&mut game, bot);
            let near = by_anchor(&game, 5.0, -2.5);
            let far = by_anchor(&game, 12.0, 6.5);
            put(&mut game, &mut stands, FOE, near);
            put(&mut game, &mut stands, THIRD, far);
            if ring {
                game.outfits.kits[THIRD] = Kit::default().holding(Utility::Emp, 1);
                assert!(game.use_black(THIRD, far, Use::Emp));
                assert_eq!(game.pulses_seen().len(), 1);
            }
            let hit = run(&mut game, &stands, 7.5, |game| game.health[FOE] < HEALTH || game.health[THIRD] < HEALTH);
            if hit.is_some() && game.health[THIRD] < HEALTH {
                first[usize::from(ring)] += 1;
            }
        }
    }
    println!("the further one hit first in {} games of 16 with no ring, and in {} with one round them", first[0], first[1]);
    assert!(first[1] >= first[0] + 3, "{first:?}");
    assert!(first[1] < 16, "every bot goes for the presser");
}

#[test]
fn a_real_sleeper_is_left_asleep_by_some_bots_and_woken_by_others() {
    // Someone of another team by it, put to sleep by a third team's dart
    // (a real one, flown): left to sleep the five seconds out, or hit,
    // which wakes them.
    let (mut left, mut woken) = (0, 0);
    for seed in 1..=20 {
        let (mut game, mut stands) = alone(seed, ArenaMap::Town);
        let bot = by_anchor(&game, 5.0, 3.0);
        put_bot(&mut game, bot);
        let sleeper = by_anchor(&game, 5.0, -1.0);
        let thrower = by_anchor(&game, 5.0, -9.0);
        put(&mut game, &mut stands, FOE, sleeper);
        game.outfits.kits[THIRD] = Kit::default().holding(Utility::Dart, 1);
        assert!(game.use_black(THIRD, thrower, Use::Dart { heading: toward(thrower, sleeper) }));
        assert!(run(&mut game, &stands, 1.0, |game| game.down(FOE) == Some(Down::Asleep)).is_some(), "seed {seed}: the dart puts them to sleep");
        let health = game.health[FOE];
        let up = run(&mut game, &stands, 6.0, |game| game.down(FOE) != Some(Down::Asleep)).expect("nobody sleeps longer than five seconds");
        if up > 4.5 && game.health[FOE] >= health {
            left += 1;
        } else {
            assert!(game.health[FOE] < health || !game.alive(FOE), "seed {seed}: up after {up} s, and not by a blow");
            woken += 1;
        }
    }
    println!("a sleeper by it left asleep in {left} games of 20 and woken by a blow in {woken}");
    assert!(left >= 3 && woken >= 3, "left {left}, woken {woken}");
}

#[test]
fn a_bot_put_to_sleep_in_the_air_over_the_void_falls_and_does_not_hang_there() {
    // A real dart from a person on its island meets it out over the void,
    // in the air as one that jumps a gap is (on Mars the landings are
    // jumped between): it falls asleep, as anyone would, and is dead of
    // the fall before it would have woken. (Until 2026-12-14 it hung
    // where it was until it woke, and fell then.)
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let (mut game, mut stands) = alone(3, map);
        let layout = game.layout();
        let anchor = layout.anchors[TEAM];
        let out = (layout.islands[TEAM] - anchor).normalize();
        let edge = (0..120).map(|step| anchor + out.perp() * (step as f32 * 0.25)).take_while(|at| game.nav.ground(*at).is_some()).last().expect("the anchor stands on ground");
        let over = edge + out.perp() * 3.0;
        assert!(game.nav.ground(over).is_none(), "{map:?}: void 3 m past the island's edge");
        let thrower = by_anchor(&game, 0.0, (edge - anchor).length() - 3.0);
        let hung = Vec3::new(over.x, thrower.y + 0.4, over.y);
        put(&mut game, &mut stands, FOE, thrower);
        put_bot(&mut game, hung);
        game.outfits.kits[FOE] = Kit::default().holding(Utility::Dart, 1);
        assert!(game.use_black(FOE, thrower, Use::Dart { heading: toward(thrower, hung) }));
        // (Held where it is until the dart is there: a jump's top.)
        let slept = run(&mut game, &stands, 1.0, |game| {
            if game.down(BOT) != Some(Down::Asleep) {
                put_bot(game, hung);
            }
            game.down(BOT) == Some(Down::Asleep)
        });
        assert!(slept.is_some(), "{map:?}: the dart puts it to sleep");
        let fell = run(&mut game, &stands, 4.0, |game| !game.alive(BOT) || game.at[BOT].y < -20.0);
        assert!(fell.is_some_and(|after| after < 3.5), "{map:?}: asleep in the air, it is at ({}) after four seconds", game.at[BOT]);
    }
}

#[test]
fn a_real_giant_is_kept_away_from_by_the_wary_and_met_by_the_bold() {
    // Someone of another team in the middle of its island, a giant for ten
    // seconds: in how many games the bot lands a blow on them in the first
    // nine, against the same games with them no giant, in which any bot
    // goes at them.
    let (mut met, mut fought) = (0, 0);
    for seed in 1..=16 {
        for giant in [false, true] {
            let (mut game, mut stands) = alone(seed, ArenaMap::Town);
            let bot = by_anchor(&game, 3.0, 5.0);
            put_bot(&mut game, bot);
            let foe = by_anchor(&game, 4.0, -1.0);
            put(&mut game, &mut stands, FOE, foe);
            if giant {
                game.outfits.kits[FOE] = Kit::default().holding(Utility::Giant, 1);
                assert_eq!(game.outfits.drink(FOE, Utility::Giant, game.elapsed), Some(Utility::Giant));
            }
            let hit = run(&mut game, &stands, 9.0, |game| matches!(game.last_hit[FOE], Some((BOT, ..)))).is_some();
            *if giant { &mut met } else { &mut fought } += u32::from(hit);
        }
    }
    println!("someone at its anchor hit within nine seconds in {fought} games of 16, and a giant there in {met}");
    assert!(fought >= 14, "{fought}");
    // Kept from by the wary, and not by every bot: the bold meet a giant
    // as they would anyone.
    assert!(met + 3 <= fought, "a giant is met by as many as anyone is: {met} of {fought}");
    assert!(met >= 2, "no bot meets a giant: {met}");
}

// ---------------------------------------------------------------------
// The last three (2026-12-14, the lane's last session): the Ground Slam,
// the Life Grip and the RC Bomb, each used by a computer's seat by its
// own brain through the thing's own rule, and each answered.

/// The first place past team [`TEAM`]'s island's far end with nothing
/// under it, going out from its anchor along the island's own line: how
/// far along that is.
fn edge(game: &Game) -> f32 {
    let layout = game.layout();
    let anchor = layout.anchors[TEAM];
    let out = (layout.islands[TEAM] - anchor).normalize();
    (0..400)
        .map(|step| 10.0 + step as f32 * 0.25)
        .find(|along| game.nav.ground(anchor + out * *along).is_none())
        .expect("the island ends")
}

/// A place `along` and `aside` of team [`TEAM`]'s anchor as [`by_anchor`]
/// counts them, whatever is or is not under it, at height `y`.
fn off_anchor(game: &Game, along: f32, aside: f32, y: f32) -> Vec3 {
    let layout = game.layout();
    let anchor = layout.anchors[TEAM];
    let out = (layout.islands[TEAM] - anchor).normalize();
    let at = anchor + out * along + out.perp() * aside;
    Vec3::new(at.x, y, at.y)
}

#[test]
fn a_bot_slams_two_of_another_team_bunched_six_metres_off_and_never_out_over_the_void() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut slammed = Vec::new();
        let mut laid = 0;
        for seed in SEEDS {
            // Two of team 0's side by side six metres from it, by its
            // anchor.
            let (mut game, mut stands) = alone(seed, map);
            let bot = by_anchor(&game, 4.0, 4.0);
            put_bot(&mut game, bot);
            let spot = by_anchor(&game, 4.0, -2.0);
            put(&mut game, &mut stands, FOE, spot);
            let spot = by_anchor(&game, 5.2, -2.6);
            put(&mut game, &mut stands, FOE + 4, spot);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Slam, 1);
            let took = run(&mut game, &stands, 10.0, |game| game.black.slam.counts[1] > 0);
            if let Some(took) = took {
                assert_eq!(game.outfits.kit(BOT).held(Utility::Slam), 0, "{map:?} seed {seed}: a slam and none spent");
                // (Whoever it laid flat: the two, and now and then someone
                // else's Knight or the like beside them.)
                let down = [FOE, FOE + 4].into_iter().filter(|foe| game.down(*foe) == Some(Down::Slammed)).count();
                assert!(game.black.slam.counts[2] as usize >= down, "{map:?} seed {seed}");
                laid += down;
                slammed.push(took);
                // Its brain's body came down with it, and it plays on.
                assert!(game.squad.bot(BOT).is_some_and(|bot| bot.body.at.distance(game.at[BOT]) < 0.05), "{map:?} seed {seed}");
                assert!(game.nav.ground(game.at[BOT].xz()).is_some(), "{map:?} seed {seed}: it came down on nothing");
            }
            // The same bot at the island's far edge, the same two five and
            // six metres out past it, over nothing: no slam, ever.
            let (mut game, mut stands) = alone(seed, map);
            let end = edge(&game);
            let bot = by_anchor(&game, end - 1.5, 0.0);
            put_bot(&mut game, bot);
            let spot = off_anchor(&game, end + 3.5, 0.0, bot.y);
            put(&mut game, &mut stands, FOE, spot);
            let spot = off_anchor(&game, end + 4.5, 0.8, bot.y);
            put(&mut game, &mut stands, FOE + 4, spot);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Slam, 1);
            run(&mut game, &stands, 10.0, |_| false);
            assert_eq!(game.black.slam.counts[0], 0, "{map:?} seed {seed}: a slam out over the void");
            assert_eq!(game.outfits.kit(BOT).held(Utility::Slam), 1, "{map:?} seed {seed}");
        }
        println!("{map:?}: slammed in {} games of {}, after {slammed:.1?} s, {laid} laid flat", slammed.len(), SEEDS.count());
        assert!(slammed.len() >= 4, "{map:?}: {slammed:?}");
        assert!(laid >= slammed.len(), "{map:?}: {laid} laid flat by {} slams", slammed.len());
        assert!(spread(&slammed, SEEDS.count(), 0.5), "{map:?}: all alike, {slammed:?}");
    }
}

#[test]
fn a_bot_laid_flat_by_a_slam_lies_there_and_is_up_and_about_again_after() {
    use roundtown_net::bridge_wars::black::slam::SLAM_FLAT;
    for seed in 1..=4 {
        let (mut game, mut stands) = alone(seed, ArenaMap::Town);
        let bot = by_anchor(&game, 4.0, 4.0);
        put_bot(&mut game, bot);
        let foe = by_anchor(&game, 4.0, -3.0);
        put(&mut game, &mut stands, FOE, foe);
        game.outfits.kits[FOE] = Kit::default().holding(Utility::Slam, 1);
        let aim = game.at[BOT];
        assert!(game.use_black(FOE, foe, Use::Slam { heading: toward(foe, aim), far: foe.xz().distance(aim.xz()) }));
        // (A person's slam flies on their own device: the server has them
        // where they come down as it does.)
        let lay = run(&mut game, &stands, 3.0, |game| game.down(BOT) == Some(Down::Slammed));
        if lay.is_none() {
            // It walked out from under it: its own doing.
            continue;
        }
        let there = game.at[BOT];
        run(&mut game, &stands, SLAM_FLAT - 0.3, |_| false);
        if game.alive(BOT) {
            assert!(game.at[BOT].xz().distance(there.xz()) < 0.6, "seed {seed}: it walked about lying flat");
        }
        run(&mut game, &stands, 4.0, |_| false);
        assert!(game.down(BOT).is_none(), "seed {seed}: still flat");
    }
}

/// Held by a trap with nobody of another team's about, a bot has its
/// Lifeline carry it out of it to its teammate (since 2026-12-15, Hajun:
/// "instead of making ur teammate teleport to you, you teleport to your
/// teammate, after a shrinking timer effect like the potion effect"), no
/// sooner than the potion's wait, and comes down by them with the trap
/// let go of; with its teammate fine and nothing on, it keeps it; and to
/// a teammate in the air past the island's end, with nothing by them to
/// come down on, it never goes (the Life Grip it was pulled them back
/// from there: the Lifeline saves nobody from a fall but whoever uses it).
#[test]
fn a_bot_s_lifeline_carries_it_out_of_a_trap_to_its_teammate_and_is_kept_with_nothing_on() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut out = Vec::new();
        for seed in SEEDS {
            let (mut game, mut stands) = alone(seed, map);
            let mate = by_anchor(&game, 1.0, -3.0);
            put(&mut game, &mut stands, BOT + 4, mate);
            // A trap of team 0's on the bot's island, 12 m past its anchor,
            // thrown from 4 m short of there by someone who goes home
            // again; armed a moment later.
            let (from, there) = (by_anchor(&game, 8.0, 2.0), by_anchor(&game, 12.0, 2.0));
            game.outfits.kits[FOE] = Kit::default().holding(Utility::Snare, 1);
            assert!(game.lay(FOE, from, toward(from, there), 4.0), "{map:?} seed {seed}: thrown");
            let aside = by_anchor(&game, 3.0, 5.0);
            put_bot(&mut game, aside);
            run(&mut game, &stands, 1.5, |_| false);
            let trap = game.snares.laid().first().expect("lying").at();
            put_bot(&mut game, trap);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Grip, 1);
            assert!(run(&mut game, &stands, 0.5, |game| game.snares.hold(BOT).is_some()).is_some(), "{map:?} seed {seed}: not held");
            if let Some(took) = run(&mut game, &stands, 8.0, |game| game.gripped(BOT)) {
                assert_eq!(game.outfits.kit(BOT).held(Utility::Grip), 0, "{map:?} seed {seed}: carried and none spent");
                assert!(game.snares.hold(BOT).is_none(), "{map:?} seed {seed}: held still");
                assert!(!game.gripped(BOT + 4), "{map:?} seed {seed}: its teammate carried");
                run(&mut game, &stands, 2.0, |game| !game.gripped(BOT));
                let down = game.at[BOT];
                assert!(game.nav.ground(down.xz()).is_some_and(|ground| (ground - down.y).abs() < 0.1), "{map:?} seed {seed}: put down at {down}, on nothing");
                assert!(down.xz().distance(mate.xz()) < 3.6, "{map:?} seed {seed}: put down {down}, its teammate at {mate}");
                out.push(took);
            }
            // The same with no trap, its teammate in no trouble 11 m off:
            // never.
            let (mut game, mut stands) = alone(seed, map);
            put(&mut game, &mut stands, BOT + 4, mate);
            put_bot(&mut game, there);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Grip, 1);
            run(&mut game, &stands, 10.0, |_| false);
            assert_eq!(game.outfits.kit(BOT).held(Utility::Grip), 1, "{map:?} seed {seed}: a Lifeline for nothing");
            // And with its teammate past the island's end, six metres down
            // and nothing under them: nowhere to come down, never.
            let (mut game, mut stands) = alone(seed, map);
            let end = edge(&game);
            let bot = by_anchor(&game, end - 6.0, 0.0);
            put_bot(&mut game, bot);
            let fallen = off_anchor(&game, end + 4.0, 0.0, bot.y - 6.0);
            put(&mut game, &mut stands, BOT + 4, fallen);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Grip, 1);
            assert!(run(&mut game, &stands, 8.0, |game| game.gripped(BOT)).is_none(), "{map:?} seed {seed}: carried to a teammate over the void");
            assert_eq!(game.outfits.kit(BOT).held(Utility::Grip), 1, "{map:?} seed {seed}: spent on a teammate over the void");
        }
        println!("{map:?}: out of the trap to its teammate in {} games of {}, after {out:.1?} s", out.len(), SEEDS.count());
        assert!(out.len() >= 7, "{map:?}: {out:?}");
        // (The wait is the potion's: nobody is carried sooner.)
        assert!(out.iter().all(|took| *took >= 1.6), "{map:?}: {out:?}");
        assert!(spread(&out, SEEDS.count(), 0.5), "{map:?}: all alike, {out:?}");
    }
}

/// A bot carried by its Lifeline comes down by its teammate, its brain's
/// body with it, and goes on with its game from there.
#[test]
fn a_bot_carried_by_its_lifeline_comes_down_by_its_teammate_and_finds_its_way_again() {
    for seed in 1..=6 {
        let (mut game, mut stands) = alone(seed, ArenaMap::Town);
        let far = by_anchor(&game, 12.0, 2.0);
        put_bot(&mut game, far);
        let mate = by_anchor(&game, 1.0, -3.0);
        put(&mut game, &mut stands, BOT + 4, mate);
        game.yaw[BOT + 4] = toward(mate, by_anchor(&game, 3.0, -3.0));
        // A moment of its own first, so that it is about something.
        run(&mut game, &stands, 1.0, |_| false);
        game.outfits.kits[BOT] = Kit::default().holding(Utility::Grip, 1);
        let from = game.at[BOT];
        assert!(game.use_black(BOT, from, Use::Grip), "seed {seed}");
        assert!(game.gripped(BOT) && !game.gripped(BOT + 4));
        run(&mut game, &stands, 2.5, |game| !game.gripped(BOT));
        let down = game.at[BOT];
        assert!(down.xz().distance(mate.xz()) < 3.6, "seed {seed}: put down at {down}");
        assert!(game.squad.bot(BOT).is_some_and(|bot| bot.body.at.distance(down) < 0.05), "seed {seed}: its brain's body elsewhere");
        // And on with its game from there: alive, on the ground, and not
        // walked off back to where it was through the air.
        let mut furthest = 0.0f32;
        run(&mut game, &stands, 6.0, |game| {
            let at = game.at[BOT];
            furthest = furthest.max(at.xz().distance(down.xz()));
            assert!(game.squad.bot(BOT).is_some_and(|bot| bot.body.at.distance(at) < 2.0), "seed {seed}");
            false
        });
        assert!(game.alive(BOT), "seed {seed}: dead of it");
        assert!(game.nav.ground(game.at[BOT].xz()).is_some() || furthest > 1.0, "seed {seed}");
    }
}

/// How much the two of team 0's have lost between them to an RC Bomb's
/// blast of `seat`'s.
fn bombed(game: &Game, seat: usize) -> usize {
    [FOE, FOE + 4].into_iter().filter(|foe| game.last_hit[*foe].is_some_and(|(by, _, with)| by == seat && with == Weapon::RcBomb)).count()
}

#[test]
fn a_bot_with_a_car_out_stands_and_drives_it_into_two_of_another_team_and_blows_it_up_there() {
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let (mut blown, mut hit) = (Vec::new(), 0);
        for seed in SEEDS {
            let (mut game, mut stands) = alone(seed, map);
            let end = edge(&game);
            let bot = by_anchor(&game, -1.0, 6.0);
            put_bot(&mut game, bot);
            let spot = by_anchor(&game, end - 3.0, -4.0);
            put(&mut game, &mut stands, FOE, spot);
            let spot = by_anchor(&game, end - 4.0, -4.8);
            put(&mut game, &mut stands, FOE + 4, spot);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::RcBomb, 1);
            // Its car out, as its own order asks it (`Order::black`).
            assert!(game.use_black(BOT, bot, Use::Rc), "{map:?} seed {seed}");
            let car = game.rc_of(BOT).expect("its car");
            let from = game.units.get(car).expect("the car").at();
            let mut walked = 0.0f32;
            let mut driven = 0.0f32;
            let took = run(&mut game, &stands, 21.0, |game| {
                match game.units.get(car) {
                    Some(unit) => {
                        driven = driven.max(unit.at().xz().distance(from.xz()));
                        walked = walked.max(game.at[BOT].xz().distance(bot.xz()));
                        false
                    }
                    None => true,
                }
            });
            let Some(took) = took else { panic!("{map:?} seed {seed}: the car outlived its clock") };
            let caught = bombed(&game, BOT);
            println!("{map:?} seed {seed}: the car gone after {took:.1} s, driven {driven:.1} m, {caught} of the two in its blast, the bot {walked:.1} m from where it stood");
            if caught > 0 {
                blown.push(took);
                hit += caught;
                assert!(walked < 1.5, "{map:?} seed {seed}: it walked {walked} m with the stick in its hand");
            }
        }
        println!("{map:?}: blown up on them in {} games of {}, after {blown:.1?} s, {hit} caught", blown.len(), SEEDS.count());
        assert!(blown.len() >= 6, "{map:?}: {blown:?}");
        assert!(blown.iter().all(|took| *took < 19.5), "{map:?}: only its clock blew it up, {blown:?}");
    }
}

#[test]
fn a_bot_sends_its_car_off_itself_at_people_a_way_off() {
    // Its own use: nobody near it, two of another team at the island's far
    // end. (Some go over and fight them instead, with a car on a button.)
    let mut sent = 0;
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        for seed in 1..=16 {
            let (mut game, mut stands) = alone(seed, map);
            let end = edge(&game);
            let bot = by_anchor(&game, -1.0, 6.0);
            put_bot(&mut game, bot);
            let spot = by_anchor(&game, end - 3.0, -4.0);
            put(&mut game, &mut stands, FOE, spot);
            let spot = by_anchor(&game, end - 4.0, -4.8);
            put(&mut game, &mut stands, FOE + 4, spot);
            game.outfits.kits[BOT] = Kit::default().holding(Utility::RcBomb, 1);
            let took = run(&mut game, &stands, 12.0, |game| game.rc_of(BOT).is_some());
            sent += u32::from(took.is_some());
            if took.is_some() {
                assert_eq!(game.outfits.kit(BOT).held(Utility::RcBomb), 0, "{map:?} seed {seed}");
            }
        }
    }
    println!("a car sent off by the bot itself in {sent} games of 32");
    assert!(sent >= 3, "sent in {sent} of 32");
    assert!(sent < 32, "every bot alike");
}

#[test]
fn a_real_car_coming_is_hit_by_some_bots_and_run_from_by_others() {
    use roundtown_net::bridge_wars::black::rc::Asked;
    let (mut struck, mut broke, mut ran, mut caught) = (0, 0, 0, 0);
    for seed in 1..=16 {
        let (mut game, mut stands) = alone(seed, ArenaMap::Town);
        let end = edge(&game);
        let bot = by_anchor(&game, 3.0, 5.0);
        put_bot(&mut game, bot);
        let foe = by_anchor(&game, end - 3.0, -4.0);
        put(&mut game, &mut stands, FOE, foe);
        game.yaw[FOE] = toward(foe, bot);
        game.outfits.kits[FOE] = Kit::default().holding(Utility::RcBomb, 1);
        assert!(game.use_black(FOE, foe, Use::Rc), "seed {seed}");
        let car = game.rc_of(FOE).expect("the car");
        let full = game.units.get(car).expect("the car").full;
        let (mut least, mut furthest) = (1.0f32, 0.0f32);
        // Driven at the bot as a person's device drives it, 9 m a second,
        // and blown up within a metre of it.
        run(&mut game, &stands, 12.0, |game| {
            let Some(unit) = game.units.get(car) else { return true };
            least = least.min(unit.health / full);
            let at = unit.at();
            let to = game.at[BOT];
            furthest = furthest.max(to.xz().distance(bot.xz()));
            let off = (to.xz() - at.xz()).clamp_length_max(9.0 * FRAME);
            let next = Vec3::new(at.x + off.x, at.y, at.z + off.y);
            let next = next.with_y(game.nav.ground(next.xz()).unwrap_or(at.y));
            if at.xz().distance(to.xz()) < 1.0 {
                game.rc_asked(FOE, Asked::Bomb { id: car });
            } else {
                game.rc_asked(FOE, Asked::Drive { id: car, at: next.to_array(), yaw: 0.0 });
            }
            false
        });
        let hit = game.last_hit[BOT].is_some_and(|(by, _, with)| by == FOE && with == Weapon::RcBomb);
        struck += u32::from(least < 0.999);
        broke += u32::from(least < 0.999 && !hit);
        ran += u32::from(furthest > 8.0);
        caught += u32::from(hit);
    }
    println!("a car coming: struck in {struck} games of 16, broken before it blew in {broke}, run from in {ran}, the bot caught in its blast in {caught}");
    assert!(struck >= 2, "struck in {struck}");
    assert!(struck < 16 || ran > 0, "every bot alike");
}
