//! Whether the computer's players stand about with someone of another
//! team by them (Hajun, 2026-12-15, having played on the volcano: "the bots
//! tend to stand still a lot during faceoff or pvp in a weird way"): in
//! whole games of theirs (`many_games_of_bots`), how much of the time one
//! of them has someone of another team within [`NEAR`] it is going nowhere
//! ([`NOWHERE`] in a second), what it was about while it did, and the
//! longest such stands, to follow one with `RT_TRACE`.
//!
//! Nothing is asserted here: the three maps are read side by side
//! (`RT_MAP`), the town's and Mars's being what he has played for days and
//! found right.

use roundtown_net::bots::{Goal, Stance};
use roundtown_net::nav::Region;

use super::*;

/// How near someone of another team has to be to a bot for it to be
/// facing them, in metres across the ground; and how much higher or lower
/// they may be.
const NEAR: f32 = 9.0;
const LEVEL: f32 = 3.5;
/// How often each is looked at, in seconds, and over how many looks it is
/// judged to be going nowhere (a second's).
const EVERY: f32 = 0.25;
const LOOKS: usize = 5;
/// How little it has moved in that second to be going nowhere, in metres
/// (a body walks seven in one).
const NOWHERE: f32 = 0.6;
/// A stand worth telling of lasts this long at least, in seconds.
const TOLD_FROM: f32 = 1.5;

/// One stand: a bot gone nowhere with someone of another team by it.
#[derive(Clone, Debug)]
pub(super) struct Stand {
    seat: usize,
    since: f32,
    lasted: f32,
    at: Vec2,
    /// What it stood on (`land`), what it was about and how it was
    /// fighting as it began, who was by it and how far, and whether it
    /// could have walked straight to them.
    land: &'static str,
    goal: &'static str,
    stance: &'static str,
    foe: usize,
    away: f32,
    line: bool,
    /// Blows it gave and took meanwhile.
    gave: u32,
    took: u32,
    /// How it was walking as it began (`Bot::walking`).
    walking: String,
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    /// Seconds one of them had someone of another team by it; of those,
    /// seconds it was going nowhere of its own accord; and going nowhere
    /// held (lying flat or asleep, in a trap, driving a car, in the air of
    /// a slam or a grip).
    faced: f32,
    still: f32,
    held: f32,
    /// The seconds going nowhere, by what it was about, how it was
    /// fighting, and whether it could have walked straight at them.
    by: HashMap<(&'static str, &'static str, bool), f32>,
    /// And by what it stood on.
    on: HashMap<&'static str, f32>,
    stands: Vec<Stand>,
}

fn goal_name(goal: Goal) -> &'static str {
    match goal {
        Goal::Idle => "idle",
        Goal::Collect => "pad",
        Goal::Shop(_) => "shop",
        Goal::Lay(..) => "lay",
        Goal::Fetch(..) => "fetch",
        Goal::Defend => "defend",
        Goal::Guard => "guard",
        Goal::Retreat => "retreat",
        Goal::Raid(_) => "raid",
        Goal::Hunt => "hunt",
        Goal::Scout(_) => "scout",
    }
}

fn stance_name(stance: Option<Stance>) -> &'static str {
    match stance {
        None => "-",
        Some(Stance::Press) => "press",
        Some(Stance::Circle) => "circle",
        Some(Stance::Poke) => "poke",
        Some(Stance::Wait) => "wait",
        Some(Stance::Ambush) => "ambush",
        Some(Stance::Rush) => "rush",
    }
}

fn land_name(game: &Game, at: Vec2) -> &'static str {
    let grid = game.nav.grid();
    match grid.height(at).and_then(|_| grid.region(at)) {
        None if game.nav.on_plank(at) => "bridge",
        None => "air",
        Some(Region::Team(_)) => "team",
        Some(Region::Sapphire(_)) => "sapphire",
        Some(Region::Middle) => "middle",
        Some(Region::Core) => "core",
        Some(Region::Step(_)) => "step",
        Some(Region::Stone(_)) => "stone",
        Some(Region::Landing(_)) => "landing",
        Some(Region::Chain(_)) => "chain",
        Some(_) => "other",
    }
}

/// What is kept from frame to frame of one game.
pub(super) struct Watch {
    next: f32,
    /// Where each stood at its last [`LOOKS`] looks.
    spots: [std::collections::VecDeque<Vec2>; ARENA_SEATS],
    /// The stand each is in, if it is in one.
    stands: [Option<Stand>; ARENA_SEATS],
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(_game: &Game, _told: &mut Told) -> Self {
        Self { next: 0.0, spots: Default::default(), stands: Default::default() }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        let now = game.elapsed;
        if now < self.next {
            return;
        }
        let since = self.next - EVERY;
        self.next += EVERY;
        for seat in 0..ARENA_SEATS {
            let Some(bot) = game.squad.bot(seat) else {
                continue;
            };
            if !game.alive(seat) {
                self.spots[seat].clear();
                self.close(seat, now, told);
                continue;
            }
            let at3 = game.at[seat];
            let at = at3.xz();
            let spots = &mut self.spots[seat];
            spots.push_back(at);
            if spots.len() > LOOKS {
                spots.pop_front();
            }
            let nowhere = spots.len() == LOOKS && spots[0].distance(at) < NOWHERE;
            let foe = (0..ARENA_SEATS)
                .filter(|&other| arena_team(other) != arena_team(seat) && game.alive(other))
                .filter(|&other| (game.at[other].y - at3.y).abs() <= LEVEL)
                .map(|other| (other, game.at[other].xz().distance(at)))
                .filter(|(_, away)| *away <= NEAR)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            let Some((foe, away)) = foe else {
                self.close(seat, now, told);
                continue;
            };
            told.faced += EVERY;
            if !nowhere {
                self.close(seat, now, told);
                continue;
            }
            let held = game.down(seat).is_some()
                || game.snares.hold(seat).is_some()
                || game.rc_of(seat).is_some()
                || game.slamming(seat)
                || game.gripped(seat);
            if held {
                told.held += EVERY;
                self.close(seat, now, told);
                continue;
            }
            let line = game.nav.line(at, game.at[foe].xz());
            let (goal, stance, land) = (goal_name(bot.goal()), stance_name(bot.stance()), land_name(game, at));
            told.still += EVERY;
            *told.by.entry((goal, stance, line)).or_default() += EVERY;
            *told.on.entry(land).or_default() += EVERY;
            // Blows since the last look: its own on anyone, and anyone's
            // on it.
            let gave = (0..ARENA_SEATS).filter(|&other| game.last_hit[other].is_some_and(|(by, when, _)| by == seat && when > since)).count() as u32;
            let took = u32::from(game.last_hit[seat].is_some_and(|(_, when, _)| when > since));
            let stand = self.stands[seat].get_or_insert_with(|| Stand {
                seat,
                since: now - EVERY * (LOOKS - 1) as f32,
                lasted: 0.0,
                at,
                land,
                goal,
                stance,
                foe,
                away,
                line,
                gave: 0,
                took: 0,
                walking: bot.walking(),
            });
            stand.lasted = now - stand.since;
            stand.gave += gave;
            stand.took += took;
        }
    }

    /// The stand `seat` was in is over.
    fn close(&mut self, seat: usize, _now: f32, told: &mut Told) {
        if let Some(stand) = self.stands[seat].take()
            && stand.lasted >= TOLD_FROM
        {
            told.stands.push(stand);
        }
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        for seat in 0..ARENA_SEATS {
            self.close(seat, game.elapsed, told);
        }
    }
}

/// Says what came of it over `games`, each with its seed.
pub(super) fn tell(games: &[(u64, &Told)], map: ArenaMap) {
    let count = games.len().max(1) as f32;
    let sum = |of: &dyn Fn(&Told) -> f32| games.iter().map(|(_, told)| of(told)).sum::<f32>();
    let (faced, still, held) = (sum(&|told| told.faced), sum(&|told| told.still), sum(&|told| told.held));
    let stands: Vec<(u64, &Stand)> = games.iter().flat_map(|(seed, told)| told.stands.iter().map(|stand| (*seed, stand))).collect();
    let quiet = |stand: &Stand| stand.gave == 0 && stand.took == 0;
    let longer = |from: f32, until: f32, quiet_only: bool| {
        stands.iter().filter(|(_, stand)| (from..until).contains(&stand.lasted) && (!quiet_only || quiet(stand))).count() as f32 / count
    };
    println!(
        "standing about ({map:?}): someone of another team within {NEAR} m for {:.0} s a game, all eight together; going nowhere of its own accord {:.1}% of that ({:.0} s a game), held {:.1}%",
        faced / count,
        100.0 * still / faced.max(1.0),
        still / count,
        100.0 * held / faced.max(1.0),
    );
    println!(
        "  stands a game of 1.5-3 s {:.1} ({:.1} with no blow given or taken), 3-5 s {:.1} ({:.1}), 5-10 s {:.1} ({:.1}), longer {:.2} ({:.2}); seconds a game in stands with no blow {:.0}",
        longer(1.5, 3.0, false),
        longer(1.5, 3.0, true),
        longer(3.0, 5.0, false),
        longer(3.0, 5.0, true),
        longer(5.0, 10.0, false),
        longer(5.0, 10.0, true),
        longer(10.0, f32::INFINITY, false),
        longer(10.0, f32::INFINITY, true),
        stands.iter().filter(|(_, stand)| quiet(stand)).map(|(_, stand)| stand.lasted).sum::<f32>() / count,
    );
    let mut by: HashMap<(&'static str, &'static str, bool), f32> = HashMap::new();
    let mut on: HashMap<&'static str, f32> = HashMap::new();
    for (_, told) in games {
        for (key, seconds) in &told.by {
            *by.entry(*key).or_default() += seconds;
        }
        for (key, seconds) in &told.on {
            *on.entry(*key).or_default() += seconds;
        }
    }
    let mut by: Vec<_> = by.into_iter().collect();
    by.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!(
        "  going nowhere, seconds a game by what it was about, how it fought and whether it could walk straight at them: {}",
        by.iter()
            .take(14)
            .map(|((goal, stance, line), seconds)| format!("{goal}/{stance}/{} {:.1}", if *line { "straight" } else { "no way straight" }, seconds / count))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut on: Vec<_> = on.into_iter().collect();
    on.sort_by(|a, b| b.1.total_cmp(&a.1));
    println!("  and by what it stood on: {}", on.iter().map(|(land, seconds)| format!("{land} {:.1}", seconds / count)).collect::<Vec<_>>().join(", "));
    // The quiet stands by what they were, and the longest of them, to
    // follow.
    let mut kinds: HashMap<(&'static str, &'static str, bool, &'static str), (u32, f32)> = HashMap::new();
    for (_, stand) in stands.iter().filter(|(_, stand)| quiet(stand)) {
        let kind = kinds.entry((stand.goal, stand.stance, stand.line, stand.land)).or_default();
        kind.0 += 1;
        kind.1 += stand.lasted;
    }
    let mut kinds: Vec<_> = kinds.into_iter().collect();
    kinds.sort_by(|a, b| b.1.1.total_cmp(&a.1.1));
    println!(
        "  stands with no blow, by what they began as (how many a game, seconds a game): {}",
        kinds
            .iter()
            .take(16)
            .map(|((goal, stance, line, land), (many, seconds))| format!(
                "{goal}/{stance}/{}/{land} {:.2} {:.1}",
                if *line { "straight" } else { "no way" },
                *many as f32 / count,
                seconds / count
            ))
            .collect::<Vec<_>>()
            .join(", ")
    );
    if std::env::var_os("RT_STANDS").is_some() {
        let mut longest: Vec<&(u64, &Stand)> = stands.iter().filter(|(_, stand)| quiet(stand)).collect();
        longest.sort_by(|a, b| b.1.lasted.total_cmp(&a.1.lasted));
        for (seed, stand) in longest.iter().take(40) {
            println!(
                "    seed {seed} seat {} from {:.1} s for {:.1} s at ({:.1}, {:.1}) on {}: {}/{}, seat {} {:.1} m off, {}; {}",
                stand.seat,
                stand.since,
                stand.lasted,
                stand.at.x,
                stand.at.y,
                stand.land,
                stand.goal,
                stand.stance,
                stand.foe,
                stand.away,
                if stand.line { "a straight walk" } else { "no straight walk" },
                stand.walking,
            );
        }
    }
}

// ------------------------------------------------------------ whole flows

/// The seat the computer plays in the games below, and someone of another
/// team's, a person who stands where the test puts them and does nothing
/// (`lane_car`'s `alone`).
const BOT: usize = 1;
const FOE: usize = 0;

/// Somewhere a body can stand `far` metres from `from` with a straight
/// walk between the two, as near the way `toward` as there is one.
fn beside(game: &Game, from: Vec2, toward: Vec2, far: f32) -> Option<Vec2> {
    let ahead = toward.normalize_or_zero();
    (0..16)
        .map(|turn| {
            // Straight on, then a sixteenth of a turn to either side, and so on round.
            let side = if turn % 2 == 0 { 1.0 } else { -1.0 };
            let spin = side * ((turn + 1) / 2) as f32 * std::f32::consts::TAU / 16.0;
            from + Vec2::from_angle(spin).rotate(ahead) * far
        })
        .find(|at| game.nav.walkable_at(*at) && game.nav.line(from, *at))
}

/// The longest the computer's seat goes nowhere in a game played on for
/// `secs` or until `done`: seconds on end in which it has moved less than
/// [`NOWHERE`] in a second, alive; and how far from where it began it got.
fn longest_stand(game: &mut Game, secs: f32, mut done: impl FnMut(&Game) -> bool) -> (f32, f32, bool) {
    let began = game.at[BOT].xz();
    let mut spots: std::collections::VecDeque<Vec2> = std::collections::VecDeque::new();
    let (mut next, mut still, mut longest, mut furthest) = (0.0f32, 0.0f32, 0.0f32, 0.0f32);
    let from = game.elapsed;
    let ended = lane_car::play(game, secs, |game| {
        if !game.alive(BOT) {
            spots.clear();
            still = 0.0;
            return done(game);
        }
        let here = game.at[BOT].xz();
        furthest = furthest.max(here.distance(began));
        if game.elapsed - from >= next {
            next += EVERY;
            spots.push_back(here);
            if spots.len() > LOOKS {
                spots.pop_front();
            }
            if spots.len() == LOOKS && spots.iter().all(|spot| spot.distance(here) < NOWHERE) {
                still += EVERY;
                longest = longest.max(still);
                if std::env::var_os("RT_STANDS").is_some()
                    && let Some(bot) = game.squad.bot(BOT)
                {
                    println!(
                        "    {:.2} s: still {still:.2} s at {here}, {:.2} m from them at {} (their health {:.0}, its own {:.0}): {:?}/{:?}; {}",
                        game.elapsed - from,
                        here.distance(game.at[FOE].xz()),
                        game.at[FOE].xz(),
                        game.health[FOE],
                        game.health[BOT],
                        bot.goal(),
                        bot.stance(),
                        bot.walking()
                    );
                }
            } else {
                still = 0.0;
            }
        }
        done(game)
    });
    (longest, furthest, ended)
}

/// A computer's seat hurt on a piece of the land round the volcano's
/// crater that only a jump over the lava joins to its way home, someone
/// of another team by it: it goes home over the lava, and does not stand
/// where it is until its health is back (Hajun, 2026-12-15: "the bots
/// tend to stand still a lot during faceoff or pvp in a weird way";
/// `bots::RETREATS_BY_JUMPS`: with it off, every one of these stands for
/// the fourteen seconds).
#[test]
fn hurt_on_the_volcano_s_ring_a_bot_goes_home_over_the_lava() {
    let mut home_bound = 0;
    for seed in 1..=10u64 {
        let mut game = lane_car::alone(seed, ArenaMap::Volcano);
        let home = game.nav.heart(Region::Team(1));
        lane_car::bridge(&mut game, 0, Region::Team(1), Region::Landing(1));
        let rungs = lane_car::bridge(&mut game, 1, Region::Landing(1), Region::Middle);
        let ashore = *rungs.last().expect("a bridge in");
        assert!(game.nav.connected(home, ashore), "seed {seed}: the bridges in");
        // Over a channel from the piece the bridge comes ashore on.
        let hop = game
            .nav
            .hops()
            .iter()
            .flat_map(|hop| [*hop, hop.turned()])
            .find(|hop| {
                game.nav.connected(hop.a_in, home) && !game.nav.connected(hop.b_in, home) && game.nav.grid().region(hop.b_in) == Some(Region::Middle)
            })
            .expect("a channel beside the bridge's end");
        let onward = hop.b_in - hop.a_in;
        let stood = beside(&game, hop.b_in, onward, 4.0).expect("room on the piece");
        let foe = beside(&game, stood, onward, 5.0).expect("room for someone by it");
        lane_car::put_at(&mut game, BOT, stood);
        lane_car::put_at(&mut game, FOE, foe);
        game.health[BOT] = 0.2 * HEALTH;
        assert!(!game.nav.connected(stood, home), "seed {seed}: a walk home from the start");
        let (stand, furthest, over) = longest_stand(&mut game, 14.0, |game| game.alive(BOT) && game.nav.connected(game.at[BOT].xz(), home));
        println!("seed {seed}: over the lava toward home {over}, stood {stand:.2} s at the longest, got {furthest:.1} m from where it began");
        assert!(stand < 3.0, "seed {seed}: stood {stand} s with someone by it");
        if over {
            home_bound += 1;
        }
    }
    assert!(home_bound >= 8, "over the lava toward home in {home_bound} of 10");
}

/// And one hurt with no way home at all, on one of the town's smaller
/// islands with nothing bridged and someone of another team by it, is not
/// getting away: it does not stand there either, and mostly turns on
/// them (until 2026-12-15 it stood, hitting only whoever came within 2.6
/// m of it).
#[test]
fn hurt_with_no_way_home_a_bot_does_not_stand_by_whoever_is_on_it() {
    let mut turned = 0;
    for seed in 1..=10u64 {
        let mut game = lane_car::alone(seed, ArenaMap::Town);
        let stood = game.nav.heart(Region::Sapphire(1));
        let home = game.nav.heart(Region::Team(1));
        let foe = beside(&game, stood, -stood, 5.0).expect("room on the island");
        lane_car::put_at(&mut game, BOT, stood);
        lane_car::put_at(&mut game, FOE, foe);
        game.health[BOT] = 0.2 * HEALTH;
        assert!(!game.nav.connected(stood, home), "seed {seed}: a way home with nothing built");
        // Until it has hit them, or stepped off for home (as one with
        // no way there may: it is back on its island in four seconds).
        let (stand, furthest, done) = longest_stand(&mut game, 10.0, |game| game.health[FOE] < HEALTH || !game.alive(BOT));
        let hit = game.health[FOE] < HEALTH;
        println!("seed {seed}: stood {stand:.2} s at the longest, got {furthest:.1} m from where it began, hit them {hit}, alive {}", game.alive(BOT));
        assert!(stand < 3.0, "seed {seed}: stood {stand} s with someone by it");
        if done && hit {
            turned += 1;
        }
    }
    assert!(turned >= 7, "turned on whoever was by it in {turned} of 10");
}
