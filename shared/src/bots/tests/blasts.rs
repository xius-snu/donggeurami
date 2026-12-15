//! The tests of `blasts` (Hajun's asks of 2026-12-14 about the computer's
//! players: dynamite and the fireball: which bridges are worth a stick, and what a fireball is thrown for).
//!
//! The nevers are tried over every seed and every kind of player this file
//! tries: a stick at a bridge nobody of another team is out on, or at a
//! short one; a fireball that takes a plank from under the thrower or its
//! teammate. Each case is tried over many seeds too, for its spread: by
//! Hajun's rule nothing is a definite if-then, so the same moment does not
//! give the same answer every time.

#[allow(unused_imports)]
use super::*;
use crate::bridge_wars::units::{UnitKind, Units};
use crate::bridge_wars::{FIREBALL_PLANKS, Flight};

use super::super::blasts::{Fire, Going, Kind, LONG_ENOUGH};

/// Every kind of player there is, by name.
fn everyone() -> Vec<&'static str> {
    PERSONAS.iter().map(|persona| persona.name).collect()
}

/// Two islands `apart` metres apart on the x axis, their middles at the
/// origin and at (`apart`, 0), 12 m across, the first `near` and the second
/// `far`, with nothing between them yet, and the straight bridge there
/// would be.
pub(super) fn islands(apart: f32, near: Region, far: Region) -> (Nav, Span) {
    let columns = ((apart + 20.0) / 0.5) as usize;
    let mut grid = Grid::blank(columns, 40, Vec2::new(-10.0, -10.0));
    for row in 0..40 {
        for column in 0..columns {
            let at = grid.centre_of(column, row);
            for (centre, region) in [(Vec2::ZERO, near), (Vec2::new(apart, 0.0), far)] {
                let away = at.distance(centre);
                if away <= 6.0 {
                    grid.set(column, row, Some(0.25), away <= 5.5, Some(region));
                }
            }
        }
    }
    grid.place_land(near, Vec2::ZERO);
    grid.place_land(far, Vec2::new(apart, 0.0));
    let span = grid.span(near, far, 0.0).expect("a span between them");
    (Nav::new(Arc::new(grid)), span)
}

/// [`islands`] with the bridge laid, by the bot of seat 1.
pub(super) fn bridged_apart(apart: f32, near: Region, far: Region) -> (Nav, Span) {
    let (mut nav, span) = islands(apart, near, far);
    for index in 0..=span.planks() {
        nav.hear(1, 0, index as u16, span.rung(index));
    }
    assert!(nav.joined(near, far));
    (nav, span)
}

/// Someone standing `at`, in play, whole.
fn standing(at: Vec2, person: bool) -> Seen {
    Seen {
        at: Vec3::new(at.x, 0.25, at.y),
        alive: true,
        in_play: true,
        unseen: false,
        person,
        health: 1.0,
        flat: false,
        held: None,
        asleep: false,
        up_in: 0.0,
    }
}

/// How many of the kinds `who`, eight seeds each, standing `at` in `seat`
/// on `nav`, would throw a stick to come down `down`, with everyone else as
/// `others` has them, each its own least for a bridge thrown as in a game
/// ([`Squad::long_enough`]).
fn asked(nav: &Nav, who: &[&str], seat: usize, at: Vec2, down: Vec2, unmanned: bool, others: &[(usize, Seen)]) -> u32 {
    let mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
    let purses = [[0u16; 5]; ARENA_SEATS];
    let mut outfits = Outfits::default();
    outfits.seat(ARENA_SEATS);
    let mut yes = 0;
    for name in who {
        for seed in 0..8 {
            let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
            squad.seat(seat, Vec3::new(at.x, 0.25, at.y), 0.0);
            assert!(squad.cast(seat, name));
            let mut bot = squad.bot(seat).expect("seated").clone();
            squad.long_enough(&mut bot);
            let mut seen = vec![Seen::default(); ARENA_SEATS];
            seen[seat] = standing(at, false);
            for &(other, them) in others {
                seen[other] = them;
            }
            let view = View {
                elapsed: 300.0,
                nav,
                seats: &seen,
                purses: &purses,
                outfits: &outfits,
                mint: &mint,
                anchors: [120.0; ARENA_TEAMS],
                sticks: &[],
                traffic: None,
                snares: &[],
                sentries: &[],
                stock: None,
                units: &[],
                pulses: &[],
            };
            yes += u32::from(squad.worth_blowing(&bot, &view, down, unmanned));
        }
    }
    yes
}

#[test]
fn a_stick_is_never_thrown_at_a_bridge_with_nobody_of_another_team_out_on_it() {
    // Another team's island (team 1's) and the middle, 56 m apart: a
    // bridge of 44 m, longer than anyone's least. The thrower of team 2
    // stands on the middle.
    let (nav, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let rungs = span.planks();
    let out = |rung: usize| span.rung(rung);
    let middle = Vec2::new(52.0, 1.0);
    let down = out(rungs - 6);
    let all = everyone();
    let many = all.len() as u32 * 8;
    // With someone of team 1 out on it: most of them, as in a game.
    let manned = asked(&nav, &all, 6, middle, down, false, &[(1, standing(out(rungs - 6), true))]);
    assert!(manned > many / 2, "{manned} of {many} with someone out on it");
    // **With nobody on it**, however it is asked: never. Team 1 at home,
    // on the land at the bridge's end, on the middle by it.
    for others in [
        vec![(1, standing(Vec2::new(2.0, 1.0), true))],
        vec![(1, standing(Vec2::new(5.0, 0.0), false)), (5, standing(Vec2::new(-2.0, 0.0), false))],
        vec![(1, standing(Vec2::new(51.0, 0.0), true))],
        vec![],
    ] {
        assert_eq!(asked(&nav, &all, 6, middle, down, false, &others), 0, "{others:?}");
        assert_eq!(asked(&nav, &all, 6, middle, down, true, &others), 0, "unmanned, {others:?}");
    }
    // Nor with the only one out on it unseen: it does not see them.
    let unseen = Seen { unseen: true, ..standing(out(rungs - 6), true) };
    assert_eq!(asked(&nav, &all, 6, middle, down, false, &[(1, unseen)]), 0);
    // Nor with someone out on it of its own team alone, nor a zombie
    // (`Squad::step` hands no zombie over as a seat): only another team's.
    assert_eq!(asked(&nav, &all, 6, middle, down, false, &[(2, standing(out(rungs - 6), false))]), 0);
}

#[test]
fn a_stick_is_never_thrown_at_a_short_bridge_and_at_a_middling_one_by_some() {
    let all = everyone();
    let many = all.len() as u32 * 8;
    // The bridge of `bridged`, 30 m between the islands' middles: 18 m of
    // planks, as a step in to the island in the void is. Someone of team 1
    // out on it, thrown at from the middle: never.
    let (nav, span) = two_islands();
    let nav = {
        let mut nav = nav;
        for index in 0..=span.planks() {
            nav.hear(1, 0, index as u16, span.rung(index));
        }
        nav
    };
    let going = Going::of(&nav, span.rung(6), DYNAMITE_RADIUS, true).expect("planks");
    assert!(going.metres < LONG_ENOUGH.0, "{} m", going.metres);
    let middle = Vec2::new(27.0, 1.0);
    assert_eq!(asked(&nav, &all, 6, middle, span.rung(6), false, &[(1, standing(span.rung(6), true))]), 0);
    // Nor its own island's, with someone coming over it: the old test's
    // case, on a bridge too short since 2026-12-14.
    assert_eq!(asked(&nav, &all, 5, Vec2::new(3.0, 1.0), span.rung(4), false, &[(0, standing(span.rung(4), true))]), 0);
    // A middling one, 30 m: by those whose least it is over, not by all.
    let (nav, span) = bridged_apart(42.0, Region::Team(1), Region::Middle);
    let going = Going::of(&nav, span.rung(8), DYNAMITE_RADIUS, true).expect("planks");
    assert!((LONG_ENOUGH.0..LONG_ENOUGH.1).contains(&going.metres), "{} m", going.metres);
    let some = asked(&nav, &all, 6, Vec2::new(38.0, 1.0), span.rung(8), false, &[(1, standing(span.rung(8), true))]);
    assert!(some > 0 && some < many * 3 / 4, "{some} of {many} at a bridge of {} m", going.metres);
}

#[test]
fn how_long_a_bridge_has_to_be_is_thrown_for_each_bot_between_22_and_38_m() {
    let mut least: Vec<f32> = Vec::new();
    for name in everyone() {
        for seed in 0..12 {
            let mut squad = Squad::new(seed * 7 + 3, Skill::MODERATE, ArenaMap::Town);
            squad.seat(5, Vec3::new(0.0, 0.25, 0.0), 0.0);
            assert!(squad.cast(5, name));
            let mut bot = squad.bot(5).expect("seated").clone();
            let thrown = squad.long_enough(&mut bot);
            // Kept for the life once thrown.
            assert_eq!(squad.long_enough(&mut bot), thrown);
            least.push(thrown);
            // And thrown again for the next.
            bot.blasts.died(100.0);
            assert!(bot.blasts.long_enough.is_none());
        }
    }
    let (low, high) = least.iter().fold((f32::INFINITY, 0.0f32), |(low, high), at| (low.min(*at), high.max(*at)));
    assert!(least.iter().all(|at| (LONG_ENOUGH.0..=LONG_ENOUGH.1).contains(at)), "{low} to {high}");
    assert!(low < 26.0 && high > 34.0, "from {low} to {high} m");
    let mut sorted = least.clone();
    sorted.sort_by(f32::total_cmp);
    sorted.dedup_by(|a, b| (*a - *b).abs() < 0.01);
    assert!(sorted.len() > least.len() / 2, "{} different of {}", sorted.len(), least.len());
}

#[test]
fn a_long_bridge_of_his_two_kinds_is_thrown_at_readier_than_another() {
    let all = everyone();
    let many = all.len() as u32 * 8;
    // Another team's island to the middle, and the middle to a smaller
    // island, each 44 m: someone of team 1 out on each, the thrower of team
    // 2 on the middle.
    let (theirs, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let at = span.rung(span.planks() - 6);
    assert_eq!(Kind::of(&Going::of(&theirs, at, DYNAMITE_RADIUS, true).expect("planks").lands, 2), Kind::TheirsToMiddle);
    let named = asked(&theirs, &all, 6, Vec2::new(52.0, 1.0), at, false, &[(1, standing(at, true))]);
    let (sapphire, span) = bridged_apart(56.0, Region::Middle, Region::Sapphire(0));
    let at = span.rung(6);
    assert_eq!(Kind::of(&Going::of(&sapphire, at, DYNAMITE_RADIUS, true).expect("planks").lands, 2), Kind::MiddleToSapphire);
    let other = asked(&sapphire, &all, 6, Vec2::new(4.0, 1.0), at, false, &[(1, standing(at, true))]);
    // A smaller island to another team's: his second kind.
    let (side, span) = bridged_apart(56.0, Region::Sapphire(0), Region::Team(1));
    let at = span.rung(span.planks() - 6);
    assert_eq!(Kind::of(&Going::of(&side, at, DYNAMITE_RADIUS, true).expect("planks").lands, 2), Kind::SapphireToTheirs);
    let side = asked(&side, &all, 6, Vec2::new(-3.0, 1.0), at, false, &[(1, standing(at, true))]);
    assert!(named > other * 3 / 2 && side > other * 3 / 2, "his two kinds {named} and {side} times of {many}, another {other}");
    // Not every time and not never, either of them: a spread.
    assert!(named < many && other > 0, "{named}, {other} of {many}");
}

/// A bot of `who` in seat 5 (team 1), hurt to `health`, on `nav`, `now`
/// seconds into a fight, stepped a frame at a time as a game would, with
/// someone of team 0 in seat 0 and its teammate in seat 1 where the
/// caller says, and whatever units there are.
struct Scene {
    nav: Nav,
    squad: Squad,
    outfits: Outfits,
    mint: Mint,
    now: f32,
    health: f32,
    units: Units,
}

impl Scene {
    const SEAT: usize = 5;
    const FRAME: f32 = 1.0 / 60.0;

    fn new(nav: Nav, seed: u64, who: &str, at: Vec2, health: f32, fireballs: u8) -> Self {
        let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
        squad.seat(Self::SEAT, Vec3::new(at.x, 0.25, at.y), 0.0);
        assert!(squad.cast(Self::SEAT, who), "nobody is called {who}");
        let mut outfits = Outfits::default();
        outfits.seat(ARENA_SEATS);
        outfits.kits[Self::SEAT] = Kit::default().holding(Utility::Fireball, fireballs);
        Self {
            nav,
            squad,
            outfits,
            mint: Mint::new(ArenaMap::Town, 0.0, &mut || 0.5),
            now: 300.0,
            health,
            units: Units::default(),
        }
    }

    fn bot(&self) -> &Bot {
        self.squad.bot(Self::SEAT).expect("seated")
    }

    /// One frame with the someone at `foe` and the teammate at `mate`:
    /// what the bot is ordered to do.
    fn step(&mut self, foe: Option<Vec2>, mate: Option<Vec2>) -> Order {
        self.now += Self::FRAME;
        let mut seen = vec![Seen::default(); ARENA_SEATS];
        if let Some(at) = foe {
            seen[0] = standing(at, true);
        }
        if let Some(at) = mate {
            seen[1] = standing(at, true);
        }
        seen[Self::SEAT] = Seen {
            at: self.bot().body.at,
            health: self.health,
            ..standing(Vec2::ZERO, false)
        };
        let purses = [[0u16; 5]; ARENA_SEATS];
        let view = View {
            elapsed: self.now,
            nav: &self.nav,
            seats: &seen,
            purses: &purses,
            outfits: &self.outfits,
            mint: &self.mint,
            anchors: [120.0; ARENA_TEAMS],
            sticks: &[],
            traffic: None,
            snares: &[],
            sentries: &[],
            stock: None,
            units: self.units.all(),
            pulses: &[],
        };
        self.squad.step(Self::SEAT, &view, Self::FRAME)
    }

    /// The case of the bot's last fireball, if it threw one this frame.
    fn fired(&self) -> Option<(Fire, Option<usize>)> {
        self.bot().blasts.fired.filter(|(at, ..)| (*at - self.now).abs() < 1e-4).map(|(_, fire, whom)| (fire, whom))
    }
}

/// Where a fireball thrown from `feet` the way `heading` says bursts, as the
/// game flies it, at whoever of `bodies` it meets first, or at the end of
/// its range.
fn bursts(feet: Vec3, heading: f32, bodies: &[Vec3]) -> Vec2 {
    let mut flight = Flight::thrown(feet, heading);
    for _ in 0..200 {
        let spent = flight.fly(1.0 / 60.0);
        if spent || bodies.iter().any(|body| flight.meets(*body)) {
            break;
        }
    }
    flight.at().xz()
}

#[test]
fn hurt_and_chased_over_a_bridge_a_bot_throws_back_at_the_planks_between_and_never_at_its_own() {
    // Its own island (team 1's) at the origin and the middle 56 m off, a
    // bridge of 44 m between. Hurt, out on it toward the middle's end, and
    // someone of team 0 coming after it over the bridge, 11 m behind and
    // gaining on it at 2.5 m a second, whatever it does.
    let (nav, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let start = span.rung(span.planks() - 8);
    let mut thrown: Vec<f32> = Vec::new();
    let mut tried = 0;
    for who in ["INTJ", "ENTP", "ISTJ", "ESFP"] {
        for seed in 0..8 {
            tried += 1;
            let mut scene = Scene::new(nav.clone(), seed, who, start, 0.2, 2);
            let mut foe = start + Vec2::X * 11.0;
            for frame in 0..(3.0 / Scene::FRAME) as usize {
                let order = scene.step(Some(foe), None);
                let here = scene.bot().body.at.xz();
                if let Some(heading) = order.throw {
                    let (fire, whom) = scene.fired().expect("a case");
                    // **Never at planks it stands on**: where the ball
                    // bursts as the game flies it, the hole it makes is
                    // clear of the bot.
                    let burst = bursts(scene.bot().body.at, heading, &[Vec3::new(foe.x, 0.25, foe.y)]);
                    let hole = Going::of(&scene.nav, burst, FIREBALL_PLANKS, false);
                    assert!(hole.as_ref().is_none_or(|hole| !hole.under(&scene.nav, here)), "{who}, seed {seed}: it holed the planks it stood on");
                    assert_eq!((fire, whom), (Fire::Bridge, Some(0)), "{who}, seed {seed}");
                    assert!(hole.is_some_and(|hole| hole.under(&scene.nav, foe)), "{who}, seed {seed}: no hole under whoever is after it");
                    thrown.push(frame as f32 * Scene::FRAME);
                    break;
                }
                let gap = 11.0 - 2.5 * (frame + 1) as f32 * Scene::FRAME;
                foe = here + Vec2::X * gap.max(1.0);
            }
        }
    }
    // More than half of them, not at one moment. (Some turn on whoever
    // is after them, and the gap closes too far for it.)
    assert!(thrown.len() * 2 > tried, "thrown back {} times of {tried}", thrown.len());
    let (soonest, latest) = thrown.iter().fold((f32::INFINITY, 0.0f32), |(low, high), at| (low.min(*at), high.max(*at)));
    assert!(latest - soonest > 0.3, "all within {soonest} and {latest} s");
    // Whoever is after it close behind, from 4.5 m and gaining on it: a
    // ball would burst on them with the bot in its hole. Never. (Gaining,
    // as the first half's are, so that they are after it; and hurt badly
    // too, 0.05, where it may cut its own way home by a throw
    // (`Squad::parts_from_home`), so that only `Squad::spares` stands
    // between it and the throw. With them keeping a steady 4.5 m behind,
    // as this was until the checker's look of 2026-12-14, nobody counted
    // as after it and no ball was ever thrown: it held with `spares` taken
    // out.)
    for health in [0.2, 0.05] {
        for who in ["INTJ", "ENTP", "ISTJ", "ESFP"] {
            for seed in 0..8 {
                let mut scene = Scene::new(nav.clone(), seed, who, start, health, 2);
                for frame in 0..(1.5 / Scene::FRAME) as usize {
                    let here = scene.bot().body.at.xz();
                    let gap = (4.5 - 2.5 * frame as f32 * Scene::FRAME).max(1.6);
                    let foe = here + Vec2::X * gap;
                    let order = scene.step(Some(foe), None);
                    if let Some(heading) = order.throw {
                        let burst = bursts(scene.bot().body.at, heading, &[Vec3::new(foe.x, 0.25, foe.y)]);
                        let hole = Going::of(&scene.nav, burst, FIREBALL_PLANKS, false);
                        assert!(hole.is_none_or(|hole| !hole.under(&scene.nav, scene.bot().body.at.xz())), "{who}, seed {seed}, health {health}: it holed its own planks");
                    }
                }
            }
        }
    }
}

#[test]
fn a_bot_does_not_cut_its_own_way_home_unless_that_is_what_saves_it() {
    // Out on the bridge from its island to the middle, someone of team 0
    // after it from its island's side, between it and home: a ball at them
    // holes the way home. Hurt, not badly: never. Hurt badly: by a throw,
    // some do.
    let (nav, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let at = span.rung(14);
    let chase = |health: f32| {
        let mut did = 0;
        for who in ["INTJ", "ENTP", "ISTJ", "ESFP", "ESTP"] {
            for seed in 0..8 {
                let mut scene = Scene::new(nav.clone(), seed, who, at, health, 2);
                let mut bot = scene.bot().clone();
                // Its own leanings, with "hurt" over where it is.
                let mut leanings = scene.squad.fire_leanings(&mut bot);
                leanings.hurt = leanings.hurt.max(health + 0.05).max(0.4);
                leanings.keen = [1.0; 5];
                bot.blasts.leanings = Some(leanings);
                let mut foe = at - Vec2::X * 9.5;
                for _ in 0..(2.0 / Scene::FRAME) as usize {
                    scene.now += Scene::FRAME;
                    foe += Vec2::X * 6.0 * Scene::FRAME;
                    let mut seen = vec![Seen::default(); ARENA_SEATS];
                    seen[0] = standing(foe, true);
                    seen[Scene::SEAT] = Seen { health, ..standing(at, false) };
                    let purses = [[0u16; 5]; ARENA_SEATS];
                    let view = View {
                        elapsed: scene.now,
                        nav: &scene.nav,
                        seats: &seen,
                        purses: &purses,
                        outfits: &scene.outfits,
                        mint: &scene.mint,
                        anchors: [120.0; ARENA_TEAMS],
                        sticks: &[],
                        traffic: None,
                        snares: &[],
                        sentries: &[],
                        stock: None,
                        units: &[],
                        pulses: &[],
                    };
                    scene.squad.watch(&view);
                    if scene.squad.fire_case(&mut bot, &view, Scene::FRAME).is_some() {
                        did += 1;
                        break;
                    }
                }
            }
        }
        did
    };
    let some_hurt = chase(0.36);
    assert_eq!(some_hurt, 0, "it cut its own way home {some_hurt} times, not badly hurt");
    let badly = chase(0.05);
    assert!(badly > 0 && badly < 40, "badly hurt it cut its way home {badly} times of forty");
}

#[test]
fn hurt_and_chased_on_land_a_bot_throws_back_at_whoever_is_after_it_not_all_at_one_moment() {
    // On its own island, hurt, someone of team 0 coming at it over the
    // land from 8 m off, a moment after it last threw one to engage (its
    // fights' pace not come round again): a ball back at them, by most,
    // at moments of their own; whole, none until its fights' pace says.
    let (nav, _) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let mut thrown: Vec<f32> = Vec::new();
    let tried = 32;
    for (index, who) in ["INTJ", "ENTP", "ISTJ", "ESFP"].into_iter().enumerate() {
        for seed in 0..8 {
            for (health, kept) in [(0.2, true), (1.0, false)] {
                let mut scene = Scene::new(nav.clone(), seed + 10 * index as u64, who, Vec2::new(-2.0, 0.0), health, 2);
                // Its pad on its island, as on every map (these two
                // islands are not where the town's are): one gets away
                // only with a way home to get away by, since 2026-12-15
                // (`RETREATS_BY_JUMPS`), and at home it has one.
                let mut spots = scene.squad.spots(&scene.nav);
                spots[Scene::SEAT % ARENA_TEAMS].pad = Vec2::new(2.0, 0.0);
                scene.squad.spots = Some(spots);
                if let Some(bot) = scene.squad.bots[Scene::SEAT].as_mut() {
                    bot.throw_at = f32::INFINITY;
                }
                let mut foe = Vec2::new(-2.0, 0.0) + Vec2::new(0.0, 8.0);
                for frame in 0..(2.0 / Scene::FRAME) as usize {
                    let order = scene.step(Some(foe), None);
                    let here = scene.bot().body.at.xz();
                    foe += (here - foe).normalize_or_zero() * 6.0 * Scene::FRAME;
                    if order.throw.is_some() {
                        assert!(kept, "{who}, seed {seed}: whole, it threw before its fights' pace");
                        assert_eq!(scene.fired().expect("a case").0, Fire::Chased, "{who}, seed {seed}");
                        thrown.push(frame as f32 * Scene::FRAME);
                        break;
                    }
                }
            }
        }
    }
    assert!(thrown.len() * 2 > tried, "thrown back {} times of {tried}", thrown.len());
    let (soonest, latest) = thrown.iter().fold((f32::INFINITY, 0.0f32), |(low, high), at| (low.min(*at), high.max(*at)));
    assert!(latest - soonest > 0.3, "all within {soonest} and {latest} s");
}

/// What a bot of `who` on `nav` at `at`, holding fireballs, raiding team 0
/// if `raids`, makes of `units` and `sentries` with someone of team 0 at
/// `foe`, a frame at a time for `secs`: the case it first throws for and
/// when, as [`Squad::fire_case`] has it.
fn first_case(nav: &Nav, seed: u64, who: &str, at: Vec2, raids: bool, units: &Units, sentries: &[Placed], foe: Option<Vec2>, secs: f32) -> Option<(Fire, f32)> {
    let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
    squad.seat(5, Vec3::new(at.x, 0.25, at.y), 0.0);
    assert!(squad.cast(5, who));
    let mut bot = squad.bot(5).expect("seated").clone();
    if raids {
        bot.goal = Goal::Raid(0);
    }
    let mut outfits = Outfits::default();
    outfits.seat(ARENA_SEATS);
    outfits.kits[5] = Kit::default().holding(Utility::Fireball, 2);
    let mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
    let purses = [[0u16; 5]; ARENA_SEATS];
    let mut now = 300.0;
    for frame in 0..(secs / Scene::FRAME) as usize {
        now += Scene::FRAME;
        let mut seen = vec![Seen::default(); ARENA_SEATS];
        if let Some(foe) = foe {
            seen[0] = standing(foe, true);
        }
        seen[5] = standing(at, false);
        let view = View {
            elapsed: now,
            nav,
            seats: &seen,
            purses: &purses,
            outfits: &outfits,
            mint: &mint,
            anchors: [120.0; ARENA_TEAMS],
            sticks: &[],
            traffic: None,
            snares: &[],
            sentries,
            stock: None,
            units: units.all(),
            pulses: &[],
        };
        squad.watch(&view);
        if let Some((_, fire, _)) = squad.fire_case(&mut bot, &view, Scene::FRAME) {
            return Some((fire, frame as f32 * Scene::FRAME));
        }
    }
    None
}

/// Whether the cases thrown over many seeds are spread: most of them, and
/// not all at one moment.
fn spread_out(cases: &[Option<(Fire, f32)>], fire: Fire) -> (usize, f32) {
    let times: Vec<f32> = cases.iter().filter_map(|case| case.filter(|(thrown, _)| *thrown == fire).map(|(_, at)| at)).collect();
    let (soonest, latest) = times.iter().fold((f32::INFINITY, 0.0f32), |(low, high), at| (low.min(*at), high.max(*at)));
    (times.len(), latest - soonest)
}

#[test]
fn a_bot_throws_at_an_rc_car_coming_at_it_and_at_two_zombies_together_and_not_at_one() {
    let nav = island();
    let who = ["INTJ", "ENTP", "ISTJ", "ESFP"];
    // A car of team 0's 9 m off, facing it: at it, by most, at moments of
    // their own. The same car facing away: never for a car.
    let car = |facing: f32| {
        let mut units = Units::default();
        units.make(UnitKind::Car, 0, Vec3::new(9.0, 0.25, 0.0), facing, 40.0);
        units
    };
    // (Facing -x, toward the bot at the origin: a heading as a plank heads.)
    let coming = car(std::f32::consts::FRAC_PI_2);
    let going = car(-std::f32::consts::FRAC_PI_2);
    let mut at_cars = Vec::new();
    for name in who {
        for seed in 0..8 {
            at_cars.push(first_case(&nav, seed, name, Vec2::new(-1.0, 0.0), false, &coming, &[], None, 1.5));
            assert_eq!(first_case(&nav, seed, name, Vec2::new(-1.0, 0.0), false, &going, &[], None, 1.5), None, "{name}, seed {seed}");
        }
    }
    let (many, apart) = spread_out(&at_cars, Fire::Car);
    assert!(many * 3 >= at_cars.len() * 2 && apart > 0.2, "at a car {many} times of {}, {apart} s apart", at_cars.len());
    // Two zombies of team 0's a metre apart, 7 m off; and one alone.
    let mut two = Units::default();
    two.make(UnitKind::Ghoul, 0, Vec3::new(0.0, 0.25, 7.0), 0.0, 60.0);
    two.make(UnitKind::Ghoul, 0, Vec3::new(1.0, 0.25, 7.5), 0.0, 60.0);
    let mut one = Units::default();
    one.make(UnitKind::Ghoul, 0, Vec3::new(0.0, 0.25, 7.0), 0.0, 60.0);
    let mut at_two = Vec::new();
    for name in who {
        for seed in 0..8 {
            at_two.push(first_case(&nav, seed, name, Vec2::new(0.0, -1.0), false, &two, &[], None, 2.0));
            assert_eq!(first_case(&nav, seed, name, Vec2::new(0.0, -1.0), false, &one, &[], None, 2.0), None, "{name}, seed {seed}");
        }
    }
    let (many, apart) = spread_out(&at_two, Fire::Ghouls);
    assert!(many * 2 > at_two.len() && apart > 0.2, "at two zombies {many} times of {}, {apart} s apart", at_two.len());
    // The same two flickering, three seconds before they go of themselves
    // (since 2026-12-15, `black::graveyard::GHOULS_GO`): never.
    if crate::bots::blasts::GHOULS_NEARLY_GONE {
        let mut going = Units::default();
        for at in [Vec3::new(0.0, 0.25, 7.0), Vec3::new(1.0, 0.25, 7.5)] {
            let id = going.make(UnitKind::Ghoul, 0, at, 0.0, 60.0);
            going.lasts_until(id, Some(3.0));
        }
        for name in who {
            for seed in 0..8 {
                assert_eq!(first_case(&nav, seed, name, Vec2::new(0.0, -1.0), false, &going, &[], None, 2.0), None, "{name}, seed {seed}");
            }
        }
    }
}

#[test]
fn raiding_a_base_a_bot_throws_at_whoever_keeps_it_and_at_its_sentries() {
    // Hajun's map: on the shore of team 0's island, on a raid on them; one
    // of them by their anchor; or a sentry of theirs there and nobody.
    let nav = Nav::arena(ArenaMap::Town);
    let layout = nav.layout();
    let island = layout.islands[0];
    let toward = (Vec2::ZERO - island).normalize();
    let shore = nav.nearest_walkable(island + toward * (layout.island_radius - 3.0)).expect("the shore");
    let keeper = nav.nearest_walkable(shore - toward * 7.0).expect("their island");
    let sentry = Placed {
        id: 1,
        by: 0,
        lob: crate::bridge_wars::Lob::thrown(Vec3::new(keeper.x, 0.25, keeper.y), 0.0, 0.0, 0.25),
        standing: true,
        health: 50.0,
        reload: 0.0,
        hurt: 0.0,
    };
    // (And since later on 2026-12-15 a Knight that guards their anchor,
    // `FIRE_GUARDS`, where the sentry stood.)
    let mut guard = Units::default();
    guard.make(UnitKind::Knight, 0, Vec3::new(keeper.x, 0.25, keeper.y), 0.0, 80.0);
    let guards = super::super::blasts::FIRE_GUARDS && crate::bridge_wars::black::knight::GUARDS;
    let who = ["INTJ", "ENTP", "ESTP", "ESFP"];
    let (mut at_keepers, mut at_sentries, mut at_guards) = (Vec::new(), Vec::new(), Vec::new());
    for name in who {
        for seed in 0..8 {
            at_keepers.push(first_case(&nav, seed, name, shore, true, &Units::default(), &[], Some(keeper), 3.0));
            at_sentries.push(first_case(&nav, seed, name, shore, true, &Units::default(), std::slice::from_ref(&sentry), None, 3.0));
            // Not on a raid, it is nothing of this case's.
            assert_ne!(first_case(&nav, seed, name, shore, false, &Units::default(), std::slice::from_ref(&sentry), None, 3.0).map(|(fire, _)| fire), Some(Fire::Raid));
            if guards {
                at_guards.push(first_case(&nav, seed, name, shore, true, &guard, &[], None, 3.0));
                assert_ne!(first_case(&nav, seed, name, shore, false, &guard, &[], None, 3.0).map(|(fire, _)| fire), Some(Fire::Raid));
            }
        }
    }
    for (cases, what) in [(&at_keepers, "whoever keeps it"), (&at_sentries, "a sentry"), (&at_guards, "a Knight that guards")] {
        if cases.is_empty() {
            continue;
        }
        let (many, apart) = spread_out(cases, Fire::Raid);
        assert!(many * 2 > cases.len() && apart > 0.3, "at {what} {many} times of {}, {apart} s apart", cases.len());
    }
}

#[test]
fn a_bridge_still_being_laid_or_holed_is_the_bridge_it_heads_to_be() {
    // Another team's island (team 1's) and the middle 56 m apart, a bridge
    // from their island laid two thirds of the way: from their island to
    // the middle, to someone of team 2, one of Hajun's two kinds.
    let (mut nav, span) = islands(56.0, Region::Team(1), Region::Middle);
    let laid = span.planks() * 2 / 3;
    for index in 0..=laid {
        nav.hear(1, 0, index as u16, span.rung(index));
    }
    let going = Going::of(&nav, span.rung(laid - 3), DYNAMITE_RADIUS, true).expect("planks");
    assert!(going.lands.contains(&Region::Middle), "{:?}", going.lands);
    assert_eq!(Kind::of(&going.lands, 2), Kind::TheirsToMiddle);
    // Laid from the middle toward their island, the same.
    let (mut nav, span) = islands(56.0, Region::Middle, Region::Team(1));
    for index in 0..=laid {
        nav.hear(1, 0, index as u16, span.rung(index));
    }
    let going = Going::of(&nav, span.rung(laid - 3), DYNAMITE_RADIUS, true).expect("planks");
    assert_eq!(Kind::of(&going.lands, 2), Kind::TheirsToMiddle);
    // And one whole with a hole in it: each side of the hole the same.
    let (mut nav, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    nav.blast(span.rung(span.planks() / 2), FIREBALL_PLANKS);
    for side in [span.rung(4), span.rung(span.planks() - 4)] {
        let going = Going::of(&nav, side, DYNAMITE_RADIUS, true).expect("planks");
        assert_eq!(Kind::of(&going.lands, 2), Kind::TheirsToMiddle, "{:?}", going.lands);
    }
}

#[test]
fn a_bot_waits_for_whoever_is_on_the_bridge_to_be_out_on_it_and_not_a_step_from_the_land() {
    // The bridge from team 1's island to the middle, 44 m; the thrower of
    // team 2 on the middle, someone of team 1 on the bridge at a metre and
    // a half from the middle's shore, and at 15 m out.
    let (nav, span) = bridged_apart(56.0, Region::Team(1), Region::Middle);
    let mint = Mint::new(ArenaMap::Town, 0.0, &mut || 0.5);
    let purses = [[0u16; 5]; ARENA_SEATS];
    let mut outfits = Outfits::default();
    outfits.seat(ARENA_SEATS);
    let shore = span.rung(span.planks());
    let toward = (span.rung(0) - shore).normalize();
    let asked = |away: f32| {
        let mut yes = 0;
        for name in everyone() {
            for seed in 0..4 {
                let mut squad = Squad::new(seed, Skill::MODERATE, ArenaMap::Town);
                squad.seat(6, Vec3::new(52.0, 0.25, 1.0), 0.0);
                assert!(squad.cast(6, name));
                let bot = squad.bot(6).expect("seated").clone();
                let mut seen = vec![Seen::default(); ARENA_SEATS];
                seen[6] = standing(Vec2::new(52.0, 1.0), false);
                let them = shore + toward * away;
                seen[1] = standing(them, true);
                let view = View {
                    elapsed: 300.0,
                    nav: &nav,
                    seats: &seen,
                    purses: &purses,
                    outfits: &outfits,
                    mint: &mint,
                    anchors: [120.0; ARENA_TEAMS],
                    sticks: &[],
                    traffic: None,
                    snares: &[],
                    sentries: &[],
                    stock: None,
                    units: &[],
                    pulses: &[],
                };
                yes += u32::from(squad.far_enough_out(&bot, &view, them));
            }
        }
        yes
    };
    let many = everyone().len() as u32 * 4;
    assert_eq!(asked(1.5), 0, "a step from the land");
    assert_eq!(asked(15.0), many, "out on it");
    let between = asked(4.5);
    assert!(between > 0 && between < many, "{between} of {many} at 4.5 m");
}
