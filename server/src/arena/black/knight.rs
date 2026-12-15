//! Knight on the server (since 2026-12-13; the `minions` lane's). Its
//! rules are `roundtown_net::bridge_wars::black::knight`'s, its mind
//! `roundtown_net::bridge_wars::black::walkers`'.
//!
//! A person's device asks it as `Use::Knight`, and a bot's brain as
//! `Order::black`; [`Game::use_black`] hands either to
//! [`Game::use_knight`]: a copy of its owner (`UnitKind::Knight`, their look,
//! "{name}'s Knight" over it as the devices name it) comes beside them
//! with 80 health and the Silver Sword, for 60 s or until it is killed, its
//! seconds on their button ([`Kit::knight_until`]), one at a time. It keeps
//! 2 to 3 m from them, goes for the nearest enemy character within 12 m of
//! itself and not beyond 20 m of them, and hits as a player of their team
//! with that sword does, by their doing ([`Game::knight_walk`], from
//! `Game::unit_minds`); what they drink while it lives it has too, read off
//! their kit every frame (`black::knight::Tally`). With them dead it fights
//! on where it is.
//!
//! **Since later on 2026-12-15 it guards its owner's anchor** (Hajun: "how
//! would u make it so knight just defends anchor ... when u tap knight ...
//! Knight spawned at your anchor, and the knight can just roam around while
//! staying in ur island or very near like on bridge and fight defenders who
//! come near", "infinite lasting until death", "removed from itemslo right
//! away", "u cannot buy another knight item while ur knight is still
//! alive"; `knight::GUARDS`): pressed anywhere, over the void too, it comes
//! beside their team's anchor ([`guard_spot`]), lives until it is killed
//! or falls, their owner's death or leaving nothing to it, and keeps to the
//! island ([`Post`]); their button is empty at once, and says
//! `knight::GUARDING` while it lives, which the stall sells them no other
//! Knight for.

use roundtown_net::bridge_wars::black::knight::{
    GUARDING, GUARDS, KNIGHT_HEALTH, KNIGHT_SECS, Tally, guard_spot, knight_damage, knight_knocks, knight_spot, knight_until,
};
use roundtown_net::bridge_wars::black::walkers::{Around, Minds, Owner, Post};
use roundtown_net::bridge_wars::units::{UnitEnd, UnitKind};

use super::super::*;

/// A Knight in the game: its unit's number, whose, when in the fight it
/// ends and what its owner's button says of it, what it has of its owner
/// ([`Tally`]), and whether it struck the frame before (which sees it again
/// if it is unseen).
#[derive(Debug)]
struct Knight {
    id: u32,
    seat: usize,
    ends: (f32, u16),
    tally: Tally,
    attacked: bool,
}

/// What a game keeps of its Knights: each, and their minds.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    knights: Vec<Knight>,
    minds: Minds,
}

/// What of a Knight its room is told, out of `Game::events`: nothing but
/// the unit itself, which every device is sent as any unit is.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {}

impl Game {
    /// The one in `seat`, standing at `at`, has pressed their Knight: a
    /// person's device ([`hear`]) or one of the computer's players
    /// (`Order::black`), through the one function. Whether it was used.
    /// Called only while the fight is on, for someone alive and not lying
    /// flat who holds one and whose Knight is not alive
    /// ([`Game::use_black`]); refused here too, and nothing spent, while
    /// one of theirs is still about (their button's seconds lost with a
    /// death), and over the void, with no ground under them for it to
    /// stand on (mine). A Knight that guards (since later on 2026-12-15,
    /// `knight::GUARDS`) comes by their anchor wherever they are, over the
    /// void too, and is refused only while one of theirs is about, or on a
    /// map with no ground by their anchor, which none has.
    pub(in crate::arena) fn use_knight(&mut self, seat: usize, at: Vec3) -> bool {
        if !self.units.owned(seat, UnitKind::Knight).is_empty() {
            return false;
        }
        let (spot, yaw, ends, until) = if GUARDS {
            let Some((spot, yaw)) = guard_spot(&self.nav, arena_team(seat)) else {
                return false;
            };
            (spot, yaw, f32::INFINITY, GUARDING)
        } else {
            if self.nav.ground(at.xz()).is_none() {
                return false;
            }
            let until = knight_until(self.elapsed);
            (knight_spot(&self.nav, at, self.yaw[seat]), self.yaw[seat], self.elapsed + KNIGHT_SECS, until)
        };
        if !self.outfits.spend(seat, Utility::Knight) {
            return false;
        }
        let id = self.make_unit(UnitKind::Knight, seat, spot, yaw, KNIGHT_HEALTH);
        self.outfits.kits[seat].knight_until = until;
        let tally = Tally::new(&self.outfits.kit(seat), KNIGHT_HEALTH);
        self.black.knight.knights.push(Knight {
            id,
            seat,
            ends: (ends, until),
            tally,
            attacked: false,
        });
        info!("Bridge Wars game {}: seat {seat}'s Knight {id} comes at {spot:.1}, pressed at {at:.1}", self.id);
        true
    }

    /// A frame of the fight, `dt` seconds, for its Knights: each whose
    /// time is up ended ([`UnitEnd::Ended`]), and each other's seconds on
    /// its owner's button again once they are back from the dead (a Knight
    /// that guards: no time, and `GUARDING` on the button).
    pub(in crate::arena) fn knight_step(&mut self, dt: f32) {
        let _ = dt;
        let elapsed = self.elapsed;
        let over: Vec<u32> = self.black.knight.knights.iter().filter(|knight| elapsed >= knight.ends.0).map(|knight| knight.id).collect();
        for id in over {
            self.end_unit(id, UnitEnd::Ended, None);
        }
        for index in 0..self.black.knight.knights.len() {
            let Knight { seat, ends: (_, until), .. } = self.black.knight.knights[index];
            if self.alive(seat)
                && self.outfits.kit(seat).knight_until != until
            {
                self.outfits.kits[seat].knight_until = until;
            }
        }
    }

    /// A frame of the Knight numbered `id`'s mind, `dt` seconds of it:
    /// what it has of its owner this frame ([`Tally::follow`]), whom it
    /// goes for and its blow, dealt by its owner's doing as a player of
    /// their team with the Silver Sword hits ([`Game::walker_blow`]), and
    /// how it walks, for `Game::unit_minds` to walk it by.
    pub(in crate::arena) fn knight_walk(&mut self, id: u32, dt: f32) -> Vec2 {
        let Some(mut unit) = self.units.get(id).copied() else {
            return Vec2::ZERO;
        };
        // Only a Knight pressed has a mind: one made by hand, as the hooks'
        // tests and `Try::Unit` make them, stands as it did (mine: other
        // lanes' tests make them to be hit).
        let Some(index) = self.black.knight.knights.iter().position(|knight| knight.id == id) else {
            return Vec2::ZERO;
        };
        let seat = self.black.knight.knights[index].seat;
        let alive = seat < self.seats.len() && self.alive(seat);
        let kit = if alive { self.outfits.kit(seat) } else { Kit::default() };
        let knight = &mut self.black.knight.knights[index];
        let attacked = std::mem::take(&mut knight.attacked);
        knight.tally.follow(&mut unit, &kit, self.elapsed, alive, attacked);
        let foes = self.foes(unit.team());
        let walkers = self.walkers_at();
        // (A Knight that guards keeps to its team's island, since later on
        // 2026-12-15, its anchor standing or not.)
        let team = unit.team();
        let post = GUARDS.then(|| Post::of(&self.nav, team, self.anchors[usize::from(team) % ARENA_TEAMS] > 0.0));
        let around = Around {
            nav: &self.nav,
            foes: &foes,
            walkers: &walkers,
            owner: alive.then(|| Owner { at: self.at[seat], kit }),
            elapsed: self.elapsed,
            post,
        };
        let stepped = self.black.knight.minds.step(&mut unit, &around, dt);
        if let Some(stands) = self.units.get_mut(id) {
            *stands = unit;
        }
        if let Some(blow) = stepped.blow {
            self.black.knight.knights[index].attacked = true;
            let damage = knight_damage(&self.outfits.team(seat));
            self.walker_blow(seat, blow, damage, damage, Weapon::Knight, knight_knocks(unit.giant));
        }
        stepped.walk
    }

    /// A Knight has ended, killed, fallen or its time up: its mind goes
    /// with it, and its owner's button is free again ("or until it dies").
    pub(in crate::arena) fn knight_ended(&mut self, end: Ended) {
        self.black.knight.minds.forget(end.id);
        let Some(index) = self.black.knight.knights.iter().position(|knight| knight.id == end.id) else {
            return;
        };
        let knight = self.black.knight.knights.remove(index);
        if knight.seat < self.outfits.kits.len() && self.outfits.kits[knight.seat].knight_until == knight.ends.1
        {
            self.outfits.kits[knight.seat].knight_until = 0;
        }
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: nothing, the Knight being a unit the room is sent as any is.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (commands, tells, bodies, game, now);
    match happened {}
}

#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::black::knight::{GUARD_BESIDE, KNIGHT_BESIDE, KNIGHT_KEEPS, KNIGHT_SWORD};
    use roundtown_net::bridge_wars::black::giant::GIANT_HEALTH;
    use roundtown_net::bridge_wars::price;
    use roundtown_net::nav::Region;
    use roundtown_net::{ANCHOR_RADIUS, ArenaMap, Venue, Ware, arrival};

    use super::super::super::tests::full_game;
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;

    /// A game in the fight with nobody moved by the game but the computer's
    /// seats `bots`, everyone where they arrive on their island.
    fn quiet(bots: &[usize]) -> Game {
        let mut game = full_game();
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = bots.contains(&seat);
            game.at[seat] = arrival(Venue::Arena(ArenaMap::Town), seat).0;
            game.at[seat].y = game.nav.ground(game.at[seat].xz()).unwrap_or(game.at[seat].y);
        }
        game
    }

    fn ground(game: &Game, at: Vec2) -> Vec3 {
        let at = game.nav.nearest_walkable(at).expect("ground near there");
        Vec3::new(at.x, game.nav.ground(at).unwrap(), at.y)
    }

    fn run(game: &mut Game, secs: f32) {
        let mut gone = 0.0;
        while gone < secs {
            game.step(FRAME);
            game.events.clear();
            gone += FRAME;
        }
    }

    /// Seat `seat` on team 0's island's open middle with a Knight pressed.
    fn pressed(game: &mut Game, seat: usize) -> bool {
        game.at[seat] = ground(game, game.nav.heart(Region::Team(0)));
        game.yaw[seat] = 0.0;
        game.outfits.kits[seat] = Kit::default().holding(Utility::Knight, 1);
        let at = game.at[seat];
        game.use_black(seat, at, Use::Knight)
    }

    #[test]
    fn a_knight_from_a_person_s_seat_comes_beside_them_keeps_by_them_and_ends_after_sixty_seconds() {
        // (Not played since later on 2026-12-15, `knight::GUARDS`: kept, as
        // what it tests is.)
        if GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        assert!(pressed(&mut game, 0));
        let knights = game.units.owned(0, UnitKind::Knight);
        assert_eq!(knights.len(), 1);
        let id = knights[0];
        let knight = *game.units.get(id).unwrap();
        assert_eq!((knight.health, knight.full, knight.team()), (KNIGHT_HEALTH, KNIGHT_HEALTH, 0));
        assert!((knight.at().xz().distance(game.at[0].xz()) - KNIGHT_BESIDE).abs() < 0.01);
        let kit = game.outfits.kit(0);
        assert_eq!(kit.held(Utility::Knight), 0, "spent");
        assert_eq!(kit.knight_until, (game.elapsed + KNIGHT_SECS).ceil() as u16);
        assert!(kit.knighted(game.elapsed));
        // One at a time: another pressed does nothing, and spends nothing.
        game.outfits.kits[0] = game.outfits.kit(0).holding(Utility::Knight, 1);
        let at = game.at[0];
        assert!(!game.use_black(0, at, Use::Knight));
        assert_eq!(game.outfits.kit(0).held(Utility::Knight), 1);
        // Its owner walks off 8 m: it follows to 2 to 3 m of them.
        game.at[0] = ground(&game, game.nav.heart(Region::Team(0)) + Vec2::new(6.0, 6.0));
        run(&mut game, 3.0);
        let off = game.units.get(id).unwrap().at().xz().distance(game.at[0].xz());
        assert!((KNIGHT_KEEPS.0 - 0.4..=KNIGHT_KEEPS.1).contains(&off), "{off} m from its owner");
        // Gone 60 s after it came, and the button's seconds with it.
        run(&mut game, KNIGHT_SECS - 3.0 + 0.2);
        assert!(game.units.get(id).is_none());
        assert_eq!(game.outfits.kit(0).knight_until, 0);
        assert!(game.use_black(0, at, Use::Knight), "the next one may come");
    }

    #[test]
    fn a_knight_from_a_computer_s_seat_goes_through_the_same_function_and_hits_as_a_player_with_the_silver_sword() {
        // (Not played since later on 2026-12-15, `knight::GUARDS`: kept, as
        // what it tests is.)
        if GUARDS {
            return;
        }
        // Seat 4, team 0, one of the computer's; seat 1 (team 1) 7 m off.
        let mut game = quiet(&[4]);
        assert!(pressed(&mut game, 4));
        let id = game.units.owned(4, UnitKind::Knight)[0];
        game.bot[4] = false;
        let heart = game.nav.heart(Region::Team(0));
        game.at[1] = ground(&game, heart + Vec2::new(-5.0, 5.0));
        game.health[1] = 100.0;
        // Seat 1 has a shield on: what it keeps off is kept off the
        // Knight's blow too.
        game.outfits.kits[1].shield = 1;
        let blow = knight_damage(&game.outfits.team(4));
        let taken = game.outfits.through(1, blow);
        assert!(taken < blow);
        let silver = Kit {
            sword: KNIGHT_SWORD,
            ..Kit::default()
        };
        assert_eq!(blow, punch_damage(DAMAGE, &silver, &game.outfits.team(4)));
        let mut hits = Vec::new();
        let mut was = game.health[1];
        let mut killed = None;
        for _ in 0..(20.0 / FRAME) as usize {
            game.step(FRAME);
            for event in game.events.drain(..) {
                if let Event::Feed(Feed::Killed { seat, by, with }) = event {
                    killed = Some((seat, by, with));
                }
            }
            if game.health[1] < was {
                hits.push(was - game.health[1]);
            }
            was = game.health[1];
            if killed.is_some() {
                break;
            }
        }
        assert!(hits.len() > 1, "never hit");
        // Each blow what the Silver Sword takes through the shield, but the
        // last, which took what was left.
        let (last, blows) = hits.split_last().unwrap();
        assert!(blows.iter().all(|hit| (*hit - taken).abs() < 1e-3), "{hits:?}");
        assert!(*last <= taken + 1e-3);
        assert_eq!(killed, Some((1, 4, Weapon::Knight)), "the kill its owner's, with a Knight");
        assert!(game.units.get(id).is_some());
    }

    #[test]
    fn a_knight_fights_on_after_its_owner_dies_has_their_potions_and_frees_their_button_when_killed() {
        // (Not played since later on 2026-12-15, `knight::GUARDS`: kept, as
        // what it tests is.)
        if GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        assert!(pressed(&mut game, 0));
        let id = game.units.owned(0, UnitKind::Knight)[0];
        // A Giant Potion drunk: a giant, with the health for one.
        game.outfits.kits[0].giant_until = (game.elapsed + 5.0) as u16;
        run(&mut game, 0.2);
        let knight = *game.units.get(id).unwrap();
        assert!(knight.giant);
        assert_eq!(knight.full, KNIGHT_HEALTH + GIANT_HEALTH);
        // Invisibility drunk: unseen, and out of every enemy's foes.
        game.outfits.kits[0].unseen_until = (game.elapsed + 10.0) as u16;
        run(&mut game, 0.1);
        assert!(game.units.get(id).unwrap().unseen);
        assert!(game.foes(1).iter().all(|foe| foe.who != roundtown_net::bridge_wars::units::Target::Unit(id)));
        // Its owner dies: it stays, its seconds gone from their button with
        // their kit, and on it again as they come back.
        game.health[0] = 0.0;
        game.die(0);
        run(&mut game, 0.5);
        assert!(game.units.get(id).is_some(), "it fights on");
        assert_eq!(game.outfits.kit(0).knight_until, 0);
        run(&mut game, RESPAWN_SECS + 0.5);
        assert!(game.alive(0));
        assert!(game.outfits.kit(0).knighted(game.elapsed), "on their button again");
        // Killed: the button free.
        game.units.hurt(id, 1_000.0, Some(1));
        run(&mut game, 0.1);
        assert!(game.units.get(id).is_none());
        assert_eq!(game.outfits.kit(0).knight_until, 0);
    }

    #[test]
    fn a_knight_is_refused_over_the_void_without_one_dead_or_flat_and_nothing_is_spent() {
        // (Not played since later on 2026-12-15, `knight::GUARDS`: kept, as
        // what it tests is.)
        if GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        game.outfits.kits[0] = Kit::default().holding(Utility::Knight, 1);
        // Over the void.
        let void = Vec3::new(game.at[0].x + 400.0, game.at[0].y, game.at[0].z);
        assert!(!game.use_black(0, void, Use::Knight));
        // Lying flat; dead.
        let at = ground(&game, game.nav.heart(Region::Team(0)));
        game.lay_down(0, roundtown_net::bridge_wars::Down::RunOver, 5.0);
        assert!(!game.use_black(0, at, Use::Knight));
        game.flat[0] = 0.0;
        game.health[0] = 0.0;
        assert!(!game.use_black(0, at, Use::Knight));
        assert_eq!(game.outfits.kit(0).held(Utility::Knight), 1);
        assert!(game.units.all().is_empty());
        // None held.
        game.health[0] = 100.0;
        game.outfits.kits[0] = Kit::default();
        assert!(!game.use_black(0, at, Use::Knight));
    }

    // ---------------------------------------------- a Knight that guards
    // (Since later on 2026-12-15, `knight::GUARDS`: by its owner's anchor,
    // until it is killed.)

    /// Seat `seat` at the middle of the map, far from its island, with a
    /// Knight pressed there.
    fn pressed_away(game: &mut Game, seat: usize) -> bool {
        game.at[seat] = ground(game, game.nav.heart(Region::Middle));
        game.yaw[seat] = 0.0;
        game.outfits.kits[seat] = Kit::default().holding(Utility::Knight, 1);
        let at = game.at[seat];
        game.use_black(seat, at, Use::Knight)
    }

    /// Whether `at` is on team `team`'s island's land or by it.
    fn home(game: &Game, team: u8, at: Vec3) -> bool {
        game.nav.grid().off_region(at.xz(), Region::Team(team), 1.0).is_some()
    }

    #[test]
    fn a_knight_that_guards_comes_by_its_owner_s_anchor_from_wherever_it_is_pressed_and_lasts_until_it_is_killed() {
        if !GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        assert!(pressed_away(&mut game, 0));
        let id = game.units.owned(0, UnitKind::Knight)[0];
        let knight = *game.units.get(id).unwrap();
        assert_eq!((knight.health, knight.full, knight.team()), (KNIGHT_HEALTH, KNIGHT_HEALTH, 0));
        let anchor = game.nav.layout().anchors[0];
        assert!((knight.at().xz().distance(anchor) - (ANCHOR_RADIUS + GUARD_BESIDE)).abs() < 0.01, "{} m from the anchor", knight.at().xz().distance(anchor));
        assert!(knight.at().xz().distance(game.at[0].xz()) > 50.0);
        // Its button empty at once, and the stall selling no other while
        // it lives.
        game.step(FRAME);
        let kit = game.outfits.kit(0);
        assert_eq!((kit.held(Utility::Knight), kit.slot_of(Utility::Knight), kit.knight_until), (0, None, GUARDING));
        assert_eq!(price(Ware::Utility(Utility::Knight), &kit, &game.outfits.team(0)), None);
        game.outfits.kits[0] = game.outfits.kit(0).holding(Utility::Knight, 1);
        let at = game.at[0];
        assert!(!game.use_black(0, at, Use::Knight), "a second");
        assert_eq!(game.outfits.kit(0).held(Utility::Knight), 1, "spent on nothing");
        game.outfits.kits[0] = Kit { knight_until: GUARDING, ..Kit::default() };
        // Long after a minute, still there, about its island.
        let mut stood = Vec::new();
        for _ in 0..(90.0 / FRAME) as usize {
            game.step(FRAME);
            game.events.clear();
            stood.push(game.units.get(id).expect("still there").at());
        }
        assert!(stood.iter().all(|at| home(&game, 0, *at)), "off its island");
        assert!(stood.iter().any(|at| at.xz().distance(knight.at().xz()) > 3.0), "never about it");
        assert!(game.outfits.kit(0).knighted(game.elapsed));
        // Killed: the button free, and the stall sells another.
        game.units.hurt(id, 1_000.0, Some(1));
        run(&mut game, 0.1);
        assert!(game.units.get(id).is_none());
        let kit = game.outfits.kit(0);
        assert_eq!(kit.knight_until, 0);
        assert!(price(Ware::Utility(Utility::Knight), &kit, &game.outfits.team(0)).is_some());
        assert!(pressed_away(&mut game, 0), "the next one may come");
    }

    #[test]
    fn a_knight_that_guards_goes_for_whoever_comes_onto_its_island_and_kills_for_its_owner_with_the_silver_sword() {
        if !GUARDS {
            return;
        }
        // Seat 4, team 0, one of the computer's, through the same function,
        // far away; seat 1 (team 1) by team 0's anchor.
        let mut game = quiet(&[4]);
        assert!(pressed_away(&mut game, 4));
        let id = game.units.owned(4, UnitKind::Knight)[0];
        game.bot[4] = false;
        let layout = game.nav.layout();
        let (anchor, island) = (layout.anchors[0], layout.islands[0]);
        game.at[1] = ground(&game, anchor + (island - anchor).normalize().perp() * 3.0);
        game.health[1] = 100.0;
        game.outfits.kits[1].shield = 1;
        let blow = knight_damage(&game.outfits.team(4));
        let taken = game.outfits.through(1, blow);
        let silver = Kit {
            sword: KNIGHT_SWORD,
            ..Kit::default()
        };
        assert_eq!(blow, punch_damage(DAMAGE, &silver, &game.outfits.team(4)));
        let mut hits = Vec::new();
        let mut was = game.health[1];
        let mut killed = None;
        for _ in 0..(20.0 / FRAME) as usize {
            game.step(FRAME);
            for event in game.events.drain(..) {
                if let Event::Feed(Feed::Killed { seat, by, with }) = event {
                    killed = Some((seat, by, with));
                }
            }
            if game.health[1] < was {
                hits.push(was - game.health[1]);
            }
            was = game.health[1];
            if killed.is_some() {
                break;
            }
        }
        let (last, blows) = hits.split_last().expect("never hit");
        assert!(!blows.is_empty() && blows.iter().all(|hit| (*hit - taken).abs() < 1e-3), "{hits:?}");
        assert!(*last <= taken + 1e-3);
        assert_eq!(killed, Some((1, 4, Weapon::Knight)), "the kill its owner's, with a Knight");
        // And whoever is far out on a bridge is nothing to it: seat 2 (team
        // 2) 40 m off its island, where no Knight of the old kind's owner
        // was either.
        game.at[2] = Vec3::new(island.x * 0.5, game.at[2].y, island.y * 0.5);
        game.health[2] = 100.0;
        run(&mut game, 8.0);
        assert!(home(&game, 0, game.units.get(id).unwrap().at()), "gone after someone far off");
    }

    #[test]
    fn a_knight_that_guards_outlives_its_owner_and_its_anchor_has_their_potions_and_frees_their_button_when_killed() {
        if !GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        assert!(pressed_away(&mut game, 0));
        let id = game.units.owned(0, UnitKind::Knight)[0];
        // A Giant Potion drunk: a giant, with the health for one.
        game.outfits.kits[0].giant_until = (game.elapsed + 5.0) as u16;
        run(&mut game, 0.2);
        let knight = *game.units.get(id).unwrap();
        assert!(knight.giant);
        assert_eq!(knight.full, KNIGHT_HEALTH + GIANT_HEALTH);
        // Its owner dies: it stays, nothing on their button while they are
        // dead, and on it again as they come back.
        game.health[0] = 0.0;
        game.die(0);
        run(&mut game, 0.5);
        assert!(game.units.get(id).is_some(), "it guards on");
        assert_eq!(game.outfits.kit(0).knight_until, 0);
        run(&mut game, RESPAWN_SECS + 0.5);
        assert!(game.alive(0));
        assert_eq!(game.outfits.kit(0).knight_until, GUARDING, "on their button again");
        // Their anchor broken and they die, out: it guards on (mine, as a
        // sentry of a team that is out stands and shoots on).
        game.anchors[0] = 0.0;
        game.health[0] = 0.0;
        game.die(0);
        run(&mut game, 20.0);
        assert!(game.out[0]);
        let knight = game.units.get(id).expect("it guards on");
        assert!(home(&game, 0, knight.at()));
        // Killed: gone, and the button free.
        game.units.hurt(id, 1_000.0, Some(1));
        run(&mut game, 0.1);
        assert!(game.units.get(id).is_none());
        assert_eq!(game.outfits.kit(0).knight_until, 0);
    }

    #[test]
    fn a_knight_that_guards_is_pressed_over_the_void_too_and_refused_dead_flat_or_with_none() {
        if !GUARDS {
            return;
        }
        let mut game = quiet(&[]);
        game.outfits.kits[0] = Kit::default().holding(Utility::Knight, 1);
        // Lying flat; dead; refused, and nothing spent.
        let at = ground(&game, game.nav.heart(Region::Team(0)));
        game.lay_down(0, roundtown_net::bridge_wars::Down::RunOver, 5.0);
        assert!(!game.use_black(0, at, Use::Knight));
        game.flat[0] = 0.0;
        game.health[0] = 0.0;
        assert!(!game.use_black(0, at, Use::Knight));
        assert_eq!(game.outfits.kit(0).held(Utility::Knight), 1);
        assert!(game.units.all().is_empty());
        // Over the void: by the anchor all the same.
        game.health[0] = 100.0;
        let void = Vec3::new(game.at[0].x + 400.0, game.at[0].y, game.at[0].z);
        assert!(game.use_black(0, void, Use::Knight));
        let id = game.units.owned(0, UnitKind::Knight)[0];
        assert!(home(&game, 0, game.units.get(id).unwrap().at()));
        // None held.
        game.units.hurt(id, 1_000.0, Some(1));
        run(&mut game, 0.1);
        game.outfits.kits[0] = Kit::default();
        assert!(!game.use_black(0, at, Use::Knight));
    }
}
