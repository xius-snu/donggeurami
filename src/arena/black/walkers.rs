//! The Knight and the Graveyard's zombies in a game this device runs,
//! offline (since 2026-12-13, the `minions` lane's): what the server does
//! online (`server/src/arena/black/{knight,graveyard,walkers}.rs`), here
//! by the same rules (`roundtown_net::bridge_wars::black::{knight,
//! graveyard, walkers}`).
//!
//! What this device's game keeps of both is [`Offline`]: the Knights, the
//! rings lying and the zombies risen in them, each kind's minds; filled as
//! each is used (`knight::used`, `graveyard::used`) and gone with the game.
//! [`walk`] is a frame of them: rings risen in and gone, Knights ended and
//! their owners' buttons kept, and every Knight and zombie walked by its
//! mind on its own legs alone (`units::step_offline` steps every unit with
//! no walk, which lifts, drops and knocks it; any other of their kinds,
//! made by hand, is stood as the hooks stand one), its blow dealt by its
//! owner's doing as a blow of the computer's players is. Since 2026-12-15
//! a zombie goes a minute after its throw (`graveyard::GHOULS_GO`: told
//! its end as it rises, which the units' own tick keeps), and its
//! thrower's button counts the seconds of those that go last
//! (`Kit::graveyard_until`), as the server's `Game::haunt` does.

use std::collections::HashMap;

use roundtown_net::bots::Dice;
use roundtown_net::bridge_wars::black::graveyard::{
    GHOUL_DAMAGE, GHOUL_HEALTH, GHOULS, GHOULS_EACH, GHOULS_GO, RING_LASTS, ghouls_end, rises_at, rising_spot,
};
use roundtown_net::bridge_wars::black::knight::{GUARDS, Tally, knight_damage, knight_knocks};
use roundtown_net::bridge_wars::black::walkers::{Around, Blow, Minds, Owner, Post, walk_only};
use roundtown_net::UnitSeen;
use roundtown_net::bridge_wars::units::{Target, UnitEnd, UnitKind};

use super::super::units::Gone;
use super::super::*;
use crate::black::graveyard::Rings;

pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Offline>()
        .add_systems(Update, walk.after(crate::move_bodies).before(super::super::reap));
}

/// A Knight in this device's game: its unit's number, whose, when in the
/// fight it ends and what its owner's button says of it, what it has of
/// its owner, and whether it struck the frame before.
pub(super) struct Knight {
    pub(super) id: u32,
    pub(super) seat: usize,
    pub(super) ends: (f32, u16),
    pub(super) tally: Tally,
    pub(super) attacked: bool,
}

/// A Graveyard's ring lying: whose, where its middle is, which way it was
/// thrown, when it was put down by the town's clock, how long ago in the
/// fight's own seconds, how many have risen in it, and until when in whole
/// seconds into the fight its zombies stand, as its thrower's button
/// counts them (since 2026-12-15, `graveyard::graveyard_until`).
pub(super) struct Ring {
    pub(super) seat: usize,
    pub(super) at: Vec3,
    pub(super) heading: f32,
    pub(super) since: f64,
    pub(super) age: f32,
    pub(super) risen: usize,
    pub(super) until: u16,
}

/// What this device's own game keeps of its Knights and Graveyards: which
/// game it is of, the Knights, the rings lying, the zombies risen still
/// about, each with until when its thrower's button counts it, each kind's
/// minds, and the dice where a zombie rises is thrown by.
#[derive(Resource)]
pub(super) struct Offline {
    game: Option<u32>,
    pub(super) knights: Vec<Knight>,
    pub(super) rings: Vec<Ring>,
    risen: Vec<(u32, u16)>,
    knight_minds: Minds,
    ghoul_minds: Minds,
    dice: Dice,
}

impl Default for Offline {
    fn default() -> Self {
        Self {
            game: None,
            knights: Vec::new(),
            rings: Vec::new(),
            risen: Vec::new(),
            knight_minds: Minds::new(fastrand::u64(..)),
            ghoul_minds: Minds::new(fastrand::u64(..)),
            dice: Dice::new(fastrand::u64(..)),
        }
    }
}

/// A walker's blow to be dealt: which walker's (its unit's number), whose,
/// the blow, what it takes off a player before their shield and off a
/// unit, with what, and how hard it knocks a unit.
struct Dealt {
    by: u32,
    owner: usize,
    blow: Blow,
    damage: f32,
    with: Weapon,
    knocks: f32,
}

/// A frame of this device's game's Knights and Graveyards, offline: see
/// the module's words. Nothing of it with no game of its own, which leaves
/// nothing of either behind.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn walk(
    time: Res<Time>,
    game: Option<ResMut<Game>>,
    mut offline: ResMut<Offline>,
    mut rings: ResMut<Rings>,
    mut gone: MessageReader<Gone>,
    mut bodies: Query<(&Transform, &mut Health, &mut Shove, &mut PlayerJump, Has<Dead>), (With<WalkCycle>, Without<UnitSeen>)>,
    mut fed: MessageWriter<Fed>,
    shown: Res<super::super::units::Shown>,
    mut commands: Commands,
) {
    let Some(mut game) = game.filter(|game| !game.online) else {
        gone.clear();
        if offline.game.is_some() {
            *offline = Offline::default();
        }
        if !rings.0.is_empty() {
            rings.0.clear();
        }
        return;
    };
    let game = &mut *game;
    if offline.game != Some(game.id) {
        *offline = Offline {
            game: Some(game.id),
            ..Offline::default()
        };
    }
    let offline = &mut *offline;
    // What has ended: its mind with it, and a Knight's owner's button free.
    for Gone(end) in gone.read().copied() {
        match end.kind {
            UnitKind::Knight => {
                offline.knight_minds.forget(end.id);
                if let Some(index) = offline.knights.iter().position(|knight| knight.id == end.id) {
                    let knight = offline.knights.remove(index);
                    if let Some(kit) = game.outfits.kits.get_mut(knight.seat)
                        && kit.knight_until == knight.ends.1
                    {
                        kit.knight_until = 0;
                    }
                }
            }
            UnitKind::Ghoul => {
                offline.ghoul_minds.forget(end.id);
                offline.risen.retain(|&(id, _)| id != end.id);
            }
            UnitKind::Car => {}
        }
    }
    if !game.playing() {
        return;
    }
    let Some(nav) = game.brains.as_deref().map(|brains| &brains.nav) else {
        return;
    };
    let dt = time.delta_secs();
    let elapsed = game.elapsed;
    // Where each seat's body stands, alive.
    let alive: HashMap<usize, Vec3> = game
        .bodies
        .iter()
        .enumerate()
        .filter_map(|(seat, body)| {
            let (place, _, _, _, dead) = bodies.get(body.as_ref().copied()?).ok()?;
            (!dead).then_some((seat, place.translation))
        })
        .collect();
    // Knights: ended as their time is up; their seconds on their owner's
    // button again once they are back from the dead.
    for knight in &offline.knights {
        if elapsed >= knight.ends.0 {
            game.units.end(knight.id, UnitEnd::Ended, None);
        } else if alive.contains_key(&knight.seat)
            && let Some(kit) = game.outfits.kits.get_mut(knight.seat)
            && kit.knight_until != knight.ends.1
        {
            kit.knight_until = knight.ends.1;
        }
    }
    // Rings: older, a zombie risen in each at its times, gone at the end.
    let mut risings = Vec::new();
    for ring in &mut offline.rings {
        ring.age += dt;
        while ring.risen < GHOULS && ring.age >= rises_at(ring.risen) {
            ring.risen += 1;
            risings.push((ring.seat, ring.at, ring.heading, ring.since, ring.until));
        }
    }
    offline.rings.retain(|ring| ring.age < RING_LASTS);
    let lying: Vec<(u8, Vec3, f64)> = offline.rings.iter().map(|ring| (ring.seat as u8, ring.at, ring.since)).collect();
    if rings.0 != lying {
        rings.0 = lying;
    }
    for (seat, ring, heading, since, until) in risings {
        let dice = &mut offline.dice;
        let Some(spot) = rising_spot(nav, ring, &mut || dice.roll()) else {
            continue;
        };
        let theirs = game.units.owned(seat, UnitKind::Ghoul);
        if theirs.len() >= GHOULS_EACH
            && let Some(&oldest) = theirs.iter().min()
        {
            game.units.end(oldest, UnitEnd::Ended, None);
        }
        let id = game.units.make(UnitKind::Ghoul, seat, spot, heading, GHOUL_HEALTH);
        game.units.lasts_until(id, ghouls_end(since));
        offline.risen.push((id, until));
        info!("seat {seat}'s Graveyard raised zombie {id} at {spot:.1}");
    }
    // Each thrower's button as what of theirs stands, while they are
    // alive (since 2026-12-15): the server's `Game::haunt` over again.
    if GHOULS_GO {
        let mut most = [0u16; ARENA_SEATS];
        for ring in offline.rings.iter().filter(|ring| ring.risen < GHOULS && ring.seat < ARENA_SEATS) {
            most[ring.seat] = most[ring.seat].max(ring.until);
        }
        for &(id, until) in &offline.risen {
            if let Some(unit) = game.units.get(id)
                && let Some(most) = most.get_mut(usize::from(unit.owner))
            {
                *most = (*most).max(until);
            }
        }
        for (seat, until) in most.into_iter().enumerate() {
            if alive.contains_key(&seat)
                && let Some(kit) = game.outfits.kits.get_mut(seat)
                && kit.graveyard_until != until
            {
                kit.graveyard_until = until;
            }
        }
    }
    // Every Knight and zombie walked by its mind, and its blow kept to be
    // dealt; any other of their kinds left as it is.
    let walkers: Vec<(u32, Vec3)> = game.units.all().iter().filter(|unit| unit.kind.walks()).map(|unit| (unit.id, unit.at())).collect();
    let mut dealt = Vec::new();
    for &(id, _) in &walkers {
        let Some(mut unit) = game.units.get(id).copied() else {
            continue;
        };
        let team = unit.team();
        let foes = game.units.foes(team, &game.standing);
        let walk = match unit.kind {
            UnitKind::Knight => match offline.knights.iter_mut().find(|knight| knight.id == id) {
                Some(knight) => {
                    let seat = knight.seat;
                    let owner = alive.get(&seat).map(|&at| Owner {
                        at,
                        kit: game.outfits.kit(seat),
                    });
                    let kit = owner.map(|owner| owner.kit).unwrap_or_default();
                    let attacked = std::mem::take(&mut knight.attacked);
                    knight.tally.follow(&mut unit, &kit, elapsed, owner.is_some(), attacked);
                    // (A Knight that guards keeps to its team's island,
                    // since later on 2026-12-15, its anchor standing or not.)
                    let post = GUARDS.then(|| Post::of(nav, team, game.anchors[usize::from(team) % ARENA_TEAMS] > 0.0));
                    let around = Around {
                        nav,
                        foes: &foes,
                        walkers: &walkers,
                        owner,
                        elapsed,
                        post,
                    };
                    let stepped = offline.knight_minds.step(&mut unit, &around, dt);
                    if let Some(blow) = stepped.blow {
                        knight.attacked = true;
                        dealt.push(Dealt {
                            by: id,
                            owner: seat,
                            blow,
                            damage: knight_damage(&game.outfits.team(seat)),
                            with: Weapon::Knight,
                            knocks: knight_knocks(unit.giant),
                        });
                    }
                    stepped.walk
                }
                None => Vec2::ZERO,
            },
            UnitKind::Ghoul if offline.risen.iter().any(|&(risen, _)| risen == id) => {
                let around = Around {
                    nav,
                    foes: &foes,
                    walkers: &walkers,
                    owner: None,
                    elapsed,
                    post: None,
                };
                let stepped = offline.ghoul_minds.step(&mut unit, &around, dt);
                if let Some(blow) = stepped.blow {
                    dealt.push(Dealt {
                        by: id,
                        owner: usize::from(unit.owner),
                        blow,
                        damage: GHOUL_DAMAGE,
                        with: Weapon::Ghoul,
                        knocks: 1.0,
                    });
                }
                stepped.walk
            }
            _ => continue,
        };
        // Walked on its legs alone: `units::step_offline` steps every unit
        // with no walk, which lifts, drops and knocks it.
        walk_only(&mut unit.body, nav, walk, dt);
        if let Some(stands) = game.units.get_mut(id) {
            *stands = unit;
        }
    }
    // The blows, as a blow of the computer's players lands offline
    // (`deal_damage`): swung, its arm and its sword, whether it lands or
    // not (the checker's, 2026-12-13: a blow landed with no swing); not on
    // one still reeling, through the shield, knocked, a number off, and the
    // kill the owner's.
    for Dealt {
        by,
        owner,
        blow,
        damage,
        with,
        knocks,
    } in dealt
    {
        if let Some(&body) = shown.0.get(&by) {
            commands.entity(body).try_insert(crate::Punching::next());
        }
        match blow.on {
            Target::Seat(victim) => {
                let Some(body) = game.bodies.get(victim).copied().flatten() else {
                    continue;
                };
                let Ok((place, mut health, mut shove, mut jump, dead)) = bodies.get_mut(body) else {
                    continue;
                };
                if dead || arena_team(victim) == arena_team(owner) {
                    continue;
                }
                let feet = place.translation;
                // (A giant Knight's blow knocks twice as far across the
                // ground, as the server's does through `Game::harm`: the
                // integrator's joining of this lane and the Giant Potion's,
                // 2026-12-14; a zombie's and a plain Knight's once.)
                if !shove.knock_by(&mut jump, blow.from.xz(), feet.xz(), blow.running, knocks, 1.0) {
                    continue;
                }
                let damage = game.outfits.through(victim, damage);
                game.outfits.reveal(victim);
                health.take(damage);
                if let Some(said) = game.struck(victim, owner, with, feet, health.gone()) {
                    fed.write(said);
                }
                spawn_number(&mut commands, feet, damage);
                if health.gone() {
                    let dead = game.die(victim);
                    commands.entity(body).insert(dead);
                }
            }
            Target::Unit(id) => {
                let Some(unit) = game.units.get_mut(id) else {
                    continue;
                };
                if unit.team() == arena_team(owner) || unit.reel > 0.0 {
                    continue;
                }
                unit.reel = rules::HURT_TIME;
                // (Asleep, knocked as anyone since 2026-12-15:
                // `Down::knocked`.)
                let knocked = unit.kind.walks() && unit.lying.knockable();
                let Some(hurt) = game.units.hurt(id, damage, Some(owner)) else {
                    continue;
                };
                if knocked
                    && !hurt.ended
                    && let Some(unit) = game.units.get_mut(id)
                {
                    unit.knocked(blow.from.xz(), blow.running, knocks, knocks);
                }
            }
        }
    }
}
