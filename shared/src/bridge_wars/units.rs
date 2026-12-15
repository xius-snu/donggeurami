//! Bodies in a game of Bridge Wars that are nobody's seat (since
//! 2026-12-13, for the Black Market): a Knight, a Graveyard's zombie (a
//! *ghoul* here, to keep it apart from sudden death's zombies, which
//! nothing hurts and which are seats of their own) and an RC car. Each has
//! health and an owner, by seat, whose team it is on, and comes and goes
//! all game long. **None of them is a seat**: nothing that counts seats,
//! teams by seat, places or kills learns of them, and they are kept here,
//! apart, by both hosts (the server's `Game`, and the device's own in a game
//! played offline), stepped by the same rules.
//!
//! What a kind is beyond that (how a knight goes for someone, when a car
//! blows up) is its own lane's: here a unit is made, moved by whatever mind
//! its lane gives it ([`Units::step`]) or put where its driver says
//! ([`Units::put`]), hurt by everything that hurts a player through one
//! place ([`Units::hurt`]), laid down as a player is ([`Units::lay`]), aimed
//! at by sentries and anchors' lasers ([`Units::marks`]), ended at a time
//! its lane gives it, if any ([`Units::lasts_until`], since 2026-12-15: a
//! Graveyard's zombies), and ended, each end told once with why and by
//! whom ([`Units::take_ended`]).

use bevy::math::{Vec2, Vec3, Vec3Swizzles};
use serde::{Deserialize, Serialize};

use super::{BLAST_HEIGHT, BODY, Down, HURT_TIME, Lying, SQUASH_DAMAGE, SQUASH_SECS};
use crate::bots::Body;
use crate::chat::CREDIT_SECS;
use crate::nav::Nav;
use crate::{ARENA_SEATS, arena_team};

/// How far from its middle a unit is there to be hit, across the ground,
/// by a punch and by a blast, in metres: a body's (mine).
pub const UNIT_RADIUS: f32 = 0.45;
/// How far over or under a hitter's feet a unit's may be for a punch to
/// land on it, in metres (mine: a little more than a body is tall, as a
/// punch at a sentry on a step below lands).
pub const UNIT_HIGH: f32 = 2.5;

/// What a unit is. Each has nothing of its own here but its name: what it
/// looks like, how it moves and what it does are its lane's.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum UnitKind {
    /// A copy of its owner, fighting for them (the Knight, `minions`).
    Knight,
    /// A Graveyard's zombie (`minions`): a ghoul, to keep it apart from
    /// sudden death's zombies.
    Ghoul,
    /// An RC Bomb's car (`rc`), moved by its driver.
    Car,
}

impl UnitKind {
    /// Whether it walks, as a body does: everything but the car, which is
    /// driven, and which lies down for nothing.
    pub fn walks(self) -> bool {
        !matches!(self, UnitKind::Car)
    }
}

/// Why a unit has ended ([`Ended::why`]): its health is gone; it fell out
/// of the world; a bus ran it over (a car, which a bus ends; a walker is
/// laid flat); or its lane ended it (a clock run out, an owner's ninth
/// ghoul, its car blown up).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum UnitEnd {
    Killed,
    Fell,
    RunOver,
    Ended,
}

/// A unit in a game ([`Units`]): which it is, of the game's, never used
/// again; what it is; whose, by seat, so on that seat's team; its body,
/// as a bot's is ([`Body`]: where it stands, which way it faces, what a
/// knock carries it by); where it stood as the frame began, for the buses;
/// its health, and the most it has; how long it still reels from the last
/// hand that took ([`HURT_TIME`]), in which no other counts; how it lies, if
/// it does, and until when by the host's clock; whether its lane has it
/// unseen (no sentry nor laser aims at it) or a giant; and who last hit it,
/// by seat, and how long ago, in seconds, for a fall's credit.
///
/// And since 2026-12-15 until when by the host's clock it stands, if its
/// lane has it go then ([`Units::lasts_until`]: a Graveyard's zombie,
/// `black::graveyard::GHOULS_GO`), which every device is sent to draw it
/// going by; and how many seconds that is from the frame's beginning, for
/// a mind that has no clock (the computer's players').
#[derive(Clone, Copy, Debug)]
pub struct Unit {
    pub id: u32,
    pub kind: UnitKind,
    pub owner: u8,
    pub body: Body,
    pub was: Vec3,
    pub health: f32,
    pub full: f32,
    pub reel: f32,
    pub lying: Lying,
    pub until: f64,
    pub unseen: bool,
    pub giant: bool,
    pub last_hit: Option<(u8, f32)>,
    pub ends: Option<f64>,
    pub lasts: Option<f32>,
}

impl Unit {
    /// Whose team it is on.
    pub fn team(&self) -> u8 {
        arena_team(usize::from(self.owner))
    }

    /// Knocks it from `from`, `back` times as hard away and `up` times as
    /// hard upward as a punch ([`Body::knock_by`]); half as far away if it
    /// is a giant, whatever knocked it, as a giant of the players is
    /// (Hajun: "you take half the knockback"; a Knight is a giant with its
    /// owner; the integrator's joining of two lanes, 2026-12-14). Every
    /// knock a unit takes goes through here, on both hosts.
    pub fn knocked(&mut self, from: Vec2, running: bool, back: f32, up: f32) {
        self.body.knock_by(from, running, back * super::black::giant::knock_taken(self.giant), up);
    }

    /// Where its feet are.
    pub fn at(&self) -> Vec3 {
        self.body.at
    }

    /// How it lies, if it does.
    pub fn down(&self) -> Option<Down> {
        self.lying.how()
    }
}

/// A unit that has ended ([`Units::take_ended`]): which, what it was,
/// whose, where, why, and by whose doing, by seat, if anyone's (the blow or
/// the blast that took the last of it; whoever hit it a moment before it
/// fell, [`CREDIT_SECS`]).
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Ended {
    pub id: u32,
    pub kind: UnitKind,
    pub owner: u8,
    pub at: Vec3,
    pub why: UnitEnd,
    pub by: Option<u8>,
}

/// What a hurt did to a unit ([`Units::hurt`]): where it stood, how much it
/// took, whether that woke it, and whether that ended it.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hurt {
    pub at: Vec3,
    pub taken: f32,
    pub woke: bool,
    pub ended: bool,
}

/// A unit that a sentry or an anchor's laser may aim at ([`Units::marks`]):
/// which, whose team, and where its feet are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Mark {
    pub unit: u32,
    pub team: u8,
    pub at: Vec3,
}

/// Whom something aims at: a player by seat, or a unit by its number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Target {
    Seat(usize),
    Unit(u32),
}

/// An enemy, as a lane's mind or the computer's players see one
/// ([`Units::foes`]): who, what kind of unit if it is one, of which team,
/// and where their feet are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Foe {
    pub who: Target,
    pub kind: Option<UnitKind>,
    pub team: u8,
    pub at: Vec3,
}

/// A sentry's shot at a unit ([`super::Volley::at_units`]): which sentry,
/// whose, by seat, where it stands, which unit it hit, and for how much.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UnitShot {
    pub id: u32,
    pub by: u8,
    pub from: Vec3,
    pub unit: u32,
    pub damage: f32,
}

/// An anchor's laser's shot at a unit ([`super::Zaps::units`]): whose
/// anchor, which unit, and for how much.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct UnitZap {
    pub team: u8,
    pub unit: u32,
    pub damage: f32,
}

/// Whether a blast at `centre` reaching `radius` across the ground reaches
/// feet at `feet`: a fireball's blast's shape ([`super::in_blast`]) at any
/// radius, for a lane's own blast.
pub fn in_reach_of(centre: Vec3, radius: f32, feet: Vec3) -> bool {
    let across = Vec2::new(centre.x - feet.x, centre.z - feet.z).length();
    across <= radius + BODY && (centre.y - (feet.y + 1.0)).abs() <= BLAST_HEIGHT
}

/// Something put into a game to be looked at, by a debug build's server run
/// with `RT_BM_TRY=1` (never the VM) and by the scripted lines of a run
/// offline: a unit 3 m in front of whoever asks, theirs or the next seat's;
/// someone laid down (0 the asker, 1 the next seat, 2 every walking unit);
/// every sentry, laser, trap and blindness trap switched off; every unit
/// ended.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Debug)]
pub enum Try {
    Unit { kind: UnitKind, theirs: bool },
    Down { who: u8, kind: Down, secs: f32 },
    Jam { secs: f32 },
    Clear,
}

/// Every unit of a game, with the rules of them: the server's online, and
/// the device's own in a game played offline, as the
/// [`super::Sentries`] are. Numbers count up from 1 and are never used
/// again in a game.
#[derive(Clone, Debug, Default)]
pub struct Units {
    units: Vec<Unit>,
    next: u32,
    ended: Vec<Ended>,
    now: f64,
}

impl Units {
    /// Makes a unit of `kind` for whoever is in seat `owner`, standing at
    /// `at` facing `yaw`, whole with `health`: which it is.
    pub fn make(&mut self, kind: UnitKind, owner: usize, at: Vec3, yaw: f32, health: f32) -> u32 {
        self.next = self.next.wrapping_add(1).max(1);
        let id = self.next;
        self.units.push(Unit {
            id,
            kind,
            owner: owner as u8,
            body: Body::standing(at, yaw),
            was: at,
            health,
            full: health,
            reel: 0.0,
            lying: Lying::default(),
            until: 0.0,
            unseen: false,
            giant: false,
            last_hit: None,
            ends: None,
            lasts: None,
        });
        id
    }

    /// The unit numbered `id` goes at `ends` by the host's clock, ended by
    /// nobody as the first frame from then begins ([`Units::tick`],
    /// [`UnitEnd::Ended`]), unless something ends it sooner; or, with
    /// none, as nothing else ends it. Since 2026-12-15: a Graveyard's
    /// zombies, a minute after their throw (`black::graveyard::ghouls_end`).
    pub fn lasts_until(&mut self, id: u32, ends: Option<f64>) {
        let now = self.now;
        if let Some(unit) = self.get_mut(id) {
            unit.ends = ends;
            unit.lasts = ends.map(|ends| (ends - now) as f32);
        }
    }

    /// Every unit there is, in the order they were made.
    pub fn all(&self) -> &[Unit] {
        &self.units
    }

    /// The unit numbered `id`, if it is still there.
    pub fn get(&self, id: u32) -> Option<&Unit> {
        self.units.iter().find(|unit| unit.id == id)
    }

    /// The unit numbered `id`, for its lane's mind to write its body and
    /// its flags.
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Unit> {
        self.units.iter_mut().find(|unit| unit.id == id)
    }

    /// The units of `kind` whoever is in seat `owner` has, oldest first:
    /// for "a ninth taking the oldest's place".
    pub fn owned(&self, owner: usize, kind: UnitKind) -> Vec<u32> {
        self.units.iter().filter(|unit| usize::from(unit.owner) == owner && unit.kind == kind).map(|unit| unit.id).collect()
    }

    /// A frame begun, `dt` seconds on, `now` by the host's clock, first of
    /// anything done to the units in it: where each stands is where it
    /// stood as the frame began; its reel, its lying down and who last hit
    /// it go on (forgotten after [`CREDIT_SECS`]); whoever is under
    /// `void` has fallen out of the world, by whoever hit it last; and
    /// whoever's time has come is gone ([`Units::lasts_until`]), by nobody.
    pub fn tick(&mut self, dt: f32, now: f64, void: f32) {
        self.now = now;
        for unit in &mut self.units {
            unit.was = unit.body.at;
            unit.reel = (unit.reel - dt).max(0.0);
            unit.lying.tick(dt);
            unit.lasts = unit.ends.map(|ends| (ends - now) as f32);
            if let Some((_, ago)) = &mut unit.last_hit {
                *ago += dt;
            }
            if unit.last_hit.is_some_and(|(_, ago)| ago > CREDIT_SECS) {
                unit.last_hit = None;
            }
        }
        let fallen: Vec<(u32, Option<usize>)> = self
            .units
            .iter()
            .filter(|unit| unit.body.at.y < void)
            .map(|unit| (unit.id, unit.last_hit.map(|(by, _)| usize::from(by))))
            .collect();
        for (id, by) in fallen {
            self.end(id, UnitEnd::Fell, by);
        }
        let over: Vec<u32> = self.units.iter().filter(|unit| unit.ends.is_some_and(|ends| now >= ends)).map(|unit| unit.id).collect();
        for id in over {
            self.end(id, UnitEnd::Ended, None);
        }
    }

    /// Whoever of the units is lower than `under` has it where it stands
    /// has fallen out of the world too, as one under the void has
    /// ([`Units::tick`]), by whoever hit it last: into the volcano's lava
    /// ([`lava_under`](super::lava_under); since 2026-12-14), a host's
    /// to ask after its tick.
    pub fn take_under(&mut self, under: impl Fn(Vec2) -> Option<f32>) {
        let fallen: Vec<(u32, Option<usize>)> = self
            .units
            .iter()
            .filter(|unit| under(unit.body.at.xz()).is_some_and(|low| unit.body.at.y < low))
            .map(|unit| (unit.id, unit.last_hit.map(|(by, _)| usize::from(by))))
            .collect();
        for (id, by) in fallen {
            self.end(id, UnitEnd::Fell, by);
        }
    }

    /// A frame of a walking unit's mind, `dt` seconds of it, over `nav`:
    /// walked by `walk`, metres a second across the ground, as a body is
    /// ([`Body::step`]); lying down, it walks nowhere and nothing carries
    /// it, and it comes down onto the ground under it. A car is not
    /// stepped: it is put ([`Units::put`]).
    pub fn step(&mut self, id: u32, nav: &Nav, walk: Vec2, dt: f32) {
        let Some(unit) = self.get_mut(id) else {
            return;
        };
        if unit.lying.how().is_some() {
            unit.body.shove = Vec2::ZERO;
            unit.body.lift = unit.body.lift.min(0.0);
            unit.body.step(nav, Vec2::ZERO, dt);
            return;
        }
        unit.body.step(nav, walk, dt);
    }

    /// The unit numbered `id` is at `at` facing `yaw`: a car where its
    /// driver says.
    pub fn put(&mut self, id: u32, at: Vec3, yaw: f32) {
        if let Some(unit) = self.get_mut(id) {
            unit.body.at = at;
            unit.body.yaw = yaw;
        }
    }

    /// **The one place a unit is hurt**: `damage` off the unit numbered
    /// `id`, by whoever is in seat `by` if anyone. Asleep, it is woken
    /// first. At none it is gone, killed by `by` ([`Units::take_ended`]).
    /// What it did, if there was such a unit.
    pub fn hurt(&mut self, id: u32, damage: f32, by: Option<usize>) -> Option<Hurt> {
        let index = self.units.iter().position(|unit| unit.id == id)?;
        let unit = &mut self.units[index];
        let woke = unit.lying.wake();
        if woke {
            unit.until = 0.0;
        }
        let taken = damage.max(0.0).min(unit.health);
        unit.health -= taken;
        if let Some(by) = by {
            unit.last_hit = Some((by as u8, 0.0));
        }
        let at = unit.body.at;
        let ended = unit.health <= 0.0;
        if ended {
            self.end(id, UnitEnd::Killed, by);
        }
        Some(Hurt { at, taken, woke, ended })
    }

    /// A hand or a sword at the unit numbered `id`, by whoever is in seat
    /// `hitter`, from `from` across the ground, on the run if `running`,
    /// for `damage`: as a blow at a player, nothing on one of the hitter's
    /// own team nor on one still reeling from the last that took
    /// ([`HURT_TIME`]). A walker that was not lying down is knocked as one
    /// of the computer's players is ([`Body::knock_by`]); a car is knocked
    /// by nothing; and a blow that wakes a sleeper knocks it as a sleeping
    /// player (since 2026-12-15, [`Down::knocked`]: the one rule for both,
    /// mine; until then, and with the switch off, nowhere).
    pub fn strike(&mut self, id: u32, hitter: usize, from: Vec2, running: bool, damage: f32) -> Option<Hurt> {
        self.strike_hard(id, hitter, from, running, damage, 1.0)
    }

    /// [`Units::strike`], the walker knocked `back` times as far across the
    /// ground as a plain blow knocks it, and no higher: twice by a giant's
    /// hand or sword (since 2026-12-14, the integrator's joining of two
    /// lanes: Hajun's "your punches knock 2x as far" is of a giant's blows,
    /// and a Knight or a Graveyard's zombie is knocked as a player is;
    /// [`super::black::giant::knock_given`]).
    pub fn strike_hard(&mut self, id: u32, hitter: usize, from: Vec2, running: bool, damage: f32, back: f32) -> Option<Hurt> {
        let unit = self.get_mut(id)?;
        if unit.team() == arena_team(hitter) || unit.reel > 0.0 {
            return None;
        }
        unit.reel = HURT_TIME;
        let knocks = unit.kind.walks() && unit.lying.knockable();
        let hurt = self.hurt(id, damage, Some(hitter))?;
        if knocks
            && !hurt.ended
            && let Some(unit) = self.get_mut(id)
        {
            unit.knocked(from, running, back, 1.0);
        }
        Some(hurt)
    }

    /// A blast from `from` across the ground, of someone of `team`'s, by
    /// whoever is in seat `by` if anyone: `damage` off every unit of
    /// another team whose feet it `reaches`, and a walker that was not
    /// lying down (or lay asleep, since 2026-12-15: [`Down::knocked`])
    /// knocked by `knock`, as hard away and upward as a punch's so many
    /// times, if it knocks. Which it hurt, and how.
    pub fn blast(
        &mut self,
        reaches: &dyn Fn(Vec3) -> bool,
        from: Vec2,
        team: u8,
        damage: f32,
        by: Option<usize>,
        knock: Option<(f32, f32)>,
    ) -> Vec<(u32, Hurt)> {
        let reached: Vec<(u32, bool)> = self
            .units
            .iter()
            .filter(|unit| unit.team() != team && reaches(unit.body.at))
            .map(|unit| (unit.id, unit.kind.walks() && unit.lying.knockable()))
            .collect();
        let mut hurt = Vec::new();
        for (id, knocks) in reached {
            let Some(done) = self.hurt(id, damage, by) else {
                continue;
            };
            if let Some((back, up)) = knock
                && knocks
                && !done.ended
                && let Some(unit) = self.get_mut(id)
            {
                unit.knocked(from, false, back, up);
            }
            hurt.push((id, done));
        }
        hurt
    }

    /// A bus's front has come to the unit numbered `id`: a car is ended by
    /// it ([`UnitEnd::RunOver`]); a walker not lying flat already (asleep,
    /// it is woken) takes [`SQUASH_DAMAGE`] and, still standing, lies flat
    /// for [`SQUASH_SECS`], as a player does. Nobody's doing. What it did.
    pub fn run_over(&mut self, id: u32) -> Option<Hurt> {
        let unit = self.get(id)?;
        let at = unit.body.at;
        if !unit.kind.walks() {
            self.end(id, UnitEnd::RunOver, None);
            return Some(Hurt {
                at,
                taken: 0.0,
                woke: false,
                ended: true,
            });
        }
        if unit.lying.how().is_some_and(|how| how != Down::Asleep) {
            return None;
        }
        let hurt = self.hurt(id, SQUASH_DAMAGE, None)?;
        if !hurt.ended {
            self.lay(id, Down::RunOver, SQUASH_SECS);
            if let Some(unit) = self.get_mut(id) {
                unit.body.shove = Vec2::ZERO;
                unit.body.lift = unit.body.lift.min(0.0);
            }
        }
        Some(hurt)
    }

    /// Lays the walking unit numbered `id` down as `kind` for `secs`, by
    /// the one rule ([`Lying::lay`]): until when is the host's clock and
    /// what is left. Whether anything changed; a car lies down for nothing.
    pub fn lay(&mut self, id: u32, kind: Down, secs: f32) -> bool {
        let now = self.now;
        let Some(unit) = self.get_mut(id) else {
            return false;
        };
        if !unit.kind.walks() || !unit.lying.lay(kind, secs) {
            return false;
        }
        unit.until = now + f64::from(unit.lying.left);
        true
    }

    /// How the unit numbered `id` lies, if it does.
    pub fn down(&self, id: u32) -> Option<Down> {
        self.get(id).and_then(Unit::down)
    }

    /// Ends the unit numbered `id`, `why`, by whoever is in seat `by` if
    /// anyone: gone, and told once ([`Units::take_ended`]). Whether there
    /// was such a unit.
    pub fn end(&mut self, id: u32, why: UnitEnd, by: Option<usize>) -> bool {
        let Some(index) = self.units.iter().position(|unit| unit.id == id) else {
            return false;
        };
        let unit = self.units.remove(index);
        self.ended.push(Ended {
            id,
            kind: unit.kind,
            owner: unit.owner,
            at: unit.body.at,
            why,
            by: by.map(|by| by as u8),
        });
        true
    }

    /// Every unit gone with the game, telling nothing.
    pub fn clear(&mut self) {
        self.units.clear();
        self.ended.clear();
    }

    /// Every end since this was last asked, each once, in the order they
    /// came.
    pub fn take_ended(&mut self) -> Vec<Ended> {
        std::mem::take(&mut self.ended)
    }

    /// Every unit a sentry or an anchor's laser may aim at: all but the
    /// unseen.
    pub fn marks(&self) -> Vec<Mark> {
        self.units
            .iter()
            .filter(|unit| !unit.unseen)
            .map(|unit| Mark {
                unit: unit.id,
                team: unit.team(),
                at: unit.body.at,
            })
            .collect()
    }

    /// Everything standing that is an enemy of `team`: the players of
    /// `standing` (by seat, where their feet are; never a seat past the
    /// eighth, sudden death's zombies being nobody's enemy) of another
    /// team, and every unit of another team that is not unseen.
    pub fn foes(&self, team: u8, standing: &[(usize, Vec3)]) -> Vec<Foe> {
        let players = standing.iter().filter(|(seat, _)| *seat < ARENA_SEATS && arena_team(*seat) != team).map(|&(seat, at)| Foe {
            who: Target::Seat(seat),
            kind: None,
            team: arena_team(seat),
            at,
        });
        let units = self.units.iter().filter(|unit| !unit.unseen && unit.team() != team).map(|unit| Foe {
            who: Target::Unit(unit.id),
            kind: Some(unit.kind),
            team: unit.team(),
            at: unit.body.at,
        });
        players.chain(units).collect()
    }

    /// What the room is sent of `unit` ([`crate::UnitSeen`]).
    pub fn seen(&self, unit: &Unit) -> crate::UnitSeen {
        crate::UnitSeen {
            id: unit.id,
            kind: unit.kind,
            owner: unit.owner,
            health: unit.health,
            full: unit.full,
            down: unit.lying.how().map(|how| (how, unit.until)),
            unseen: unit.unseen,
            giant: unit.giant,
            ends: unit.ends,
        }
    }
}

/// The nearest unit of `marks` of another team than `team` to `foot`,
/// within `reach` across the ground of it and `high` over or under `height`,
/// with how far, squared, across the ground: what [`super::sentry_aim`] and
/// [`super::laser_aim`] weigh against the nearest player.
pub(super) fn nearest_mark(marks: &[Mark], team: u8, foot: Vec2, height: f32, reach: f32, high: f32) -> Option<(u32, f32)> {
    marks
        .iter()
        .filter(|mark| mark.team != team && (mark.at.y - height).abs() <= high)
        .map(|mark| (mark.unit, mark.at.xz().distance_squared(foot)))
        .filter(|(_, far)| *far <= reach * reach)
        .min_by(|a, b| a.1.total_cmp(&b.1))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn units() -> Units {
        let mut units = Units::default();
        units.tick(0.0, 100.0, -50.0);
        units
    }

    #[test]
    fn a_unit_given_an_end_goes_then_by_nobody_counting_down_to_it_and_one_with_none_stays() {
        let mut units = units();
        let timed = units.make(UnitKind::Ghoul, 2, Vec3::ZERO, 0.0, 60.0);
        let kept = units.make(UnitKind::Ghoul, 2, Vec3::X, 0.0, 60.0);
        units.lasts_until(timed, Some(160.0));
        assert_eq!(units.get(timed).unwrap().lasts, Some(60.0));
        assert_eq!(units.seen(units.get(timed).unwrap()).ends, Some(160.0));
        assert_eq!((units.get(kept).unwrap().ends, units.seen(units.get(kept).unwrap()).ends), (None, None));
        units.tick(1.0, 159.5, -50.0);
        assert_eq!(units.get(timed).unwrap().lasts, Some(0.5));
        assert!(units.take_ended().is_empty());
        // Killed sooner, gone sooner, as ever.
        let killed = units.make(UnitKind::Ghoul, 2, Vec3::Z, 0.0, 60.0);
        units.lasts_until(killed, Some(160.0));
        units.hurt(killed, 60.0, Some(5));
        assert_eq!(units.take_ended().iter().map(|end| (end.id, end.why, end.by)).collect::<Vec<_>>(), vec![(killed, UnitEnd::Killed, Some(5))]);
        units.tick(0.5, 160.0, -50.0);
        let ended = units.take_ended();
        assert_eq!(ended.len(), 1);
        assert_eq!((ended[0].id, ended[0].why, ended[0].by, ended[0].owner), (timed, UnitEnd::Ended, None, 2));
        units.tick(1_000.0, 2_000.0, -50.0);
        assert!(units.take_ended().is_empty());
        assert!(units.get(kept).is_some_and(|unit| unit.lasts.is_none()));
    }

    #[test]
    fn numbers_count_up_from_one_and_are_never_used_again() {
        let mut units = units();
        let a = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, 80.0);
        let b = units.make(UnitKind::Ghoul, 1, Vec3::X, 0.0, 60.0);
        assert_eq!((a, b), (1, 2));
        assert!(units.end(a, UnitEnd::Ended, None));
        assert!(!units.end(a, UnitEnd::Ended, None), "ended once");
        let c = units.make(UnitKind::Car, 0, Vec3::ZERO, 0.0, 40.0);
        assert_eq!(c, 3);
        assert_eq!(units.owned(0, UnitKind::Car), vec![3]);
        assert_eq!(units.get(b).map(|unit| (unit.kind, unit.owner, unit.health, unit.full)), Some((UnitKind::Ghoul, 1, 60.0, 60.0)));
        assert_eq!(units.take_ended(), vec![Ended { id: 1, kind: UnitKind::Knight, owner: 0, at: Vec3::ZERO, why: UnitEnd::Ended, by: None }]);
        assert!(units.take_ended().is_empty(), "each told once");
    }

    #[test]
    fn a_ninth_takes_the_place_of_the_oldest_by_owned() {
        let mut units = units();
        let ids: Vec<u32> = (0..9).map(|_| units.make(UnitKind::Ghoul, 2, Vec3::ZERO, 0.0, 60.0)).collect();
        units.make(UnitKind::Ghoul, 3, Vec3::ZERO, 0.0, 60.0);
        assert_eq!(units.owned(2, UnitKind::Ghoul), ids);
        let oldest = units.owned(2, UnitKind::Ghoul)[0];
        assert!(units.end(oldest, UnitEnd::Ended, None));
        assert_eq!(units.owned(2, UnitKind::Ghoul).len(), 8);
    }

    #[test]
    fn a_hand_refuses_its_own_team_and_a_reeling_unit_and_knocks_a_walker_standing() {
        let mut units = units();
        let knight = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, 80.0);
        let car = units.make(UnitKind::Car, 0, Vec3::new(5.0, 0.0, 0.0), 0.0, 40.0);
        // Seat 4 is team 0's, as the owner's: no blow lands.
        assert_eq!(units.strike(knight, 4, Vec2::new(0.0, 1.0), false, 12.0), None);
        let hurt = units.strike(knight, 1, Vec2::new(0.0, 1.0), true, 12.0).unwrap();
        assert_eq!((hurt.taken, hurt.woke, hurt.ended), (12.0, false, false));
        let body = units.get(knight).unwrap().body;
        assert!(body.shove.y < 0.0 && body.lift > 0.0, "knocked away from the hitter: {body:?}");
        assert_eq!(units.strike(knight, 1, Vec2::new(0.0, 1.0), true, 12.0), None, "still reeling");
        units.tick(HURT_TIME + 0.01, 101.0, -50.0);
        assert!(units.strike(knight, 1, Vec2::new(0.0, 1.0), false, 12.0).is_some());
        assert_eq!(units.get(knight).unwrap().health, 56.0);
        // A giant's blow knocks a walker twice as far across the ground,
        // and no higher.
        let plain = units.make(UnitKind::Ghoul, 0, Vec3::new(20.0, 0.0, 0.0), 0.0, 60.0);
        let hard = units.make(UnitKind::Ghoul, 0, Vec3::new(40.0, 0.0, 0.0), 0.0, 60.0);
        units.strike(plain, 1, Vec2::new(20.0, 1.0), false, 12.0).unwrap();
        units.strike_hard(hard, 1, Vec2::new(40.0, 1.0), false, 12.0, 2.0).unwrap();
        let (plain, hard) = (units.get(plain).unwrap().body, units.get(hard).unwrap().body);
        assert!((hard.shove.length() - 2.0 * plain.shove.length()).abs() < 1e-4 && plain.shove.length() > 0.0, "{plain:?} {hard:?}");
        assert_eq!(hard.lift, plain.lift);
        // A giant of a unit (a Knight whose owner is one) is knocked half
        // as far, and as high.
        let big = units.make(UnitKind::Knight, 0, Vec3::new(60.0, 0.0, 0.0), 0.0, 80.0);
        units.get_mut(big).unwrap().giant = true;
        units.strike(big, 1, Vec2::new(60.0, 1.0), false, 12.0).unwrap();
        let big = units.get(big).unwrap().body;
        assert!((big.shove.length() - 0.5 * plain.shove.length()).abs() < 1e-4, "{plain:?} {big:?}");
        assert_eq!(big.lift, plain.lift);
        // A car is hurt and knocked by nothing.
        units.strike(car, 1, Vec2::new(5.0, 1.0), true, 12.0).unwrap();
        let car_body = units.get(car).unwrap().body;
        assert_eq!((car_body.shove, car_body.lift), (Vec2::ZERO, 0.0));
        assert_eq!(units.get(car).unwrap().health, 28.0);
        // Nor a walker lying down.
        let ghoul = units.make(UnitKind::Ghoul, 0, Vec3::new(-5.0, 0.0, 0.0), 0.0, 60.0);
        assert!(units.lay(ghoul, Down::Slammed, 2.0));
        units.strike(ghoul, 1, Vec2::new(-5.0, 1.0), true, 12.0).unwrap();
        let ghoul_body = units.get(ghoul).unwrap().body;
        assert_eq!((ghoul_body.shove, ghoul_body.lift), (Vec2::ZERO, 0.0));
    }

    #[test]
    fn hurt_to_nothing_ends_it_once_with_why_and_by_whom() {
        let mut units = units();
        let ghoul = units.make(UnitKind::Ghoul, 0, Vec3::new(1.0, 0.0, 2.0), 0.0, 20.0);
        let hurt = units.hurt(ghoul, 15.0, Some(3)).unwrap();
        assert!(!hurt.ended);
        let hurt = units.hurt(ghoul, 15.0, Some(5)).unwrap();
        assert_eq!((hurt.taken, hurt.ended), (5.0, true));
        assert_eq!(units.hurt(ghoul, 15.0, Some(5)), None, "gone");
        assert_eq!(
            units.take_ended(),
            vec![Ended { id: ghoul, kind: UnitKind::Ghoul, owner: 0, at: Vec3::new(1.0, 0.0, 2.0), why: UnitEnd::Killed, by: Some(5) }]
        );
    }

    #[test]
    fn a_sleeper_is_woken_before_the_damage_and_knocked_by_that_blow_as_the_switch_says() {
        let mut units = units();
        let knight = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, 80.0);
        assert!(units.lay(knight, Down::Asleep, 5.0));
        assert_eq!(units.get(knight).unwrap().until, 105.0);
        assert_eq!(units.down(knight), Some(Down::Asleep));
        let hurt = units.strike(knight, 1, Vec2::new(0.0, 1.0), true, 12.0).unwrap();
        assert!(hurt.woke);
        assert_eq!(units.down(knight), None);
        let body = units.get(knight).unwrap().body;
        if crate::bridge_wars::black::dart::SLEEPERS_KNOCKED {
            // Since 2026-12-15: knocked as a sleeping player is, away from
            // whoever hit it (mine, the one rule for both).
            assert!(body.shove.y < 0.0 && body.lift > 0.0, "{body:?}");
        } else {
            assert_eq!((body.shove, body.lift), (Vec2::ZERO, 0.0), "the blow that woke knocks nowhere");
        }
        // Slammed, a blow knocks it nowhere, the switch on or off.
        let slammed = units.make(UnitKind::Knight, 0, Vec3::new(4.0, 0.0, 0.0), 0.0, 80.0);
        assert!(units.lay(slammed, Down::Slammed, 2.0));
        assert!(!units.strike(slammed, 1, Vec2::new(4.0, 1.0), true, 12.0).unwrap().woke);
        let body = units.get(slammed).unwrap().body;
        assert_eq!((body.shove, body.lift), (Vec2::ZERO, 0.0), "groundslam is ok");
        assert_eq!(units.down(slammed), Some(Down::Slammed));
        // Woken by any hurt, a sentry's shot or a laser's too.
        assert!(units.lay(knight, Down::Asleep, 5.0));
        assert!(units.hurt(knight, 8.0, None).unwrap().woke);
        // And a car sleeps never.
        let car = units.make(UnitKind::Car, 0, Vec3::ZERO, 0.0, 40.0);
        assert!(!units.lay(car, Down::Asleep, 5.0));
        assert!(!units.lay(car, Down::Slammed, 2.0));
        assert_eq!(units.down(car), None);
    }

    #[test]
    fn a_blast_hurts_another_team_s_alone_and_knocks_the_walkers_standing() {
        let mut units = units();
        let ours = units.make(UnitKind::Knight, 1, Vec3::new(1.0, 0.0, 0.0), 0.0, 80.0);
        let theirs = units.make(UnitKind::Ghoul, 2, Vec3::new(-1.0, 0.0, 0.0), 0.0, 60.0);
        let car = units.make(UnitKind::Car, 3, Vec3::new(0.0, 0.0, 1.0), 0.0, 40.0);
        let far = units.make(UnitKind::Ghoul, 2, Vec3::new(30.0, 0.0, 0.0), 0.0, 60.0);
        let centre = Vec3::new(0.0, 1.0, 0.0);
        let hurt = units.blast(&|feet| in_reach_of(centre, 4.0, feet), Vec2::ZERO, 1, 20.0, Some(5), Some((1.8, 1.4)));
        let ids: Vec<u32> = hurt.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, vec![theirs, car]);
        assert_eq!(units.get(ours).unwrap().health, 80.0);
        assert_eq!(units.get(far).unwrap().health, 60.0);
        assert!(units.get(theirs).unwrap().body.shove.x < 0.0, "knocked away");
        assert_eq!(units.get(car).unwrap().body.shove, Vec2::ZERO, "a car is not knocked");
        assert_eq!(units.get(car).unwrap().health, 20.0);
        // A walker asleep is woken and knocked as the switch says (since
        // 2026-12-15); one slammed, never.
        let mut units = self::units();
        let asleep = units.make(UnitKind::Ghoul, 2, Vec3::new(-1.0, 0.0, 0.0), 0.0, 60.0);
        let slammed = units.make(UnitKind::Ghoul, 2, Vec3::new(1.0, 0.0, 0.0), 0.0, 60.0);
        assert!(units.lay(asleep, Down::Asleep, 5.0) && units.lay(slammed, Down::Slammed, 2.0));
        units.blast(&|feet| in_reach_of(centre, 4.0, feet), Vec2::ZERO, 1, 20.0, Some(5), Some((1.8, 1.4)));
        assert_eq!(units.down(asleep), None, "woken");
        let knocked = units.get(asleep).unwrap().body.shove.x < 0.0;
        assert_eq!(knocked, crate::bridge_wars::black::dart::SLEEPERS_KNOCKED);
        assert_eq!(units.get(slammed).unwrap().body.shove, Vec2::ZERO);
        assert_eq!(units.down(slammed), Some(Down::Slammed));
    }

    #[test]
    fn a_bus_lays_a_walker_flat_once_and_ends_a_car() {
        let mut units = units();
        let ghoul = units.make(UnitKind::Ghoul, 0, Vec3::ZERO, 0.0, 60.0);
        let car = units.make(UnitKind::Car, 0, Vec3::X, 0.0, 40.0);
        let hurt = units.run_over(ghoul).unwrap();
        assert_eq!(hurt.taken, SQUASH_DAMAGE);
        assert_eq!(units.down(ghoul), Some(Down::RunOver));
        assert_eq!(units.get(ghoul).unwrap().until, 100.0 + f64::from(SQUASH_SECS));
        assert_eq!(units.run_over(ghoul), None, "not twice");
        assert_eq!(units.get(ghoul).unwrap().health, 40.0);
        assert!(units.run_over(car).unwrap().ended);
        assert_eq!(units.take_ended().last().map(|end| (end.id, end.why, end.by)), Some((car, UnitEnd::RunOver, None)));
        // Asleep, it is woken by it and laid flat.
        let knight = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, 80.0);
        units.lay(knight, Down::Asleep, 5.0);
        let hurt = units.run_over(knight).unwrap();
        assert!(hurt.woke);
        assert_eq!(units.down(knight), Some(Down::RunOver));
        // Up again once its while is.
        units.tick(SQUASH_SECS + 0.1, 111.0, -50.0);
        assert_eq!(units.down(ghoul), None);
    }

    #[test]
    fn under_the_void_it_has_fallen_by_whoever_hit_it_a_moment_before() {
        let mut units = units();
        let knocked = units.make(UnitKind::Knight, 0, Vec3::ZERO, 0.0, 80.0);
        let long_ago = units.make(UnitKind::Ghoul, 0, Vec3::ZERO, 0.0, 60.0);
        let nobody = units.make(UnitKind::Car, 0, Vec3::ZERO, 0.0, 40.0);
        units.hurt(long_ago, 1.0, Some(2));
        units.tick(CREDIT_SECS + 0.5, 106.0, -50.0);
        units.hurt(knocked, 1.0, Some(3));
        for id in [knocked, long_ago, nobody] {
            units.get_mut(id).unwrap().body.at.y = -60.0;
        }
        units.tick(0.1, 106.1, -50.0);
        let ends: Vec<(u32, UnitEnd, Option<u8>)> = units.take_ended().iter().map(|end| (end.id, end.why, end.by)).collect();
        assert_eq!(ends, vec![(knocked, UnitEnd::Fell, Some(3)), (long_ago, UnitEnd::Fell, None), (nobody, UnitEnd::Fell, None)]);
        assert!(units.all().is_empty());
    }

    #[test]
    fn marks_and_foes_leave_out_the_unseen_their_own_team_and_the_zombies() {
        let mut units = units();
        let seen = units.make(UnitKind::Knight, 1, Vec3::X, 0.0, 80.0);
        let unseen = units.make(UnitKind::Knight, 1, Vec3::Z, 0.0, 80.0);
        units.get_mut(unseen).unwrap().unseen = true;
        let ours = units.make(UnitKind::Ghoul, 0, Vec3::Y, 0.0, 60.0);
        let marks = units.marks();
        assert_eq!(marks.iter().map(|mark| mark.unit).collect::<Vec<_>>(), vec![seen, ours]);
        let standing = [(1, Vec3::ONE), (4, Vec3::ONE), (9, Vec3::ONE), (2, Vec3::NEG_ONE)];
        let foes = units.foes(0, &standing);
        let who: Vec<Target> = foes.iter().map(|foe| foe.who).collect();
        assert_eq!(who, vec![Target::Seat(1), Target::Seat(2), Target::Unit(seen)]);
        assert_eq!(foes[2].kind, Some(UnitKind::Knight));
        assert_eq!(foes[0].kind, None);
    }

    #[test]
    fn what_the_room_is_sent_says_how_it_lies_and_until_when() {
        let mut units = units();
        let ghoul = units.make(UnitKind::Ghoul, 6, Vec3::ZERO, 0.0, 60.0);
        let seen = units.seen(units.get(ghoul).unwrap());
        assert_eq!((seen.id, seen.kind, seen.owner, seen.health, seen.full, seen.down), (ghoul, UnitKind::Ghoul, 6, 60.0, 60.0, None));
        units.lay(ghoul, Down::Slammed, 2.0);
        let seen = units.seen(units.get(ghoul).unwrap());
        assert_eq!(seen.down, Some((Down::Slammed, 102.0)));
        let bytes = postcard::to_allocvec(&seen).unwrap();
        assert_eq!(postcard::from_bytes::<crate::UnitSeen>(&bytes).unwrap(), seen);
    }

    #[test]
    fn a_walker_lying_down_walks_nowhere_and_a_car_is_put() {
        let nav = Nav::new(std::sync::Arc::new(crate::nav::Grid::blank(4, 4, Vec2::splat(-2.0))));
        let mut units = units();
        let knight = units.make(UnitKind::Knight, 0, Vec3::new(0.0, -100.0, 0.0), 0.0, 80.0);
        units.lay(knight, Down::Asleep, 5.0);
        units.step(knight, &nav, Vec2::new(5.0, 0.0), 0.1);
        assert_eq!(units.get(knight).unwrap().body.at.x, 0.0);
        let car = units.make(UnitKind::Car, 0, Vec3::ZERO, 0.0, 40.0);
        units.put(car, Vec3::new(3.0, 1.0, 4.0), 1.0);
        let unit = units.get(car).unwrap();
        assert_eq!((unit.body.at, unit.body.yaw), (Vec3::new(3.0, 1.0, 4.0), 1.0));
    }
}
