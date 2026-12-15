//! Sleep Dart on the server (since 2026-12-13; Hajun's sheet: "A long
//! narrow band similar to fireball, but narrower, the first enemy hit falls
//! asleep for 5 second ... and any damage they take wakes them up"). Its
//! rules are `roundtown_net::bridge_wars::black::dart`'s, its numbers
//! first: here they are stepped for a game the server runs.
//!
//! A person's device asks it as `Use::Dart { heading }`, and a bot's brain as
//! `Order::black`; [`Game::use_black`] hands either to [`Game::use_dart`],
//! which throws it from where the server has the thrower's feet and spends
//! one off their buttons. [`Game::dart_step`] flies every dart in the air
//! on each frame of the fight, over the map's own land and past its
//! anchors, and the first enemy character on its line sleeps: a player of
//! another team (`Game::lay_down`, which tells the room as everyone lying
//! down is told, `Flattened`) or a walking unit of another team's
//! (`Units::lay`, told with the unit, `UnitSeen`). Everyone in the game is
//! told each dart as it sets out and where it stopped ([`Happened`],
//! `Tell::DartThrown`, `Tell::DartStopped`), to draw it flying; nothing of
//! it is kept for a device that comes back, a dart being in the air half a
//! second at most (mine).

use super::super::*;
use roundtown_net::bridge_wars::black::dart::{DART_SLEEP, Dart, Stop, standing_anchors};

/// What a game keeps of its Sleep Darts: every one in the air, by its
/// number, with its thrower's seat; the next number; and how many were
/// thrown, put someone to sleep, were stopped by land or an anchor and
/// flew their whole range, for the journal and the tests.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    flying: Vec<(u32, Dart, usize)>,
    next: u32,
    pub(in crate::arena) counts: [u32; 4],
}

/// Whom a dart may put to sleep: a player, by seat, or a walking unit, by
/// its number.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Sleeper {
    Seat(usize),
    Unit(u32),
}

/// What of a Sleep Dart its room is told, out of `Game::events`: one has
/// set out, numbered `dart`, thrown by whoever is in `seat`, as `shown`;
/// and one has stopped `flown` metres out.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    Thrown { dart: u32, seat: usize, shown: Dart },
    Stopped { dart: u32, flown: f32 },
}

impl Game {
    /// The one in `seat`, standing at `at`, has thrown a Sleep Dart
    /// `heading` (radians, as a plank heads). Whether it was used: thrown
    /// from [`Dart::thrown`] and one spent off their buttons, the room
    /// told. Called only while the fight is on, for someone alive and not
    /// lying down (flat or asleep) who holds one, every number in it a
    /// number ([`Game::use_black`]); refused here too for a seat that is
    /// not a player's (a zombie's), so that nothing is spent for it.
    pub(in crate::arena) fn use_dart(&mut self, seat: usize, at: Vec3, heading: f32) -> bool {
        if seat >= ARENA_SEATS.min(self.seats.len()) || !heading.is_finite() || !at.is_finite() || self.down(seat).is_some() {
            return false;
        }
        if !self.outfits.spend(seat, Utility::Dart) {
            return false;
        }
        let shown = Dart::thrown(at, heading);
        let state = &mut self.black.dart;
        let dart = state.next;
        state.next = state.next.wrapping_add(1);
        state.flying.push((dart, shown, seat));
        state.counts[0] += 1;
        self.events.push(Event::Black(black::Happened::Dart(Happened::Thrown { dart, seat, shown })));
        true
    }

    /// A frame of the fight, `dt` seconds, for its Sleep Darts: each flown
    /// on ([`Dart::fly`]) over the map's land (`Nav::grid`: land alone,
    /// never a bridge) past every anchor still standing, toward every
    /// player of another team than its thrower's who is alive and here,
    /// and every walking unit of another team's (not a car, nor a sentry,
    /// nor sudden death's zombies, all of which it flies through). The
    /// first it meets sleeps for [`DART_SLEEP`] (asleep already, from now;
    /// lying flat, as they were); whoever threw it unseen is seen again,
    /// as for any attack ("attacking another person or anchor reveals
    /// u"). Each that stops, the room is told where.
    pub(in crate::arena) fn dart_step(&mut self, dt: f32) {
        if self.black.dart.flying.is_empty() {
            return;
        }
        let mut flying = std::mem::take(&mut self.black.dart.flying);
        let layout = self.layout();
        let anchors = standing_anchors(&layout.anchors, &self.anchors, Some(self.nav.grid()), 0.0);
        let mut stopped = Vec::new();
        flying.retain_mut(|(dart, flight, thrower)| {
            let team = arena_team(*thrower);
            let mut characters: Vec<(Sleeper, Vec3)> = (0..self.seats.len().min(ARENA_SEATS))
                .filter(|&seat| arena_team(seat) != team && self.alive(seat) && self.present[seat])
                .map(|seat| (Sleeper::Seat(seat), self.at[seat]))
                .collect();
            characters.extend(
                self.units
                    .all()
                    .iter()
                    .filter(|unit| unit.kind.walks() && unit.team() != team)
                    .map(|unit| (Sleeper::Unit(unit.id), unit.at())),
            );
            match flight.fly(dt, Some(self.nav.grid()), &anchors, &characters) {
                None => true,
                Some(stop) => {
                    stopped.push((*dart, *flight, *thrower, stop));
                    false
                }
            }
        });
        self.black.dart.flying = flying;
        for (dart, flight, thrower, stop) in stopped {
            match stop {
                Stop::Slept(sleeper) => {
                    let slept = match sleeper {
                        Sleeper::Seat(seat) => {
                            let slept = self.lay_down(seat, Down::Asleep, DART_SLEEP);
                            // A hand in their harm, for an assist (since
                            // 2026-12-15, mine: `black::skulls::HELD_COUNTS`).
                            if slept {
                                self.skulls.held(seat, thrower, self.elapsed);
                            }
                            slept
                        }
                        Sleeper::Unit(id) => self.units.lay(id, Down::Asleep, DART_SLEEP),
                    };
                    self.outfits.reveal(thrower);
                    self.black.dart.counts[1] += 1;
                    info!("Bridge Wars game {}: seat {thrower}'s Sleep Dart met {sleeper:?} {:.1} m out, who sleeps: {slept}", self.id, flight.flown);
                }
                Stop::Land | Stop::Anchor => {
                    self.black.dart.counts[2] += 1;
                    debug!("Bridge Wars game {}: seat {thrower}'s Sleep Dart stopped on {stop:?} {:.1} m out", self.id, flight.flown);
                }
                Stop::Spent => self.black.dart.counts[3] += 1,
            }
            self.events.push(Event::Black(black::Happened::Dart(Happened::Stopped { dart, flown: flight.flown })));
        }
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: every person in it is told ([`Tell::DartThrown`],
/// [`Tell::DartStopped`]), the computer's seats having no device.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (commands, now);
    let told = match happened {
        Happened::Thrown { dart, seat, shown } => Tell::DartThrown {
            dart,
            seat: seat as u8,
            x: shown.from.x,
            y: shown.from.y,
            z: shown.from.z,
            heading: shown.heading,
        },
        Happened::Stopped { dart, flown } => Tell::DartStopped { dart, flown },
    };
    let room = game.room();
    for seat in 0..game.seats.len().min(ARENA_SEATS) {
        if game.bot[seat] || game.vacant[seat] || game.gone[seat] {
            continue;
        }
        if let Ok((body, ..)) = bodies.get(game.seats[seat])
            && body.room == room
            && let Some(client) = body.client
        {
            tell(tells, client, told.clone());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::tests::full_game;
    use super::*;
    use roundtown_net::bridge_wars::black::dart::{DART_AHEAD, DART_BODY, DART_REACH, DART_SPEED};
    use roundtown_net::bridge_wars::units::UnitKind;

    /// Somewhere over the void, far from any land or anchor, with nobody
    /// near: where the tests stand the thrower and whoever it is thrown at.
    const NOWHERE: Vec3 = Vec3::new(60.0, 0.0, 75.0);

    /// Seat `thrower` holding `count` darts stands at [`NOWHERE`] facing up
    /// the screen; every other seat is put far off, out of the way.
    fn ready(thrower: usize, count: u8) -> Game {
        let mut game = full_game();
        for seat in 0..ARENA_SEATS {
            game.at[seat] = Vec3::new(-300.0 - seat as f32 * 10.0, 0.0, 300.0);
        }
        game.at[thrower] = NOWHERE;
        game.outfits.kits[thrower] = Kit::default().holding(Utility::Dart, count);
        game.events.clear();
        game
    }

    /// Flies every dart until none is in the air, a sixtieth of a second at
    /// a time: how many frames it took.
    fn fly_out(game: &mut Game) -> usize {
        let mut frames = 0;
        while !game.black.dart.flying.is_empty() {
            game.dart_step(1.0 / 60.0);
            frames += 1;
            assert!(frames < 300, "a dart never stopped");
        }
        frames
    }

    /// Where the darts the room was told of stopped, by number.
    fn stops(game: &Game) -> Vec<(u32, f32)> {
        game.events
            .iter()
            .filter_map(|event| match event {
                Event::Black(black::Happened::Dart(Happened::Stopped { dart, flown })) => Some((*dart, *flown)),
                _ => None,
            })
            .collect()
    }

    fn thrown(game: &Game) -> usize {
        game.events.iter().filter(|event| matches!(event, Event::Black(black::Happened::Dart(Happened::Thrown { .. })))).count()
    }

    #[test]
    fn a_person_s_dart_puts_the_first_enemy_on_its_line_to_sleep_through_a_teammate_and_hurts_nobody() {
        // Seat 0, a person's (team 0); seat 4 is their teammate, 3 m up the
        // screen; seat 1 (team 1) 6 m; seat 2 (team 2) 9 m.
        let mut game = ready(0, 3);
        assert!(!game.bot[0]);
        game.at[4] = NOWHERE + Vec3::new(0.0, 0.0, -3.0);
        game.at[1] = NOWHERE + Vec3::new(0.3, 0.0, -6.0);
        game.at[2] = NOWHERE + Vec3::new(0.0, 0.0, -9.0);
        let health = game.health.clone();
        assert!(game.use_black(0, NOWHERE, Use::Dart { heading: 0.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Dart), 2, "one spent as it is thrown");
        assert_eq!(thrown(&game), 1);
        let frames = fly_out(&mut game);
        assert_eq!(game.down(1), Some(Down::Asleep));
        assert!((game.flat[1] - DART_SLEEP).abs() < 0.05, "{}", game.flat[1]);
        assert_eq!((game.down(4), game.down(2)), (None, None), "its own team, and whoever was behind");
        assert_eq!(game.health, health, "no damage");
        // It stopped where it came within reach of them, in the time that
        // takes at its speed.
        let [(0, flown)] = stops(&game)[..] else { panic!("{:?}", game.events) };
        let reach = DART_REACH + DART_BODY;
        assert!((flown - (6.0 - DART_AHEAD - (reach * reach - 0.09).sqrt())).abs() < 0.01, "{flown}");
        assert!((frames as f32 / 60.0 - flown / DART_SPEED).abs() < 0.04, "{frames}");
        assert_eq!(game.black.dart.counts, [1, 1, 0, 0]);
    }

    #[test]
    fn a_computer_s_seat_throws_one_through_the_same_function_and_a_sleeper_hit_again_sleeps_from_then() {
        let mut game = ready(2, 2);
        assert!(game.bot[2]);
        game.at[3] = NOWHERE + Vec3::new(-4.0, 0.0, 0.0);
        // A quarter turn: to the left, -X.
        let left = std::f32::consts::FRAC_PI_2;
        assert!(game.use_black(2, NOWHERE, Use::Dart { heading: left }));
        fly_out(&mut game);
        assert_eq!(game.down(3), Some(Down::Asleep));
        // Two seconds on, a second dart: five seconds from then.
        for _ in 0..120 {
            game.flat[3] -= 1.0 / 60.0;
        }
        assert!(game.flat[3] < DART_SLEEP - 1.9);
        assert!(game.use_black(2, NOWHERE, Use::Dart { heading: left }));
        fly_out(&mut game);
        assert!((game.flat[3] - DART_SLEEP).abs() < 0.05, "{}", game.flat[3]);
        assert_eq!(game.outfits.kit(2).held(Utility::Dart), 0);
        assert_eq!(game.black.dart.counts, [2, 2, 0, 0]);
    }

    #[test]
    fn nothing_is_thrown_or_spent_for_the_dead_the_flat_the_asleep_a_zombie_none_held_or_a_fight_not_on() {
        let mut game = ready(0, 1);
        let ask = Use::Dart { heading: 0.0 };
        let refused = |game: &mut Game, seat: usize| {
            game.events.clear();
            assert!(!game.use_black(seat, NOWHERE, ask));
            assert!(game.events.is_empty() && game.black.dart.flying.is_empty());
        };
        // Lying flat, run over; and asleep.
        assert!(game.lay_down(0, Down::RunOver, 3.0));
        refused(&mut game, 0);
        game.flat[0] = 0.0;
        assert!(game.lay_down(0, Down::Asleep, 3.0));
        refused(&mut game, 0);
        game.flat[0] = 0.0;
        // Dead.
        game.health[0] = 0.0;
        refused(&mut game, 0);
        game.health[0] = 100.0;
        // A heading that is no number.
        game.events.clear();
        assert!(!game.use_black(0, NOWHERE, Use::Dart { heading: f32::INFINITY }));
        // The fight not on.
        game.stage = ArenaStage::Waiting;
        refused(&mut game, 0);
        game.stage = ArenaStage::Playing;
        assert_eq!(game.outfits.kit(0).held(Utility::Dart), 1, "nothing spent for any of it");
        // None held.
        assert!(game.use_black(0, NOWHERE, ask));
        fly_out(&mut game);
        refused(&mut game, 0);
        // A zombie's seat, holding one somehow.
        super::super::super::tests::risen(&mut game, 1);
        let zombie = ARENA_SEATS;
        assert!(!game.use_dart(zombie, NOWHERE, 0.0));
    }

    #[test]
    fn it_flies_through_cars_its_own_team_and_sudden_death_s_zombies_and_puts_an_enemy_knight_to_sleep() {
        let mut game = ready(0, 3);
        // A car of team 1's 3 m up the screen, and a knight of team 1's 6 m.
        let car = game.make_unit(UnitKind::Car, 1, NOWHERE + Vec3::new(0.0, 0.0, -3.0), 0.0, 40.0);
        let knight = game.make_unit(UnitKind::Knight, 1, NOWHERE + Vec3::new(0.0, 0.0, -6.0), 0.0, 80.0);
        // Their own team's knight in the way is flown through too.
        let own = game.make_unit(UnitKind::Ghoul, 4, NOWHERE + Vec3::new(0.0, 0.0, -2.0), 0.0, 60.0);
        assert!(game.use_black(0, NOWHERE, Use::Dart { heading: 0.0 }));
        fly_out(&mut game);
        assert_eq!(game.units.down(knight), Some(Down::Asleep));
        assert_eq!((game.units.down(car), game.units.down(own)), (None, None));
        // A blow wakes it, as any damage does.
        assert!(game.hurt_unit(knight, 5.0, Some(0)).is_some());
        assert_eq!(game.units.down(knight), None);
        // Sudden death's zombie in the way: through it, to the enemy
        // behind it (the knight, awake, stood aside).
        game.units.put(knight, NOWHERE + Vec3::new(20.0, 0.0, 0.0), 0.0);
        super::super::super::tests::risen(&mut game, 1);
        let zombie = ARENA_SEATS;
        game.at[zombie] = NOWHERE + Vec3::new(0.0, 0.0, -2.0);
        game.present[zombie] = true;
        game.at[1] = NOWHERE + Vec3::new(0.0, 0.0, -10.0);
        assert!(game.use_black(0, NOWHERE, Use::Dart { heading: 0.0 }));
        fly_out(&mut game);
        assert_eq!(game.down(zombie), None);
        assert_eq!(game.down(1), Some(Down::Asleep));
        assert_eq!(game.black.dart.counts, [2, 2, 0, 0]);
    }

    #[test]
    fn land_and_a_standing_anchor_stop_it_and_whoever_is_behind_them_stays_awake() {
        for map in [ArenaMap::Town, ArenaMap::Mars] {
            let mut game = ready(0, 2);
            game.map = map;
            game.nav = Nav::arena(map);
            let layout = map.layout();
            // In front of team 1's anchor, on its island, thrown at it,
            // with seat 1 behind it.
            let anchor = layout.anchors[1];
            let toward = (layout.islands[1] - anchor).normalize_or(Vec2::X);
            let stand = anchor + toward * 4.0;
            let feet = stand.extend(game.nav.grid().height(stand).expect("an island")).xzy();
            let way = (anchor - stand).normalize();
            let heading = (-way.x).atan2(-way.y);
            let behind = anchor - toward * 2.5;
            game.at[1] = behind.extend(game.nav.grid().height(behind).unwrap_or(feet.y)).xzy();
            assert!(game.use_black(0, feet, Use::Dart { heading }));
            fly_out(&mut game);
            assert_eq!(game.down(1), None, "{map:?}");
            assert_eq!(game.black.dart.counts[2], 1, "{map:?}: stopped by the anchor");
            // Broken, the anchor is no longer in the way.
            game.anchors[1] = 0.0;
            assert!(game.use_black(0, feet, Use::Dart { heading }));
            fly_out(&mut game);
            assert_eq!(game.down(1), Some(Down::Asleep), "{map:?}");
            // From under an island's edge, in the void, into the land.
            game.flat[1] = 0.0;
            game.outfits.kits[0] = Kit::default().holding(Utility::Dart, 1);
            let island = layout.islands[2];
            game.at[2] = island.extend(0.0).xzy();
            let under = (island + Vec2::new(0.0, 6.0)).extend(-6.0).xzy();
            assert!(game.use_black(0, under, Use::Dart { heading: 0.0 }));
            fly_out(&mut game);
            assert_eq!(game.down(2), None, "{map:?}");
            assert_eq!(game.black.dart.counts[2], 2, "{map:?}: stopped by land");
        }
    }

    #[test]
    fn in_a_whole_game_s_steps_a_computer_s_dart_puts_a_person_to_sleep_and_the_room_is_told_it_set_out_and_stopped() {
        let mut game = full_game();
        let island = game.layout().islands[0];
        let floor = game.nav.grid().height(island).expect("an island");
        // Seat 0, a person's, on their island; seat 1, the computer's,
        // 3 m up the screen from them, throwing down it.
        game.at[0] = island.extend(floor).xzy();
        game.outfits.kits[1] = Kit::default().holding(Utility::Dart, 1);
        game.events.clear();
        assert!(game.use_black(1, game.at[0] + Vec3::new(0.0, 0.0, -3.0), Use::Dart { heading: std::f32::consts::PI }));
        for _ in 0..10 {
            game.step(1.0 / 60.0);
        }
        assert_eq!(game.down(0), Some(Down::Asleep));
        assert_eq!(thrown(&game), 1);
        assert_eq!(stops(&game).len(), 1);
        // Asleep, they use nothing: a dart of their own stays on its button.
        game.outfits.kits[0] = Kit::default().holding(Utility::Dart, 1);
        assert!(!game.use_black(0, game.at[0], Use::Dart { heading: 0.0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::Dart), 1);
        // And at the end of their sleep they are up.
        for _ in 0..(DART_SLEEP * 60.0) as usize + 10 {
            game.step(1.0 / 60.0);
        }
        assert_eq!(game.down(0), None);
    }

    #[test]
    fn a_dart_in_the_air_flies_on_when_its_thrower_dies_and_what_they_held_goes_with_them() {
        let mut game = ready(0, 3);
        game.at[1] = NOWHERE + Vec3::new(0.0, 0.0, -8.0);
        assert!(game.use_black(0, NOWHERE, Use::Dart { heading: 0.0 }));
        game.dart_step(1.0 / 60.0);
        game.die(0);
        assert_eq!(game.outfits.kit(0).held(Utility::Dart), 0, "the two left are lost");
        fly_out(&mut game);
        assert_eq!(game.down(1), Some(Down::Asleep));
    }

    #[test]
    fn any_damage_wakes_a_sleeper_and_a_bus_lays_them_flat_instead() {
        let asleep = |game: &mut Game| {
            game.flat[1] = 0.0;
            game.health[1] = 100.0;
            game.hurt[1] = 0.0;
            assert!(game.lay_down(1, Down::Asleep, DART_SLEEP));
        };
        let mut game = ready(0, 0);
        game.at[1] = NOWHERE + Vec3::new(0.0, 0.0, -1.5);
        let from = Spot::of(NOWHERE, Quat::IDENTITY);
        // A punch.
        asleep(&mut game);
        game.wound(1, 0, from, false);
        assert_eq!(game.down(1), None, "a punch");
        // A fireball's blast, a stick of dynamite's, a sentry's shot, a
        // knight's or a zombie's blow (each through `hurt_by`).
        for with in [Weapon::Fireball, Weapon::Dynamite, Weapon::Sentry, Weapon::Knight, Weapon::Ghoul] {
            asleep(&mut game);
            game.harm(1, 0, from, false, 5.0, with);
            assert_eq!(game.down(1), None, "{with:?}");
        }
        // A blast of a unit's kind (an RC Bomb's).
        asleep(&mut game);
        game.blast(game.at[1], 2.0, 0, 0, 5.0, Weapon::RcBomb, true);
        assert_eq!(game.down(1), None, "a blast");
        // An anchor's laser.
        asleep(&mut game);
        game.zap(Zap { team: 0, seat: 1, damage: 5.0 });
        assert_eq!(game.down(1), None, "a laser");
        // A bus: woken, and flat instead.
        asleep(&mut game);
        game.run_over(1);
        assert_eq!(game.down(1), Some(Down::RunOver), "a bus");
    }

    #[test]
    fn whoever_is_killed_within_ten_seconds_of_a_dart_putting_them_to_sleep_pays_its_thrower_half_a_skull() {
        // (Since 2026-12-15: skulls, Hajun's; a dart's sleep as an assist,
        // mine, `black::skulls::HELD_COUNTS`.)
        use roundtown_net::Item;
        use roundtown_net::bridge_wars::black::skulls;
        let mut game = ready(0, 3);
        game.at[1] = NOWHERE + Vec3::new(0.3, 0.0, -6.0);
        game.elapsed = 200.0;
        assert!(game.use_black(0, NOWHERE, Use::Dart { heading: 0.0 }));
        fly_out(&mut game);
        assert_eq!(game.down(1), Some(Down::Asleep));
        // Seat 2 kills them in their sleep.
        game.elapsed += 4.0;
        game.health[1] = 5.0;
        assert!(!game.hurt_by(1, 2, 20.0, Weapon::Fists));
        let held = |seat: usize| game.purses[seat][Item::Skull.index()];
        let (kill, assist) = if skulls::SKULLS { (skulls::KILL, if skulls::FOR_ASSISTS && skulls::HELD_COUNTS { skulls::ASSIST } else { 0 }) } else { (0, 0) };
        assert_eq!((held(2), held(0)), (kill, assist));
    }
}
