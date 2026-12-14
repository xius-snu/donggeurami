//! What came of the Black Market's things in a whole game of the
//! computer's players (since 2026-12-14, the `bots` lane's second
//! session), for `many_games_of_bots`: watched from outside, frame by
//! frame, off what the game itself keeps (who holds what, who was hit with
//! what, who lies asleep, what is switched off, the units about), so that
//! nothing of the things' own rules is touched to count it.
//!
//! The brief's bars are read off it: each of the nine bought and used in a
//! fair share of the games its stall sells it in, by several kinds of
//! player; none used for nothing more than now and then (an EMP's ring
//! that switched nothing off, a dart that met nobody, a giant that landed
//! no blow, a Graveyard or a Knight that hit nobody); amethyst still
//! buying Aura Swords.

use std::collections::HashMap;

use roundtown_net::bridge_wars::Down;
use roundtown_net::bridge_wars::black::emp::EMP_RADIUS;
use roundtown_net::bridge_wars::units::UnitKind;

use super::*;

/// What came of the stall and its nine in one game.
#[derive(Clone, Debug, Default)]
pub(super) struct Market {
    /// Which of the nine the stall sold, in `Utility::BLACK`'s order.
    pub(super) stock: [bool; 9],
    /// How many of each anyone came by (bought, or out of a Lucky Box),
    /// and how many left a button while its holder stood; and of each, who
    /// by, by kind of player.
    pub(super) got: [u32; 9],
    pub(super) used: [u32; 9],
    pub(super) got_by: HashMap<&'static str, [u32; 9]>,
    pub(super) used_by: HashMap<&'static str, [u32; 9]>,
    /// Things bought standing at the stall: how many, when the first was,
    /// and by how many of the eight.
    pub(super) bought: u32,
    pub(super) first_bought: Option<f32>,
    pub(super) buyers: [bool; ARENA_SEATS],
    /// Who stood at the stall at all (within 5 m of it), and when the
    /// first did.
    pub(super) visitors: [bool; ARENA_SEATS],
    pub(super) first_visit: Option<f32>,
    /// Aura Swords bought, and when the first was.
    pub(super) aura: u32,
    pub(super) first_aura: Option<f32>,
    /// EMPs: rings pressed, how many of them switched nothing off while
    /// they lasted; and what was switched off, of sentries, anchors'
    /// lasers, traps and blindness traps, how many and for how many
    /// seconds between them.
    pub(super) rings: u32,
    pub(super) rings_for_nothing: u32,
    pub(super) off: [u32; 4],
    pub(super) off_secs: [f32; 4],
    /// Sleep Darts: thrown, met someone, stopped by land or an anchor,
    /// flown out (the game's own count); people put to sleep, of whom so
    /// many were woken by a blow, slept it out, and died asleep or within
    /// three seconds of being up; and how many slept while their team's
    /// anchor was being hit.
    pub(super) darts: [u32; 4],
    pub(super) sleeps: u32,
    pub(super) woken: u32,
    pub(super) slept_out: u32,
    pub(super) sleeper_died: u32,
    pub(super) slept_through_a_siege: u32,
    /// And how many fell into the void asleep or just up, met by a dart
    /// in the air or at an edge (the harness's own count, as it tells a
    /// fall from a walk off an edge).
    pub(super) fell_asleep: u32,
    /// Graveyards' zombies and Knights: how many came, how many were
    /// broken (a Knight before its minute was up), how many blows they
    /// landed on players, for how much damage, and how many they killed.
    pub(super) graveyards: u32,
    pub(super) graveyards_for_nothing: u32,
    pub(super) knights_for_nothing: u32,
    pub(super) ghouls: u32,
    pub(super) ghouls_broken: u32,
    pub(super) ghoul_hits: u32,
    pub(super) ghoul_damage: f32,
    pub(super) ghoul_kills: u32,
    pub(super) knights: u32,
    pub(super) knights_broken: u32,
    pub(super) knight_hits: u32,
    pub(super) knight_damage: f32,
    pub(super) knight_kills: u32,
    /// Giants: how many times anyone was one, how many of those landed no
    /// blow on anyone, the blows giants landed, whom they killed, and how
    /// many died giants.
    pub(super) giants: u32,
    pub(super) giants_for_nothing: u32,
    pub(super) giant_blows: u32,
    pub(super) giant_kills: u32,
    pub(super) giants_died: u32,
    /// Anchors broken by punches before they all break, and of those, how
    /// many with something of the breaker's team at work there: an EMP's
    /// ring (or the anchor's laser off), a Knight, a Graveyard's zombie, a
    /// giant, and one of the anchor's own team asleep.
    pub(super) anchors: u32,
    pub(super) anchors_with: [u32; 5],
    /// By seat, for telling the levels apart ([`SEAT_TOLD`] says what
    /// each number is).
    pub(super) by_seat: [[u32; 10]; ARENA_SEATS],
}

/// What [`Market::by_seat`]'s numbers are, in their order.
pub(super) const SEAT_TOLD: [&str; 10] = [
    "came by",
    "used",
    "rings",
    "rings for nothing",
    "giants",
    "giants that landed no blow",
    "blows as a giant",
    "kills as a giant",
    "blows by its Knight and zombies",
    "kills by its Knight and zombies",
];

/// One EMP's ring while it lasts: whether it has switched anything off.
struct Ring {
    switched: bool,
}

/// Someone asleep: since when, and what their team's anchor had then.
struct Sleep {
    since: f32,
    anchor: f32,
    sieged: bool,
}

/// What the watcher remembers from frame to frame.
pub(super) struct Watch {
    held: [[u8; 9]; ARENA_SEATS],
    sword: [u8; ARENA_SEATS],
    alive: [bool; ARENA_SEATS],
    health: [f32; ARENA_SEATS],
    hit_at: [f32; ARENA_SEATS],
    hit_with: [Option<Weapon>; ARENA_SEATS],
    rings: HashMap<u8, Ring>,
    off: Vec<(u8, u32)>,
    asleep: [Option<Sleep>; ARENA_SEATS],
    up_at: [f32; ARENA_SEATS],
    units: HashMap<u32, (UnitKind, f32)>,
    /// Each giant now: whether it has landed a blow.
    giant: [Option<bool>; ARENA_SEATS],
    /// Each seat's zombies and its Knight, while any stands: whether any
    /// has landed a blow on a player.
    yard: [Option<bool>; ARENA_SEATS],
    knight: [Option<bool>; ARENA_SEATS],
}

impl Watch {
    pub(super) fn new(game: &Game, told: &mut Market) -> Self {
        if let Some(stock) = game.outfits.stock {
            for (place, kind) in Utility::BLACK.into_iter().enumerate() {
                told.stock[place] = stock.contains(&kind);
            }
        }
        Self {
            held: [[0; 9]; ARENA_SEATS],
            sword: [0; ARENA_SEATS],
            alive: [true; ARENA_SEATS],
            health: [HEALTH; ARENA_SEATS],
            hit_at: [f32::NEG_INFINITY; ARENA_SEATS],
            hit_with: [None; ARENA_SEATS],
            rings: HashMap::new(),
            off: Vec::new(),
            asleep: std::array::from_fn(|_| None),
            up_at: [f32::NEG_INFINITY; ARENA_SEATS],
            units: HashMap::new(),
            giant: [None; ARENA_SEATS],
            yard: [None; ARENA_SEATS],
            knight: [None; ARENA_SEATS],
        }
    }

    /// A frame of `game` just stepped, `dt` long, its events not yet
    /// cleared.
    pub(super) fn frame(&mut self, game: &Game, told: &mut Market, dt: f32) {
        let now = game.elapsed;
        let layout = game.layout();
        let giant_now = |seat: usize| seat < ARENA_SEATS && game.outfits.kit(seat).giant(now);
        // What is on whose buttons, and the swords.
        for seat in 0..ARENA_SEATS {
            let kit = game.outfits.kit(seat);
            let who = game.squad.bot(seat).map_or("-", |bot| bot.persona().name);
            let standing = game.alive(seat);
            if standing && !told.visitors[seat] && game.at[seat].xz().distance(layout.black_market) < 5.0 {
                told.visitors[seat] = true;
                told.first_visit.get_or_insert(now);
            }
            for (place, kind) in Utility::BLACK.into_iter().enumerate() {
                let (held, was) = (kit.held(kind), self.held[seat][place]);
                if held > was {
                    let more = u32::from(held - was);
                    told.got[place] += more;
                    told.by_seat[seat][0] += more;
                    told.got_by.entry(who).or_default()[place] += more;
                    if told.stock[place] && game.at[seat].xz().distance(layout.black_market) < 9.0 {
                        told.bought += more;
                        told.first_bought.get_or_insert(now);
                        told.buyers[seat] = true;
                    }
                } else if held < was && standing && self.alive[seat] {
                    let fewer = u32::from(was - held);
                    told.used[place] += fewer;
                    told.by_seat[seat][1] += fewer;
                    told.used_by.entry(who).or_default()[place] += fewer;
                }
                self.held[seat][place] = held;
            }
            if kit.sword == 3 && self.sword[seat] < 3 {
                told.aura += 1;
                told.first_aura.get_or_insert(now);
            }
            self.sword[seat] = kit.sword;
        }
        // Blows that landed this frame, by what and by whom.
        for seat in 0..ARENA_SEATS {
            let Some((by, when, with)) = game.last_hit[seat] else {
                continue;
            };
            if when <= self.hit_at[seat] {
                continue;
            }
            self.hit_at[seat] = when;
            self.hit_with[seat] = Some(with);
            let damage = (self.health[seat] - game.health[seat].max(0.0)).max(0.0);
            match with {
                Weapon::Knight => {
                    told.knight_hits += 1;
                    told.knight_damage += damage;
                    if by < ARENA_SEATS {
                        told.by_seat[by][8] += 1;
                    }
                    if let Some(landed) = self.knight.get_mut(by).and_then(Option::as_mut) {
                        *landed = true;
                    }
                }
                Weapon::Ghoul => {
                    told.ghoul_hits += 1;
                    told.ghoul_damage += damage;
                    if by < ARENA_SEATS {
                        told.by_seat[by][8] += 1;
                    }
                    if let Some(landed) = self.yard.get_mut(by).and_then(Option::as_mut) {
                        *landed = true;
                    }
                }
                Weapon::Fists | Weapon::Sword(_) if giant_now(by) => {
                    told.giant_blows += 1;
                    told.by_seat[by][6] += 1;
                    if let Some(landed) = self.giant.get_mut(by).and_then(Option::as_mut) {
                        *landed = true;
                    }
                }
                _ => {}
            }
        }
        // Kills, and anchors broken.
        for event in &game.events {
            let (victim, by, with) = match event {
                Event::Feed(Feed::Killed { seat, by, with }) => (usize::from(*seat), usize::from(*by), Some(*with)),
                Event::Feed(Feed::Knocked { seat, by }) => (usize::from(*seat), usize::from(*by), self.hit_with.get(usize::from(*seat)).copied().flatten()),
                Event::Feed(Feed::AnchorBroken { team, by }) if now < ANCHORS_BREAK - 1.0 => {
                    let (team, by) = (usize::from(*team), usize::from(*by));
                    let theirs = arena_team(by);
                    let anchor = layout.anchors[team % ARENA_TEAMS];
                    let near = |at: Vec3, within: f32| at.xz().distance(anchor) < within;
                    let ring = game.jams.laser_off(team as u8)
                        || game.pulses_seen().iter().any(|pulse| arena_team(usize::from(pulse.seat)) == theirs && near(game.at[usize::from(pulse.seat)], EMP_RADIUS + 4.0));
                    let unit = |kind: UnitKind, within: f32| game.units.all().iter().any(|unit| unit.kind == kind && unit.team() == theirs && near(unit.at(), within));
                    let giant = (0..ARENA_SEATS).any(|seat| arena_team(seat) == theirs && game.alive(seat) && giant_now(seat) && near(game.at[seat], 12.0));
                    let asleep = (0..ARENA_SEATS).any(|seat| usize::from(arena_team(seat)) == team && (self.asleep[seat].is_some() || now - self.up_at[seat] < 1.0));
                    told.anchors += 1;
                    for (place, with) in [ring, unit(UnitKind::Knight, 20.0), unit(UnitKind::Ghoul, 14.0), giant, asleep].into_iter().enumerate() {
                        told.anchors_with[place] += u32::from(with);
                    }
                    continue;
                }
                _ => continue,
            };
            if victim >= ARENA_SEATS {
                continue;
            }
            match with {
                Some(Weapon::Knight) => told.knight_kills += 1,
                Some(Weapon::Ghoul) => told.ghoul_kills += 1,
                Some(Weapon::Fists | Weapon::Sword(_)) if giant_now(by) => {
                    told.giant_kills += 1;
                    told.by_seat[by][7] += 1;
                }
                _ => {}
            }
            if matches!(with, Some(Weapon::Knight | Weapon::Ghoul)) && by < ARENA_SEATS {
                told.by_seat[by][9] += 1;
            }
        }
        // The giants.
        for seat in 0..ARENA_SEATS {
            let (is, standing) = (giant_now(seat), game.alive(seat));
            match (self.giant[seat], is && standing) {
                (None, true) => {
                    told.giants += 1;
                    told.by_seat[seat][4] += 1;
                    self.giant[seat] = Some(false);
                }
                (Some(landed), false) => {
                    told.giants_for_nothing += u32::from(!landed);
                    told.by_seat[seat][5] += u32::from(!landed);
                    told.giants_died += u32::from(!standing);
                    self.giant[seat] = None;
                }
                _ => {}
            }
        }
        // What is switched off, and the rings that did it.
        let mut off: Vec<(u8, u32)> = Vec::new();
        off.extend(game.sentries.placed().iter().filter(|sentry| game.jams.sentry_off(sentry.id)).map(|sentry| (0, sentry.id)));
        off.extend(
            (0..ARENA_TEAMS)
                .filter(|&team| game.anchors[team] > 0.0 && game.outfits.teams[team].laser > 0 && game.jams.laser_off(team as u8))
                .map(|team| (1, team as u32)),
        );
        off.extend(game.snares.laid().iter().filter(|snare| game.jams.snare_off(snare.id)).map(|snare| (2, snare.id)));
        off.extend((0..ARENA_TEAMS).filter(|&team| game.outfits.teams[team].traps > 0 && game.jams.blind_off(team as u8)).map(|team| (3, team as u32)));
        let pulses = game.pulses_seen();
        for pulse in &pulses {
            if !self.rings.contains_key(&pulse.seat) {
                told.rings += 1;
                if usize::from(pulse.seat) < ARENA_SEATS {
                    told.by_seat[usize::from(pulse.seat)][2] += 1;
                }
                self.rings.insert(pulse.seat, Ring { switched: false });
            }
        }
        for thing in &off {
            told.off_secs[usize::from(thing.0)] += dt;
            if !self.off.contains(thing) {
                told.off[usize::from(thing.0)] += 1;
                for ring in self.rings.values_mut() {
                    ring.switched = true;
                }
            }
        }
        self.off = off;
        let over: Vec<u8> = self.rings.keys().filter(|seat| !pulses.iter().any(|pulse| pulse.seat == **seat)).copied().collect();
        for seat in over {
            if let Some(ring) = self.rings.remove(&seat) {
                told.rings_for_nothing += u32::from(!ring.switched);
                if usize::from(seat) < ARENA_SEATS {
                    told.by_seat[usize::from(seat)][3] += u32::from(!ring.switched);
                }
            }
        }
        // Whoever sleeps, and what comes of it.
        for seat in 0..ARENA_SEATS {
            let team = usize::from(arena_team(seat)) % ARENA_TEAMS;
            let standing = game.alive(seat);
            let asleep = standing && game.down(seat) == Some(Down::Asleep);
            match (&mut self.asleep[seat], asleep) {
                (None, true) => {
                    told.sleeps += 1;
                    self.asleep[seat] = Some(Sleep {
                        since: now,
                        anchor: game.anchors[team],
                        sieged: false,
                    });
                }
                (Some(sleep), true) => {
                    if game.anchors[team] < sleep.anchor - 1e-3 {
                        sleep.sieged = true;
                    }
                    sleep.anchor = game.anchors[team];
                }
                (Some(sleep), false) => {
                    told.slept_through_a_siege += u32::from(sleep.sieged);
                    if !standing {
                        told.sleeper_died += 1;
                    } else if now - sleep.since < 4.6 {
                        told.woken += 1;
                    } else {
                        told.slept_out += 1;
                    }
                    self.up_at[seat] = now;
                    self.asleep[seat] = None;
                }
                (None, false) => {}
            }
            if !standing && self.alive[seat] && now - self.up_at[seat] < 3.0 && now - self.up_at[seat] > 0.0 {
                told.sleeper_died += 1;
            }
        }
        // The units about.
        for unit in game.units.all() {
            if self.units.contains_key(&unit.id) {
                continue;
            }
            match unit.kind {
                UnitKind::Knight => told.knights += 1,
                UnitKind::Ghoul => told.ghouls += 1,
                _ => {}
            }
            self.units.insert(unit.id, (unit.kind, now));
        }
        let gone: Vec<u32> = self.units.keys().filter(|id| game.units.get(**id).is_none()).copied().collect();
        for id in gone {
            match self.units.remove(&id) {
                Some((UnitKind::Knight, since)) if now - since < 59.0 => told.knights_broken += 1,
                Some((UnitKind::Ghoul, _)) => told.ghouls_broken += 1,
                _ => {}
            }
        }
        // Each seat's zombies and its Knight, from the first's coming to
        // the last's going.
        for seat in 0..ARENA_SEATS {
            let has = |kind: UnitKind| game.units.all().iter().any(|unit| unit.kind == kind && usize::from(unit.owner) == seat);
            match (self.yard[seat], has(UnitKind::Ghoul)) {
                (None, true) => {
                    told.graveyards += 1;
                    self.yard[seat] = Some(false);
                }
                (Some(landed), false) => {
                    told.graveyards_for_nothing += u32::from(!landed);
                    self.yard[seat] = None;
                }
                _ => {}
            }
            match (self.knight[seat], has(UnitKind::Knight)) {
                (None, true) => self.knight[seat] = Some(false),
                (Some(landed), false) => {
                    told.knights_for_nothing += u32::from(!landed);
                    self.knight[seat] = None;
                }
                _ => {}
            }
        }
        for seat in 0..ARENA_SEATS {
            self.alive[seat] = game.alive(seat);
            self.health[seat] = game.health[seat];
        }
    }

    /// The game is over: what the game itself counted.
    pub(super) fn over(&mut self, game: &Game, told: &mut Market) {
        told.darts = game.black.dart.counts;
        told.rings_for_nothing += self.rings.values().filter(|ring| !ring.switched).count() as u32;
        told.giants_for_nothing += self.giant.iter().flatten().filter(|landed| !**landed).count() as u32;
        told.graveyards_for_nothing += self.yard.iter().flatten().filter(|landed| !**landed).count() as u32;
        told.knights_for_nothing += self.knight.iter().flatten().filter(|landed| !**landed).count() as u32;
    }
}

/// Says what came of the stall and its nine over `games`.
pub(super) fn tell(games: &[&Market]) {
    let many = games.len().max(1) as f32;
    let mean = |pick: &dyn Fn(&Market) -> f32| games.iter().map(|game| pick(game)).sum::<f32>() / many;
    let sum = |pick: &dyn Fn(&Market) -> f32| games.iter().map(|game| pick(game)).sum::<f32>();
    let names = ["ground slam", "RC bomb", "sleep dart", "EMP", "graveyard", "knight", "giant potion", "lucky box", "life grip"];
    // The stall: who gets there, and when.
    let mut firsts: Vec<f32> = games.iter().filter_map(|game| game.first_bought).collect();
    firsts.sort_by(f32::total_cmp);
    println!(
        "the stall: something bought at it in {} games of {}, the first at {:.0} s at the middling ({:.0} s the soonest, {:.0} s the latest); {:.1} things bought there a game, by {:.1} of the eight",
        firsts.len(),
        games.len(),
        firsts.get(firsts.len() / 2).copied().unwrap_or(0.0),
        firsts.first().copied().unwrap_or(0.0),
        firsts.last().copied().unwrap_or(0.0),
        mean(&|game| game.bought as f32),
        mean(&|game| game.buyers.iter().filter(|bought| **bought).count() as f32),
    );
    let mut visits: Vec<f32> = games.iter().filter_map(|game| game.first_visit).collect();
    visits.sort_by(f32::total_cmp);
    println!(
        "the stall: someone stood at it in {} games of {}, the first at {:.0} s at the middling ({:.0} s the soonest); {:.1} of the eight stood at it in a game",
        visits.len(),
        games.len(),
        visits.get(visits.len() / 2).copied().unwrap_or(0.0),
        visits.first().copied().unwrap_or(0.0),
        mean(&|game| game.visitors.iter().filter(|stood| **stood).count() as f32),
    );
    let mut auras: Vec<f32> = games.iter().filter_map(|game| game.first_aura).collect();
    auras.sort_by(f32::total_cmp);
    println!(
        "Aura Swords: {:.2} bought a game, one at least in {} games of {}, the first at {:.0} s at the middling",
        mean(&|game| game.aura as f32),
        auras.len(),
        games.len(),
        auras.get(auras.len() / 2).copied().unwrap_or(0.0),
    );
    // Each of the nine: in the four, come by and used in those games, and
    // by how many kinds of player.
    for (place, name) in names.into_iter().enumerate() {
        let sold: Vec<&&Market> = games.iter().filter(|game| game.stock[place]).collect();
        let kinds = |pick: &dyn Fn(&Market) -> &HashMap<&'static str, [u32; 9]>| {
            let mut by: HashMap<&'static str, u32> = HashMap::new();
            for game in games {
                for (who, counts) in pick(game) {
                    if counts[place] > 0 {
                        *by.entry(*who).or_default() += counts[place];
                    }
                }
            }
            let mut by: Vec<(&'static str, u32)> = by.into_iter().collect();
            by.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(b.0)));
            let most: Vec<String> = by.iter().take(4).map(|(who, count)| format!("{who} {count}")).collect();
            format!("{} kinds ({})", by.len(), most.join(", "))
        };
        println!(
            "{name}: in the four of {} games; come by in {} of them and used in {} ({:.2} and {:.2} a game of those); come by by {}; used by {}",
            sold.len(),
            sold.iter().filter(|game| game.got[place] > 0).count(),
            sold.iter().filter(|game| game.used[place] > 0).count(),
            sold.iter().map(|game| game.got[place] as f32).sum::<f32>() / sold.len().max(1) as f32,
            sold.iter().map(|game| game.used[place] as f32).sum::<f32>() / sold.len().max(1) as f32,
            kinds(&|game| &game.got_by),
            kinds(&|game| &game.used_by),
        );
    }
    // What came of each.
    println!(
        "EMPs: {:.0} rings in all, {:.0} of them switched nothing off; switched off {:.0} sentries, {:.0} lasers, {:.0} traps and {:.0} blindness traps, for {:.0}, {:.0}, {:.0} and {:.0} s between them",
        sum(&|game| game.rings as f32),
        sum(&|game| game.rings_for_nothing as f32),
        sum(&|game| game.off[0] as f32),
        sum(&|game| game.off[1] as f32),
        sum(&|game| game.off[2] as f32),
        sum(&|game| game.off[3] as f32),
        sum(&|game| game.off_secs[0]),
        sum(&|game| game.off_secs[1]),
        sum(&|game| game.off_secs[2]),
        sum(&|game| game.off_secs[3]),
    );
    println!(
        "sleep darts: {:.0} thrown in all, {:.0} met someone, {:.0} stopped by land or an anchor, {:.0} flew out; {:.0} of the players put to sleep, of whom {:.0} were woken by a blow, {:.0} slept it out and {:.0} died asleep or within 3 s of being up ({:.0} of them into the void); {:.0} slept while their anchor was hit",
        sum(&|game| game.darts[0] as f32),
        sum(&|game| game.darts[1] as f32),
        sum(&|game| game.darts[2] as f32),
        sum(&|game| game.darts[3] as f32),
        sum(&|game| game.sleeps as f32),
        sum(&|game| game.woken as f32),
        sum(&|game| game.slept_out as f32),
        sum(&|game| game.sleeper_died as f32),
        sum(&|game| game.fell_asleep as f32),
        sum(&|game| game.slept_through_a_siege as f32),
    );
    println!(
        "graveyards: {:.0} in all, {:.0} of them landed no blow; {:.0} zombies rose, {:.0} were broken; they landed {:.0} blows on players for {:.0} damage and killed {:.0}",
        sum(&|game| game.graveyards as f32),
        sum(&|game| game.graveyards_for_nothing as f32),
        sum(&|game| game.ghouls as f32),
        sum(&|game| game.ghouls_broken as f32),
        sum(&|game| game.ghoul_hits as f32),
        sum(&|game| game.ghoul_damage),
        sum(&|game| game.ghoul_kills as f32),
    );
    println!(
        "knights: {:.0} came in all, {:.0} of them landed no blow, {:.0} were broken before their minute was up; they landed {:.0} blows on players for {:.0} damage and killed {:.0}",
        sum(&|game| game.knights as f32),
        sum(&|game| game.knights_for_nothing as f32),
        sum(&|game| game.knights_broken as f32),
        sum(&|game| game.knight_hits as f32),
        sum(&|game| game.knight_damage),
        sum(&|game| game.knight_kills as f32),
    );
    println!(
        "giants: {:.0} in all, {:.0} of them landed no blow; giants landed {:.0} blows and killed {:.0}, and {:.0} died giants",
        sum(&|game| game.giants as f32),
        sum(&|game| game.giants_for_nothing as f32),
        sum(&|game| game.giant_blows as f32),
        sum(&|game| game.giant_kills as f32),
        sum(&|game| game.giants_died as f32),
    );
    println!(
        "anchors broken by punches before they all break: {:.0} in all; with the breaker's team's EMP at work there {:.0}, a Knight {:.0}, a Graveyard's zombie {:.0}, a giant {:.0}, one of its own team asleep {:.0}",
        sum(&|game| game.anchors as f32),
        sum(&|game| game.anchors_with[0] as f32),
        sum(&|game| game.anchors_with[1] as f32),
        sum(&|game| game.anchors_with[2] as f32),
        sum(&|game| game.anchors_with[3] as f32),
        sum(&|game| game.anchors_with[4] as f32),
    );
}
