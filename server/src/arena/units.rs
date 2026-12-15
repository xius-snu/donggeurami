//! What the Black Market's things stand on in a game of Bridge Wars (since
//! 2026-12-13): laying anyone down as one of three kinds and asking how
//! they lie ([`Down`]), switching sentries, lasers, traps and blindness
//! traps off for a while ([`Jams`]), and units, bodies that are nobody's
//! seat ([`Units`]): made, moved, hurt, shown and ended. All of it one
//! `impl Game` of what each thing's lane calls, and what [`Game::step`]
//! does with them; the rules themselves are `roundtown_net::bridge_wars`'s
//! `down`, `jams` and `units`, which a device playing offline goes by too.
//!
//! **Where a lane acts**: in [`Game::unit_minds`] (how a walker of its
//! kind moves), [`Game::unit_ended`] (what an end of its kind does) and
//! [`Game::unit_member`] (a walker's name and look), each a `match` with an
//! arm a kind, empty until its lane fills it.

use std::collections::HashMap;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use roundtown_net::bridge_wars::jams::Jam;
use roundtown_net::bridge_wars::units::{Ended, Foe, Hurt, Try, UNIT_HIGH, UNIT_RADIUS, Unit, UnitEnd, UnitKind, in_reach_of};
use roundtown_net::bridge_wars::*;
use roundtown_net::chat::Weapon;
use roundtown_net::{ARENA_SEATS, ARENA_TEAMS, Member, Spot, UnitSeen, arena_team};

use super::{BUS_ROAD, Bus, Game};
use crate::rooms::InRoom;

/// What a unit put in to be looked at has ([`Try::Unit`]): `ITEMS.md`'s
/// numbers for each kind, a Knight's 80, a Graveyard's zombie's 60 and an
/// RC car's 40 (the integrator's; the kinds themselves have none here).
fn tried_health(kind: UnitKind) -> f32 {
    match kind {
        UnitKind::Knight => 80.0,
        UnitKind::Ghoul => 60.0,
        UnitKind::Car => 40.0,
    }
}

/// Who a walking unit numbered `unit` of the game numbered `game` is to
/// everyone ([`Member::id`]): clear of people's ids, which count up from 1,
/// of the computer's players' (`bot_id`, from `u64::MAX / 2` down), of
/// their builders' (`builder_id`, from `u64::MAX / 4` down), and of every
/// other game's units, a game having fewer than 65,536 of them.
pub(super) fn unit_member_id(game: u32, unit: u32) -> u64 {
    u64::MAX / 8 - u64::from(game) * 65_536 - u64::from(unit % 65_536)
}

impl Game {
    // ------------------------------------------------------------- down

    /// Lays whoever is in `seat` down as `kind` for `secs` (since
    /// 2026-12-13): any player alive, or any of sudden death's zombies, by
    /// the one rule ([`Lying::lay`]: laid down already, the later end;
    /// asleep and run over or slammed, flat instead). Until when is this
    /// frame's clock and what is left, which the room is sent
    /// ([`Game::flattened`]). One the game moves lies where it is, nothing
    /// carrying it. Whether anything changed. What a lane calls.
    pub(crate) fn lay_down(&mut self, seat: usize, kind: Down, secs: f32) -> bool {
        // (Nor whoever a Life Grip is pulling: since 2026-12-13,
        // `black/grip.rs`.)
        if seat >= self.seats.len() || !self.alive(seat) || self.gripped(seat) {
            return false;
        }
        let mut lying = Lying {
            kind: self.down[seat],
            left: self.flat[seat],
        };
        if !lying.lay(kind, secs) {
            return false;
        }
        self.down[seat] = lying.kind;
        self.flat[seat] = lying.left;
        self.flat_until[seat] = self.now() + f64::from(lying.left);
        // One the game moves is on the ground where it was, whatever was
        // carrying it (what a bus did, since 2026-11-16).
        if self.bot[seat] {
            let mind = &mut self.minds[seat];
            mind.shove = Vec2::ZERO;
            mind.lift = 0.0;
            if !self.brained(seat) {
                self.at[seat].y = self.nav.ground(self.at[seat].xz()).unwrap_or(BUS_ROAD);
            }
        }
        debug!("Bridge Wars game {}: seat {seat} lies down, {kind:?}, for {:.1} s", self.id, lying.left);
        true
    }

    /// How whoever is in `seat` lies, if they do.
    pub(crate) fn down(&self, seat: usize) -> Option<Down> {
        (seat < self.flat.len() && self.flat[seat] > 0.0).then(|| self.down[seat])
    }

    /// Whoever in `seat` sleeps is woken: up at once. Whether they slept.
    /// Every damage does it first ([`Game::hurt_by`], [`Game::zap`],
    /// [`Game::run_over`]).
    pub(crate) fn wake(&mut self, seat: usize) -> bool {
        if self.down(seat) != Some(Down::Asleep) {
            return false;
        }
        self.flat[seat] = 0.0;
        debug!("Bridge Wars game {}: seat {seat} is woken", self.id);
        true
    }

    // ------------------------------------------------------------- jams

    /// Switches `what` off for `secs` from now (since 2026-12-13, the
    /// EMP's): on again by itself. What a lane calls.
    pub(crate) fn jam(&mut self, what: Jam, secs: f32) {
        let until = self.now() + f64::from(secs);
        self.jams.off(what, until);
    }

    // ------------------------------------------------------------ units

    /// Makes a unit of `kind` for whoever is in seat `owner`, at `at`
    /// facing `yaw`, whole with `health`: which it is. The room is sent it
    /// as the frame is flushed ([`show_units`]).
    pub(crate) fn make_unit(&mut self, kind: UnitKind, owner: usize, at: Vec3, yaw: f32, health: f32) -> u32 {
        let id = self.units.make(kind, owner, at, yaw, health);
        debug!("Bridge Wars game {}: seat {owner}'s {kind:?} {id} made at {at:.1}", self.id);
        id
    }

    /// Ends the unit numbered `id`, `why`, by whoever is in `by` if anyone:
    /// told once ([`Game::unit_ends`]). Whether there was such a unit.
    pub(crate) fn end_unit(&mut self, id: u32, why: UnitEnd, by: Option<usize>) -> bool {
        self.units.end(id, why, by)
    }

    /// `damage` off the unit numbered `id`, by whoever is in `by` if anyone
    /// ([`Units::hurt`]): what a lane's own hurt calls.
    #[allow(dead_code, reason = "the Black Market's lanes call it")]
    pub(crate) fn hurt_unit(&mut self, id: u32, damage: f32, by: Option<usize>) -> Option<Hurt> {
        self.units.hurt(id, damage, by)
    }

    /// A punch by whoever is in `hitter`, standing at `from`, on the run if
    /// `running`, on the unit numbered `id`, if it is another team's and
    /// within `reach` of them across the ground (counting its width) and
    /// [`UNIT_HIGH`] in height: as a punch on a sentry
    /// ([`Game::strike_sentry`]), the punch's damage off it, more with the
    /// hitter's sword and their team's upgrade, and a walker knocked as one
    /// of the computer's players is. Hitting one is attacking: whoever was
    /// unseen is seen again. Whether it took.
    pub(crate) fn strike_unit(&mut self, hitter: usize, id: u32, from: Vec3, running: bool, reach: f32) -> bool {
        if !self.playing() || hitter >= ARENA_SEATS || !self.alive(hitter) {
            return false;
        }
        let Some(unit) = self.units.get(id) else {
            return false;
        };
        let at = unit.at();
        if unit.team() == arena_team(hitter) || at.xz().distance(from.xz()) > reach + UNIT_RADIUS || (at.y - from.y).abs() > UNIT_HIGH {
            return false;
        }
        self.outfits.reveal(hitter);
        let damage = punch_damage(DAMAGE, &self.outfits.kit(hitter), &self.outfits.team(hitter));
        // A giant's blow knocks a walker twice as far, as it knocks a
        // player (`Game::harm`; the integrator's joining of the Giant
        // Potion's lane and the units', 2026-12-14).
        let back = roundtown_net::bridge_wars::black::giant::knock_given(self.giant(hitter), roundtown_net::chat::Weapon::Fists);
        self.units.strike_hard(id, hitter, from.xz(), running, damage, back).is_some()
    }

    /// Every player a sentry or a laser may shoot, by seat, where their
    /// feet are: alive, in the game, not falling, not unseen.
    pub(crate) fn standing(&self) -> Vec<(usize, Vec3)> {
        (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| self.alive(seat) && self.present[seat] && self.minds[seat].falling.is_none())
            .filter(|&seat| !self.outfits.kit(seat).unseen(self.elapsed))
            // (Nor whoever a Life Grip is pulling: since 2026-12-13.)
            .filter(|&seat| !self.gripped(seat))
            .map(|seat| (seat, self.at[seat]))
            .collect()
    }

    /// Everything standing that is an enemy of `team` ([`Units::foes`]):
    /// players and units alike, each with where it is and what it is. For
    /// a lane's mind, and later the computer's players.
    #[allow(dead_code, reason = "the Black Market's lanes call it")]
    pub(crate) fn foes(&self, team: u8) -> Vec<Foe> {
        self.units.foes(team, &self.standing())
    }

    /// A lane's own blast at `at`, reaching `radius` ([`in_reach_of`]), of
    /// `team`'s, by whoever is in `by`, `with` that: `damage` off everything
    /// of another team it reaches, players through their shields (knocked
    /// from there if it `knocks`, as [`Game::harm`] knocks for `with`),
    /// units ([`Units::blast`]) and sentries ([`Game::blast_sentries`]).
    /// Whoever threw it unseen is seen again if it hurt anyone. Its planks,
    /// traps and anchors are its lane's.
    #[allow(clippy::too_many_arguments)]
    #[allow(dead_code, reason = "the Black Market's lanes call it")]
    pub(crate) fn blast(&mut self, at: Vec3, radius: f32, team: u8, by: usize, damage: f32, with: Weapon, knocks: bool) {
        let reached: Vec<usize> = (0..self.seats.len().min(ARENA_SEATS))
            .filter(|&seat| arena_team(seat) != team && self.alive(seat) && self.present[seat])
            .filter(|&seat| in_reach_of(at, radius, self.at[seat]))
            .collect();
        let from = Spot::of(at, Quat::IDENTITY);
        for &seat in &reached {
            let damage = self.outfits.through(seat, damage);
            if knocks {
                self.harm(seat, by, from, false, damage, with);
            } else {
                self.hurt_by(seat, by, damage, with);
            }
        }
        let knock = knocks.then_some(if with == Weapon::Fireball {
            (FIREBALL_KNOCK, FIREBALL_LIFT)
        } else if with == Weapon::RcBomb {
            // An RC Bomb's, harder still (the `rc` lane's).
            Self::rc_knock()
        } else {
            (1.0, 1.0)
        });
        let units = self.units.blast(&|feet| in_reach_of(at, radius, feet), at.xz(), team, damage, Some(by), knock);
        self.blast_sentries(at, radius, team, damage);
        if (!reached.is_empty() || !units.is_empty()) && by < ARENA_SEATS {
            self.outfits.reveal(by);
        }
    }

    /// Every walking unit, a frame of its mind: each moved by what its
    /// kind's lane works out ([`Units::step`]), over the game's map. A car
    /// is not stepped: its driver puts it (the `rc` lane's arm).
    pub(crate) fn unit_minds(&mut self, dt: f32) {
        let walkers: Vec<(u32, UnitKind)> = self.units.all().iter().filter(|unit| unit.kind.walks()).map(|unit| (unit.id, unit.kind)).collect();
        for (id, kind) in walkers {
            let walk = match kind {
                // The `minions` lane's.
                UnitKind::Knight => self.knight_walk(id, dt),
                // The `minions` lane's.
                UnitKind::Ghoul => self.ghoul_walk(id, dt),
                UnitKind::Car => continue,
            };
            self.units.step(id, &self.nav, walk, dt);
        }
    }

    /// The buses, gone from `was` to `is` this frame, on the units: each
    /// whose front has come to one between where it stood as the frame
    /// began and where it stands ([`Bus::runs_over`]) runs it over
    /// ([`Units::run_over`]): a car ended, a walker flat with a bus's
    /// damage. No crossing saves a unit (mine: the buses stop for players).
    pub(crate) fn unit_buses(&mut self, was: &[Bus], is: &[Bus]) {
        let hit: Vec<u32> = self
            .units
            .all()
            .iter()
            .filter(|unit| is.iter().zip(was).any(|(now, then)| now.runs_over(then, unit.was, unit.at(), super::BODY_RADIUS)))
            .map(|unit| unit.id)
            .collect();
        for id in hit {
            if self.units.run_over(id).is_some() {
                debug!("Bridge Wars game {}: a bus ran unit {id} over", self.id);
            }
        }
    }

    /// The ends of this frame, each told once ([`Units::take_ended`]):
    /// kept in [`Game::ended`] until the next frame's, and each acted on by
    /// its kind ([`Game::unit_ended`]).
    pub(crate) fn unit_ends(&mut self) {
        self.ended = self.units.take_ended();
        for end in self.ended.clone() {
            info!(
                "Bridge Wars game {}: seat {}'s {:?} {} ended, {:?}, by {:?}",
                self.id, end.owner, end.kind, end.id, end.why, end.by
            );
            self.unit_ended(end);
        }
    }

    /// **Where each lane acts on an end of its kind**: a car blows up; a
    /// knight's button is free again. Empty until the lanes fill it.
    fn unit_ended(&mut self, end: Ended) {
        // A Knight killed pays its killer a skull (since 2026-12-15, mine:
        // `black::skulls::FOR_A_KNIGHT`).
        if end.why == UnitEnd::Killed {
            let paid = self.skulls.unit(end.kind, usize::from(end.owner), end.by.map(usize::from));
            self.pay_skulls(&paid, "a unit");
        }
        match end.kind {
            // The `minions` lane's.
            UnitKind::Knight => self.knight_ended(end),
            // The `minions` lane's.
            UnitKind::Ghoul => self.ghoul_ended(end),
            // The `rc` lane's: it blows up, unless it went out of the
            // world (`black::rc`).
            UnitKind::Car => self.rc_ended(end),
        }
    }

    /// Who a walking unit is to everyone, as a body ([`Member`]): an id of
    /// its own ([`unit_member_id`]), the computer's, and a name and look by
    /// its kind, an empty name and its owner's look until its lane says.
    pub(crate) fn unit_member(&self, unit: &Unit) -> Member {
        let owner = usize::from(unit.owner);
        let look = self.members.get(owner).map(|member| member.look.clone()).unwrap_or_default();
        let (name, look) = match unit.kind {
            // The `minions` lane's: its owner's name, which every device
            // makes "{name}'s Knight", and their look.
            UnitKind::Knight => (self.members.get(owner).map(|member| member.name.clone()).unwrap_or_default(), look),
            // The `minions` lane's: no name, sudden death's zombie's look.
            UnitKind::Ghoul => (String::new(), ZOMBIE_LOOK.to_string()),
            UnitKind::Car => (String::new(), String::new()),
        };
        Member {
            id: unit_member_id(self.id, unit.id),
            name,
            look,
            ai: true,
        }
    }

    /// Puts `what` into the game to be looked at, asked by whoever is in
    /// `seat` ([`Ask::Try`]; a debug build run with `RT_BM_TRY=1` alone).
    pub(super) fn try_it(&mut self, seat: usize, what: Try) {
        info!("Bridge Wars game {}: seat {seat} tries {what:?}", self.id);
        match what {
            Try::Unit { kind, theirs } => {
                let owner = if theirs { (seat + 1) % ARENA_SEATS } else { seat };
                let (at, yaw) = (self.at[seat], self.yaw[seat]);
                let ahead = Quat::from_rotation_y(yaw) * Vec3::NEG_Z;
                let spot = at + ahead * 3.0;
                let ground = self.nav.ground(spot.xz()).unwrap_or(at.y);
                self.make_unit(kind, owner, Vec3::new(spot.x, ground, spot.z), yaw + std::f32::consts::PI, tried_health(kind));
            }
            Try::Down { who, kind, secs } => match who {
                0 => {
                    self.lay_down(seat, kind, secs);
                }
                1 => {
                    self.lay_down((seat + 1) % ARENA_SEATS, kind, secs);
                }
                _ => {
                    let walkers: Vec<u32> = self.units.all().iter().filter(|unit| unit.kind.walks()).map(|unit| unit.id).collect();
                    for id in walkers {
                        self.units.lay(id, kind, secs);
                    }
                }
            },
            Try::Jam { secs } => {
                let sentries: Vec<u32> = self.sentries.placed().iter().map(|sentry| sentry.id).collect();
                let snares: Vec<u32> = self.snares.laid().iter().map(|snare| snare.id).collect();
                for id in sentries {
                    self.jam(Jam::Sentry(id), secs);
                }
                for id in snares {
                    self.jam(Jam::Snare(id), secs);
                }
                for team in 0..ARENA_TEAMS as u8 {
                    self.jam(Jam::Laser(team), secs);
                    self.jam(Jam::Blind(team), secs);
                }
            }
            Try::Clear => {
                let all: Vec<u32> = self.units.all().iter().map(|unit| unit.id).collect();
                for id in all {
                    self.end_unit(id, UnitEnd::Ended, None);
                }
            }
        }
    }
}

/// The units as the room is to be sent them, by comparing (since
/// 2026-12-13): each new one spawned, a walker as a body (its
/// [`Game::unit_member`], so that a device draws it as anyone's), a car as
/// a thing, both with their [`Spot`], the game's venue and [`UnitSeen`];
/// each that has moved or changed sent again, and only then; and each no
/// longer there despawned. Its last line of [`super::flush`].
pub(super) fn show_units(commands: &mut Commands, game: &mut Game) {
    let room = game.room();
    let venue = game.venue();
    let mut shown: HashMap<u32, (Entity, Spot, UnitSeen)> = std::mem::take(&mut game.shown_units);
    let mut kept = HashMap::with_capacity(shown.len());
    for unit in game.units.all() {
        let seen = game.units.seen(unit);
        let mut spot = Spot::of(unit.at(), Quat::from_rotation_y(unit.body.yaw));
        match shown.remove(&unit.id) {
            Some((entity, last, last_seen)) => {
                // Come to a stop, it is sent once more as standing still,
                // as the computer's players are.
                spot.still = (spot.x, spot.y, spot.z) == (last.x, last.y, last.z);
                let spot = if spot.same(&last) {
                    last
                } else {
                    commands.entity(entity).insert(spot);
                    spot
                };
                if seen != last_seen {
                    commands.entity(entity).insert(seen);
                }
                kept.insert(unit.id, (entity, spot, seen));
            }
            None => {
                let entity = if unit.kind.walks() {
                    commands.spawn((Replicated, game.unit_member(unit), spot, venue, InRoom(room), seen)).id()
                } else {
                    commands.spawn((Replicated, spot, venue, InRoom(room), seen)).id()
                };
                kept.insert(unit.id, (entity, spot, seen));
            }
        }
    }
    for (_, (entity, ..)) in shown.drain() {
        commands.entity(entity).try_despawn();
    }
    game.shown_units = kept;
}


#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::black::dart::SLEEPERS_KNOCKED;
    use roundtown_net::bridge_wars::units::Target;
    use roundtown_net::{ArenaMap, Jammed, Kit, PAD_TOP, Utility, Venue, arrival};

    use super::super::tests::{full_game, in_front_of, play, risen, steady_buses, until_armed};
    use super::super::{Event, ISLAND_TOP};
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;
    /// Where seat 0 stands, on its island clear of its anchor and its
    /// stands, as the traps' tests have it.
    const FROM: Vec3 = Vec3::new(-6.0, ISLAND_TOP, 132.0);

    /// A game in the fight with nobody moving but by the test: everyone a
    /// person, each where they arrive on their island, seat 0 at [`FROM`].
    fn quiet() -> Game {
        let mut game = full_game();
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = false;
            game.at[seat] = arrival(Venue::Arena(ArenaMap::Town), seat).0.with_y(ISLAND_TOP);
        }
        game.at[0] = FROM;
        game
    }

    /// [`FROM`] and `off` across the ground from it.
    fn by(off: Vec2) -> Vec3 {
        FROM + Vec3::new(off.x, 0.0, off.y)
    }

    /// Frames of the fight until `until` holds, for at most `secs`: whether
    /// it did.
    fn step_until(game: &mut Game, secs: f32, until: &mut dyn FnMut(&mut Game) -> bool) -> bool {
        let mut gone = 0.0;
        while gone < secs {
            game.step(FRAME);
            gone += FRAME;
            if until(game) {
                return true;
            }
        }
        false
    }

    /// Every end of the frames of the fight played for `secs`.
    fn ends_while(game: &mut Game, secs: f32) -> Vec<(u32, UnitEnd, Option<u8>)> {
        let mut ends = Vec::new();
        let mut gone = 0.0;
        while gone < secs {
            game.step(FRAME);
            gone += FRAME;
            ends.extend(game.ended.iter().map(|end| (end.id, end.why, end.by)));
        }
        ends
    }

    // ------------------------------------------------------------- units

    #[test]
    fn a_unit_of_each_kind_hit_by_a_hand_to_nothing_ends_once_killed_by_the_hitter() {
        for kind in [UnitKind::Knight, UnitKind::Ghoul, UnitKind::Car] {
            let mut game = quiet();
            // Of seat 1's, team 1, a metre in front of seat 0.
            let at = by(Vec2::new(0.0, -1.0));
            let id = game.make_unit(kind, 1, at, 0.0, 20.0);
            // Its own team's hand lands nowhere; nor one out of reach.
            assert!(!game.strike_unit(1, id, at, false, 2.0));
            assert!(!game.strike_unit(0, id, FROM + Vec3::Z * 20.0, false, 2.0));
            assert!(game.strike_unit(0, id, FROM, false, 2.0));
            assert_eq!(game.units.get(id).unwrap().health, 20.0 - DAMAGE, "{kind:?}");
            assert!(!game.strike_unit(0, id, FROM, false, 2.0), "still reeling");
            assert_eq!(game.units.get(id).unwrap().body.shove != Vec2::ZERO, kind.walks(), "{kind:?}: a walker knocked, a car not");
            let mut ends = Vec::new();
            for _ in 0..60 {
                if let Some(here) = game.units.get(id).map(Unit::at) {
                    game.strike_unit(0, id, here + Vec3::Z * 0.5, false, 2.0);
                }
                game.step(FRAME);
                ends.extend(game.ended.iter().map(|end| (end.id, end.kind, end.why, end.by)));
            }
            assert_eq!(ends, vec![(id, kind, UnitEnd::Killed, Some(0))], "{kind:?}");
            assert!(game.units.get(id).is_none());
            game.step(FRAME);
            assert!(game.ended.is_empty(), "and nothing the frame after");
        }
    }

    #[test]
    fn a_fireball_and_dynamite_hurt_another_team_s_units_and_leave_their_own_be() {
        let mut game = quiet();
        let theirs = game.make_unit(UnitKind::Knight, 1, by(Vec2::new(0.0, -6.0)), 0.0, 80.0);
        let ours = game.make_unit(UnitKind::Ghoul, 4, by(Vec2::new(1.0, -6.0)), 0.0, 60.0);
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        assert!(game.throw(0, FROM, 0.0));
        assert!(step_until(&mut game, 2.0, &mut |game| game.units.get(theirs).is_some_and(|unit| unit.health < 80.0)), "the fireball never reached it");
        let knight = *game.units.get(theirs).unwrap();
        assert_eq!(knight.health, 80.0 - FIREBALL_DAMAGE);
        assert!(knight.body.shove != Vec2::ZERO, "knocked, as a body is");
        assert_eq!(game.units.get(ours).unwrap().health, 60.0, "its own team's fireball leaves it be");
        // Dynamite, at a car of team 2's, in a game of its own (the
        // fireball's knock may well have the knight off the island).
        let mut game = quiet();
        let car = game.make_unit(UnitKind::Car, 2, by(Vec2::new(-3.0, -5.0)), 0.0, 40.0);
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        assert!(game.lob(0, by(Vec2::new(-3.0, 0.0)), 0.0, 5.0));
        let ends = ends_while(&mut game, 3.0);
        assert!(ends.is_empty(), "{ends:?}");
        let car = *game.units.get(car).unwrap();
        assert_eq!(car.health, 40.0 - DYNAMITE_DAMAGE);
        assert_eq!(car.body.shove, Vec2::ZERO, "dynamite knocks nobody");
    }

    #[test]
    fn a_laser_shoots_another_team_s_unit_and_never_an_unseen_one_nor_its_own() {
        let mut game = quiet();
        game.outfits.teams[0].laser = 1;
        let anchor = game.layout().anchors[0];
        let id = game.make_unit(UnitKind::Ghoul, 1, Vec3::new(anchor.x + 2.0, PAD_TOP, anchor.y), 0.0, 60.0);
        let mine = game.make_unit(UnitKind::Knight, 4, Vec3::new(anchor.x - 2.0, PAD_TOP, anchor.y), 0.0, 80.0);
        let mut shots = Vec::new();
        assert!(step_until(&mut game, 2.0, &mut |game| {
            shots.extend(game.events.drain(..).filter_map(|event| match event {
                Event::UnitShot { team, unit, from } => Some((team, unit, from)),
                _ => None,
            }));
            game.units.get(id).is_some_and(|unit| unit.health < 60.0)
        }));
        assert_eq!(game.units.get(id).unwrap().health, 60.0 - LASER_DAMAGE[1]);
        assert_eq!(shots, vec![(0, id, None)], "told, with no sentry's foot");
        game.units.get_mut(id).unwrap().unseen = true;
        assert!(!step_until(&mut game, 3.0, &mut |game| game.units.get(id).is_some_and(|unit| unit.health < 60.0 - LASER_DAMAGE[1])));
        assert_eq!(game.units.get(mine).unwrap().health, 80.0);
        // Killed by it: nobody's.
        game.units.get_mut(id).unwrap().unseen = false;
        game.units.get_mut(id).unwrap().health = 1.0;
        let ends = ends_while(&mut game, 2.0);
        assert_eq!(ends, vec![(id, UnitEnd::Killed, None)]);
    }

    #[test]
    fn a_sentry_shoots_another_team_s_unit_its_thrower_s_kill() {
        let mut game = quiet();
        game.outfits.kits[0] = Kit::default().holding(Utility::Sentry, 1);
        assert!(game.place(0, FROM, 0.0, 3.0));
        let target = game.make_unit(UnitKind::Car, 1, by(Vec2::new(4.0, -3.0)), 0.0, 40.0);
        let own = game.make_unit(UnitKind::Knight, 0, by(Vec2::new(-2.0, -3.0)), 0.0, 80.0);
        let mut shots = Vec::new();
        assert!(step_until(&mut game, 4.0, &mut |game| {
            shots.extend(game.events.drain(..).filter_map(|event| match event {
                Event::UnitShot { team, unit, from } => Some((team, unit, from.is_some())),
                _ => None,
            }));
            game.units.get(target).is_some_and(|unit| unit.health < 40.0)
        }));
        assert_eq!(shots, vec![(0, target, true)]);
        assert_eq!(game.units.get(target).unwrap().health, 40.0 - SENTRY_DAMAGE);
        assert_eq!(game.units.get(own).unwrap().health, 80.0, "never its own team's");
        game.units.get_mut(target).unwrap().health = 1.0;
        let ends = ends_while(&mut game, 2.0);
        assert_eq!(ends, vec![(target, UnitEnd::Killed, Some(0))]);
    }

    #[test]
    fn a_bus_lays_a_walker_flat_with_its_twenty_and_ends_a_car() {
        let mut game = quiet();
        game.buses = Some(steady_buses());
        let clock = f64::from(game.elapsed);
        let walker = game.make_unit(UnitKind::Ghoul, 1, in_front_of(0, clock, 0.2, 0.0), 0.0, 60.0);
        let car = game.make_unit(UnitKind::Car, 1, in_front_of(1, clock, 0.2, 0.0), 0.0, 40.0);
        let ends = ends_while(&mut game, 0.5);
        assert_eq!(ends, vec![(car, UnitEnd::RunOver, None)]);
        let ghoul = *game.units.get(walker).expect("a walker lives through it");
        assert_eq!(ghoul.health, 60.0 - SQUASH_DAMAGE);
        assert_eq!(ghoul.down(), Some(Down::RunOver));
        assert!((ghoul.until - (f64::from(game.elapsed) + f64::from(ghoul.lying.left))).abs() < 0.05);
    }

    #[test]
    fn a_giant_s_blow_knocks_a_knight_and_a_zombie_twice_as_far_as_a_person_s() {
        for kind in [UnitKind::Knight, UnitKind::Ghoul] {
            let pushed = |giant: bool| {
                let mut game = quiet();
                if giant {
                    game.outfits.kits[0].giant_until = (game.elapsed + 10.0).ceil() as u16;
                    assert!(game.giant(0));
                }
                let id = game.make_unit(kind, 1, by(Vec2::new(0.0, -1.0)), 0.0, 80.0);
                assert!(game.strike_unit(0, id, FROM, false, 2.0));
                let body = game.units.get(id).unwrap().body;
                (body.shove.length(), body.lift)
            };
            let ((plain, lift), (hard, lifted)) = (pushed(false), pushed(true));
            assert!(plain > 0.0 && (hard - 2.0 * plain).abs() < 1e-4, "{kind:?}: {plain} {hard}");
            assert_eq!(lift, lifted, "{kind:?}: and no higher");
        }
    }

    #[test]
    fn a_walker_knocked_off_an_edge_falls_by_the_hitter_and_a_lane_ends_its_own() {
        let mut game = quiet();
        let id = game.make_unit(UnitKind::Knight, 1, by(Vec2::new(0.0, -1.0)), 0.0, 80.0);
        assert!(game.strike_unit(0, id, FROM, true, 2.0));
        game.units.get_mut(id).unwrap().body.at.y = ISLAND_TOP - FALL_TO_DIE - 1.0;
        assert_eq!(ends_while(&mut game, 0.1), vec![(id, UnitEnd::Fell, Some(0))]);
        let lone = game.make_unit(UnitKind::Car, 3, Vec3::new(0.0, ISLAND_TOP - FALL_TO_DIE - 1.0, 0.0), 0.0, 40.0);
        assert_eq!(ends_while(&mut game, 0.1), vec![(lone, UnitEnd::Fell, None)]);
        let knight = game.make_unit(UnitKind::Knight, 3, by(Vec2::new(0.0, -2.0)), 0.0, 80.0);
        assert!(game.end_unit(knight, UnitEnd::Ended, None));
        assert!(!game.end_unit(knight, UnitEnd::Ended, None), "once");
        assert_eq!(ends_while(&mut game, 0.1), vec![(knight, UnitEnd::Ended, None)]);
    }

    #[test]
    fn a_lane_s_blast_hurts_everything_of_another_team_in_its_reach_and_foes_are_players_and_units() {
        let mut game = quiet();
        let at = by(Vec2::new(0.0, -4.0));
        game.at[1] = at + Vec3::X;
        let foe = game.make_unit(UnitKind::Ghoul, 2, at - Vec3::X, 0.0, 60.0);
        let own = game.make_unit(UnitKind::Knight, 4, at + Vec3::Z, 0.0, 80.0);
        game.blast(at, 2.3, 0, 0, 55.0, Weapon::RcBomb, true);
        assert_eq!(game.health[1], HEALTH - 55.0);
        assert_eq!(game.units.get(foe).unwrap().health, 5.0);
        assert!(game.units.get(foe).unwrap().body.shove != Vec2::ZERO);
        assert_eq!(game.units.get(own).unwrap().health, 80.0);
        assert_eq!(game.health[0], HEALTH, "nor its thrower");
        let foes: Vec<Target> = game.foes(0).iter().map(|foe| foe.who).collect();
        assert!(foes.contains(&Target::Unit(foe)) && foes.contains(&Target::Seat(1)));
        assert!(!foes.contains(&Target::Unit(own)) && !foes.contains(&Target::Seat(4)) && !foes.contains(&Target::Seat(0)));
    }

    #[test]
    fn a_walker_lies_down_and_is_woken_as_a_player_is() {
        let mut game = quiet();
        let id = game.make_unit(UnitKind::Knight, 1, by(Vec2::new(0.0, -1.0)), 0.0, 80.0);
        game.step(FRAME);
        assert!(game.units.lay(id, Down::Asleep, 5.0));
        assert_eq!(game.units.seen(game.units.get(id).unwrap()).down.map(|(how, _)| how), Some(Down::Asleep));
        assert!(game.strike_unit(0, id, FROM, true, 2.0));
        assert_eq!(game.units.down(id), None, "woken");
        // By a blow that knocks it as it knocks a sleeping player (since
        // 2026-12-15, the brief's: one rule for both), away from the
        // hitter; with the switch off, nowhere.
        let shove = game.units.get(id).unwrap().body.shove;
        if SLEEPERS_KNOCKED {
            assert!(shove.y < 0.0 && shove.x.abs() < 1e-4, "{shove}");
        } else {
            assert_eq!(shove, Vec2::ZERO, "by a blow that knocks it nowhere");
        }
        assert!(game.units.lay(id, Down::Slammed, 2.0));
        assert!(!game.units.lay(id, Down::Asleep, 5.0));
        // Slammed, a blow knocks it nowhere, the switch on or off.
        let unit = game.units.get_mut(id).unwrap();
        (unit.body.shove, unit.body.lift, unit.reel) = (Vec2::ZERO, 0.0, 0.0);
        assert!(game.strike_unit(0, id, FROM, true, 2.0));
        assert_eq!(game.units.get(id).unwrap().body.shove, Vec2::ZERO, "groundslam is ok");
        assert_eq!(game.units.down(id), Some(Down::Slammed));
        play(&mut game, 2.2);
        assert_eq!(game.units.down(id), None);
    }

    // ------------------------------------------------------------- down

    /// Seat 1 asleep, five seconds.
    fn asleep(game: &mut Game) {
        assert!(game.lay_down(1, Down::Asleep, 5.0));
        assert_eq!(game.down(1), Some(Down::Asleep));
    }

    /// Since 2026-12-15 (Hajun: "someone hit by sleep dart should be able
    /// to be knocked back, groundslam is ok."): the blow that wakes a
    /// sleeper knocks them as anyone, which for a person is their device
    /// told so; with the switch off, nowhere.
    #[test]
    fn a_sleeper_is_woken_by_a_punch_before_it_takes_and_knocked_by_it_as_the_switch_says() {
        let mut game = quiet();
        game.at[1] = by(Vec2::new(0.0, -1.0));
        asleep(&mut game);
        game.wound(1, 0, Spot::of(FROM, Quat::IDENTITY), true);
        assert_eq!(game.down(1), None, "woken");
        assert_eq!(game.health[1], HEALTH - DAMAGE);
        let knocked = |game: &Game| game.events.iter().any(|event| matches!(event, Event::Knocked { seat: 1, running: true, .. }));
        assert_eq!(knocked(&game), SLEEPERS_KNOCKED, "knocked as anyone, or with the switch off nowhere");
        game.events.clear();
        game.hurt[1] = 0.0;
        game.wound(1, 0, Spot::of(FROM, Quat::IDENTITY), true);
        assert!(knocked(&game), "and the next blow knocks");
    }

    /// Whoever a Ground Slam or a bus has laid flat is hit where they lie
    /// and knocked nowhere, the switch on or off (Hajun, 2026-12-15:
    /// "groundslam is ok").
    #[test]
    fn whoever_lies_slammed_or_run_over_is_hit_where_they_lie_and_knocked_nowhere() {
        for kind in [Down::Slammed, Down::RunOver] {
            let mut game = quiet();
            game.at[1] = by(Vec2::new(0.0, -1.0));
            assert!(game.lay_down(1, kind, 5.0));
            game.wound(1, 0, Spot::of(FROM, Quat::IDENTITY), true);
            assert_eq!(game.health[1], HEALTH - DAMAGE, "{kind:?}: hit");
            assert_eq!(game.down(1), Some(kind), "{kind:?}: and still down");
            assert!(!game.events.iter().any(|event| matches!(event, Event::Knocked { .. })), "{kind:?}: knocked nowhere");
        }
    }

    /// Asleep, whatever wakes them knocks them as it would have knocked
    /// them awake (since 2026-12-15, with the switch on): a fireball does,
    /// and dynamite, a sentry and an anchor's laser knock nobody, awake or
    /// asleep, and so only wake them.
    #[test]
    fn a_sleeper_is_woken_by_a_fireball_dynamite_a_sentry_and_a_laser_and_knocked_as_anyone_awake() {
        let woken = |game: &mut Game, what: &str, knocks: bool| {
            asleep(game);
            let health = game.health[1];
            assert!(step_until(game, 4.0, &mut |game| game.health[1] < health), "{what} never hit");
            assert_eq!(game.down(1), None, "{what} wakes");
            let knocked = game.events.iter().any(|event| matches!(event, Event::Knocked { seat: 1, .. }));
            assert_eq!(knocked, knocks && SLEEPERS_KNOCKED, "{what}: knocked as anyone awake is");
        };
        // A fireball knocks whoever is awake; the rest, nobody.
        let mut game = quiet();
        game.at[1] = by(Vec2::new(0.0, -6.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        assert!(game.throw(0, FROM, 0.0));
        woken(&mut game, "a fireball", true);
        let mut game = quiet();
        game.at[1] = by(Vec2::new(0.0, -5.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        assert!(game.lob(0, FROM, 0.0, 5.0));
        woken(&mut game, "dynamite", false);
        let mut game = quiet();
        game.at[1] = by(Vec2::new(3.0, -3.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Sentry, 1);
        assert!(game.place(0, FROM, 0.0, 3.0));
        woken(&mut game, "a sentry", false);
        let mut game = quiet();
        game.outfits.teams[0].laser = 1;
        let anchor = game.layout().anchors[0];
        game.at[1] = Vec3::new(anchor.x + 2.0, PAD_TOP, anchor.y);
        woken(&mut game, "a laser", false);
        // Each of the four on someone awake, the same.
        let awake = |game: &mut Game, what: &str| {
            let health = game.health[1];
            assert!(step_until(game, 4.0, &mut |game| game.health[1] < health), "{what} never hit");
            game.events.iter().any(|event| matches!(event, Event::Knocked { seat: 1, .. }))
        };
        let mut game = quiet();
        game.at[1] = by(Vec2::new(0.0, -6.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1);
        assert!(game.throw(0, FROM, 0.0));
        assert!(awake(&mut game, "a fireball"));
        let mut game = quiet();
        game.at[1] = by(Vec2::new(0.0, -5.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Dynamite, 1);
        assert!(game.lob(0, FROM, 0.0, 5.0));
        assert!(!awake(&mut game, "dynamite"));
        let mut game = quiet();
        game.outfits.teams[0].laser = 1;
        let anchor = game.layout().anchors[0];
        game.at[1] = Vec3::new(anchor.x + 2.0, PAD_TOP, anchor.y);
        assert!(!awake(&mut game, "a laser"));
    }

    /// One of the computer's players asleep by the edge of an island,
    /// punched from the land side: knocked out over the void (since
    /// 2026-12-15, the switch on), where with it off it stayed where it
    /// lay.
    #[test]
    fn one_of_the_computer_s_asleep_by_the_edge_is_punched_out_over_the_void() {
        let mut game = full_game();
        assert!(game.brained(1));
        // Out from team 0's island's middle, the way away from the middle
        // of the map, to the last ground before the void.
        let layout = game.layout();
        let middle = layout.islands[0];
        let out = middle.normalize();
        let edge = (0..400)
            .map(|step| middle + out * (step as f32 * 0.1))
            .take_while(|at| game.nav.ground(*at).is_some())
            .last()
            .expect("an island");
        let ground = |at: Vec2| game.nav.ground(at).expect("ground");
        let lies = edge - out * 0.3;
        let hitter = edge - out * 1.3;
        game.at[0] = Vec3::new(hitter.x, ground(hitter), hitter.y);
        game.at[1] = Vec3::new(lies.x, ground(lies), lies.y);
        game.squad.stand(1, game.at[1], 0.0, game.elapsed);
        asleep(&mut game);
        game.step(FRAME);
        assert_eq!(game.down(1), Some(Down::Asleep));
        game.wound(1, 0, Spot::of(game.at[0], Quat::IDENTITY), true);
        assert_eq!(game.down(1), None, "woken");
        let past = |game: &Game| game.nav.ground(game.at[1].xz()).is_none() && (game.at[1].xz() - edge).dot(out) > 0.0;
        let went = step_until(&mut game, 1.0, &mut |game| past(game));
        assert_eq!(went, SLEEPERS_KNOCKED, "carried out over the void: {:?} from {edge}", game.at[1]);
    }

    #[test]
    fn a_sleeper_is_run_over_by_a_bus_woken_and_flat_ten_seconds() {
        let mut game = quiet();
        game.buses = Some(steady_buses());
        game.away[1] = true;
        game.at[1] = in_front_of(0, f64::from(game.elapsed), 0.2, 0.0);
        asleep(&mut game);
        let health = game.health[1];
        assert!(step_until(&mut game, 0.5, &mut |game| game.health[1] < health), "never run over");
        assert_eq!(game.health[1], health - SQUASH_DAMAGE);
        assert_eq!(game.down(1), Some(Down::RunOver));
        assert!(game.flat[1] > SQUASH_SECS - 0.1);
        assert_eq!(game.flattened().how(1).map(|(how, _)| how), Some(Down::RunOver));
    }

    #[test]
    fn a_sleeper_slammed_is_flat_and_a_sleep_runs_out_and_a_zombie_lies_as_a_lane_lays_it() {
        let mut game = quiet();
        asleep(&mut game);
        assert_eq!(game.flattened().how(1).map(|(how, _)| how), Some(Down::Asleep));
        assert!(game.flat[1] > 0.0, "and so throws no punch, as one lying flat (hear)");
        assert!(game.lay_down(1, Down::Slammed, 2.0));
        assert_eq!((game.down(1), game.flat[1]), (Some(Down::Slammed), 2.0));
        assert!(!game.wake(1), "nobody flat is woken");
        assert!(!game.lay_down(1, Down::Asleep, 5.0), "a dart never lengthens a flat");
        assert_eq!(game.flattened().how(1).map(|(how, _)| how), Some(Down::Slammed));
        play(&mut game, 2.1);
        assert_eq!(game.down(1), None);
        asleep(&mut game);
        play(&mut game, 5.1);
        assert_eq!(game.down(1), None, "a sleep runs out by itself");
        let mut game = quiet();
        risen(&mut game, 1);
        assert!(game.lay_down(ARENA_SEATS, Down::Slammed, 2.0));
        assert_eq!(game.down(ARENA_SEATS), Some(Down::Slammed));
        assert_eq!(game.flattened().how(ARENA_SEATS).map(|(how, _)| how), Some(Down::Slammed));
    }

    // ------------------------------------------------------------- jams

    #[test]
    fn a_jammed_laser_and_sentry_shoot_nobody_and_shoot_again_after() {
        let mut game = quiet();
        game.outfits.teams[0].laser = 1;
        let anchor = game.layout().anchors[0];
        game.at[1] = Vec3::new(anchor.x + 2.0, PAD_TOP, anchor.y);
        game.jam(Jam::Laser(0), 3.0);
        assert!(game.jams.shown().lasers.iter().any(|(team, _)| *team == 0));
        let health = game.health[1];
        assert!(!step_until(&mut game, 2.9, &mut |game| game.health[1] < health), "zapped while off");
        assert!(step_until(&mut game, 1.0, &mut |game| game.health[1] < health), "never zapped again");
        assert_eq!(game.jams.shown(), Jammed::default(), "and empties");
        let mut game = quiet();
        game.at[1] = by(Vec2::new(3.0, -3.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Sentry, 1);
        assert!(game.place(0, FROM, 0.0, 3.0));
        let id = game.sentries.placed()[0].id;
        game.jam(Jam::Sentry(id), 3.0);
        assert_eq!(game.jams.shown().sentries.iter().map(|(sentry, _)| *sentry).collect::<Vec<_>>(), vec![id]);
        let health = game.health[1];
        assert!(!step_until(&mut game, 2.9, &mut |game| game.health[1] < health), "shot while off");
        assert!(step_until(&mut game, 1.0, &mut |game| game.health[1] < health), "never shot again");
    }

    #[test]
    fn a_jammed_trap_holds_nobody_is_told_to_everyone_and_holds_after() {
        let mut game = quiet();
        game.outfits.kits[0] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(0, FROM, 0.0, 4.0));
        let snare = game.snares.laid()[0].id;
        let spot = game.snares.laid()[0].at();
        until_armed(&mut game, snare);
        assert!(!game.jams.snare_off(snare));
        game.jam(Jam::Snare(snare), 2.0);
        assert_eq!(game.jams.shown().snares.iter().map(|(id, _)| *id).collect::<Vec<_>>(), vec![snare]);
        // Told to everyone meanwhile: `snare_devices` sees it from every
        // seat while it is off (`Jams::snare_off`); seen so in the
        // checker's run of 2026-12-14, three devices, another team's told
        // A's trap for the jam's 8 s alone.
        assert!(game.jams.snare_off(snare));
        game.at[1] = spot + Vec3::Z * 2.0;
        game.step(FRAME);
        game.at[1] = spot;
        play(&mut game, 0.5);
        assert!(game.snares.hold(1).is_none(), "held while off");
        assert!(game.snares.get(snare).is_some(), "and not used up");
        game.at[1] = spot + Vec3::Z * 2.0;
        play(&mut game, 1.6);
        assert!(game.jams.shown().snares.is_empty());
        assert!(!game.jams.snare_off(snare), "and to its team alone again");
        game.at[1] = spot;
        play(&mut game, 0.2);
        assert!(game.snares.hold(1).is_some(), "held after");
    }

    #[test]
    fn a_jammed_blindness_trap_blinds_nobody_and_springs_after() {
        let mut game = quiet();
        game.outfits.teams[1].traps = 1;
        game.jam(Jam::Blind(1), 2.0);
        assert_eq!(game.jams.shown(), Jammed::default(), "a blindness trap's is not sent");
        let island = game.layout().islands[1];
        game.at[0] = Vec3::new(island.x, ISLAND_TOP, island.y);
        play(&mut game, 1.5);
        assert!(!game.outfits.kits[0].blind);
        assert_eq!(game.outfits.teams[1].traps, 1, "not used up");
        play(&mut game, 1.0);
        assert!(game.outfits.kits[0].blind, "springs after");
        assert_eq!(game.outfits.teams[1].traps, 0);
    }

    // ------------------------------------------------- shown, and closed

    #[test]
    fn units_are_shown_as_they_change_and_a_closed_game_leaves_none_and_nothing_jammed() {
        let mut world = World::new();
        let mut game = quiet();
        let knight = game.make_unit(UnitKind::Knight, 1, by(Vec2::new(0.0, -2.0)), 0.0, 80.0);
        game.make_unit(UnitKind::Car, 2, by(Vec2::new(2.0, -2.0)), 0.0, 40.0);
        game.jam(Jam::Laser(1), 5.0);
        let flush = |world: &mut World, game: &mut Game, close: bool| {
            let mut queue = bevy::ecs::world::CommandQueue::default();
            let mut commands = Commands::new(&mut queue, world);
            if close {
                super::super::close(&mut commands, game);
            } else {
                show_units(&mut commands, game);
            }
            queue.apply(world);
        };
        flush(&mut world, &mut game, false);
        let mut seen = world.query::<(Entity, &UnitSeen, Option<&Member>)>();
        assert_eq!(seen.iter(&world).count(), 2);
        let (walker, member) = seen
            .iter(&world)
            .find_map(|(entity, seen, member)| (seen.kind == UnitKind::Knight).then(|| (entity, member.cloned())))
            .expect("the knight");
        let member = member.expect("a walker is sent as a body");
        assert!(member.ai && !game.members.iter().any(|seat| seat.id == member.id), "a member nobody's seat has");
        assert!(seen.iter(&world).any(|(_, seen, member)| seen.kind == UnitKind::Car && member.is_none()));
        // Hurt, it is sent again; and gone, despawned.
        game.hurt_unit(knight, 10.0, Some(0));
        flush(&mut world, &mut game, false);
        assert_eq!(world.get::<UnitSeen>(walker).map(|seen| seen.health), Some(70.0));
        game.end_unit(knight, UnitEnd::Ended, None);
        flush(&mut world, &mut game, false);
        assert!(world.get_entity(walker).is_err());
        assert_eq!(seen.iter(&world).count(), 1);
        flush(&mut world, &mut game, true);
        assert!(game.units.all().is_empty() && game.shown_units.is_empty());
        assert_eq!(game.jams.shown(), Jammed::default());
        assert_eq!(seen.iter(&world).count(), 0);
    }
}
