//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is dynamite and the fireball: which bridges are worth a stick, and what a fireball is thrown for:
//! what came of it in a whole game of the computer's players ([`Told`], for
//! `many_games_of_bots`), and its own whole-flow tests, a computer's seat
//! in a real [`Game`].
//!
//! Watched from outside, frame by frame, off what the game itself keeps
//! (the sticks and balls in the air, what blew and burst, who was hit with
//! what, the planks and who stood on them), so that nothing of the rules is
//! touched to count it; and the brain's own word for why it threw each
//! (`Squad::blasts_tally`, `blasts_fired`).

use std::collections::HashMap;

use roundtown_net::nav::Region;

use super::*;

/// The kinds of bridge a stick comes down on, by the land its planks come
/// ashore on, to whoever threw it: another team's island to the middle
/// (on Mars, to the landing before it), a smaller island to another team's
/// island, the middle to a smaller island, in to the island in the void or
/// a step by it, its own island's, and anything else.
const KINDS: [&str; 6] = [
    "another team's island to the middle",
    "a smaller island to another team's",
    "the middle to a smaller island",
    "in to the island in the void or a step",
    "its own island's",
    "anything else",
];

/// The kind of a bridge whose planks come ashore on `lands`, to someone of
/// `team` ([`KINDS`]).
fn kind_of(lands: &[Region], team: u8) -> usize {
    let any = |wanted: &dyn Fn(&Region) -> bool| lands.iter().any(wanted);
    if lands.contains(&Region::Team(team)) {
        return 4;
    }
    let theirs = any(&|land| matches!(land, Region::Team(other) if *other != team));
    if theirs && any(&|land| matches!(land, Region::Middle | Region::Landing(_))) {
        0
    } else if theirs && any(&|land| matches!(land, Region::Sapphire(_))) {
        1
    } else if any(&|land| matches!(land, Region::Sapphire(_))) && any(&|land| matches!(land, Region::Middle | Region::Stone(_))) {
        2
    } else if any(&|land| matches!(land, Region::Core | Region::Step(_))) {
        3
    } else {
        5
    }
}

/// Whether `at` is over the plank from `a` to `b`: along it, a little past
/// either end, and within its width.
fn over(at: Vec2, a: Vec2, b: Vec2) -> bool {
    let along = b - a;
    let length = along.length();
    if length < 1e-4 {
        return false;
    }
    let way = along / length;
    let off = at - a;
    (-0.3..=length + 0.3).contains(&off.dot(way)) && off.perp_dot(way).abs() <= roundtown_net::nav::PLANK_HALF_WIDTH
}

/// A bridge as some of its planks name it: the planks, their metres, and
/// the land they come ashore on.
struct Bridge {
    planks: Vec<(Vec2, Vec2)>,
    metres: f32,
    lands: Vec<Region>,
}

impl Bridge {
    fn of(game: &Game, named: impl Iterator<Item = (u8, u16, u16)>) -> Bridge {
        let nav = &game.nav;
        let planks: Vec<(Vec2, Vec2)> = named
            .filter_map(|(seat, chain, plank)| {
                let rungs = nav.rungs(seat, chain);
                Some((*rungs.get(usize::from(plank))?, *rungs.get(usize::from(plank) + 1)?))
            })
            .collect();
        // (As the computer's players see it: the land it comes ashore on
        // or heads for.)
        let lands = roundtown_net::bots::Squad::blasts_lands(nav, &planks);
        let metres = planks.iter().map(|(a, b)| a.distance(*b)).sum();
        Bridge { planks, metres, lands }
    }

    /// What a stick coming down `at` would bring down, as it is thrown.
    fn under_a_stick(game: &Game, at: Vec2) -> Bridge {
        let taken = game.nav.would_blast(at, DYNAMITE_RADIUS);
        let later = game.nav.cascade(&taken);
        Bridge::of(game, taken.into_iter().chain(later.into_iter().map(|fall| fall.0)))
    }

    /// Whoever of another team than `team`'s stands out on it, over no
    /// land, by seat, each where `at` has them and alive if `alive` says.
    fn on_it(&self, game: &Game, team: u8, at: &[Vec3], alive: &[bool]) -> Vec<usize> {
        (0..ARENA_SEATS)
            .filter(|&seat| arena_team(seat) != team && alive[seat])
            .filter(|&seat| {
                let at = at[seat].xz();
                game.nav.grid().height(at).is_none() && self.planks.iter().any(|&(a, b)| over(at, a, b))
            })
            .collect()
    }
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// The brain's own counts: fireballs by what for, sticks by why
    /// (`Squad::blasts_tally`).
    pub(super) fireballs: [u32; 6],
    pub(super) sticks: [u32; 5],
    /// Sticks thrown; of them, where they came down would take no plank;
    /// would take planks with nobody of another team out on that bridge as
    /// thrown; on a bridge of under 22 m of planks (the least of the
    /// spread); and the metres of each that would take planks.
    pub(super) thrown: u32,
    pub(super) thrown_no_planks: u32,
    pub(super) thrown_at_nobody: u32,
    pub(super) thrown_short: u32,
    pub(super) thrown_metres: Vec<f32>,
    /// Sticks that blew; of them, those that took no plank, and those that
    /// took none and hurt nobody either.
    pub(super) blew: u32,
    pub(super) blew_no_planks: u32,
    pub(super) blew_at_nothing: u32,
    /// Of those that took planks: the metres of the bridge that came down
    /// with each, its kind ([`KINDS`]), how many of another team stood on it
    /// as it was thrown and as it blew, between them; how many of those
    /// fell with it, and how many sticks someone of another team fell
    /// with; and of the thrower's own team, how many fell.
    pub(super) blew_metres: Vec<f32>,
    pub(super) blew_kinds: [u32; 6],
    pub(super) on_as_thrown: u32,
    pub(super) on_as_blew: u32,
    pub(super) fell: u32,
    pub(super) sticks_felling: u32,
    pub(super) fell_own: u32,
    /// Fireballs thrown; how many hurt anyone; players, units and sentries
    /// hurt between them; planks taken, and by how many balls.
    pub(super) balls: u32,
    pub(super) balls_hurting: u32,
    pub(super) hurt_players: u32,
    pub(super) hurt_units: u32,
    pub(super) hurt_sentries: u32,
    pub(super) ball_planks: u32,
    pub(super) balls_holing: u32,
    /// Of the brain's cases, balls that hurt anyone, by case.
    pub(super) hurting_by_case: [u32; 6],
    /// Fireballs thrown back over a bridge (the brain's case of it): how
    /// many; how many left whoever it was thrown at cut off from the
    /// thrower a second after it burst, and how many fell; and how many
    /// throwers stood 10 s after.
    pub(super) backs: u32,
    pub(super) backs_cut: u32,
    pub(super) backs_fell: u32,
    pub(super) backs_lived: u32,
    pub(super) backs_followed: u32,
}

/// A stick in the air or lying, as it was thrown: by whom, and who of
/// another team stood on the bridge it would bring down.
struct Lit {
    by: usize,
    on: u32,
}

/// A ball in the air: by whom, where it was last, and the brain's case.
struct Ball {
    by: usize,
    at: Vec3,
    case: Option<usize>,
    chaser: Option<usize>,
}

/// A fireball thrown back over a bridge, followed up: by whom, at whom,
/// when, where and when it burst, and what has been told of it.
struct Back {
    by: usize,
    chaser: Option<usize>,
    thrown: f32,
    burst: Option<f32>,
    told_chaser: bool,
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    sticks: HashMap<u32, Lit>,
    balls: HashMap<u32, Ball>,
    backs: Vec<Back>,
    /// Who stood on a bridge a stick brought down, until when a death
    /// counts as falling with it: seat, until, whether of another team than
    /// the thrower's, and the stick.
    falling: Vec<(usize, f32, bool, u32)>,
    felled: Vec<u32>,
    hit_at: [f32; ARENA_SEATS],
    units: HashMap<u32, f32>,
    sentries: HashMap<u32, f32>,
    /// Where everyone was, and who was alive, as the frame began: what the
    /// brain saw as it threw.
    before: Vec<Vec3>,
    alive_before: Vec<bool>,
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, _told: &mut Told) -> Self {
        Self {
            before: game.at.clone(),
            alive_before: (0..ARENA_SEATS).map(|seat| game.alive(seat)).collect(),
            sticks: HashMap::new(),
            balls: HashMap::new(),
            backs: Vec::new(),
            falling: Vec::new(),
            felled: Vec::new(),
            hit_at: [f32::NEG_INFINITY; ARENA_SEATS],
            units: HashMap::new(),
            sentries: HashMap::new(),
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        let now = game.elapsed;
        // Who was hit this frame, with what and by whom.
        let mut hit: Vec<(usize, usize, Weapon)> = Vec::new();
        for seat in 0..ARENA_SEATS {
            if let Some(Some((by, when, with))) = game.last_hit.get(seat)
                && *when > self.hit_at[seat]
            {
                self.hit_at[seat] = *when;
                hit.push((seat, *by, *with));
            }
        }
        // Units and sentries that lost health this frame, and where.
        let mut units_hurt: Vec<(u8, Vec3)> = Vec::new();
        let mut units_now = HashMap::new();
        for unit in game.units.all() {
            if self.units.get(&unit.id).is_some_and(|was| unit.health < *was - 1e-3) {
                units_hurt.push((unit.team(), unit.at()));
            }
            units_now.insert(unit.id, unit.health);
        }
        self.units = units_now;
        let mut sentries_hurt: Vec<(u8, Vec3)> = Vec::new();
        let mut sentries_now = HashMap::new();
        for sentry in game.sentries.placed() {
            if self.sentries.get(&sentry.id).is_some_and(|was| sentry.health < *was - 1e-3) {
                sentries_hurt.push((arena_team(usize::from(sentry.by)), sentry.at()));
            }
            sentries_now.insert(sentry.id, sentry.health);
        }
        self.sentries = sentries_now;
        let holed: Vec<(Vec2, u32)> = game
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Holed(shown) => Some((Vec2::new(shown.x, shown.z), shown.planks.len() as u32)),
                _ => None,
            })
            .collect();
        for event in &game.events {
            match event {
                Event::Lobbed { stick, .. } => {
                    let Some(lobbed) = game.sticks.iter().find(|lobbed| lobbed.id == *stick) else {
                        continue;
                    };
                    let team = arena_team(lobbed.by);
                    let bridge = Bridge::under_a_stick(game, lobbed.lob.to.xz());
                    let on = bridge.on_it(game, team, &self.before, &self.alive_before).len() as u32;
                    told.thrown += 1;
                    if bridge.planks.is_empty() {
                        told.thrown_no_planks += 1;
                    } else {
                        told.thrown_metres.push(bridge.metres);
                        told.thrown_at_nobody += u32::from(on == 0);
                        told.thrown_short += u32::from(bridge.metres < 22.0);
                    }
                    self.sticks.insert(*stick, Lit { by: lobbed.by, on });
                }
                Event::Blew { stick, shown } => {
                    let Some(lit) = self.sticks.remove(stick) else {
                        continue;
                    };
                    told.blew += 1;
                    let team = arena_team(lit.by);
                    let bridge = Bridge::of(game, shown.planks.iter().copied().chain(shown.later.iter().map(|&(seat, chain, plank, _)| (seat, chain, plank))));
                    if bridge.planks.is_empty() {
                        told.blew_no_planks += 1;
                        let hurt = hit.iter().any(|&(_, by, with)| by == lit.by && with == Weapon::Dynamite);
                        told.blew_at_nothing += u32::from(!hurt);
                        continue;
                    }
                    told.blew_metres.push(bridge.metres);
                    told.blew_kinds[kind_of(&bridge.lands, team)] += 1;
                    told.on_as_thrown += lit.on;
                    let alive: Vec<bool> = (0..ARENA_SEATS).map(|seat| game.alive(seat)).collect();
                    told.on_as_blew += bridge.on_it(game, team, &game.at, &alive).len() as u32;
                    // Whoever stands on it, of any team.
                    for seat in 0..ARENA_SEATS {
                        let at = game.at[seat].xz();
                        if game.alive(seat) && game.nav.grid().height(at).is_none() && bridge.planks.iter().any(|&(a, b)| over(at, a, b)) {
                            self.falling.push((seat, now + 8.0, arena_team(seat) != team, *stick));
                        }
                    }
                }
                Event::Thrown { ball, shown } => {
                    let by = usize::from(shown.seat);
                    let fired = game.squad.blasts_fired(by).filter(|(at, ..)| (now - at).abs() < 0.2);
                    let case = fired.map(|(_, case, _)| case);
                    let chaser = fired.and_then(|(_, _, whom)| whom);
                    told.balls += 1;
                    if case == Some(2) {
                        told.backs += 1;
                        self.backs.push(Back {
                            by,
                            chaser,
                            thrown: now,
                            burst: None,
                            told_chaser: false,
                        });
                    }
                    let at = game.balls.iter().find(|(id, ..)| id == ball).map_or(game.at[by], |(_, flight, _)| flight.at());
                    self.balls.insert(*ball, Ball { by, at, case, chaser });
                }
                _ => {}
            }
        }
        // The balls still flying, where they are.
        for (id, flight, _) in &game.balls {
            if let Some(ball) = self.balls.get_mut(id) {
                ball.at = flight.at();
            }
        }
        for event in &game.events {
            let Event::Burst(id) = event else {
                continue;
            };
            let Some(ball) = self.balls.remove(id) else {
                continue;
            };
            let team = arena_team(ball.by);
            let players = hit.iter().filter(|&&(_, by, with)| by == ball.by && with == Weapon::Fireball).count() as u32;
            let near = |at: Vec3| at.xz().distance(ball.at.xz()) <= BLAST_RADIUS + 1.5;
            let units = units_hurt.iter().filter(|(owner, at)| *owner != team && near(*at)).count() as u32;
            let sentries = sentries_hurt.iter().filter(|(owner, at)| *owner != team && near(*at)).count() as u32;
            let planks: u32 = holed.iter().filter(|(at, _)| at.distance(ball.at.xz()) < 2.0).map(|(_, planks)| planks).sum();
            told.hurt_players += players;
            told.hurt_units += units;
            told.hurt_sentries += sentries;
            let hurting = players + units + sentries > 0;
            told.balls_hurting += u32::from(hurting);
            if hurting && let Some(case) = ball.case {
                told.hurting_by_case[case] += 1;
            }
            told.ball_planks += planks;
            told.balls_holing += u32::from(planks > 0);
            if ball.case == Some(2) {
                for back in self.backs.iter_mut().filter(|back| back.by == ball.by && back.burst.is_none() && back.chaser == ball.chaser) {
                    back.burst = Some(now);
                }
            }
        }
        // Whoever stood on a bridge a stick brought down, and died before
        // long: fell with it.
        self.falling.retain(|&(seat, until, theirs, stick)| {
            if !game.alive(seat) {
                if theirs {
                    told.fell += 1;
                    if !self.felled.contains(&stick) {
                        self.felled.push(stick);
                        told.sticks_felling += 1;
                    }
                } else {
                    told.fell_own += 1;
                }
                return false;
            }
            now < until
        });
        // Fireballs thrown back over a bridge, followed up.
        self.backs.retain_mut(|back| {
            if let (Some(burst), Some(chaser)) = (back.burst, back.chaser)
                && !back.told_chaser
                && now >= burst + 1.0
            {
                back.told_chaser = true;
                if !game.alive(chaser) {
                    told.backs_fell += 1;
                } else if !game.alive(back.by) || !game.nav.connected(game.at[chaser].xz(), game.at[back.by].xz()) {
                    told.backs_cut += 1;
                }
            }
            if now >= back.thrown + 10.0 {
                told.backs_lived += u32::from(game.alive(back.by));
                told.backs_followed += 1;
                return false;
            }
            true
        });
        self.before.clone_from(&game.at);
        self.alive_before = (0..ARENA_SEATS).map(|seat| game.alive(seat)).collect();
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        let tally = game.squad.blasts_tally();
        told.fireballs = tally.fireballs;
        told.sticks = tally.sticks;
    }
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    let many = games.len().max(1) as f32;
    let sum = |pick: &dyn Fn(&Told) -> u32| games.iter().map(|game| pick(game)).sum::<u32>();
    let mean = |pick: &dyn Fn(&Told) -> u32| sum(pick) as f32 / many;
    let share = |part: u32, whole: u32| if whole == 0 { 0.0 } else { 100.0 * part as f32 / whole as f32 };
    let middling = |mut all: Vec<f32>| {
        all.sort_by(f32::total_cmp);
        (all.first().copied().unwrap_or(0.0), all.get(all.len() / 2).copied().unwrap_or(0.0), all.last().copied().unwrap_or(0.0))
    };
    // Sticks.
    let thrown = sum(&|game| game.thrown);
    let (least, mid, most) = middling(games.iter().flat_map(|game| game.thrown_metres.iter().copied()).collect());
    println!(
        "blasts: a game, {:.2} sticks thrown; of all {thrown}, {} at no plank, {} at a bridge with nobody of another team on it as thrown, {} at a bridge under 22 m; a bridge's metres as thrown {least:.0} the least, {mid:.0} the middling, {most:.0} the most",
        thrown as f32 / many,
        sum(&|game| game.thrown_no_planks),
        sum(&|game| game.thrown_at_nobody),
        sum(&|game| game.thrown_short),
    );
    let blew = sum(&|game| game.blew);
    let bridges: u32 = games.iter().map(|game| game.blew_metres.len() as u32).sum();
    let (least, mid, most) = middling(games.iter().flat_map(|game| game.blew_metres.iter().copied()).collect());
    let kinds: Vec<String> = (0..KINDS.len()).map(|kind| format!("{} {}", KINDS[kind], sum(&|game| game.blew_kinds[kind]))).collect();
    let named = sum(&|game| game.blew_kinds[0] + game.blew_kinds[1]);
    println!(
        "blasts: a game, {:.2} sticks blew; of all {blew}, {} took no plank ({} of them hurting nobody either), {bridges} brought a bridge down: {least:.0} m the least, {mid:.0} the middling, {most:.0} the most; by kind, {}; of Hajun's two kinds {named} ({:.0}%)",
        blew as f32 / many,
        sum(&|game| game.blew_no_planks),
        sum(&|game| game.blew_at_nothing),
        kinds.join(", "),
        share(named, bridges),
    );
    let felling = sum(&|game| game.sticks_felling);
    println!(
        "blasts: of the {bridges} bridges brought down, {} of another team on them as thrown and {} as they blew, between them; {} of another team fell with them, from {felling} sticks ({:.0}% of the sticks that brought one down); {} of the thrower's own team fell",
        sum(&|game| game.on_as_thrown),
        sum(&|game| game.on_as_blew),
        sum(&|game| game.fell),
        share(felling, bridges),
        sum(&|game| game.fell_own),
    );
    let whys = ["at someone on a long bridge of his two kinds", "on another long bridge", "on its own island's", "at nobody, burnt behind a raid", "at nobody, a way cut"];
    let whys: Vec<String> = (0..whys.len()).map(|why| format!("{} {:.2}", whys[why], mean(&|game| game.sticks[why]))).collect();
    println!("blasts: a game, sticks by the brain's why: {}", whys.join(", "));
    // Fireballs.
    let balls = sum(&|game| game.balls);
    println!(
        "blasts: a game, {:.2} fireballs thrown; of all {balls}, {} hurt someone ({:.0}%), {} players, {} units and {} sentries hurt between them; {} took planks, {} planks",
        balls as f32 / many,
        sum(&|game| game.balls_hurting),
        share(sum(&|game| game.balls_hurting), balls),
        sum(&|game| game.hurt_players),
        sum(&|game| game.hurt_units),
        sum(&|game| game.hurt_sentries),
        sum(&|game| game.balls_holing),
        sum(&|game| game.ball_planks),
    );
    let cases = ["engaging", "hurt and chased", "chased over a bridge", "raiding", "at an RC car", "at a Graveyard's zombies"];
    let cases: Vec<String> = (0..cases.len())
        .map(|case| format!("{} {} ({} hurting someone)", cases[case], sum(&|game| game.fireballs[case]), sum(&|game| game.hurting_by_case[case])))
        .collect();
    println!("blasts: fireballs by the brain's case, in all: {}", cases.join(", "));
    let backs = sum(&|game| game.backs);
    println!(
        "blasts: {backs} thrown back over a bridge; whoever it was at cut off {} and fell {} ({:.0}% one or the other); the thrower standing 10 s on {} of {} followed that long ({:.0}%)",
        sum(&|game| game.backs_cut),
        sum(&|game| game.backs_fell),
        share(sum(&|game| game.backs_cut + game.backs_fell), backs),
        sum(&|game| game.backs_lived),
        sum(&|game| game.backs_followed),
        share(sum(&|game| game.backs_lived), sum(&|game| game.backs_followed)),
    );
}

// The whole-flow tests: the computer in one seat of a real game, every
// other seat a person who stands where the test puts them.

/// The seat the computer plays in here, team 1's first, and a person of
/// team 0's, who chases it.
const BOT: usize = 1;
const FOE: usize = 0;
const FRAME: f32 = 1.0 / 30.0;

/// A game on `map`, the fight just begun, with the computer in [`BOT`]
/// alone and a person in every other seat, each where they arrive.
fn alone(seed: u64, map: ArenaMap) -> Game {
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
    game
}

/// What came of one chase over a bridge ([`chased_over_a_bridge`]).
#[derive(Debug, Default)]
struct Chase {
    /// When the bot threw a fireball back, seconds into the chase, if it
    /// did.
    thrown: Option<f32>,
    /// Whether it was thrown for being chased over a bridge, as the brain
    /// has it.
    for_the_bridge: bool,
    /// Whether a hole was made in the bridge between the two of them, or
    /// under whoever chased.
    holed_between: bool,
    /// Whether a plank went from under the bot, ever.
    holed_under_it: bool,
    /// Whether the chaser was left with no way on to the bot: no ground
    /// under them, or none joining them to it.
    stopped: bool,
    /// Whether the bot was still alive at the end.
    lived: bool,
}

/// Team 1's island and the middle joined by a bridge on `map` (on Mars,
/// the landing before it); the bot of team 1 out on it, hurt to a fifth of
/// its health, toward the far end, with a fireball or two; and a person of team 0's coming after it
/// over the bridge from `behind` metres off, at `pace` metres a second, for
/// `secs`.
fn chased_over_a_bridge(seed: u64, map: ArenaMap, behind: f32, pace: f32, secs: f32) -> Chase {
    use roundtown_net::nav::PLANK_TOP;
    let mut game = alone(seed, map);
    // (On Mars a team's way to the middle is over the landing before its
    // island, 48 m off it.)
    let to = if map == ArenaMap::Mars { Region::Landing(1) } else { Region::Middle };
    let span = game.nav.grid().span(Region::Team(1), to, 0.0).expect("a span");
    for index in 0..=span.planks() {
        game.nav.hear(5, 0, index as u16, span.rung(index));
    }
    let length = span.length();
    let on = |share: f32| {
        let at = span.point(share.clamp(0.0, 1.0));
        Vec3::new(at.x, PLANK_TOP, at.y)
    };
    let start = 0.72;
    game.at[BOT] = on(start);
    game.squad.stand(BOT, on(start), 0.0, game.elapsed);
    game.health[BOT] = 0.2 * HEALTH;
    game.outfits.kits[BOT] = Kit::default().holding(Utility::Fireball, 2);
    let mut chaser = start + behind / length;
    game.at[FOE] = on(chaser);
    let stands = game.at.clone();
    let from = game.elapsed;
    let mut chase = Chase::default();
    while game.playing() && game.elapsed < from + secs {
        game.step(FRAME);
        let mut burst = None;
        for event in std::mem::take(&mut game.events) {
            match event {
                Event::Thrown { shown, .. } if usize::from(shown.seat) == BOT && chase.thrown.is_none() => {
                    chase.thrown = Some(game.elapsed - from);
                    chase.for_the_bridge = game.squad.blasts_fired(BOT).is_some_and(|(_, case, _)| case == 2);
                }
                Event::Holed(blasted) => burst = Some(Vec2::new(blasted.x, blasted.z)),
                Event::Land(seat) if seat != FOE => game.at[seat] = stands[seat],
                _ => {}
            }
        }
        let bot = game.at[BOT].xz();
        let foe = game.at[FOE].xz();
        if burst.is_some() {
            chase.holed_between = chase.holed_between || game.nav.ground(foe).is_none() || !game.nav.connected(foe, bot);
        }
        chase.holed_under_it = chase.holed_under_it || (game.alive(BOT) && game.nav.ground(bot).is_none() && game.at[BOT].y > -1.0);
        // The chaser comes on along the bridge after it, while there is a
        // bridge under them to come on over.
        if game.nav.ground(foe).is_some() {
            let toward = span.share_of(bot);
            chaser = if toward < chaser { (chaser - pace * FRAME / length).max(toward) } else { chaser };
            game.at[FOE] = on(chaser);
        }
    }
    let (bot, foe) = (game.at[BOT].xz(), game.at[FOE].xz());
    chase.stopped = game.nav.ground(foe).is_none() || !game.nav.connected(foe, bot);
    chase.lived = game.alive(BOT);
    chase
}

#[test]
fn a_hurt_bot_chased_over_a_bridge_throws_back_and_the_bridge_behind_it_breaks() {
    // Hajun, 2026-12-14: "especially more if theyre chasing u on a bridge
    // so u can fireball backwards at them so the bridge behind u breaks".
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let chases: Vec<Chase> = (1..=10).map(|seed| chased_over_a_bridge(seed, map, 8.5, 9.0, 4.0)).collect();
        let thrown: Vec<f32> = chases.iter().filter_map(|chase| chase.thrown).collect();
        // Never a plank from under itself.
        assert!(chases.iter().all(|chase| !chase.holed_under_it), "{map:?}: {chases:#?}");
        // Most of them throw back, for the bridge, not all at one moment,
        // and the bridge between is holed and the chaser stopped.
        let back = chases.iter().filter(|chase| chase.for_the_bridge && chase.holed_between && chase.stopped).count();
        assert!(back >= 6, "{map:?}: {back} of ten threw back and holed the bridge between: {chases:#?}");
        let (soonest, latest) = thrown.iter().fold((f32::INFINITY, 0.0f32), |(low, high), at| (low.min(*at), high.max(*at)));
        assert!(latest - soonest > 0.2, "{map:?}: all thrown between {soonest} and {latest} s");
        assert!(chases.iter().filter(|chase| chase.lived).count() >= 6, "{map:?}: {chases:#?}");
    }
}

#[test]
fn a_hurt_bot_never_holes_the_planks_it_stands_on_with_its_chaser_close() {
    // The chaser 4 m behind and keeping up: a ball at them would burst
    // with the bot in its hole. Never.
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        for seed in 1..=10 {
            let chase = chased_over_a_bridge(seed, map, 4.0, 10.5, 3.0);
            assert!(!chase.holed_under_it, "{map:?}, seed {seed}: {chase:?}");
        }
    }
}
