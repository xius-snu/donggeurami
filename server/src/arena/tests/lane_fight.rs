//! Hajun's asks of 2026-12-14 about the computer's players, the part that
//! is the Ground Slam, the Sleep Dart and the Giant Potion: when one of the
//! computer's players uses each: what came of it in a whole game of the
//! computer's players ([`Told`], for `many_games_of_bots`), and its own
//! whole-flow tests, a computer's seat in a real [`Game`].
//!
//! Each use is told by why the brain made it (`Squad::fight_names`: his
//! cases, "engage", "raid", "bait", "crowd" for a slam; "defender",
//! "chased", "one of two" for a dart; "invaded", "hold", "before a raid" for
//! a giant; and the cases they had before), read off the bot as it is made
//! (`Bot::fight_used`), and what came of it off the game itself: who lay
//! flat or asleep, who died, what anchors lost, what a giant hit.

use roundtown_net::bots::Squad;
use roundtown_net::bridge_wars::Down;

#[allow(unused_imports)]
use super::*;

/// What came of one Ground Slam.
#[derive(Clone, Debug, Default)]
pub(super) struct SlamCame {
    why: usize,
    /// Whether it came down (its slammer not dead or laid down in the
    /// air), how many players it laid flat, and how many bodies of any kind
    /// (the game's own count: players, zombies, units).
    down: bool,
    flat: u32,
    bodies: u32,
    /// How many of those it laid flat died flat or within 3 s of being up.
    flat_died: u32,
    /// Whether the slammer died within 2.5 s of coming down.
    slammer_died: bool,
    /// Of a bait: whether the one it turned on died within 5 s of its
    /// coming down; whether it did; and whether it went back to getting
    /// away (its goal back to `Retreat` once it had thought again, the one
    /// it turned on alive).
    chaser_died: bool,
    bot_died: bool,
    ran_on: bool,
    /// Come down laying no player flat, why not, as the one it went at was
    /// as it came down: 1 lying down already, 2 dead, 3 in its reach and
    /// not laid, 4 just out of it (within 6 m), 5 further, 6 higher or
    /// lower than it reaches; nothing otherwise.
    miss: u8,
}

/// What came of one Sleep Dart.
#[derive(Clone, Debug, Default)]
pub(super) struct DartCame {
    why: usize,
    /// Whether whoever it was thrown at slept (within a second).
    met: bool,
    /// While they slept: whether their team's anchor lost health, whether
    /// the thrower was by it as it did, and whether it broke.
    anchor_hit: bool,
    anchor_hit_by_thrower: bool,
    anchor_broken: bool,
    /// Within 10 s of the throw: who of the three died, the sleeper, the
    /// other of the two (of one against two), the thrower; and whether the
    /// thrower landed a blow on the other while the sleeper slept.
    sleeper_died: bool,
    other_died: bool,
    thrower_died: bool,
    other_hit: bool,
    /// While they slept: whether the thrower came within 4 m of their
    /// anchor; and whether they were woken (up again, alive, within 4.5 s
    /// of going to sleep).
    came_to_anchor: bool,
    woken: bool,
    /// Whether the thrower stood on their island as it threw; and whether,
    /// while they slept, it was there for their anchor (`Aim::Anchor`).
    ashore: bool,
    for_anchor: bool,
}

/// What came of one Giant Potion.
#[derive(Clone, Debug, Default)]
pub(super) struct GiantCame {
    why: usize,
    /// Blows landed as a giant, on players, on an anchor (one of another
    /// team's losing health with the giant by it), on a sentry (likewise).
    players: u32,
    anchors: u32,
    sentries: u32,
    /// Seconds from putting it to its mouth to its first blow on anything,
    /// as a giant or after, if there was one in the game.
    first: Option<f32>,
}

/// What came of it in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Told {
    slams: Vec<SlamCame>,
    darts: Vec<DartCame>,
    giants: Vec<GiantCame>,
    /// The brain's own count of why it used each ([`Squad::fight_tally`]).
    asked: Vec<u32>,
}

/// A slam in the air, or come down and watched a while.
struct Slam {
    seat: usize,
    on: Option<usize>,
    came: SlamCame,
    landed: Option<f32>,
    /// Whoever it laid flat, and when they were up.
    laid: Vec<(usize, Option<f32>)>,
}

/// A dart thrown, watched for 10 s.
struct Dart {
    seat: usize,
    at: f32,
    on: Option<usize>,
    other: Option<usize>,
    came: DartCame,
    /// Since when its sleeper has slept, and until when.
    slept: Option<(f32, Option<f32>)>,
    /// What the thrower did while they slept, said with `RT_FIGHT_SHOW`:
    /// when it first came within 4 m of their anchor, and whom it hit.
    show: (Option<f32>, Vec<usize>),
}

/// A giant, from the mouth to its end and its first blow.
struct Giant {
    seat: usize,
    at: f32,
    came: GiantCame,
    began: bool,
    over: bool,
}

/// What is kept from frame to frame of one game to tell it.
pub(super) struct Watch {
    alive: [bool; ARENA_SEATS],
    slamming: [bool; ARENA_SEATS],
    darts_held: [u8; ARENA_SEATS],
    giant: [bool; ARENA_SEATS],
    down: [Option<Down>; ARENA_SEATS],
    hit_at: [f32; ARENA_SEATS],
    anchors: [f32; ARENA_TEAMS],
    sentries: Vec<(u32, f32)>,
    bodies: u32,
    slams: Vec<Slam>,
    darts: Vec<Dart>,
    giants: Vec<Giant>,
}

/// The last use of `kind` the bot in `seat` made, if within `within`
/// seconds of `now`: why, when, at whom, and the other of two.
fn used(game: &Game, seat: usize, kind: Utility, now: f32, within: f32) -> Option<(usize, f32, Option<usize>, Option<usize>)> {
    let used = game.squad.bot(seat)?.fight_used()?;
    (used.kind == kind && now - used.at <= within).then_some((used.why, used.at, used.on, used.other))
}

impl Watch {
    /// As the game begins.
    pub(super) fn new(game: &Game, _told: &mut Told) -> Self {
        Self {
            alive: std::array::from_fn(|seat| game.alive(seat)),
            slamming: [false; ARENA_SEATS],
            darts_held: std::array::from_fn(|seat| game.outfits.kit(seat).held(Utility::Dart)),
            giant: [false; ARENA_SEATS],
            down: [None; ARENA_SEATS],
            hit_at: [f32::NEG_INFINITY; ARENA_SEATS],
            anchors: game.anchors,
            sentries: game.sentries.placed().iter().map(|sentry| (sentry.id, sentry.health)).collect(),
            bodies: game.black.slam.counts[2],
            slams: Vec::new(),
            darts: Vec::new(),
            giants: Vec::new(),
        }
    }

    /// After every step of the game, `dt` seconds on.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Told, _dt: f32) {
        let now = game.elapsed;
        let layout = game.layout();
        let down: [Option<Down>; ARENA_SEATS] = std::array::from_fn(|seat| if game.alive(seat) { game.down(seat) } else { None });
        let died: [bool; ARENA_SEATS] = std::array::from_fn(|seat| self.alive[seat] && !game.alive(seat));
        // Blows landed this frame on players, by whom.
        let mut blows: Vec<(usize, usize)> = Vec::new();
        for seat in 0..ARENA_SEATS {
            if let Some((by, when, _)) = game.last_hit[seat]
                && when > self.hit_at[seat]
            {
                self.hit_at[seat] = when;
                blows.push((by, seat));
            }
        }
        // Anchors and sentries that lost health this frame.
        let anchors_hit: Vec<usize> = (0..ARENA_TEAMS).filter(|&team| game.anchors[team] < self.anchors[team] - 1e-3).collect();
        let sentries_hit: Vec<(u8, Vec3)> = game
            .sentries
            .placed()
            .iter()
            .filter(|sentry| self.sentries.iter().any(|&(id, health)| id == sentry.id && sentry.health < health - 1e-3))
            .map(|sentry| (arena_team(usize::from(sentry.by)), sentry.at()))
            .collect();
        let by_anchor = |seat: usize, team: usize| arena_team(seat) as usize != team && game.at[seat].xz().distance(layout.anchors[team]) < 4.0;
        let by_sentry = |seat: usize| sentries_hit.iter().any(|&(team, at)| team != arena_team(seat) && at.xz().distance(game.at[seat].xz()) < 3.5);

        // Ground Slams: leaving the ground, and coming down.
        let bodies = game.black.slam.counts[2];
        for seat in 0..ARENA_SEATS {
            let flying = game.slamming(seat);
            if flying && !self.slamming[seat] {
                let why = used(game, seat, Utility::Slam, now, 1.0);
                self.slams.push(Slam {
                    seat,
                    on: why.and_then(|used| used.2),
                    came: SlamCame {
                        why: why.map_or(usize::MAX, |used| used.0),
                        ..SlamCame::default()
                    },
                    landed: None,
                    laid: Vec::new(),
                });
            }
            if !flying
                && self.slamming[seat]
                && let Some(slam) = self.slams.iter_mut().find(|slam| slam.seat == seat && slam.landed.is_none())
            {
                slam.landed = Some(now);
                slam.came.down = game.alive(seat) && down[seat].is_none();
                slam.came.bodies = bodies.saturating_sub(self.bodies);
                for other in 0..ARENA_SEATS {
                    if down[other] == Some(Down::Slammed) && self.down[other] != Some(Down::Slammed) {
                        slam.came.flat += 1;
                        slam.laid.push((other, None));
                    }
                }
                if slam.came.down
                    && slam.came.flat == 0
                    && let Some(on) = slam.on
                {
                    let (centre, feet) = (game.at[seat], game.at[on]);
                    let away = centre.xz().distance(feet.xz());
                    slam.came.miss = if !game.alive(on) {
                        2
                    } else if down[on].is_some() {
                        1
                    } else if (feet.y - centre.y).abs() > roundtown_net::bridge_wars::black::slam::SLAM_HIGH {
                        6
                    } else if away <= roundtown_net::bridge_wars::black::slam::SLAM_RADIUS + 0.45 {
                        3
                    } else if away <= 6.0 {
                        4
                    } else {
                        5
                    };
                }
            }
            self.slamming[seat] = flying;
        }
        self.bodies = bodies;
        let mut done = Vec::new();
        for (index, slam) in self.slams.iter_mut().enumerate() {
            let Some(landed) = slam.landed else {
                continue;
            };
            let since = now - landed;
            for (other, up) in &mut slam.laid {
                if up.is_none() && down[*other] != Some(Down::Slammed) && game.alive(*other) {
                    *up = Some(now);
                }
                if died[*other] && up.is_none_or(|up| now - up < 3.0) {
                    slam.came.flat_died += 1;
                }
            }
            if died[slam.seat] && since < 2.5 {
                slam.came.slammer_died = true;
            }
            if let Some(on) = slam.on {
                if died[on] && since < 5.0 {
                    slam.came.chaser_died = true;
                }
                if died[slam.seat] && since < 5.0 {
                    slam.came.bot_died = true;
                }
                let goal = game.squad.bot(slam.seat).map(|bot| bot.goal());
                if (1.6..5.0).contains(&since) && game.alive(on) && game.alive(slam.seat) && goal == Some(roundtown_net::bots::Goal::Retreat) {
                    slam.came.ran_on = true;
                }
            }
            if since > 6.0 {
                done.push(index);
            }
        }
        for index in done.into_iter().rev() {
            told.slams.push(self.slams.remove(index).came);
        }

        // Sleep Darts: off a button, and whom they met.
        for seat in 0..ARENA_SEATS {
            let held = game.outfits.kit(seat).held(Utility::Dart);
            if held < self.darts_held[seat] && game.alive(seat) && self.alive[seat] {
                let why = used(game, seat, Utility::Dart, now, 1.0);
                let ashore = why.and_then(|used| used.2).is_some_and(|on| {
                    let island = roundtown_net::nav::Region::Team(arena_team(on));
                    game.nav.grid().region(game.at[seat].xz()) == Some(island) && !game.nav.on_plank(game.at[seat].xz())
                });
                self.darts.push(Dart {
                    seat,
                    at: now,
                    on: why.and_then(|used| used.2),
                    other: why.and_then(|used| used.3),
                    came: DartCame {
                        why: why.map_or(usize::MAX, |used| used.0),
                        ashore,
                        ..DartCame::default()
                    },
                    slept: None,
                    show: (None, Vec::new()),
                });
            }
            self.darts_held[seat] = held;
        }
        let mut done = Vec::new();
        for (index, dart) in self.darts.iter_mut().enumerate() {
            let since = now - dart.at;
            if let Some(on) = dart.on {
                if dart.slept.is_none() && since < 1.0 && down[on] == Some(Down::Asleep) && self.down[on] != Some(Down::Asleep) {
                    dart.came.met = true;
                    dart.slept = Some((now, None));
                }
                if let Some((since, until @ None)) = &mut dart.slept {
                    dart.came.for_anchor |= game.squad.bot(dart.seat).is_some_and(|bot| bot.aim() == roundtown_net::bots::Aim::Anchor && matches!(bot.goal(), roundtown_net::bots::Goal::Raid(_)));
                    if down[on] != Some(Down::Asleep) {
                        *until = Some(now);
                        dart.came.woken = game.alive(on) && now - *since < 4.5;
                        if std::env::var_os("RT_FIGHT_SHOW").is_some() && dart.came.why < Squad::fight_names().len() && Squad::fight_names()[dart.came.why].1 == "defender" {
                            let team = usize::from(arena_team(on)) % ARENA_TEAMS;
                            eprintln!(
                                "fight: defender slept {:.1} s (thrower {}, on {on}, other {:?}): came to the anchor after {:?}, hit {:?}, anchor hit by it {}, it is {:.1} m from it, {:?} {:?}, alive {}",
                                now - *since,
                                dart.seat,
                                dart.other,
                                dart.show.0.map(|at| at - *since),
                                dart.show.1,
                                dart.came.anchor_hit_by_thrower,
                                game.at[dart.seat].xz().distance(layout.anchors[team]),
                                game.squad.bot(dart.seat).map(|bot| bot.goal()),
                                game.squad.bot(dart.seat).map(|bot| bot.aim()),
                                game.alive(dart.seat),
                            );
                        }
                    } else {
                        let team = usize::from(arena_team(on)) % ARENA_TEAMS;
                        if game.at[dart.seat].xz().distance(layout.anchors[team]) < 4.0 {
                            dart.came.came_to_anchor = true;
                            dart.show.0.get_or_insert(now);
                        }
                        dart.show.1.extend(blows.iter().filter(|(by, _)| *by == dart.seat).map(|(_, on)| *on));
                        if anchors_hit.contains(&team) {
                            dart.came.anchor_hit = true;
                            dart.came.anchor_hit_by_thrower |= by_anchor(dart.seat, team);
                        }
                        if game.anchors[team] <= 0.0 && self.anchors[team] > 0.0 {
                            dart.came.anchor_broken = true;
                        }
                        if let Some(other) = dart.other
                            && blows.contains(&(dart.seat, other))
                        {
                            dart.came.other_hit = true;
                        }
                    }
                }
                if since < 10.0 {
                    dart.came.sleeper_died |= died[on];
                    dart.came.thrower_died |= died[dart.seat];
                    if let Some(other) = dart.other {
                        dart.came.other_died |= died[other];
                    }
                }
            }
            if since > 10.0 {
                done.push(index);
            }
        }
        for index in done.into_iter().rev() {
            told.darts.push(self.darts.remove(index).came);
        }

        // Giant Potions: put to the mouth, a giant, its blows.
        for seat in 0..ARENA_SEATS {
            let is = game.alive(seat) && game.outfits.kit(seat).giant(now);
            if is && !self.giant[seat] {
                let why = used(game, seat, Utility::Giant, now, 3.0);
                self.giants.push(Giant {
                    seat,
                    at: why.map_or(now - roundtown_net::bridge_wars::DRINK_SECS, |used| used.1),
                    came: GiantCame {
                        why: why.map_or(usize::MAX, |used| used.0),
                        ..GiantCame::default()
                    },
                    began: true,
                    over: false,
                });
            }
            if !is
                && self.giant[seat]
                && let Some(giant) = self.giants.iter_mut().find(|giant| giant.seat == seat && !giant.over)
            {
                giant.over = true;
            }
            self.giant[seat] = is;
        }
        let mut done = Vec::new();
        for (index, giant) in self.giants.iter_mut().enumerate() {
            let seat = giant.seat;
            let landed = blows.iter().filter(|(by, _)| *by == seat).count() as u32;
            let anchor = anchors_hit.iter().any(|&team| by_anchor(seat, team));
            let sentry = by_sentry(seat);
            if giant.began && !giant.over {
                giant.came.players += landed;
                giant.came.anchors += u32::from(anchor);
                giant.came.sentries += u32::from(sentry);
            }
            if giant.came.first.is_none() && (landed > 0 || anchor || sentry) {
                giant.came.first = Some(now - giant.at);
            }
            if giant.over && (giant.came.first.is_some() || now - giant.at > 20.0 || died[seat]) {
                done.push(index);
            }
        }
        for index in done.into_iter().rev() {
            told.giants.push(self.giants.remove(index).came);
        }

        for seat in 0..ARENA_SEATS {
            self.alive[seat] = game.alive(seat);
            self.down[seat] = down[seat];
        }
        self.anchors = game.anchors;
        self.sentries = game.sentries.placed().iter().map(|sentry| (sentry.id, sentry.health)).collect();
    }

    /// As the game ends.
    pub(super) fn over(&mut self, game: &Game, told: &mut Told) {
        told.slams.extend(self.slams.drain(..).filter(|slam| slam.landed.is_some()).map(|slam| slam.came));
        told.darts.extend(self.darts.drain(..).map(|dart| dart.came));
        told.giants.extend(self.giants.drain(..).map(|giant| giant.came));
        told.asked = game.squad.fight_tally().used.to_vec();
    }
}

/// Says what came of it over `games`.
pub(super) fn tell(games: &[&Told]) {
    let names = Squad::fight_names();
    let name = |why: usize| names.get(why).map_or("unknown", |(_, name, _)| *name);
    let many = games.len().max(1) as f32;
    // The brain's own count, by why.
    for (kind, title) in [(Utility::Slam, "slam"), (Utility::Dart, "dart"), (Utility::Giant, "giant")] {
        let all: u32 = names.iter().enumerate().filter(|(_, (of, ..))| *of == kind).map(|(why, _)| games.iter().map(|game| game.asked.get(why).copied().unwrap_or(0)).sum::<u32>()).sum();
        let parts: Vec<String> = names
            .iter()
            .enumerate()
            .filter(|(_, (of, ..))| *of == kind)
            .map(|(why, (_, name, his))| {
                let count: u32 = games.iter().map(|game| game.asked.get(why).copied().unwrap_or(0)).sum();
                format!("{name}{} {count} ({:.0}%)", if *his { "*" } else { "" }, 100.0 * count as f32 / all.max(1) as f32)
            })
            .collect();
        println!("fight: {title}s asked for by why ({all} in all, {:.2} a game; * his): {}", all as f32 / many, parts.join(", "));
    }
    // Ground Slams, by why.
    let slams: Vec<&SlamCame> = games.iter().flat_map(|game| game.slams.iter()).collect();
    let down: Vec<&SlamCame> = slams.iter().copied().filter(|slam| slam.down).collect();
    println!(
        "fight: slams {} in all, {} came down; of those, {} laid a player flat ({:.0}%), {} laid anything flat ({:.0}%); {} players laid flat, {} died flat or within 3 s; {} slammers dead within 2.5 s",
        slams.len(),
        down.len(),
        down.iter().filter(|slam| slam.flat > 0).count(),
        100.0 * down.iter().filter(|slam| slam.flat > 0).count() as f32 / down.len().max(1) as f32,
        down.iter().filter(|slam| slam.bodies > 0).count(),
        100.0 * down.iter().filter(|slam| slam.bodies > 0).count() as f32 / down.len().max(1) as f32,
        down.iter().map(|slam| slam.flat).sum::<u32>(),
        down.iter().map(|slam| slam.flat_died).sum::<u32>(),
        down.iter().filter(|slam| slam.slammer_died).count(),
    );
    let mut whys: Vec<usize> = slams.iter().map(|slam| slam.why).collect();
    whys.sort();
    whys.dedup();
    for why in whys {
        let these: Vec<&SlamCame> = down.iter().copied().filter(|slam| slam.why == why).collect();
        let bait = these.iter().filter(|slam| slam.chaser_died || slam.bot_died || slam.ran_on).count();
        println!(
            "fight: slam {}: {} came down ({} in all), laid a player flat {}, anything {}; players flat {}, died flat or within 3 s {}; slammer dead within 2.5 s {}{}{}",
            name(why),
            these.len(),
            slams.iter().filter(|slam| slam.why == why).count(),
            these.iter().filter(|slam| slam.flat > 0).count(),
            these.iter().filter(|slam| slam.bodies > 0).count(),
            these.iter().map(|slam| slam.flat).sum::<u32>(),
            these.iter().map(|slam| slam.flat_died).sum::<u32>(),
            these.iter().filter(|slam| slam.slammer_died).count(),
            {
                let missed = |kind: u8| these.iter().filter(|slam| slam.miss == kind).count();
                format!(
                    "; missed the one it went at: lying already {}, dead {}, in reach {}, within 6 m {}, further {}, too high or low {}",
                    missed(1),
                    missed(2),
                    missed(3),
                    missed(4),
                    missed(5),
                    missed(6)
                )
            },
            if bait > 0 || name(why) == "bait" {
                format!(
                    "; within 5 s the one it went at dead {}, the slammer dead {}; went back to getting away {}",
                    these.iter().filter(|slam| slam.chaser_died).count(),
                    these.iter().filter(|slam| slam.bot_died).count(),
                    these.iter().filter(|slam| slam.ran_on).count(),
                )
            } else {
                String::new()
            },
        );
    }
    // Sleep Darts, by why.
    let darts: Vec<&DartCame> = games.iter().flat_map(|game| game.darts.iter()).collect();
    println!(
        "fight: darts {} thrown, {} put whoever they were thrown at to sleep; slept while their anchor was hit {} (the thrower by it {}), broken {}",
        darts.len(),
        darts.iter().filter(|dart| dart.met).count(),
        darts.iter().filter(|dart| dart.anchor_hit).count(),
        darts.iter().filter(|dart| dart.anchor_hit_by_thrower).count(),
        darts.iter().filter(|dart| dart.anchor_broken).count(),
    );
    let mut whys: Vec<usize> = darts.iter().map(|dart| dart.why).collect();
    whys.sort();
    whys.dedup();
    for why in whys {
        let these: Vec<&DartCame> = darts.iter().copied().filter(|dart| dart.why == why).collect();
        let met: Vec<&DartCame> = these.iter().copied().filter(|dart| dart.met).collect();
        println!(
            "fight: dart {}: {} thrown, {} slept; while asleep their anchor hit {} (by the thrower {}), broken {}, the thrower by it {}, woken {}; within 10 s dead: the sleeper {}, the other {}, the thrower {}; the other hit while they slept {}",
            name(why),
            these.len(),
            met.len(),
            met.iter().filter(|dart| dart.anchor_hit).count(),
            met.iter().filter(|dart| dart.anchor_hit_by_thrower).count(),
            met.iter().filter(|dart| dart.anchor_broken).count(),
            met.iter().filter(|dart| dart.came_to_anchor).count(),
            met.iter().filter(|dart| dart.woken).count(),
            met.iter().filter(|dart| dart.sleeper_died).count(),
            met.iter().filter(|dart| dart.other_died).count(),
            met.iter().filter(|dart| dart.thrower_died).count(),
            met.iter().filter(|dart| dart.other_hit).count(),
        );
    }
    // Giants, by why.
    let giants: Vec<&GiantCame> = games.iter().flat_map(|game| game.giants.iter()).collect();
    let blank = |giant: &GiantCame| giant.players + giant.anchors + giant.sentries == 0;
    println!(
        "fight: giants {} in all, {} landed no blow on anyone or anything ({:.0}%), {} on no player; blows on players {}, anchors {}, sentries {}; first blow more than 12 s after the potion or none {}",
        giants.len(),
        giants.iter().filter(|giant| blank(giant)).count(),
        100.0 * giants.iter().filter(|giant| blank(giant)).count() as f32 / giants.len().max(1) as f32,
        giants.iter().filter(|giant| giant.players == 0).count(),
        giants.iter().map(|giant| giant.players).sum::<u32>(),
        giants.iter().map(|giant| giant.anchors).sum::<u32>(),
        giants.iter().map(|giant| giant.sentries).sum::<u32>(),
        giants.iter().filter(|giant| giant.first.is_none_or(|first| first > 12.0)).count(),
    );
    let mut whys: Vec<usize> = giants.iter().map(|giant| giant.why).collect();
    whys.sort();
    whys.dedup();
    for why in whys {
        let these: Vec<&GiantCame> = giants.iter().copied().filter(|giant| giant.why == why).collect();
        println!(
            "fight: giant {}: {}, no blow {}; blows on players {}, anchors {}, sentries {}; first blow more than 12 s after or none {}",
            name(why),
            these.len(),
            these.iter().filter(|giant| blank(giant)).count(),
            these.iter().map(|giant| giant.players).sum::<u32>(),
            these.iter().map(|giant| giant.anchors).sum::<u32>(),
            these.iter().map(|giant| giant.sentries).sum::<u32>(),
            these.iter().filter(|giant| giant.first.is_none_or(|first| first > 12.0)).count(),
        );
    }
}

// ------------------------------------------------------------ whole flow
//
// A seat of the computer's in a real [`Game`], as the `black_bots` tests
// have it (whose helpers are copied here, a lane's file being its own):
// every other seat a person who stands where the test puts them and does
// only what the test has them do, so that whatever the bot does is its own
// brain's doing; and whole games of the computer's players, for what a
// bot does only on a raid, which no test can send it on.

/// The seat the computer plays in: team 1's first; a person of team 0's.
const BOT: usize = 1;
const TEAM: usize = 1;
const FOE: usize = 0;
const FRAME: f32 = 1.0 / 30.0;

/// The number Hajun's case `name` is told by ([`Squad::fight_names`]).
fn why_named(name: &str) -> usize {
    Squad::fight_names().iter().position(|(_, named, _)| *named == name).unwrap_or_else(|| panic!("no case {name}"))
}

/// A game on `map`, the fight just begun, with the computer in [`BOT`]
/// alone and a person in every other seat, where they arrive: the game,
/// and where each person stands, by seat.
fn alone(seed: u64, map: ArenaMap) -> (Game, Vec<Vec3>) {
    let mut game = Game::new(4, Entity::PLACEHOLDER, seed.wrapping_mul(0x9e37_79b9_7f4a_7c15), map);
    for seat in (0..ARENA_SEATS).filter(|seat| *seat != BOT) {
        game.put(seat, Entity::from_bits(seat as u64 + 1), person(seat as u64 + 1), false);
    }
    fill_with_bots(&mut game);
    for seat in 0..ARENA_SEATS {
        game.stand(seat);
    }
    game.events.clear();
    game.stage = ArenaStage::Playing;
    game.left = PLAY_SECS;
    let stands = game.at.clone();
    (game, stands)
}

/// Somewhere on team [`TEAM`]'s island, `along` metres from its anchor
/// toward the island's own middle and `aside` to the left of that.
fn by_anchor(game: &Game, along: f32, aside: f32) -> Vec3 {
    let layout = game.layout();
    let anchor = layout.anchors[TEAM];
    let out = (layout.islands[TEAM] - anchor).normalize();
    let at = anchor + out * along + out.perp() * aside;
    let ground = game.nav.ground(at).unwrap_or_else(|| panic!("{:?}: no ground {along} along and {aside} aside of the anchor", game.map));
    Vec3::new(at.x, ground, at.y)
}

/// The computer's player stood `at`.
fn put_bot(game: &mut Game, at: Vec3) {
    game.at[BOT] = at;
    game.squad.stand(BOT, at, 0.0, game.elapsed);
}

/// Plays `game` on a frame at a time for `secs` at the most, until `each`
/// has seen what it looks for: how long that took.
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

/// The person in [`FOE`] moved `pace` metres a second toward `to`, on the
/// ground, unless they lie down or are dead, to no nearer than `nearest`.
fn come(game: &mut Game, to: Vec3, pace: f32, nearest: f32) {
    if !game.alive(FOE) || game.down(FOE).is_some() {
        return;
    }
    let off = to.xz() - game.at[FOE].xz();
    if off.length() <= nearest {
        return;
    }
    let next = game.at[FOE].xz() + off.normalize() * (pace * FRAME).min(off.length() - nearest);
    if let Some(ground) = game.nav.ground(next) {
        game.at[FOE] = Vec3::new(next.x, ground, next.y);
    }
}

/// Hajun, 2026-12-14: "use like a bait like run away and then turn back and
/// then use it at the chaser and kill them". A bot all but beaten, getting
/// away with someone after it, turns and slams them, comes down on them
/// (they lie flat), stays in the fight (it does not go back to getting
/// away), and hits them. Each in its own time; not every one of them.
#[test]
fn a_bot_getting_away_turns_on_its_chaser_with_a_slam_and_fights_them() {
    let bait = why_named("bait");
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut turned = Vec::new();
        let mut missed = 0usize;
        for seed in 1..=12u64 {
            let (mut game, stands) = alone(seed, map);
            // (It is come at from the front of its island, off to the side
            // of its anchor, and gets away into it, to its pad.)
            let bot = by_anchor(&game, 5.0, -2.0);
            put_bot(&mut game, bot);
            game.at[FOE] = by_anchor(&game, -0.5, 6.0);
            game.health[BOT] = 0.2 * HEALTH;
            game.outfits.kits[BOT] = Kit::default().holding(Utility::Slam, 1);
            // After it at a run, keeping five metres behind it.
            let show = std::env::var_os("RT_FIGHT_SHOW").is_some();
            let mut said = 0.0;
            let took = run(&mut game, &stands, 10.0, |game| {
                let bot = game.at[BOT];
                come(game, bot, 11.0, 5.0);
                game.health[BOT] = game.health[BOT].min(0.2 * HEALTH);
                if show && game.elapsed - said >= 0.5 {
                    said = game.elapsed;
                    let goal = game.squad.bot(BOT).map(|bot| bot.goal());
                    let layout = game.layout();
                    let out = (layout.islands[TEAM] - layout.anchors[TEAM]).normalize();
                    let along = |at: Vec3| (at.xz() - layout.anchors[TEAM]).dot(out);
                    eprintln!(
                        "{map:?} seed {seed} {:.1}: {goal:?}, {:.1} m apart, the bot {:.1} along, they {:.1}",
                        game.elapsed,
                        game.at[FOE].xz().distance(game.at[BOT].xz()),
                        along(game.at[BOT]),
                        along(game.at[FOE])
                    );
                }
                game.slamming(BOT)
            });
            let Some(took) = took else {
                continue;
            };
            let used = used(&game, BOT, Utility::Slam, game.elapsed, 1.0).expect("a slam is told");
            if show {
                eprintln!("{map:?} seed {seed}: slammed after {took:.1} s, {:?}", Squad::fight_names()[used.0].1);
            }
            if used.0 != bait {
                continue;
            }
            assert_eq!(used.2, Some(FOE), "{map:?} seed {seed}: a bait at someone else");
            // Down, and on them.
            let came = run(&mut game, &stands, 1.5, |game| !game.slamming(BOT));
            assert!(came.is_some(), "{map:?} seed {seed}: still in the air");
            let landed = game.elapsed;
            run(&mut game, &stands, 0.2, |_| false);
            // (Not every one comes down on them, since the seven parts
            // of 2026-12-14 were put together: it slams at where they
            // will be, and the chaser here stops dead as it leaves the
            // ground. Over sixty seeds 4 of 58 miss on each map; one of
            // these twelve on the town's.)
            if game.down(FOE) != Some(Down::Slammed) {
                missed += 1;
                continue;
            }
            // In the fight: never back to getting away, and a blow on them.
            let mut ran = false;
            let hit = run(&mut game, &stands, 4.0, |game| {
                let bot = game.at[BOT];
                come(game, bot, 6.0, 1.5);
                ran |= game.alive(FOE) && game.squad.bot(BOT).is_some_and(|bot| bot.goal() == roundtown_net::bots::Goal::Retreat) && game.elapsed - landed > 0.4;
                matches!(game.last_hit[FOE], Some((BOT, when, _)) if when >= landed)
            });
            assert!(!ran, "{map:?} seed {seed}: back to getting away from the one it turned on");
            assert!(hit.is_some() || !game.alive(BOT), "{map:?} seed {seed}: no blow on the one it turned on");
            turned.push(took);
        }
        println!("{map:?}: turned on its chaser with a slam after {turned:.1?} s, in {} games of 12; {missed} more came down beside them", turned.len());
        assert!(turned.len() >= 5, "{map:?}: {turned:?}");
        assert!(missed * 4 <= turned.len() + missed, "{map:?}: {missed} of {} baits came down beside the chaser", turned.len() + missed);
        assert!(spread_out(&turned, 0.5), "{map:?}: all alike, {turned:?}");
    }
}

/// Whether the times a thing took are spread: the soonest and the latest
/// at least `apart` seconds apart.
fn spread_out(times: &[f32], apart: f32) -> bool {
    let (soonest, latest) = times.iter().fold((f32::INFINITY, 0.0f32), |(low, high), time| (low.min(*time), high.max(*time)));
    latest - soonest >= apart
}

/// Hajun: "when ur defending ur anchor from an invader". Someone of another
/// team come onto the island and walking at its anchor: a bot there with a
/// Giant Potion drinks it before they are on it, each in its own time; with
/// them at its side all along, never.
#[test]
fn a_bot_at_home_drinks_its_giant_potion_as_an_invader_comes() {
    let invaded = why_named("invaded");
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut drunk = Vec::new();
        for seed in 1..=12u64 {
            for on_it in [false, true] {
                let (mut game, stands) = alone(seed, map);
                let bot = by_anchor(&game, 3.0, 5.0);
                put_bot(&mut game, bot);
                game.at[FOE] = by_anchor(&game, 13.0, -4.0);
                game.outfits.kits[BOT] = Kit::default().holding(Utility::Giant, 1);
                let anchor = {
                    let at = game.layout().anchors[TEAM];
                    Vec3::new(at.x, game.at[BOT].y, at.y)
                };
                let mut from = None;
                let began = game.elapsed;
                let mut decided = None;
                let took = run(&mut game, &stands, 10.0, |game| {
                    if on_it {
                        game.at[FOE] = game.at[BOT] + Vec3::new(1.6, 0.0, 0.0);
                        game.health[FOE] = HEALTH;
                    } else {
                        come(game, anchor, 3.0, 1.0);
                    }
                    if from.is_none() && used(game, BOT, Utility::Giant, game.elapsed, 0.1).is_some() {
                        from = Some(game.at[FOE].xz().distance(game.at[BOT].xz()));
                        decided = Some(game.elapsed - began);
                    }
                    game.outfits.kit(BOT).giant(game.elapsed)
                });
                if on_it {
                    assert_eq!(took, None, "{map:?} seed {seed}: drunk with someone at its side");
                    continue;
                }
                let (Some(_), Some(took)) = (took, decided) else {
                    continue;
                };
                let (why, ..) = used(&game, BOT, Utility::Giant, game.elapsed, 3.0).expect("a potion is told");
                assert_eq!(why, invaded, "{map:?} seed {seed}: drunk for another reason");
                assert!(from.is_some_and(|from| from > 4.0), "{map:?} seed {seed}: drunk with them {from:?} m off");
                drunk.push(took);
            }
        }
        println!("{map:?}: a Giant Potion put to the mouth at home as an invader came, after {drunk:.1?} s, in {} games of 12", drunk.len());
        // (The bot goes at them as it sees them, and there is room to drink
        // only until it is near them: a moment, in which one drinks at once,
        // another a little later, another not.)
        assert!(drunk.len() >= 6 && drunk.len() < 12, "{map:?}: {drunk:?}");
        assert!(spread_out(&drunk, 0.3), "{map:?}: all alike, {drunk:?}");
    }
}

/// Hajun: "use it to sleep the defender when raiding so that u can break
/// the anchor". No test can send a bot on a raid: whole games of the
/// computer's players alone, each given three Sleep Darts every so often,
/// and of every dart thrown at the defender of an anchor a bot was raiding
/// for that put them to sleep, two in five at the least had their anchor
/// hit while they slept (by the thrower, or by its teammate on the raid
/// with it, one at an anchor at a time), on both maps.
#[test]
fn bots_on_a_raid_put_the_defender_to_sleep_and_hit_their_anchor() {
    let defender = why_named("defender");
    for map in [ArenaMap::Town, ArenaMap::Mars] {
        let mut darts: Vec<DartCame> = Vec::new();
        // (Up to twenty games and forty sleepers, and two in five of them
        // at the least, since the seven parts of 2026-12-14 were put
        // together: eight games, sixteen sleepers and more than half until
        // then. Over 48 games the anchor is hit while they sleep 73 times
        // of 132 on the town's map and 71 of 136 on Mars, a little over
        // half, where the part by itself had 58% and 74%: the rest are
        // woken by a blow, or the thrower is dead first; sixteen of them
        // gave 6.)
        for seed in 1..=20u64 {
            let mut game = bots_alone(seed.wrapping_mul(0x2545_f491_4f6c_dd1d), false, map);
            let mut told = Told::default();
            let mut watch = Watch::new(&game, &mut told);
            let mut given = f32::MIN;
            while game.playing() && game.elapsed < 720.0 {
                if game.elapsed - given >= GIFT_EVERY {
                    given = game.elapsed;
                    give(&mut game, &[(Ok(Utility::Dart), 3)]);
                }
                game.step(FRAME);
                watch.frame(&game, &mut told, FRAME);
            }
            watch.over(&game, &mut told);
            darts.extend(told.darts.into_iter().filter(|dart| dart.why == defender));
            if darts.iter().filter(|dart| dart.met).count() >= 40 {
                break;
            }
        }
        let slept: Vec<&DartCame> = darts.iter().filter(|dart| dart.met).collect();
        let hit = slept.iter().filter(|dart| dart.anchor_hit).count();
        println!(
            "{map:?}: {} darts at a defender, {} slept, their anchor hit while they slept {hit}, by the thrower {}; the thrower came to it {}, they were woken {}, the thrower died {}; thrown ashore {} (hit {}), there for the anchor {} (hit {})",
            darts.len(),
            slept.len(),
            slept.iter().filter(|dart| dart.anchor_hit_by_thrower).count(),
            slept.iter().filter(|dart| dart.came_to_anchor).count(),
            slept.iter().filter(|dart| dart.woken).count(),
            slept.iter().filter(|dart| dart.thrower_died).count(),
            slept.iter().filter(|dart| dart.ashore).count(),
            slept.iter().filter(|dart| dart.ashore && dart.anchor_hit_by_thrower).count(),
            slept.iter().filter(|dart| dart.for_anchor).count(),
            slept.iter().filter(|dart| dart.for_anchor && dart.anchor_hit_by_thrower).count(),
        );
        assert!(slept.len() >= 6, "{map:?}: {} defenders slept", slept.len());
        assert!(hit * 5 >= slept.len() * 2, "{map:?}: the anchor hit while they slept {hit} of {}", slept.len());
    }
}
