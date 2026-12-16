//! RC Bomb on the server (since 2026-12-13; the frame `bmcore`'s, filled by
//! the `rc` lane). Its rules are `roundtown_net::bridge_wars::black::rc`'s;
//! Hajun's words for it are at the head of that file ("you tap it and it
//! spawns the rcbombcar in front of you on a ground ... you control the
//! rcbombcar with a joystick ... the car explodes like a fireball either
//! when the timer is up or you press the bomb button ... it has 40hp - so
//! it has healthbar - and it is attackable ... and it still explodes on
//! death").
//!
//! **What the server does of it**:
//!
//! - [`Game::use_rc`], from `Use::Rc` (a person's device's ask, or a bot's
//!   `Order::black`, both through [`Game::use_black`]): the car comes out
//!   ([`comes_out`]) as a unit of kind `Car` (`bmhooks`'), whole with
//!   [`RC_HEALTH`], and the RC Bomb is spent; everyone in the game is told
//!   ([`Told::Out`]). One car a seat at a time.
//! - **A person's car is their device's**, as their body is: it asks where
//!   it has driven it ([`Asked::Drive`]), and the server puts it there if it
//!   could have gone so far so fast ([`Pace`]), or tells the device where
//!   it is instead ([`Told::PutBack`]). Its bomb is [`Asked::Bomb`].
//!   Both are [`Game::rc_asked`].
//! - **A seat of the computer's drives its car by its mind**
//!   (`bots::Order::rc`, the `bots` lane's to fill, [`Game::steer_rc`]):
//!   stepped toward the point it names each frame, as a bot's body is
//!   stepped over the map ([`steer`], `Units::step`), its bomb when it says.
//! - [`Game::rc_step`]: each car blows up at [`RC_SECS`], or at once as its
//!   driver dies or is out; while its driver lies flat or asleep it stands
//!   where it is, its clock running (the integrator's).
//! - **However it ends** (`Game::unit_ended`'s arm for a car,
//!   [`Game::rc_ended`]): it blows up ([`Game::rc_blast`]), unless it went
//!   out of the world ([`blows`]); and everyone is told ([`Told::Over`]),
//!   its driver's device giving them their body back [`RC_BACK`] later.
//!
//! What a game keeps of its cars is [`State`] (`Game::black.rc`).

use roundtown_net::bridge_wars::black::rc::{
    Asked, Drive, Pace, RC_DAMAGE, RC_HEALTH, RC_PLANKS, RC_RADIUS, RC_SECS, Told, blows, comes_out, knock_of, reaches_anchor, steer,
};
use roundtown_net::bridge_wars::units::{Ended, UnitEnd, UnitKind};

use super::super::*;

/// What a game keeps of its RC Bombs: every car out, one a seat at most.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    cars: Vec<Car>,
}

/// A car out: which unit it is, whose seat drives it, when it blows up of
/// itself (the fight's seconds), what its driving has in hand ([`Pace`],
/// a person's), and what the mind of a seat of the computer's last said
/// ([`Drive`]).
#[derive(Clone, Copy, Debug)]
struct Car {
    id: u32,
    seat: usize,
    until: f32,
    pace: Pace,
    drive: Drive,
}

/// What of an RC Bomb its room is told, out of `Game::events`.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    /// `seat`'s car `id` is out at `at` facing `yaw`, to blow up at
    /// `until` by the town's clock: everyone is told.
    Out { seat: usize, id: u32, at: Vec3, yaw: f32, until: f64 },
    /// A move of `seat`'s car `id` was not taken: their device is told
    /// where it is.
    PutBack { seat: usize, id: u32, at: Vec3, yaw: f32 },
    /// `seat`'s car `id` is gone at `at`, blown up if `blew`: everyone is
    /// told.
    Over { seat: usize, id: u32, at: Vec3, blew: bool },
    /// A car's blast at `from` has knocked whoever is in `seat`, a person,
    /// whose device knocks them.
    Knocked { seat: usize, from: Vec3 },
}

impl Game {
    /// The one in `seat`, standing at `at`, has pressed their RC Bomb: their
    /// car comes out in front of them ([`comes_out`], over the map's ground
    /// and bridges), facing as they face, and the RC Bomb is spent.
    /// Refused while a car of theirs is out. Whether it was used. Called
    /// only while the fight is on, for someone alive and not lying flat who
    /// holds one ([`Game::use_black`]).
    pub(in crate::arena) fn use_rc(&mut self, seat: usize, at: Vec3) -> bool {
        if self.black.rc.cars.iter().any(|car| car.seat == seat) {
            return false;
        }
        let yaw = self.yaw.get(seat).copied().unwrap_or(0.0);
        let out = comes_out(at, yaw, |across| self.nav.ground(across));
        if !self.outfits.spend(seat, Utility::RcBomb) {
            return false;
        }
        let id = self.make_unit(UnitKind::Car, seat, out, yaw, RC_HEALTH);
        let now = self.now();
        self.black.rc.cars.push(Car {
            id,
            seat,
            until: self.elapsed + RC_SECS,
            pace: Pace::new(now),
            drive: Drive::default(),
        });
        info!("Bridge Wars game {}: seat {seat}'s RC Bomb car {id} out at {out:.1}", self.id);
        self.events.push(Event::Black(black::Happened::Rc(Happened::Out {
            seat,
            id,
            at: out,
            yaw,
            until: now + f64::from(RC_SECS),
        })));
        true
    }

    /// What `seat`'s device asks of its car ([`Asked`]): where it has
    /// driven it, taken if the car could have gone there since its last
    /// ([`Pace`]) and put back otherwise ([`Told::PutBack`]); or its bomb.
    /// Nothing for a car that is not theirs, nor while they are dead or lie
    /// flat or asleep (the car stands, its clock running; the integrator's
    /// "Lying flat or asleep, it stands still"). Whether it was done.
    pub(in crate::arena) fn rc_asked(&mut self, seat: usize, asked: Asked) -> bool {
        if !self.playing() || seat >= self.seats.len() || !self.alive(seat) || self.flat[seat] > 0.0 {
            return false;
        }
        match asked {
            Asked::Drive { id, at, yaw } => {
                let to = Vec3::from_array(at);
                let now = self.now();
                let Some(car) = self.black.rc.cars.iter_mut().find(|car| car.id == id && car.seat == seat) else {
                    return false;
                };
                let Some(from) = self.units.get(id).map(|unit| (unit.at(), unit.body.yaw)) else {
                    return false;
                };
                if !yaw.is_finite() {
                    return false;
                }
                if car.pace.take(from.0, to, now) {
                    self.units.put(id, to, yaw);
                    true
                } else {
                    debug!("Bridge Wars game {}: seat {seat}'s car {id} put back from {to:.1} to {:.1}", self.id, from.0);
                    self.events.push(Event::Black(black::Happened::Rc(Happened::PutBack {
                        seat,
                        id,
                        at: from.0,
                        yaw: from.1,
                    })));
                    false
                }
            }
            Asked::Bomb { id } => self.bomb_rc(seat, Some(id)),
        }
    }

    /// `seat`'s car's bomb pressed, the car named `id` if any (a person's
    /// device names it; a bot's mind does not need to): it ends here, by
    /// its own lane, and blows up as it goes ([`Game::rc_ended`]).
    /// Whether there was such a car.
    fn bomb_rc(&mut self, seat: usize, id: Option<u32>) -> bool {
        let Some(car) = self.black.rc.cars.iter().find(|car| car.seat == seat && id.is_none_or(|id| car.id == id)) else {
            return false;
        };
        let id = car.id;
        info!("Bridge Wars game {}: seat {seat} blew up its car {id}", self.id);
        self.end_unit(id, UnitEnd::Ended, Some(seat))
    }

    /// A frame of how a seat of the computer's drives its car
    /// (`bots::Order::rc`): kept, to step the car by until its mind says
    /// otherwise ([`Game::rc_step`]); its bomb at once, unless its driver
    /// lies flat or asleep. Whether it had a car out.
    pub(in crate::arena) fn steer_rc(&mut self, seat: usize, drive: Drive) -> bool {
        let flat = self.flat.get(seat).is_some_and(|flat| *flat > 0.0);
        let Some(car) = self.black.rc.cars.iter_mut().find(|car| car.seat == seat) else {
            return false;
        };
        car.drive = Drive { blow: false, ..drive };
        if drive.blow && !flat {
            self.bomb_rc(seat, None);
        }
        true
    }

    /// What the mind of the seat of the computer's in `seat` last said of
    /// the car it has out, if it has one: for the whole games' counting.
    #[cfg(test)]
    pub(in crate::arena) fn rc_drive_of(&self, seat: usize) -> Option<Drive> {
        self.black.rc.cars.iter().find(|car| car.seat == seat).map(|car| car.drive)
    }

    /// A frame of the fight, `dt` seconds, for its RC Bombs: each car whose
    /// clock has run out ([`RC_SECS`]), or whose driver is dead or out (the
    /// integrator's: "Killed or out, your car blows up at once"), ends,
    /// blowing up; each of the computer's players' is stepped by what its
    /// mind last said ([`steer`]), standing while they lie flat or asleep,
    /// and falling where it has nothing under it, as a bot's body does.
    pub(in crate::arena) fn rc_step(&mut self, dt: f32) {
        let cars = self.black.rc.cars.clone();
        for car in cars {
            if self.units.get(car.id).is_none() {
                continue;
            }
            if self.elapsed >= car.until || !self.alive(car.seat) {
                info!("Bridge Wars game {}: seat {}'s car {} blows up, its driver alive {}", self.id, car.seat, car.id, self.alive(car.seat));
                self.end_unit(car.id, UnitEnd::Ended, Some(car.seat));
                continue;
            }
            if !self.bot[car.seat] {
                continue;
            }
            let flat = self.flat[car.seat] > 0.0;
            let walk = match (flat, car.drive.to, self.units.get(car.id)) {
                (false, Some(to), Some(unit)) => steer(unit.at(), to),
                _ => Vec2::ZERO,
            };
            if let Some(unit) = self.units.get_mut(car.id) {
                unit.body.leap = car.drive.leap && !flat;
                if car.drive.jump && !flat {
                    unit.body.jump(&self.nav);
                }
            }
            if let Some(kept) = self.black.rc.cars.iter_mut().find(|kept| kept.id == car.id) {
                kept.drive.jump = false;
            }
            self.units.step(car.id, &self.nav, walk, dt);
        }
    }

    /// A car has ended (`Game::unit_ended`'s arm for it): gone from the
    /// cars, and, every way but out of the world ([`blows`]), blown up where
    /// it was ([`Game::rc_blast`]), its owner's doing whoever ended it;
    /// everyone told ([`Told::Over`]).
    pub(in crate::arena) fn rc_ended(&mut self, end: Ended) {
        let seat = usize::from(end.owner);
        self.black.rc.cars.retain(|car| car.id != end.id);
        let blew = blows(end.why);
        info!("Bridge Wars game {}: seat {seat}'s car {} ended {:?} at {:.1}, blew {blew}", self.id, end.id, end.why, end.at);
        if blew {
            self.rc_blast(seat, end.at);
        }
        self.events.push(Event::Black(black::Happened::Rc(Happened::Over { seat, id: end.id, at: end.at, blew })));
    }

    /// **The blast**, of whoever is in `seat`'s car at `at`, every way it
    /// ends (Hajun: "it deals 55dmg to players in the radius, big
    /// knockback, a 5m hole in the bridge, 55 off an anchor"): the planks
    /// within [`RC_PLANKS`] first, as a fireball takes them, so that
    /// whoever it knocks there has nothing under them; the traps lying
    /// there, whoever's, as a fireball's blast takes them; [`RC_DAMAGE`]
    /// off every anchor of another team it reaches ([`reaches_anchor`]),
    /// as a punch's is taken off one (it mends only once it is left alone
    /// again, and broken is said); and [`RC_DAMAGE`] off every player and
    /// unit of another team and every sentry within [`RC_RADIUS`]
    /// (`Game::blast`: through a shield, knocked [`knock_of`] as hard, a
    /// kill the driver's, said as by the RC Bomb).
    pub(in crate::arena) fn rc_blast(&mut self, seat: usize, at: Vec3) {
        if seat >= ARENA_SEATS {
            return;
        }
        let team = arena_team(seat);
        let planks = self.nav.blast(at.xz(), RC_PLANKS);
        if !planks.is_empty() {
            self.shed();
            self.holes += 1;
            self.planks_holed += planks.len() as u32;
            self.events.push(Event::Holed(Blasted {
                x: at.x,
                y: at.y,
                z: at.z,
                planks,
                at: self.clock,
                later: Vec::new(),
                fireball: true,
            }));
        }
        for snare in self.snares.blast(at, RC_PLANKS) {
            self.trapped[4] += 1;
            self.events.push(Event::Unlaid(snare));
        }
        let anchors = self.layout().anchors;
        for (other, &anchor) in anchors.iter().enumerate() {
            let foot = self.nav.ground(anchor).unwrap_or(ISLAND_TOP);
            if other == usize::from(team) || self.anchors[other] <= 0.0 || !reaches_anchor(at, anchor, foot) {
                continue;
            }
            self.outfits.reveal(seat);
            self.anchors[other] = (self.anchors[other] - RC_DAMAGE).max(0.0);
            self.wards.struck(other);
            self.skulls.struck_anchor(other, seat, self.elapsed);
            info!("Bridge Wars game {}: seat {seat}'s car took {RC_DAMAGE} off team {other}'s anchor", self.id);
            if self.anchors[other] <= 0.0 {
                info!("Bridge Wars game {}: seat {seat}'s car broke team {other}'s anchor", self.id);
                self.anchor_broken(other, seat);
            }
        }
        self.blast(at, RC_RADIUS, team, seat, RC_DAMAGE, Weapon::RcBomb, true);
    }

    /// How hard a car's blast knocks, away and up, as a share of a punch
    /// ([`knock_of`]): for `Game::harm` and `Game::blast` to knock a bot's
    /// body and a unit by.
    pub(in crate::arena) fn rc_knock() -> (f32, f32) {
        knock_of(Weapon::RcBomb)
    }

    /// A car's blast at `from` has knocked whoever is in `victim`, a
    /// person: their own device knocks their body ([`Told::Knocked`]), as
    /// it does for a punch or a fireball (`Tell::Knocked`).
    pub(in crate::arena) fn rc_knocked(&mut self, victim: usize, from: Vec3) {
        self.events.push(Event::Black(black::Happened::Rc(Happened::Knocked { seat: victim, from })));
    }

    /// The car of whoever is in `seat`, if they have one out: which unit
    /// it is (for the tests, and for the computer's players by
    /// `View::units`, where it is a unit of kind `Car` owned by them).
    #[cfg(test)]
    pub(in crate::arena) fn rc_of(&self, seat: usize) -> Option<u32> {
        self.black.rc.cars.iter().find(|car| car.seat == seat && self.units.get(car.id).is_some()).map(|car| car.id)
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: what everyone is told to everyone in the game who is a person
/// and here (as a sentry's shot is, `Event::SentryShot`), and what one is
/// told to them alone.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = (commands, now);
    let room = game.room();
    let tell_one = |tells: &mut MessageWriter<ToClients<Tell>>, seat: usize, told: Told| {
        if seat < game.seats.len()
            && !game.bot[seat]
            && !game.vacant[seat]
            && !game.gone[seat]
            && let Ok((body, ..)) = bodies.get(game.seats[seat])
            && body.room == room
            && let Some(client) = body.client
        {
            tell(tells, client, Tell::Rc(told));
        }
    };
    let everyone = game.seats.len().min(ARENA_SEATS);
    match happened {
        Happened::Out { seat, id, at, yaw, until } => {
            let told = Told::Out {
                seat: seat as u8,
                id,
                at: at.to_array(),
                yaw,
                until,
            };
            for anyone in 0..everyone {
                tell_one(tells, anyone, told);
            }
        }
        Happened::PutBack { seat, id, at, yaw } => tell_one(tells, seat, Told::PutBack { id, at: at.to_array(), yaw }),
        Happened::Over { seat, id, at, blew } => {
            let told = Told::Over {
                seat: seat as u8,
                id,
                at: at.to_array(),
                blew,
            };
            for anyone in 0..everyone {
                tell_one(tells, anyone, told);
            }
        }
        Happened::Knocked { seat, from } => tell_one(tells, seat, Told::Knocked { from: from.to_array() }),
    }
}

#[cfg(test)]
mod tests {
    use roundtown_net::bridge_wars::black::rc::{ARRIVED, RC_AHEAD, RC_SPEED};
    use roundtown_net::nav::{PLANK_TOP, Region};
    use roundtown_net::{ANCHOR_RADIUS, ArenaMap, Kit, Venue, arrival};

    use super::super::super::tests::{full_game, until_armed};
    use super::super::super::{Event, ISLAND_TOP};
    use super::*;

    const FRAME: f32 = 1.0 / 30.0;
    /// Where seat 0 stands, on its island clear of its anchor and its
    /// stands, as the traps' and the units' tests have it.
    const FROM: Vec3 = Vec3::new(-6.0, ISLAND_TOP, 132.0);

    /// A game in the fight with nobody moving but by the test: everyone a
    /// person, where they arrive on their island, seat 0 at [`FROM`] facing
    /// up the screen (-Z), with an RC Bomb.
    fn quiet() -> Game {
        let mut game = full_game();
        for seat in 0..ARENA_SEATS {
            game.bot[seat] = false;
            game.at[seat] = arrival(Venue::Arena(ArenaMap::Town), seat).0.with_y(ISLAND_TOP);
            game.yaw[seat] = 0.0;
        }
        game.at[0] = FROM;
        game.outfits.kits[0] = Kit::default().holding(Utility::RcBomb, 1);
        game
    }

    /// Seat 0's car, out at [`FROM`]'s front: which unit it is.
    fn out(game: &mut Game) -> u32 {
        assert!(game.use_black(0, FROM, Use::Rc));
        game.events.clear();
        game.rc_of(0).expect("a car")
    }

    /// What the room was told of the cars.
    fn told(game: &Game) -> Vec<Happened> {
        game.events
            .iter()
            .filter_map(|event| match event {
                Event::Black(black::Happened::Rc(happened)) => Some(happened.clone()),
                _ => None,
            })
            .collect()
    }

    /// Whether the room was told that car `id` is gone, and if so whether
    /// it blew up.
    fn over(game: &Game, id: u32) -> Option<bool> {
        told(game).into_iter().find_map(|happened| match happened {
            Happened::Over { id: gone, blew, .. } if gone == id => Some(blew),
            _ => None,
        })
    }

    #[test]
    fn a_person_s_car_comes_out_in_front_of_them_and_goes_where_their_device_drives_it_no_faster_than_it_can() {
        let mut game = quiet();
        assert!(game.use_black(0, FROM, Use::Rc));
        assert_eq!(game.outfits.kit(0).held(Utility::RcBomb), 0, "spent");
        let id = game.rc_of(0).expect("a car");
        let car = *game.units.get(id).unwrap();
        assert!(car.at().distance(FROM - Vec3::Z * RC_AHEAD) < 1e-3, "{}", car.at());
        assert_eq!((car.kind, car.health, usize::from(car.owner)), (UnitKind::Car, RC_HEALTH, 0));
        assert!(
            matches!(told(&game).as_slice(), [Happened::Out { seat: 0, id: said, until, .. }] if *said == id && (*until - game.now() - f64::from(RC_SECS)).abs() < 1e-3),
            "{:?}",
            game.events
        );
        // Another while it is out: refused, and nothing spent.
        game.outfits.kits[0] = Kit::default().holding(Utility::RcBomb, 1);
        assert!(!game.use_black(0, FROM, Use::Rc));
        assert_eq!(game.outfits.kit(0).held(Utility::RcBomb), 1);
        game.events.clear();
        // Driven along the island at its speed, fifteen times a second: taken.
        let mut at = car.at();
        for _ in 0..15 {
            for _ in 0..2 {
                game.step(FRAME);
            }
            at += Vec3::X * RC_SPEED * 2.0 * FRAME;
            assert!(game.rc_asked(0, Asked::Drive { id, at: at.to_array(), yaw: -1.5 }));
        }
        let car = *game.units.get(id).unwrap();
        assert!(car.at().distance(at) < 1e-4 && car.body.yaw == -1.5);
        // A leap across the map: put back, where it is.
        game.step(FRAME);
        assert!(!game.rc_asked(0, Asked::Drive { id, at: (at + Vec3::X * 30.0).to_array(), yaw: 0.0 }));
        assert_eq!(game.units.get(id).unwrap().at(), at);
        assert!(matches!(told(&game).as_slice(), [Happened::PutBack { seat: 0, id: said, at: back, .. }] if *said == id && *back == at));
        // Nobody else drives it; nor a car that is not there; nor a move
        // that is no number.
        assert!(!game.rc_asked(1, Asked::Drive { id, at: at.to_array(), yaw: 0.0 }));
        assert!(!game.rc_asked(0, Asked::Drive { id: id + 1, at: at.to_array(), yaw: 0.0 }));
        assert!(!game.rc_asked(0, Asked::Drive { id, at: [f32::NAN, 0.0, 0.0], yaw: 0.0 }));
        assert!(!game.rc_asked(1, Asked::Bomb { id }));
        assert!(game.rc_of(0).is_some());
    }

    #[test]
    fn its_bomb_pressed_it_blows_up_hurting_and_knocking_another_team_through_their_shields_and_not_its_own() {
        let mut game = quiet();
        let id = out(&mut game);
        let at = game.units.get(id).unwrap().at();
        // Seat 1 (team 1) a metre and a half off it; seat 5 (team 1)
        // further than its reach, a body's width and all; seat 4 (team 0,
        // seat 0's own) beside it; seat 0 itself 1.5 m off.
        game.at[1] = at + Vec3::X * 1.5;
        game.at[5] = at + Vec3::X * (RC_RADIUS + 1.0);
        game.at[4] = at - Vec3::X * 1.0;
        let shielded = game.outfits.through(1, RC_DAMAGE);
        let before = game.health.clone();
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        assert!(game.rc_of(0).is_none(), "gone at the press");
        game.unit_ends();
        assert_eq!(game.health[1], before[1] - shielded);
        assert_eq!(game.health[5], before[5], "out of its reach");
        assert_eq!((game.health[0], game.health[4]), (before[0], before[4]), "its own team's");
        let told = told(&game);
        assert!(told.iter().any(|happened| matches!(happened, Happened::Knocked { seat: 1, from } if *from == at)), "{told:?}");
        assert!(!told.iter().any(|happened| matches!(happened, Happened::Knocked { seat, .. } if *seat != 1)), "{told:?}");
        assert_eq!(over(&game, id), Some(true));
        // And nothing more of it: no second blast, no second telling.
        game.events.clear();
        game.step(FRAME);
        assert_eq!(over(&game, id), None);
        assert!(!game.rc_asked(0, Asked::Bomb { id }));
    }

    #[test]
    fn its_blast_kills_as_the_rc_bomb_its_driver_s_and_knocks_a_computer_s_player_harder_than_a_fireball() {
        let mut game = quiet();
        let id = out(&mut game);
        let at = game.units.get(id).unwrap().at();
        // Seat 1, a computer's player, beside it with 50 health; seat 2,
        // another, with all its health.
        game.bot[1] = true;
        game.bot[2] = true;
        for seat in [1, 2] {
            game.at[seat] = at + Vec3::X * 1.0 * seat as f32 * 0.8;
            game.squad.stand(seat, game.at[seat], 0.0, 0.0);
        }
        game.health[1] = 50.0;
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        assert!(!game.alive(1), "killed");
        assert_eq!(game.kills[0], 1, "its driver's kill");
        assert!(game.alive(2));
        let shove = game.squad.bot(2).expect("seat 2's").body.shove;
        let mut fireball = roundtown_net::bots::Body::standing(game.at[2], 0.0);
        fireball.knock_by(at.xz(), false, FIREBALL_KNOCK, FIREBALL_LIFT);
        assert!(shove.length() > fireball.shove.length() * 1.45, "knocked half again as far as a fireball would: {shove}");
        assert!(!told(&game).iter().any(|happened| matches!(happened, Happened::Knocked { .. })), "a computer's player is knocked here");
    }

    #[test]
    fn it_blows_up_of_itself_as_its_clock_runs_out() {
        let mut game = quiet();
        let id = out(&mut game);
        let mut gone = 0.0;
        while gone < RC_SECS + 1.0 {
            game.step(FRAME);
            gone += FRAME;
            if let Some(blew) = over(&game, id) {
                assert!(blew);
                break;
            }
        }
        assert!((gone - RC_SECS).abs() < 2.0 * FRAME, "after {gone} s");
        assert!(game.rc_of(0).is_none());
    }

    #[test]
    fn it_blows_up_as_its_health_goes_whoever_hits_it_and_the_blast_is_its_driver_s() {
        let mut game = quiet();
        let id = out(&mut game);
        let at = game.units.get(id).unwrap().at();
        // Seat 1 at it, hitting it with its hands until it goes.
        game.at[1] = at + Vec3::X * 1.0;
        let before = game.health[1];
        let mut blew = None;
        for _ in 0..600 {
            if let Some(car) = game.units.get(id) {
                game.strike_unit(1, id, car.at() + Vec3::X * 1.0, false, 2.0);
            }
            game.step(FRAME);
            blew = blew.or(over(&game, id));
            if blew.is_some() {
                break;
            }
        }
        assert_eq!(blew, Some(true));
        assert_eq!(game.health[1], before - RC_DAMAGE, "it blew up on whoever broke it");
    }

    #[test]
    fn it_blows_up_at_once_as_its_driver_dies_and_as_a_bus_runs_it_over() {
        let mut game = quiet();
        let id = out(&mut game);
        game.health[0] = 0.0;
        game.step(FRAME);
        assert_eq!(over(&game, id), Some(true));
        // A bus: a car is ended, blown up.
        let mut game = quiet();
        let id = out(&mut game);
        assert!(game.units.run_over(id).is_some_and(|hurt| hurt.ended));
        game.unit_ends();
        assert_eq!(over(&game, id), Some(true));
    }

    #[test]
    fn off_the_world_it_is_gone_without_a_blast() {
        let mut game = quiet();
        let id = out(&mut game);
        let low = game.units.get(id).unwrap().at() - Vec3::Y * 60.0;
        game.units.put(id, low, 0.0);
        game.step(FRAME);
        assert_eq!(over(&game, id), Some(false));
        assert!(!game.events.iter().any(|event| matches!(event, Event::Holed(_))));
        assert!(game.rc_of(0).is_none());
    }

    #[test]
    fn while_its_driver_lies_flat_it_stands_its_clock_running() {
        let mut game = quiet();
        let id = out(&mut game);
        let at = game.units.get(id).unwrap().at();
        game.flat[0] = 30.0;
        game.step(FRAME);
        assert!(!game.rc_asked(0, Asked::Drive { id, at: (at + Vec3::X * 0.2).to_array(), yaw: 0.0 }));
        assert!(!game.rc_asked(0, Asked::Bomb { id }));
        assert_eq!(game.units.get(id).unwrap().at(), at);
        let mut gone = FRAME;
        while over(&game, id).is_none() && gone < RC_SECS + 1.0 {
            game.flat[0] = 30.0;
            game.step(FRAME);
            gone += FRAME;
        }
        assert_eq!(over(&game, id), Some(true), "its clock ran out all the same, after {gone} s");
    }

    #[test]
    fn its_blast_takes_55_off_another_team_s_anchor_it_reaches_and_none_off_its_own() {
        let mut game = quiet();
        let id = out(&mut game);
        let anchor = game.layout().anchors[1];
        let foot = game.nav.ground(anchor).unwrap_or(ISLAND_TOP);
        let off = RC_RADIUS + ANCHOR_RADIUS - 0.3;
        game.units.put(id, Vec3::new(anchor.x + off, foot, anchor.y), 0.0);
        let before = game.anchors;
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        assert_eq!(game.anchors[1], before[1] - RC_DAMAGE);
        // Seat 1's own car at its own anchor: nothing off it.
        let mut game = quiet();
        game.outfits.kits[1] = Kit::default().holding(Utility::RcBomb, 1);
        let at = game.at[1];
        assert!(game.use_black(1, at, Use::Rc));
        let id = game.rc_of(1).unwrap();
        game.units.put(id, Vec3::new(anchor.x + off, foot, anchor.y), 0.0);
        let before = game.anchors;
        assert!(game.rc_asked(1, Asked::Bomb { id }));
        game.unit_ends();
        assert_eq!(game.anchors, before);
        // Out of reach of it: nothing either.
        let mut game = quiet();
        let id = out(&mut game);
        game.units.put(id, Vec3::new(anchor.x + RC_RADIUS + ANCHOR_RADIUS + 0.3, foot, anchor.y), 0.0);
        let before = game.anchors;
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        assert_eq!(game.anchors, before);
    }

    #[test]
    fn its_blast_takes_the_planks_within_five_metres_as_a_fireball_s_and_the_traps_lying_there() {
        let mut game = quiet();
        // Team 0's bridge to the middle, laid whole.
        let span = game.nav.grid().span(Region::Team(0), Region::Middle, 0.0).expect("a span");
        for index in 0..=span.planks() {
            game.nav.hear(4, 0, index as u16, span.rung(index));
        }
        let id = out(&mut game);
        let on = span.rung(span.planks() / 2);
        game.units.put(id, Vec3::new(on.x, PLANK_TOP, on.y), 0.0);
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        let holed: Vec<&Blasted> = game
            .events
            .iter()
            .filter_map(|event| match event {
                Event::Holed(blasted) => Some(blasted),
                _ => None,
            })
            .collect();
        assert_eq!(holed.len(), 1, "{:?}", game.events);
        assert!(holed[0].fireball && holed[0].later.is_empty());
        assert!((5..=8).contains(&holed[0].planks.len()), "{} planks", holed[0].planks.len());
        assert!(!game.nav.joined(Region::Team(0), Region::Middle));
        assert!(game.nav.ground(span.rung(1)).is_some());
        // A trap of seat 1's lying 4 m off another car of seat 0's goes;
        // and its car is no trap's.
        let mut game = quiet();
        game.outfits.kits[1] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(1, FROM + Vec3::X * 4.0, 0.0, 1.0));
        let snare = 0;
        until_armed(&mut game, snare);
        let id = out(&mut game);
        let lies = game.snares.get(snare).unwrap().at();
        assert!(lies.distance(game.units.get(id).unwrap().at()) < RC_PLANKS);
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        assert!(game.snares.get(snare).is_none(), "the trap went with it");
        assert!(game.events.iter().any(|event| matches!(event, Event::Unlaid(0))));
    }

    #[test]
    fn a_computer_s_seat_drives_its_car_as_its_mind_says_at_the_car_s_speed_and_blows_it_up() {
        let mut game = quiet();
        // Seat 1, the computer's, on its island facing up the screen. Its
        // own brain is kept out of it (`old_bots`: since 2026-12-14 the
        // brain drives a car itself, every frame, `bots::black::drive`,
        // and in a game with nobody about would have it stand): this test
        // is of the host carrying out a drive it is given, and stands in
        // for the mind. The brain's own driving is in `tests/black_bots.rs`.
        game.bot[1] = true;
        game.old_bots = true;
        let at = game.at[1];
        game.squad.stand(1, at, 0.0, 0.0);
        game.outfits.kits[1] = Kit::default().holding(Utility::RcBomb, 1);
        assert!(game.use_black(1, at, Use::Rc));
        let id = game.rc_of(1).expect("a car");
        let start = game.units.get(id).unwrap().at();
        // Toward ground 4 m off to one side.
        let to = [Vec2::X, Vec2::NEG_X, Vec2::Y, Vec2::NEG_Y]
            .into_iter()
            .map(|way| start.xz() + way * 4.0)
            .find(|to| game.nav.ground(*to).is_some_and(|ground| (ground - start.y).abs() < 0.3))
            .expect("ground about it");
        assert!(game.steer_rc(1, Drive { to: Some(to), ..default() }));
        let mut was = start;
        for _ in 0..30 {
            game.step(FRAME);
            let now = game.units.get(id).expect("still out").at();
            assert!(now.xz().distance(was.xz()) <= RC_SPEED * FRAME + 1e-3, "no faster than its speed");
            was = now;
        }
        assert!(was.xz().distance(to) <= ARRIVED + 0.05, "{was} for {to}");
        // Lying flat, its bomb is not pressed; up again, it is.
        game.flat[1] = 5.0;
        game.steer_rc(1, Drive { blow: true, ..default() });
        assert!(game.rc_of(1).is_some());
        game.flat[1] = 0.0;
        game.steer_rc(1, Drive { blow: true, ..default() });
        assert!(game.rc_of(1).is_none());
        game.unit_ends();
        assert_eq!(over(&game, id), Some(true));
        // Without a car, its mind's drive is nothing.
        assert!(!game.steer_rc(1, Drive::default()));
    }

    #[test]
    fn it_is_refused_and_nothing_spent_with_none_held_its_user_dead_lying_flat_or_asleep_or_before_the_fight() {
        // (The checker's, 2026-12-13: each refusal of the use itself, which
        // `use_black` makes before `use_rc` is reached.)
        let nothing_out = |game: &Game, why: &str| {
            assert!(game.rc_of(0).is_none() && game.units.all().is_empty(), "{why}: a car");
            assert!(told(game).is_empty(), "{why}: {:?}", game.events);
        };
        let mut game = quiet();
        game.outfits.kits[0] = Kit::default();
        assert!(!game.use_black(0, FROM, Use::Rc));
        nothing_out(&game, "none held");
        let refusals: [(&str, fn(&mut Game)); 4] = [
            ("dead", |game| game.health[0] = 0.0),
            ("run over", |game| assert!(game.lay_down(0, roundtown_net::bridge_wars::Down::RunOver, 5.0))),
            ("asleep", |game| assert!(game.lay_down(0, roundtown_net::bridge_wars::Down::Asleep, 5.0))),
            ("before the fight", |game| game.stage = ArenaStage::Countdown),
        ];
        for (why, make) in refusals {
            let mut game = quiet();
            make(&mut game);
            game.events.clear();
            assert!(!game.use_black(0, FROM, Use::Rc), "{why}");
            assert_eq!(game.outfits.kit(0).held(Utility::RcBomb), 1, "{why}: spent");
            nothing_out(&game, why);
        }
        // With a car out, its driver dead: neither driven nor blown up by
        // the device's word (its own end comes of the death, `rc_step`).
        let mut game = quiet();
        let id = out(&mut game);
        let at = game.units.get(id).unwrap().at();
        game.health[0] = 0.0;
        assert!(!game.rc_asked(0, Asked::Drive { id, at: (at + Vec3::X * 0.5).to_array(), yaw: 0.0 }));
        assert!(!game.rc_asked(0, Asked::Bomb { id }));
        assert_eq!(game.units.get(id).unwrap().at(), at);
    }

    #[test]
    fn held_by_a_trap_you_use_it_and_drive_and_blow_it_up() {
        // (The checker's, 2026-12-13; Hajun's sheet gives the trap's hold
        // nothing over the car, ITEMS.md: "Held by a trap, you drive".)
        let mut game = quiet();
        // Seat 1, of another team, throws a trap at where seat 0 stands,
        // as the traps' own test of a hold has it.
        let at = Vec3::new(-6.0, ISLAND_TOP, 126.0);
        let thrower = at + Vec3::new(0.0, 0.0, 6.0);
        game.at[0] = at;
        game.at[1] = thrower;
        game.outfits.kits[1] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(1, thrower, 0.0, 6.0));
        for _ in 0..240 {
            if game.snares.hold(0).is_some() {
                break;
            }
            game.snare(1.0 / 60.0);
        }
        assert!(game.snares.hold(0).is_some(), "the trap never shut");
        assert!(game.use_black(0, at, Use::Rc));
        game.events.clear();
        let id = game.rc_of(0).expect("a car");
        let car = game.units.get(id).unwrap().at();
        let to = car - Vec3::Z * 0.5;
        assert!(game.rc_asked(0, Asked::Drive { id, at: to.to_array(), yaw: 0.0 }));
        assert_eq!(game.units.get(id).unwrap().at(), to);
        assert!(game.rc_asked(0, Asked::Bomb { id }));
        game.unit_ends();
        assert_eq!(over(&game, id), Some(true));
    }

    #[test]
    fn a_game_over_takes_nothing_more_of_its_cars() {
        let mut game = quiet();
        let id = out(&mut game);
        game.stage = ArenaStage::Over {
            winner: None,
            places: [0; ARENA_TEAMS],
            kills: [0; ARENA_SEATS],
        };
        assert!(!game.rc_asked(0, Asked::Bomb { id }));
        assert!(!game.rc_asked(0, Asked::Drive { id, at: FROM.to_array(), yaw: 0.0 }));
    }
}
