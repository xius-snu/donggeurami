//! Graveyard on the server (since 2026-12-13; the `minions` lane's). Its
//! rules are `roundtown_net::bridge_wars::black::graveyard`'s, its zombies'
//! mind `roundtown_net::bridge_wars::black::walkers`'.
//!
//! A person's device asks it as `Use::Graveyard { heading, far }`, and a
//! bot's brain as `Order::black`; [`Game::use_black`] hands either to
//! [`Game::use_graveyard`]: the ring lies where a stick of dynamite thrown
//! so would come down, for the room to draw ([`Graveyards`], on the game's
//! own entity), and a zombie of the thrower's (a ghoul, `UnitKind::Ghoul`)
//! rises in it at a place thrown on ground or a bridge at 0.5, 1.0, 1.5
//! and 2.0 s ([`Game::graveyard_step`]), the ninth of one thrower's
//! ending the oldest. Each goes for the nearest enemy character it has a
//! way to within 14 m and hits it for 8 ([`Game::ghoul_walk`], from
//! `Game::unit_minds`), until it is killed: a death of its thrower's
//! changes nothing, and it goes with the game.
//!
//! **Since 2026-12-15 they go a minute after the release**
//! (`graveyard::GHOULS_GO`, Hajun's "60s limit"): each is told its end
//! ([`Units::lasts_until`], `graveyard::ghouls_end` of its ring's moment,
//! which the room is sent in its `UnitSeen`, and every device draws it
//! flickering up to), the units' own tick ends it then, and its thrower's
//! button counts the seconds of those that go last ([`Game::haunt`],
//! `Kit::graveyard_until`).

use roundtown_net::bots::Dice;
use roundtown_net::bridge_wars::black::graveyard::{
    GHOUL_DAMAGE, GHOUL_HEALTH, GHOULS, GHOULS_EACH, GHOULS_GO, Graveyards, RING_LASTS, ghouls_end, graveyard_until, has_ground, ring_at,
    rises_at, rising_spot,
};
use roundtown_net::bridge_wars::black::walkers::{Around, Minds};
use roundtown_net::bridge_wars::units::{UnitEnd, UnitKind};

use super::super::*;

/// A Graveyard's ring lying: whose, where its middle is, which way it was
/// thrown (its zombies rise facing that way), when it was put down by the
/// game's clock ([`Game::now`]), how long ago in the fight's own seconds,
/// how many have risen in it, and until when in whole seconds into the
/// fight its zombies stand, as its thrower's button counts them (since
/// 2026-12-15, `graveyard_until`; 0 for as long as they live).
#[derive(Debug)]
struct Ring {
    seat: usize,
    at: Vec3,
    heading: f32,
    since: f64,
    age: f32,
    risen: usize,
    until: u16,
}

/// What a game keeps of its Graveyards: the rings lying, the zombies risen
/// in them still about, by number, with until when each stands as its
/// thrower's button counts it, their minds, and the dice where in a ring each rises is thrown by (thrown from
/// the game's number as the first is used: nothing else the game throws is
/// moved by it).
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    rings: Vec<Ring>,
    risen: Vec<(u32, u16)>,
    minds: Minds,
    dice: Option<Dice>,
}

/// What of a Graveyard its room is told, out of `Game::events`: the rings
/// lying, whenever one comes or goes.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    Rings(Graveyards),
}

impl Game {
    /// The one in `seat`, standing at `at`, has aimed a Graveyard `heading`
    /// (radians, as a plank heads), to come down `far` metres off: a
    /// person's device ([`hear`]) or one of the computer's players
    /// (`Order::black`), through the one function. Whether it was used.
    /// Called only while the fight is on, for someone alive and not lying
    /// flat who holds one, every number in it a number
    /// ([`Game::use_black`]). Refused, and nothing spent, where its ring
    /// would have no ground under it for anything to rise on ("Where the
    /// ring has no ground under it, nothing rises").
    pub(in crate::arena) fn use_graveyard(&mut self, seat: usize, at: Vec3, heading: f32, far: f32) -> bool {
        let ring = ring_at(&self.nav, at, heading, far);
        if !has_ground(&self.nav, ring) {
            debug!("Bridge Wars game {}: seat {seat}'s Graveyard at {ring:.1} has no ground under it", self.id);
            return false;
        }
        if !self.outfits.spend(seat, Utility::Graveyard) {
            return false;
        }
        let since = self.now();
        self.black.graveyard.rings.push(Ring {
            seat,
            at: ring,
            heading,
            since,
            age: 0.0,
            risen: 0,
            until: graveyard_until(self.elapsed),
        });
        info!("Bridge Wars game {}: seat {seat} put a Graveyard down at {ring:.1}", self.id);
        self.tell_graveyards();
        self.haunt();
        true
    }

    /// A frame of the fight, `dt` seconds, for its Graveyards: each ring a
    /// moment older, a zombie risen in it at each of its times, and the
    /// ring gone [`RING_LASTS`] after it was put down, the room told; and
    /// each thrower's button counting what of theirs stands ([`Game::haunt`]).
    pub(in crate::arena) fn graveyard_step(&mut self, dt: f32) {
        let mut risings = Vec::new();
        for ring in &mut self.black.graveyard.rings {
            ring.age += dt;
            while ring.risen < GHOULS && ring.age >= rises_at(ring.risen) {
                ring.risen += 1;
                risings.push((ring.seat, ring.at, ring.heading, ring.since, ring.until));
            }
        }
        let lying = self.black.graveyard.rings.len();
        self.black.graveyard.rings.retain(|ring| ring.age < RING_LASTS);
        if self.black.graveyard.rings.len() != lying {
            self.tell_graveyards();
        }
        for (seat, at, heading, since, until) in risings {
            self.raise_ghoul(seat, at, heading, ghouls_end(since), until);
        }
        self.haunt();
    }

    /// Each thrower's Graveyard button as what of theirs stands (since
    /// 2026-12-15, `graveyard::GHOULS_GO`; `Kit::graveyard_until`): until
    /// when the last of their zombies stands, of a ring still raising them
    /// or risen and not yet gone, in whole seconds into the fight; nothing
    /// once none do, and their button empty with it if none is left on it
    /// (`Outfits::tick`). Written while they are alive, as the Knight's
    /// seconds are: a death empties their buttons, and they find it again
    /// as they come back.
    fn haunt(&mut self) {
        if !GHOULS_GO {
            return;
        }
        let mut until = [0u16; ARENA_SEATS];
        for ring in self.black.graveyard.rings.iter().filter(|ring| ring.risen < GHOULS && ring.seat < ARENA_SEATS) {
            until[ring.seat] = until[ring.seat].max(ring.until);
        }
        for &(id, ends) in &self.black.graveyard.risen {
            if let Some(unit) = self.units.get(id)
                && let Some(most) = until.get_mut(usize::from(unit.owner))
            {
                *most = (*most).max(ends);
            }
        }
        for (seat, until) in until.into_iter().enumerate() {
            if seat < self.outfits.kits.len() && self.alive(seat) && self.outfits.kits[seat].graveyard_until != until {
                self.outfits.kits[seat].graveyard_until = until;
            }
        }
    }

    /// A zombie of `seat`'s rises in the ring lying at `ring`, facing
    /// `heading`, at a place thrown in it on ground or a bridge, if a throw
    /// finds one; the oldest of theirs gone first if they have
    /// [`GHOULS_EACH`] already ("a ninth taking the oldest's place"). It
    /// goes at `ends` by the game's clock, if anything ends it (since
    /// 2026-12-15, `ghouls_end`), and its thrower's button counts it to
    /// `until`.
    fn raise_ghoul(&mut self, seat: usize, ring: Vec3, heading: f32, ends: Option<f64>, until: u16) {
        let id = self.id;
        let dice = self.black.graveyard.dice.get_or_insert_with(|| Dice::new(u64::from(id) ^ 0x6772_6176_6579));
        let Some(spot) = rising_spot(&self.nav, ring, &mut || dice.roll()) else {
            debug!("Bridge Wars game {id}: no ground found in seat {seat}'s Graveyard at {ring:.1}");
            return;
        };
        let theirs = self.units.owned(seat, UnitKind::Ghoul);
        if theirs.len() >= GHOULS_EACH
            && let Some(&oldest) = theirs.iter().min()
        {
            self.end_unit(oldest, UnitEnd::Ended, None);
        }
        let id = self.make_unit(UnitKind::Ghoul, seat, spot, heading, GHOUL_HEALTH);
        self.units.lasts_until(id, ends);
        self.black.graveyard.risen.push((id, until));
    }

    /// The rings lying, told to the room.
    fn tell_graveyards(&mut self) {
        let rings = Graveyards(self.black.graveyard.rings.iter().map(|ring| (ring.seat as u8, ring.at.to_array(), ring.since)).collect());
        self.events.push(Event::Black(super::Happened::Graveyard(Happened::Rings(rings))));
    }

    /// A frame of the zombie numbered `id`'s mind, `dt` seconds of it:
    /// whom it goes for and its blow, dealt by its thrower's doing
    /// ([`Game::walker_blow`]: [`GHOUL_DAMAGE`] off a player through their
    /// shield, a zombie's knock, as a blow thrown standing); how it walks,
    /// for `Game::unit_minds` to walk it by.
    pub(in crate::arena) fn ghoul_walk(&mut self, id: u32, dt: f32) -> Vec2 {
        // Only one risen in a Graveyard has a mind: one made by hand, as the
        // hooks' tests and `Try::Unit` make them, stands as it did (mine:
        // other lanes' tests make them to be hit).
        if !self.black.graveyard.risen.iter().any(|&(risen, _)| risen == id) {
            return Vec2::ZERO;
        }
        let Some(mut unit) = self.units.get(id).copied() else {
            return Vec2::ZERO;
        };
        let foes = self.foes(unit.team());
        let walkers = self.walkers_at();
        let around = Around {
            nav: &self.nav,
            foes: &foes,
            walkers: &walkers,
            owner: None,
            elapsed: self.elapsed,
            post: None,
        };
        let stepped = self.black.graveyard.minds.step(&mut unit, &around, dt);
        if let Some(stands) = self.units.get_mut(id) {
            *stands = unit;
        }
        if let Some(blow) = stepped.blow {
            self.walker_blow(usize::from(unit.owner), blow, GHOUL_DAMAGE, GHOUL_DAMAGE, Weapon::Ghoul, 1.0);
        }
        stepped.walk
    }

    /// A zombie has ended: its mind goes with it.
    pub(in crate::arena) fn ghoul_ended(&mut self, end: Ended) {
        self.black.graveyard.minds.forget(end.id);
        self.black.graveyard.risen.retain(|&(id, _)| id != end.id);
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: the rings lying put on the game's own entity, which the room is
/// sent (and which goes with the game).
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (tells, bodies, now);
    match happened {
        Happened::Rings(rings) => {
            commands.entity(game.shown).try_insert(rings);
        }
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::black::graveyard::{GHOUL_HITS_EVERY, GHOUL_SECS, GRAVEYARD_RADIUS};
    use roundtown_net::nav::Region;
    use roundtown_net::{ArenaMap, Venue, arrival};

    use super::super::super::tests::full_game;
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;

    /// A game in the fight with nobody moving but by the test, everyone
    /// where they arrive on their island, the computer's seats `bots` the
    /// computer's still (moved by nothing, here: their minds are not asked
    /// while they stand still in the test's frames), on `map`.
    fn quiet(map: ArenaMap, bots: &[usize]) -> Game {
        let mut game = full_game();
        if map != ArenaMap::Town {
            game = Game::new(0, Entity::PLACEHOLDER, 7, map);
            game.stage = ArenaStage::Playing;
            game.left = PLAY_SECS;
            for seat in 0..ARENA_SEATS {
                let member = Member {
                    id: seat as u64 + 1,
                    name: format!("Seat {seat}"),
                    look: "boy".into(),
                    ai: false,
                };
                game.put(seat, Entity::from_bits(seat as u64 + 1), member, false);
            }
        }
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = bots.contains(&seat);
            game.at[seat] = arrival(Venue::Arena(map), seat).0;
            game.at[seat].y = game.nav.ground(game.at[seat].xz()).unwrap_or(game.at[seat].y);
        }
        game
    }

    /// The ground nearest `at` across it, on `game`'s map, where a body
    /// stands.
    fn ground(game: &Game, at: Vec2) -> Vec3 {
        let at = game.nav.nearest_walkable(at).expect("ground near there");
        Vec3::new(at.x, game.nav.ground(at).unwrap(), at.y)
    }

    /// Plays `secs` of the fight, every event kept.
    fn run(game: &mut Game, secs: f32) -> Vec<Event> {
        let mut events = Vec::new();
        let mut gone = 0.0;
        while gone < secs {
            game.step(FRAME);
            events.append(&mut game.events);
            gone += FRAME;
        }
        events
    }

    fn rings_told(events: &[Event]) -> Vec<Graveyards> {
        events
            .iter()
            .filter_map(|event| match event {
                Event::Black(super::super::Happened::Graveyard(Happened::Rings(rings))) => Some(rings.clone()),
                _ => None,
            })
            .collect()
    }

    /// Seat `seat` on team 0's island's open middle, a Graveyard in hand,
    /// thrown `far` m straight up the screen; with seat 1 (of team 1) where
    /// `them` says, off its own island. What came of it.
    fn thrown(game: &mut Game, seat: usize, far: f32) -> (bool, Vec3) {
        let middle = game.nav.heart(Region::Team(0));
        game.at[seat] = ground(game, middle + Vec2::new(0.0, far * 0.5));
        game.outfits.kits[seat] = Kit::default().holding(Utility::Graveyard, 2);
        let at = game.at[seat];
        let used = game.use_black(seat, at, Use::Graveyard { heading: 0.0, far });
        (used, ring_at(&game.nav, at, 0.0, far))
    }

    #[test]
    fn a_graveyard_from_a_person_s_seat_raises_four_in_its_ring_on_ground_and_its_ring_fades_and_goes() {
        let mut game = quiet(ArenaMap::Town, &[]);
        let (used, ring) = thrown(&mut game, 0, 4.0);
        assert!(used);
        assert_eq!(game.outfits.kit(0).held(Utility::Graveyard), 1, "one spent");
        let told = rings_told(&std::mem::take(&mut game.events));
        assert_eq!(told.len(), 1);
        assert_eq!(told[0].0, vec![(0, ring.to_array(), game.now())]);
        // None at first; one each half second; four by 2 s.
        let mut counts = Vec::new();
        let mut events = Vec::new();
        for _ in 0..(4.5 / FRAME) as usize {
            game.step(FRAME);
            events.append(&mut game.events);
            counts.push((game.elapsed, game.units.owned(0, UnitKind::Ghoul).len()));
        }
        let first = |n: usize| counts.iter().find(|(_, count)| *count >= n).map(|(at, _)| *at).unwrap();
        for n in 1..=4 {
            let at = first(n);
            assert!((at - n as f32 * 0.5).abs() < FRAME * 1.5, "the {n}th up at {at}");
        }
        assert_eq!(counts.last().unwrap().1, 4);
        for id in game.units.owned(0, UnitKind::Ghoul) {
            let ghoul = game.units.get(id).unwrap();
            assert_eq!((ghoul.team(), ghoul.health, ghoul.full), (0, GHOUL_HEALTH, GHOUL_HEALTH));
        }
        // Each rose inside the ring, on ground a body walks.
        let ghouls: Vec<Vec3> = game.units.all().iter().map(|unit| unit.at()).collect();
        assert!(ghouls.iter().all(|at| game.nav.walkable_at(at.xz())));
        // The ring told gone, 4 s after.
        let told = rings_told(&events);
        assert_eq!(told, vec![Graveyards(Vec::new())]);
        let _ = GRAVEYARD_RADIUS;
    }

    #[test]
    fn a_graveyard_from_a_computer_s_seat_goes_through_the_same_function_and_its_zombies_go_for_the_nearest_enemy() {
        // Seat 4, team 0, one of the computer's.
        let mut game = quiet(ArenaMap::Town, &[4]);
        let (used, _) = thrown(&mut game, 4, 4.0);
        assert!(used);
        assert_eq!(game.outfits.kit(4).held(Utility::Graveyard), 1);
        run(&mut game, 2.1);
        assert_eq!(game.units.owned(4, UnitKind::Ghoul).len(), 4);
        // Seat 1, team 1, put 8 m off the ring on team 0's island: they come
        // and hit, 8 a blow through no shield, no oftener than 0.8 s, and
        // the kill is seat 4's, with a Graveyard's zombie.
        let middle = game.nav.heart(Region::Team(0));
        game.at[1] = ground(&game, middle + Vec2::new(-6.0, 6.0));
        game.health[1] = 100.0;
        let mut hits = Vec::new();
        let mut was = game.health[1];
        let mut killed = None;
        for _ in 0..(12.0 / FRAME) as usize {
            game.step(FRAME);
            for event in game.events.drain(..) {
                if let Event::Feed(Feed::Killed { seat, by, with }) = event {
                    killed = Some((seat, by, with));
                }
            }
            if game.health[1] < was {
                hits.push((game.elapsed, was - game.health[1]));
            }
            was = game.health[1];
            if killed.is_some() {
                break;
            }
        }
        assert!(hits.len() > 1, "never hit");
        // Each blow 8, but the last, which took what was left.
        let (last, blows) = hits.split_last().unwrap();
        assert!(blows.iter().all(|(_, taken)| (*taken - GHOUL_DAMAGE).abs() < 1e-3), "{hits:?}");
        assert!(last.1 <= GHOUL_DAMAGE + 1e-3);
        // No oftener than the victim takes a blow.
        assert!(hits.windows(2).all(|pair| pair[1].0 - pair[0].0 >= HURT_TIME - 1e-3), "{hits:?}");
        assert_eq!(killed, Some((1, 4, Weapon::Ghoul)));
        assert_eq!(game.kills[4], 1);
        let _ = GHOUL_HITS_EVERY;
    }

    #[test]
    fn a_graveyard_is_refused_over_the_void_without_one_dead_or_flat_and_nothing_is_spent() {
        let mut game = quiet(ArenaMap::Town, &[]);
        // Thrown off the edge of the island into the void.
        let middle = game.nav.heart(Region::Team(0));
        let out = (middle - Vec2::ZERO).normalize();
        let mut edge = middle;
        while game.nav.walkable_at(edge + out * 0.5) {
            edge += out * 0.5;
        }
        game.at[0] = ground(&game, edge);
        game.outfits.kits[0] = Kit::default().holding(Utility::Graveyard, 1);
        let heading = (-out.x).atan2(-out.y);
        let at = game.at[0];
        assert!(!game.use_black(0, at, Use::Graveyard { heading, far: 10.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Graveyard), 1);
        assert!(game.events.is_empty());
        // None held.
        game.outfits.kits[0] = Kit::default();
        let at = ground(&game, middle);
        assert!(!game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 4.0 }));
        // Lying flat, or dead.
        game.outfits.kits[0] = Kit::default().holding(Utility::Graveyard, 1);
        game.lay_down(0, roundtown_net::bridge_wars::Down::RunOver, 5.0);
        assert!(!game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 4.0 }));
        game.flat[0] = 0.0;
        game.health[0] = 0.0;
        assert!(!game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 4.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Graveyard), 1);
        assert!(game.units.all().is_empty());
    }

    #[test]
    fn eight_of_one_thrower_s_at_most_the_ninth_ending_the_oldest_and_they_stay_after_their_thrower_dies() {
        let mut game = quiet(ArenaMap::Town, &[]);
        let (used, _) = thrown(&mut game, 0, 3.0);
        assert!(used);
        run(&mut game, 0.6);
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 6.0 }));
        game.outfits.kits[0] = game.outfits.kit(0).holding(Utility::Graveyard, 1);
        run(&mut game, 0.6);
        assert!(game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 8.0 }));
        let mut ends = Vec::new();
        for _ in 0..(3.0 / FRAME) as usize {
            game.step(FRAME);
            ends.extend(game.ended.iter().map(|end| (end.id, end.why)));
        }
        let theirs = game.units.owned(0, UnitKind::Ghoul);
        assert_eq!(theirs.len(), GHOULS_EACH);
        assert_eq!(ends.len(), 12 - GHOULS_EACH, "{ends:?}");
        assert!(ends.iter().all(|(_, why)| *why == UnitEnd::Ended));
        // The four ended the four oldest.
        let mut ended: Vec<u32> = ends.iter().map(|(id, _)| *id).collect();
        ended.sort_unstable();
        assert!(ended.iter().all(|id| theirs.iter().all(|kept| kept > id)), "{ended:?} {theirs:?}");
        // Their thrower dies: they stay.
        game.health[0] = 0.0;
        game.die(0);
        run(&mut game, 1.0);
        assert_eq!(game.units.owned(0, UnitKind::Ghoul).len(), GHOULS_EACH);
    }

    #[test]
    fn a_closed_game_leaves_no_zombie_nor_knight_and_its_rings_go_with_its_entity() {
        let mut world = World::new();
        let mut game = quiet(ArenaMap::Town, &[]);
        game.shown = world.spawn_empty().id();
        let (used, _) = thrown(&mut game, 0, 4.0);
        assert!(used);
        game.outfits.kits[0] = game.outfits.kit(0).holding(Utility::Knight, 1);
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Knight));
        let mut events = std::mem::take(&mut game.events);
        events.append(&mut run(&mut game, 1.2));
        assert_eq!(game.units.owned(0, UnitKind::Ghoul).len(), 2);
        assert_eq!(game.units.owned(0, UnitKind::Knight).len(), 1);
        // The ring lying is on the game's entity, as `flush` puts it.
        let lying = rings_told(&events).pop().expect("a ring told");
        assert_eq!(lying.0.len(), 1);
        world.entity_mut(game.shown).insert(lying);
        let mut queue = bevy::ecs::world::CommandQueue::default();
        let mut commands = Commands::new(&mut queue, &world);
        super::super::super::close(&mut commands, &mut game);
        queue.apply(&mut world);
        assert!(game.units.all().is_empty(), "no zombie nor Knight is left");
        assert!(world.get_entity(game.shown).is_err(), "the rings went with the game's entity");
        assert_eq!(world.query::<&Graveyards>().iter(&world).count(), 0);
    }

    #[test]
    fn a_graveyard_s_four_go_together_a_minute_after_its_throw_its_button_counting_them_and_staying_with_none_left() {
        if !GHOULS_GO {
            return;
        }
        let mut game = quiet(ArenaMap::Town, &[]);
        let middle = game.nav.heart(Region::Team(0));
        game.at[0] = ground(&game, middle + Vec2::new(0.0, 2.0));
        game.outfits.kits[0] = Kit::default().holding(Utility::Graveyard, 1);
        run(&mut game, 3.3);
        let (at, thrown_at, since) = (game.at[0], game.elapsed, game.now());
        assert!(game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 4.0 }));
        let until = graveyard_until(thrown_at);
        assert_eq!(until, (thrown_at + GHOUL_SECS).ceil() as u16);
        // Its button counts from the throw, and stays with none left on
        // it, its seconds over it, as a potion's does.
        assert_eq!(game.outfits.kit(0).graveyard_until, until);
        run(&mut game, 2.2);
        let kit = game.outfits.kit(0);
        assert_eq!((kit.held(Utility::Graveyard), kit.slot_of(Utility::Graveyard), kit.lasts_until(Utility::Graveyard)), (0, Some(0), until));
        // Each of the four told its end, the throw's and the same for all:
        // a minute after the release, by the game's clock, sent in what the
        // room sees of it.
        let theirs = game.units.owned(0, UnitKind::Ghoul);
        assert_eq!(theirs.len(), GHOULS);
        for &id in &theirs {
            let ghoul = game.units.get(id).unwrap();
            assert_eq!(ghoul.ends, ghouls_end(since));
            assert_eq!(game.units.seen(ghoul).ends, Some(since + f64::from(GHOUL_SECS)));
        }
        // All four stand until just before the minute is up, and are gone
        // together as it is, ended by nobody: the button with them.
        let mut ends = Vec::new();
        while game.elapsed < thrown_at + GHOUL_SECS - 2.0 * FRAME {
            game.step(FRAME);
            ends.extend(game.ended.iter().copied());
        }
        assert!(ends.is_empty(), "{ends:?}");
        assert_eq!(game.units.owned(0, UnitKind::Ghoul).len(), GHOULS);
        let lasts = game.units.get(theirs[0]).unwrap().lasts.unwrap();
        assert!(lasts > 0.0 && lasts < 3.0 * FRAME, "{lasts} s left");
        assert_eq!(game.outfits.kit(0).slot_of(Utility::Graveyard), Some(0));
        for _ in 0..4 {
            game.step(FRAME);
            ends.extend(game.ended.iter().copied());
        }
        assert!(game.units.owned(0, UnitKind::Ghoul).is_empty());
        assert_eq!(ends.len(), GHOULS);
        assert!(ends.iter().all(|end| end.why == UnitEnd::Ended && end.by.is_none()), "{ends:?}");
        let kit = game.outfits.kit(0);
        assert_eq!((kit.graveyard_until, kit.slot_of(Utility::Graveyard)), (0, None), "the button gone as they go");
    }

    #[test]
    fn killed_sooner_they_are_gone_sooner_the_button_counts_the_throw_that_goes_last_and_goes_with_the_last_of_them() {
        if !GHOULS_GO {
            return;
        }
        let mut game = quiet(ArenaMap::Town, &[]);
        let (used, _) = thrown(&mut game, 0, 4.0);
        assert!(used);
        let first = game.outfits.kit(0).graveyard_until;
        run(&mut game, 10.0);
        // The second, ten seconds on: its time on the button, the later.
        let at = game.at[0];
        assert!(game.use_black(0, at, Use::Graveyard { heading: 0.0, far: 6.0 }));
        let second = graveyard_until(game.elapsed);
        assert!(second > first);
        assert_eq!(game.outfits.kit(0).graveyard_until, second);
        run(&mut game, 2.2);
        let theirs = game.units.owned(0, UnitKind::Ghoul);
        assert_eq!(theirs.len(), 2 * GHOULS);
        // The second's four killed: the first's still count, theirs on
        // the button now.
        for &id in &theirs[GHOULS..] {
            game.units.hurt(id, GHOUL_HEALTH, Some(1));
        }
        run(&mut game, 0.1);
        assert_eq!(game.units.owned(0, UnitKind::Ghoul).len(), GHOULS);
        assert_eq!(game.outfits.kit(0).graveyard_until, first);
        assert_eq!(game.outfits.kit(0).slot_of(Utility::Graveyard), Some(0));
        // Their thrower dies and comes back: the zombies stand on, and are
        // counted again as they are alive, their buttons emptied meanwhile.
        game.health[0] = 0.0;
        game.die(0);
        run(&mut game, 0.1);
        assert_eq!((game.outfits.kit(0).graveyard_until, game.units.owned(0, UnitKind::Ghoul).len()), (0, GHOULS));
        game.health[0] = 100.0;
        run(&mut game, 0.1);
        assert_eq!(game.outfits.kit(0).graveyard_until, first);
        // The first's killed too: nothing counted.
        game.outfits.kits[0] = game.outfits.kit(0).holding(Utility::Graveyard, 0);
        for id in game.units.owned(0, UnitKind::Ghoul) {
            game.units.hurt(id, GHOUL_HEALTH, Some(1));
        }
        run(&mut game, 0.1);
        let kit = game.outfits.kit(0);
        assert_eq!((kit.graveyard_until, kit.slot_of(Utility::Graveyard)), (0, None));
    }

    #[test]
    fn on_mars_a_graveyard_raises_its_four_too() {
        let mut game = quiet(ArenaMap::Mars, &[]);
        let (used, _) = thrown(&mut game, 0, 4.0);
        assert!(used);
        run(&mut game, 2.2);
        assert_eq!(game.units.owned(0, UnitKind::Ghoul).len(), 4);
    }
}
