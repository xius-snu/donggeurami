//! **The Lifeline on the server** (since 2026-12-15; Hajun: "instead of
//! making ur teammate teleport to you, you teleport to your teammate,
//! after a shrinking timer effect like the potion effect"): all of what is
//! below, with the two of them the other way round ([`rules::carried`],
//! [`rules::LIFELINE`]). Whoever asks it is the one carried, to where
//! [`rules::landing`] has someone come down by their teammate, as the
//! teammate stands when it is asked; it is asked when the wait has run
//! out, which is the device's own, as a potion's is, and a computer's
//! player's its brain's; refused, nothing spent, with no ground by the
//! teammate. Where the account below says "the one pulled", that is
//! whoever is carried: since then, whoever used it.
//!
//! Life Grip on the server (since 2026-12-13; Hajun's sheet: "it pulls
//! your teammate through the air wherever they are to in front of you, on
//! solid land or bridge: not void, no collision ... pull shouldnt be
//! instant, but like transition time similar to the time it takes for
//! lifeweaver to pull you"). Its rules are
//! `roundtown_net::bridge_wars::black::grip`'s; the frame `bmcore`'s.
//!
//! A person's device asks it as `Use::Grip`, and a bot's brain as
//! `Order::black`; [`Game::use_black`] hands either to [`Game::use_grip`],
//! which works out where the teammate comes down ([`rules::landing`]) and
//! how long the pull takes, spends the grip and begins the [`Pull`]: the
//! room is told ([`Tell::Grip`]: the ribbon and the bubble on every
//! device), and a person pulled is put back where the server has them
//! first ([`Tell::PutBack`]: what their device sent from before is
//! dropped), so that their device flies them from there along the very
//! arc the server goes by. [`Game::grip_step`] carries each pull on, a
//! frame of the fight at a time: the one pulled is where its arc has them
//! (`Game::at`), a person's body put there for the room to see
//! ([`flush`]), a computer's moved there and not by its brain, until they
//! come down.
//!
//! Meanwhile ([`Game::gripped`]) nothing hurts them ([`Game::hurt_by`],
//! [`Game::harm`], [`Game::wound`], [`Game::zap`], [`Game::run_over`]),
//! nothing lays them down ([`Game::lay_down`]), no sentry nor laser nor
//! unit goes for them ([`Game::standing`]), no trap takes them
//! ([`Game::snare`]), a fall they began is no death ([`Ask::Respawn`],
//! the away's fall in [`Game::fight`]), and they do nothing (`Ask::Use`,
//! [`Game::play_bot`] not run). A trap that held them has let go of them
//! as the pull began; lying flat or asleep goes on, its time running, and
//! they lie where they come down.

use roundtown_net::bridge_wars::black::grip::{self as rules, Pull};

use super::super::*;

/// What a game keeps of its Life Grips: every pull under way, by whom of
/// whom, from where to where, and how far along. At most one a seat: a
/// pull is refused to whoever is being pulled, and of whoever is.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    pulls: Vec<Pull>,
}

/// What of a Life Grip its room is told, out of `Game::events`.
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {
    /// A pull has begun: everyone in the room is told it ([`Tell::Grip`]),
    /// and whoever is pulled, a person, is put back where the server has
    /// them first, their device told so ([`Tell::PutBack`]).
    Began(Pull),
    /// Whoever is in this seat, a person, is being pulled: their body is
    /// put where the game has them this frame, for the room to see.
    Flying(usize),
}

impl Game {
    /// Whether whoever is in `seat` is being pulled by a Life Grip now:
    /// nothing touches them, and they do nothing.
    pub(in crate::arena) fn gripped(&self, seat: usize) -> bool {
        self.black.grip.pulls.iter().any(|pull| usize::from(pull.seat) == seat)
    }

    /// The one in `seat`, standing at `at`, uses their Lifeline (since
    /// 2026-12-15, [`rules::LIFELINE`]; their Life Grip until then, the
    /// two of them the other way round, [`rules::carried`]): they are
    /// carried to their teammate ([`rules::teammate`]), wherever the
    /// teammate is, to [`rules::landing`]'s place in front of the teammate
    /// or beside them as the teammate faces ([`Game::yaw`]), on the map's
    /// ground or a plank of any bridge ([`rules::standing_on`]), over
    /// [`rules::grip_secs`]; and it is spent. Whether it was used.
    /// Refused, and nothing spent, while the teammate is dead or out (Hajun:
    /// "Nothing happens, and nothing is spent, while your teammate is dead
    /// or out", the integrator's words for it), or not in the game's room,
    /// or already being pulled, or while the one who pressed it is
    /// (mine). Called only while the fight is on, for someone alive and not
    /// lying flat who holds one ([`Game::use_black`]): a person's device's
    /// ask and a computer's player's order alike, the computer's flown by
    /// this game as it flies a person's body for the room.
    pub(in crate::arena) fn use_grip(&mut self, seat: usize, at: Vec3) -> bool {
        let Some(mate) = rules::teammate(seat).filter(|&mate| mate < self.seats.len()) else {
            return false;
        };
        if self.vacant[mate] || !self.alive(mate) || !self.present[mate] || self.gripped(seat) || self.gripped(mate) {
            debug!("Bridge Wars game {}: seat {seat}'s Lifeline refused: seat {mate} not there to be come to, or one of them carried already", self.id);
            return false;
        }
        // Who is carried, and to whom: whoever used it to their teammate
        // (since 2026-12-15), each from and by where the game has them
        // stand, the one who used it at `at`.
        let (flier, host) = rules::carried(seat, mate);
        let stood = |who: usize| if who == seat { at } else { self.at[who] };
        // Nowhere by the one they come to to put anyone down, that one in
        // the air or falling with no ground near: refused, nothing spent,
        // nobody carried into the void (Hajun: "on solid land or bridge:
        // not void"; the grip's checker's finding 5, the integrator's at
        // the merge).
        let nav = &self.nav;
        let Some(to) = rules::landing(stood(host), self.yaw[host], &|spot| rules::standing_on(nav, spot)) else {
            debug!("Bridge Wars game {}: seat {seat}'s Lifeline refused: no ground by seat {host} for seat {flier}", self.id);
            return false;
        };
        let pull = Pull::new(host, flier, stood(flier), to);
        if !self.outfits.spend(seat, Utility::Grip) {
            return false;
        }
        // A trap lets go of them (the integrator's: "a trap lets go of
        // them"), and they walked over nothing on the way.
        if self.snares.release(flier) {
            debug!("Bridge Wars game {}: seat {flier} is out of the trap, carried", self.id);
        }
        self.snares.moved(flier);
        // A Ground Slam they were in the air on is over, and comes down
        // on nobody: the pull has them now (the integrator's, at the merge
        // of the two; `Game::slam_cut`).
        self.slam_cut(flier);
        // Whatever was carrying one of the computer's on is over: it is
        // the pull's now.
        if self.bot[flier] {
            let mind = &mut self.minds[flier];
            mind.shove = Vec2::ZERO;
            mind.lift = 0.0;
        }
        info!(
            "Bridge Wars game {}: seat {seat} used the Lifeline: seat {flier} carried to seat {host}, {:.1} m to {:.1} in {:.2} s",
            self.id,
            pull.from().distance(to),
            to,
            pull.secs
        );
        self.black.grip.pulls.push(pull);
        self.events.push(Event::Black(black::Happened::Grip(Happened::Began(pull))));
        true
    }

    /// A frame of the fight, `dt` seconds, for its Life Grips: each pull a
    /// frame on, the one pulled where its arc has them ([`Pull::at`]), and
    /// down at its end ([`Game::grip_landed`]). A pull of someone no longer
    /// in the game's play (gone, out; dead, which nothing should make them)
    /// is over where it is.
    pub(in crate::arena) fn grip_step(&mut self, dt: f32) {
        if self.black.grip.pulls.is_empty() {
            return;
        }
        let mut pulls = std::mem::take(&mut self.black.grip.pulls);
        let mut landed = Vec::new();
        pulls.retain_mut(|pull| {
            let seat = usize::from(pull.seat);
            if seat >= self.seats.len() || !self.alive(seat) || !self.present[seat] {
                debug!("Bridge Wars game {}: seat {seat}'s pull is over, they being out of play", self.id);
                return false;
            }
            let down = pull.tick(dt);
            self.at[seat] = pull.at();
            if !self.bot[seat] {
                self.events.push(Event::Black(black::Happened::Grip(Happened::Flying(seat))));
            }
            if down {
                landed.push(*pull);
            }
            !down
        });
        self.black.grip.pulls = pulls;
        for pull in landed {
            self.grip_landed(&pull);
        }
    }

    /// The fight is over with pulls under way: each of them down at once
    /// where it was to, as their own devices bring them down (nothing flies
    /// on under the scoreboard, the game stepped no more), and nobody is
    /// being pulled. Mine.
    pub(in crate::arena) fn grip_over(&mut self) {
        for pull in std::mem::take(&mut self.black.grip.pulls) {
            let seat = usize::from(pull.seat);
            if seat >= self.seats.len() {
                continue;
            }
            if !self.bot[seat] {
                self.events.push(Event::Black(black::Happened::Grip(Happened::Flying(seat))));
            }
            self.grip_landed(&pull);
        }
    }

    /// Whoever `pull` pulled has come down where it was to: standing there,
    /// facing as they faced, over nothing they flew across; one of the
    /// computer's stands there in its brain, and finds its way on from
    /// there ([`Squad::carried`]). Lying flat or asleep, they lie on there.
    fn grip_landed(&mut self, pull: &Pull) {
        let (seat, to) = (usize::from(pull.seat), pull.to());
        self.at[seat] = to;
        self.snares.moved(seat);
        if self.brained(seat) {
            self.squad.carried(seat, to, self.yaw[seat], self.elapsed);
        } else if self.bot[seat] {
            let mind = &mut self.minds[seat];
            mind.shove = Vec2::ZERO;
            mind.lift = 0.0;
            mind.falling = None;
        }
        debug!("Bridge Wars game {}: seat {seat} came down at {to:.1}, pulled", self.id);
    }
}

/// Carries out what of a Life Grip `happened`, for the room of `game`:
/// a pull begun told to everyone in the game whose device is there (as a
/// sentry's shot is), the one pulled, a person, put back where the server
/// has them before they are told it; and the body of a person being
/// pulled put where the game has them, written only as it moves.
pub(in crate::arena) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    let _ = commands;
    let room = game.room();
    match happened {
        Happened::Began(pull) => {
            let seat = usize::from(pull.seat);
            if !game.bot[seat]
                && let Ok((mut body, mut spot, ..)) = bodies.get_mut(game.seats[seat])
                && body.room == room
            {
                let from = Spot::of(pull.from(), spot.rotation());
                *spot = from;
                let arrival = body.arrive(now);
                if let Some(client) = body.client {
                    tell(tells, client, Tell::PutBack { arrival, spot: from });
                }
            }
            for other in 0..game.seats.len().min(ARENA_SEATS) {
                if game.bot[other] || game.vacant[other] || game.gone[other] {
                    continue;
                }
                if let Ok((body, ..)) = bodies.get(game.seats[other])
                    && body.room == room
                    && let Some(client) = body.client
                {
                    tell(tells, client, Tell::Grip(pull));
                }
            }
        }
        Happened::Flying(seat) => {
            if let Ok((body, mut spot, ..)) = bodies.get_mut(game.seats[seat])
                && body.room == room
            {
                // Down, they stand there: drawn so by everyone else until
                // their device says they move.
                let there = Spot {
                    still: !game.gripped(seat),
                    ..Spot::of(game.at[seat], spot.rotation())
                };
                if !spot.same(&there) {
                    *spot = there;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::ecs::message::Messages;
    use roundtown_net::bridge_wars::black::grip::{GRIP_AHEAD, GRIP_NEAR, ahead, grip_secs};

    use super::*;
    use crate::accounts::Bank;
    use crate::arena::tests::full_game;
    use crate::players::{Everyone, Plays, Who};
    use crate::rooms::Towns;
    use crate::social::Social;
    use crate::tables::Tables;

    const DT: f32 = 1.0 / 30.0;

    fn member(seat: usize, ai: bool) -> Member {
        Member {
            id: seat as u64 + 1,
            name: format!("Seat {seat}"),
            look: "boy".into(),
            ai,
        }
    }

    /// A game under way: everyone stood on their island, seat 0 in the
    /// middle of team 0's facing the map's middle; and seat 4, their
    /// teammate, the computer's unless `person`, out at `mate` with
    /// `grips` Lifelines in hand (since 2026-12-15 it is whoever uses it
    /// that is carried: seat 4 to seat 0, as these tests had seat 0 pull
    /// seat 4 while it was the Life Grip).
    fn ready(grips: u8, person: bool, mate: Vec3) -> Game {
        let mut game = full_game();
        if person {
            game.put(4, Entity::from_bits(5), member(4, false), false);
        }
        for seat in 0..ARENA_SEATS {
            game.stand(seat);
        }
        let island = game.layout().islands[0];
        let floor = game.nav.ground(island).expect("team 0's island");
        game.at[0] = Vec3::new(island.x, floor, island.y);
        let inward = -island.normalize();
        game.yaw[0] = (-inward.x).atan2(-inward.y);
        assert!((ahead(game.yaw[0]) - inward).length() < 1e-4);
        game.at[4] = mate;
        if game.brained(4) {
            game.squad.stand(4, mate, 0.0, game.elapsed);
        }
        game.outfits.kits[4] = Kit::default().holding(Utility::Grip, grips);
        game.events.clear();
        game
    }

    /// Seat 4 uses their Lifeline from where they stand: whether it was
    /// taken.
    fn used(game: &mut Game) -> bool {
        let at = game.at[4];
        game.use_black(4, at, Use::Grip)
    }

    /// Somewhere on the middle of the map, by the black stall: far from
    /// team 0's island.
    fn middle(game: &Game) -> Vec3 {
        let stall = game.layout().black_market;
        let spot = [Vec2::ZERO, Vec2::X, Vec2::Y, Vec2::NEG_X, Vec2::NEG_Y]
            .into_iter()
            .map(|way| stall + way * 3.0)
            .find(|spot| rules::standing_on(&game.nav, *spot).is_some())
            .expect("ground by the stall");
        Vec3::new(spot.x, game.nav.ground(spot).expect("ground"), spot.y)
    }

    fn began(game: &Game) -> Vec<Pull> {
        game.events
            .iter()
            .filter_map(|event| match event {
                Event::Black(black::Happened::Grip(Happened::Began(pull))) => Some(*pull),
                _ => None,
            })
            .collect()
    }

    #[test]
    fn the_lifeline_carries_whoever_uses_it_through_everything_to_in_front_of_their_teammate_and_is_spent_once() {
        let mut game = full_game();
        let far = middle(&game);
        game = ready(2, false, far);
        let (at, yaw) = (game.at[0], game.yaw[0]);
        assert!(rules::LIFELINE);
        assert!(used(&mut game));
        assert_eq!(game.outfits.kit(4).held(Utility::Grip), 1, "one spent");
        assert_eq!(game.outfits.kit(0).held(Utility::Grip), 0, "theirs, not their teammate's");
        let [pull] = began(&game)[..] else {
            panic!("{:?}", game.events);
        };
        assert_eq!((pull.by, pull.seat), (0, 4), "the one who used it flies, to their teammate");
        assert!(pull.from().distance(far) < 1e-4);
        // In front of their teammate, on the teammate's island's ground.
        let front = at.xz() + ahead(yaw) * GRIP_AHEAD;
        assert!(pull.to().xz().distance(front) < 1e-3, "{} not {front}", pull.to());
        assert!((pull.to().y - game.nav.ground(front).expect("ground")).abs() < 1e-3);
        assert!((pull.secs - grip_secs(far.distance(pull.to()))).abs() < 1e-5);
        assert!(game.gripped(4) && !game.gripped(0));
        // Through the air along the arc, touched by nothing, doing
        // nothing, for as long as it takes.
        game.events.clear();
        let mut frames = 0;
        let mut was = far;
        while game.gripped(4) {
            game.step(DT);
            frames += 1;
            assert!(frames < 100, "down in its time");
            let here = game.at[4];
            assert!(here.is_finite());
            assert!(here.xz().distance(was.xz()) < 60.0 * DT * 3.0, "no jumps: {was} to {here}");
            was = here;
            if frames == 10 {
                let health = game.health[4];
                game.hurt_by(4, 1, 30.0, Weapon::Fists);
                game.harm(4, 1, Spot::of(here + Vec3::X, Quat::IDENTITY), true, 30.0, Weapon::Fists);
                game.zap(Zap { team: 1, seat: 4, damage: 30.0 });
                game.run_over(4);
                assert!(!game.lay_down(4, Down::Asleep, 5.0));
                assert_eq!(game.health[4], health, "nothing hurts them");
                assert_eq!(game.flat[4], 0.0);
                assert!(!game.standing().iter().any(|(seat, _)| *seat == 4), "nothing goes for them");
                // Nor do they use anything meanwhile (a person's device's ask
                // is refused as they are, `Ask::Use`): not their other one.
                let held = game.outfits.kit(4).held(Utility::Grip);
                assert!(!used(&mut game), "carried, they use nothing");
                assert_eq!(game.outfits.kit(4).held(Utility::Grip), held);
                // And their teammate, where they stood, is not moved.
                assert!(game.at[0].distance(at) < 1e-4 && !game.gripped(0));
            }
        }
        assert!((frames as f32 * DT - pull.secs).abs() < DT * 1.5, "{frames} frames for {} s", pull.secs);
        assert!(game.at[4].distance(pull.to()) < 1e-4, "down where it was to: {}", game.at[4]);
        let bot = game.squad.bot(4).expect("the computer's");
        assert!(bot.body.at.distance(pull.to()) < 1e-4, "its brain has it there too");
        assert!(game.alive(4));
        assert!(began(&game).is_empty(), "once");
        // And it plays on from there, at its own pace.
        for _ in 0..30 {
            game.step(DT);
        }
        assert!(game.alive(4) && game.at[4].distance(pull.to()) < 12.0, "{}", game.at[4]);
    }

    /// The whole checker's (2026-12-14): a computer's seat carried walks on
    /// from where it is set down (`Squad::carried`), and is not left
    /// standing there.
    #[test]
    fn a_computer_s_seat_carried_walks_on_from_where_it_is_set_down() {
        let mut game = full_game();
        let far = middle(&game);
        game = ready(2, false, far);
        assert!(used(&mut game));
        while game.gripped(4) {
            game.step(DT);
        }
        let down = game.at[4];
        let mut furthest = 0.0f32;
        for _ in 0..(8.0 / DT) as usize {
            game.step(DT);
            if !game.alive(4) {
                break;
            }
            furthest = furthest.max(game.at[4].xz().distance(down.xz()));
        }
        assert!(furthest > 2.0, "{furthest} m from {down} in 8 s, now at {}", game.at[4]);
    }

    /// The integrator's, at the merge of the Life Grip and the Ground Slam
    /// (2026-12-14): until then both flew the one body, and the slam came
    /// down where its slammer no longer was.
    #[test]
    fn a_pull_ends_the_ground_slam_of_whoever_is_carried_and_it_comes_down_on_nobody() {
        use crate::arena::black::slam;
        let mut game = full_game();
        let far = middle(&game);
        game = ready(1, false, far);
        // Seat 4, the computer's, leaps on a Ground Slam out by the black
        // stall, a Lifeline in hand too. (No device asks for one from the
        // air of a slam, nor a brain: the server takes it all the same.)
        game.outfits.kits[4] = Kit::default().holding(Utility::Slam, 1).holding(Utility::Grip, 1);
        assert!(game.use_black(4, far, Use::Slam { heading: 0.0, far: 5.0 }), "the leap");
        let (to, secs) = game
            .events
            .iter()
            .find_map(|event| match event {
                Event::Black(black::Happened::Slam(slam::Happened::Leapt { seat: 4, to, secs })) => Some((*to, *secs)),
                _ => None,
            })
            .expect("it leapt");
        assert!(game.slamming(4));
        game.step(DT);
        assert!(game.slamming(4), "in the air still");
        // Carried off out of the air: the pull has them, and the slam is
        // over.
        assert!(used(&mut game), "the pull");
        assert!(game.gripped(4) && !game.slamming(4));
        let [pull] = began(&game)[..] else {
            panic!("{:?}", game.events);
        };
        game.events.clear();
        let mut frames = 0;
        let mut landings = 0;
        let mut off = game.at[4].xz().distance(pull.to().xz());
        while game.gripped(4) || (frames as f32) * DT < secs + 0.5 {
            game.step(DT);
            frames += 1;
            assert!(frames < 200, "down in its time");
            landings += game
                .events
                .iter()
                .filter(|event| matches!(event, Event::Black(black::Happened::Slam(slam::Happened::Landed { .. }))))
                .count();
            game.events.clear();
            if game.gripped(4) {
                // The pull's alone to move: ever nearer where it is to,
                // never back onto the leap.
                let now = game.at[4].xz().distance(pull.to().xz());
                assert!(now <= off + 1e-3, "back from {off} to {now} off, at {}", game.at[4]);
                off = now;
            }
        }
        assert_eq!(landings, 0, "the slam came down nowhere, at {to} least of all");
        assert!(!game.slamming(4) && !game.gripped(4));
        assert!(game.alive(4));
        assert!(game.at[4].distance(pull.to()) < 12.0, "by where the pull put them: {}", game.at[4]);
    }

    /// The integrator's, at the merge (2026-12-14; the grip's checker's
    /// finding 5, who saw a falling computer's player pull its teammate
    /// down after it): Hajun's "on solid land or bridge: not void".
    #[test]
    fn a_lifeline_with_no_ground_by_the_teammate_is_refused_nothing_spent_and_nobody_is_carried_into_the_void() {
        let mut game = full_game();
        let far = middle(&game);
        game = ready(1, false, far);
        // Their teammate knocked off their island and falling, ten metres
        // out past its rim and four under its top: nothing to stand on by
        // them.
        let layout = game.layout();
        let island = layout.islands[0];
        let over = island + island.normalize() * (layout.island_radius + 10.0);
        let at = Vec3::new(over.x, game.at[0].y - 4.0, over.y);
        let nav = &game.nav;
        assert_eq!(rules::landing(at, game.yaw[0], &|spot| rules::standing_on(nav, spot)), None, "void all round");
        game.at[0] = at;
        assert!(!used(&mut game), "refused");
        assert_eq!(game.outfits.kit(4).held(Utility::Grip), 1, "nothing spent");
        assert!(!game.gripped(4) && !game.gripped(0) && began(&game).is_empty(), "nobody carried");
        assert!(game.at[4].distance(far) < 1e-4, "they are where they were");
        // The teammate back on their island's edge, facing the void:
        // beside them, on it.
        let rim = island + island.normalize() * (layout.island_radius - 1.0);
        let floor = game.nav.ground(rim).expect("the island's rim");
        let at = Vec3::new(rim.x, floor, rim.y);
        game.at[0] = at;
        let out = island.normalize();
        game.yaw[0] = (-out.x).atan2(-out.y);
        assert!(used(&mut game), "taken, their teammate on ground");
        let [pull] = began(&game)[..] else {
            panic!("{:?}", game.events);
        };
        assert!(rules::standing_on(&game.nav, pull.to().xz()).is_some(), "onto ground: {}", pull.to());
        assert!(pull.to().xz().distance(at.xz()) <= GRIP_NEAR + 1e-3, "by their teammate: {} by {at}", pull.to());
    }

    #[test]
    fn a_person_whose_lifeline_s_wait_runs_out_as_they_fall_is_carried_out_of_the_void_to_beside_their_teammate_where_there_is_nothing_in_front() {
        let mut game = full_game();
        // Seat 0 the computer's, seat 4 a person, falling past the edge of
        // their island 12 m down, whose device asks for their Lifeline
        // there (its wait run out on the way down).
        game.put(0, Entity::from_bits(1), member(0, true), true);
        let island = game.layout().islands[0];
        let edge = island + island.normalize() * (game.layout().island_radius + 8.0);
        assert!(game.nav.ground(edge).is_none(), "void past the edge");
        let falling = Vec3::new(edge.x, ISLAND_TOP - 12.0, edge.y);
        game = {
            let mut ready = ready(1, true, falling);
            ready.put(0, Entity::from_bits(1), member(0, true), true);
            ready.stand(0);
            ready
        };
        assert!(game.brained(0) && !game.bot[4]);
        // Seat 0 at the very edge, facing out over the void: nothing to
        // stand on in front, so beside them.
        let out = island.normalize();
        let mut spot = island;
        while rules::standing_on(&game.nav, spot + out * 0.5).is_some() {
            spot += out * 0.5;
        }
        let at = Vec3::new(spot.x, game.nav.ground(spot).expect("the edge"), spot.y);
        game.at[0] = at;
        game.yaw[0] = (-out.x).atan2(-out.y);
        game.squad.stand(0, at, game.yaw[0], game.elapsed);
        game.events.clear();
        // As a person's device's ask is handed on (`hear`).
        assert!(game.use_black(4, falling, Use::Grip));
        let [pull] = began(&game)[..] else {
            panic!("{:?}", game.events);
        };
        let to = pull.to();
        assert!(rules::standing_on(&game.nav, to.xz()).is_some(), "on ground: {to}");
        assert!(to.xz().distance(at.xz()) <= GRIP_NEAR + 1e-3 && to.xz().distance(at.xz()) > 0.5, "beside their teammate: {to} by {at}");
        assert_eq!((pull.by, pull.seat), (0, 4));
        // A person's device would say they hit the bottom: it is no death
        // (`Ask::Respawn` is not heard while they are carried).
        assert!(game.gripped(4));
        let mut flown = 0;
        while game.gripped(4) {
            game.step(DT);
            let flying = game
                .events
                .drain(..)
                .filter(|event| matches!(event, Event::Black(black::Happened::Grip(Happened::Flying(4)))))
                .count();
            assert_eq!(flying, 1, "their body put where the game has them each frame");
            flown += 1;
            assert!(flown < 100);
        }
        assert!(game.alive(4) && game.at[4].distance(to) < 1e-4);
        assert_eq!(game.outfits.kit(4).held(Utility::Grip), 0);
        // Down, they are hurt as anyone again.
        let health = game.health[4];
        game.hurt_by(4, 1, 10.0, Weapon::Fists);
        assert!(game.health[4] < health);
    }

    #[test]
    fn a_lifeline_is_refused_and_nothing_spent_while_the_teammate_is_dead_out_gone_or_being_carried_or_the_one_who_uses_it_is() {
        let mut game = full_game();
        let far = middle(&game);
        let refused = |game: &mut Game, why: &str| {
            game.events.clear();
            assert!(!used(game), "{why}");
            assert_eq!(game.outfits.kit(4).held(Utility::Grip), 2, "{why}: nothing spent");
            assert!(began(game).is_empty(), "{why}");
        };
        // Their teammate dead (coming back).
        game = ready(2, false, far);
        game.die(0);
        refused(&mut game, "dead");
        // Out, their anchor broken.
        game = ready(2, false, far);
        game.out[0] = true;
        refused(&mut game, "out");
        // Gone from the game, and a seat nobody is in.
        game = ready(2, false, far);
        game.gone[0] = true;
        refused(&mut game, "gone");
        game = ready(2, false, far);
        game.vacant[0] = true;
        refused(&mut game, "vacant");
        // Being carried already, by their other one; and their teammate's
        // refused while they are on their way to that teammate.
        game = ready(2, false, far);
        assert!(used(&mut game));
        game.outfits.kits[4] = Kit::default().holding(Utility::Grip, 2);
        refused(&mut game, "being carried already");
        game.outfits.kits[0] = Kit::default().holding(Utility::Grip, 1);
        let mate = game.at[0];
        game.events.clear();
        assert!(!game.use_black(0, mate, Use::Grip), "their teammate on the way to them, they go nowhere");
        assert_eq!(game.outfits.kit(0).held(Utility::Grip), 1);
        // Lying flat, or with none, the frame's refusals (`use_black`).
        game = ready(2, false, far);
        game.flat[4] = 1.0;
        refused(&mut game, "flat");
        game = ready(0, false, far);
        assert!(!used(&mut game), "none held");
    }

    #[test]
    fn a_trap_lets_go_of_whoever_is_carried_and_none_takes_them_on_the_way() {
        let mut game = full_game();
        let far = middle(&game);
        game = ready(1, false, far);
        // Seat 1, of team 1, throws a trap down by seat 4, who walks onto
        // it once it is armed, and it shuts on them.
        game.outfits.kits[1] = Kit::default().holding(Utility::Snare, 1);
        assert!(game.lay(1, far, 0.0, 4.0), "thrown");
        for _ in 0..60 {
            game.snare(DT);
        }
        let down = game.snares.laid().first().expect("lying").at();
        game.at[4] = down;
        for _ in 0..3 {
            game.snare(DT);
        }
        assert!(game.snares.hold(4).is_some(), "held");
        // Held, they use what they hold (the Lifeline is a way out of a
        // trap for whoever is left alone for its wait: mine). Asleep or
        // flat they use nothing, the frame's.
        assert!(game.lay_down(4, Down::Asleep, 3.0));
        assert!(!used(&mut game), "asleep, nothing is used");
        game.flat[4] = 0.0;
        assert!(game.down(4).is_none() && game.snares.hold(4).is_some(), "awake, and held still");
        assert!(used(&mut game));
        assert!(game.snares.hold(4).is_none(), "let go of as the pull began");
        let to = began(&game)[0].to();
        while game.gripped(4) {
            game.step(DT);
            assert!(game.snares.hold(4).is_none(), "no trap takes them on the way");
        }
        assert!(game.at[4].distance(to) < 0.5, "{} by {to}", game.at[4]);
    }

    #[test]
    fn a_pull_of_someone_gone_ends_where_they_are_and_nothing_of_it_is_left_once_down() {
        let mut game = full_game();
        let far = middle(&game);
        game = ready(2, true, far);
        assert!(used(&mut game));
        for _ in 0..5 {
            game.step(DT);
        }
        let there = game.at[4];
        game.present[4] = false;
        game.step(DT);
        assert!(!game.gripped(4), "over with them gone");
        assert!(game.at[4].distance(there) < 1e-4);
        // A pull over leaves nothing behind: the next one begins afresh.
        game.present[4] = true;
        assert!(used(&mut game));
        while game.gripped(4) {
            game.step(DT);
        }
        assert!(game.black.grip.pulls.is_empty());
        // The teammate they are on their way to dying meanwhile stops
        // nothing (mine): they come down where the teammate stood.
        game.outfits.kits[4] = Kit::default().holding(Utility::Grip, 1);
        game.at[4] = far;
        assert!(used(&mut game));
        game.die(0);
        while game.gripped(4) {
            game.step(DT);
        }
        assert!(game.alive(4) && game.at[4].distance(far) > 20.0, "came all the way: {}", game.at[4]);
    }

    /// The fight ending with a pull under way: the one pulled down where it
    /// was to at once, a person's body told so, nobody left being pulled;
    /// and the computer's the same, standing there in its brain.
    #[test]
    fn a_fight_that_ends_while_someone_is_pulled_sets_them_down_where_they_were_to() {
        for person in [true, false] {
            let far = middle(&full_game());
            let mut game = ready(1, person, far);
            assert!(used(&mut game));
            let to = began(&game)[0].to();
            for _ in 0..5 {
                game.step(DT);
            }
            assert!(game.gripped(4) && game.at[4].distance(to) > 5.0, "on the way: {}", game.at[4]);
            game.events.clear();
            game.left = 0.0;
            game.step(DT);
            assert!(matches!(game.stage, ArenaStage::Over { .. }), "over: {person}");
            assert!(!game.gripped(4) && game.black.grip.pulls.is_empty(), "nobody pulled: {person}");
            assert!(game.at[4].distance(to) < 1e-4, "{} by {to}", game.at[4]);
            let told = game
                .events
                .iter()
                .any(|event| matches!(event, Event::Black(black::Happened::Grip(Happened::Flying(4)))));
            assert_eq!(told, person, "a person's body put down for the room");
        }
    }

    /// Online, whole: seat 4's device asks it (`Ask::Use`, its wait run
    /// out); it is put back where the server has them and told the pull,
    /// and so is everyone else's in the game, their teammate's too; the
    /// server moves their body for the room meanwhile, and a fall their
    /// device says they took is heard as none; down, their body stands
    /// still where it was to, in front of their teammate.
    #[test]
    fn online_the_room_is_told_the_pull_and_the_one_carried_is_put_back_and_moved_by_the_server_until_down() {
        let mut world = World::new();
        world.insert_resource(Time::<()>::default());
        world.init_resource::<ServerTick>();
        world.insert_resource(Config {
            port: 0,
            key: None,
            public: Vec::new(),
            db: None,
            allow_skip: true,
            arena_from: 0.0,
            arena_purse: 0,
            arena_old_bots: false,
        });
        world.insert_resource(Bank::Memory);
        world.insert_resource(Social::new(crate::accounts::Snapshot::default()));
        world.init_resource::<Everyone>();
        world.init_resource::<Towns>();
        world.init_resource::<Arenas>();
        world.init_resource::<Tables>();
        world.init_resource::<crate::rank::Ranks>();
        world.init_resource::<Messages<ToClients<Tell>>>();
        world.init_resource::<Messages<FromClient<Ask>>>();
        world.init_resource::<Messages<crate::rank::Played>>();
        let run = world.register_system(run);
        let hear = world.register_system(hear);
        let mut game = full_game();
        let far = middle(&game);
        // Seats 0 and 4 people, a team, and seat 1, of another team.
        let people = [0usize, 4, 1];
        for &seat in &people {
            game.put(seat, Entity::from_bits(seat as u64 + 1), member(seat, false), false);
        }
        let mut game = {
            let mut ready = ready(1, true, far);
            ready.put(1, Entity::from_bits(2), member(1, false), false);
            ready.stand(1);
            ready
        };
        game.id = 5;
        let room = game.room();
        game.shown = world.spawn_empty().id();
        for seat in 0..game.seats.len() {
            game.seats[seat] = world.spawn_empty().id();
        }
        let mut devices = HashMap::new();
        for &seat in &people {
            let device = world.spawn_empty().id();
            devices.insert(seat, device);
            let who = seat as u64 + 1;
            world.entity_mut(device).insert(Plays(game.seats[seat]));
            world.entity_mut(game.seats[seat]).insert((
                member(seat, false),
                Spot::of(game.at[seat], Quat::from_rotation_y(game.yaw[seat])),
                game.venue(),
                Body::person(device, Who(who), room, seat as u8, None, 1_000, 0.0),
            ));
        }
        let bodies = game.seats.clone();
        world.resource_mut::<Arenas>().games.insert(5, game);
        let ask = |world: &mut World, seat: usize, ask: Ask| {
            world.write_message(FromClient {
                client_id: ClientId::Client(devices[&seat]),
                message: ask,
            });
        };
        let frame = |world: &mut World| {
            world.resource_mut::<Time>().advance_by(Duration::from_secs_f32(DT));
            world.resource_mut::<ServerTick>().increment();
            world.run_system(hear).expect("the asks");
            world.run_system(run).expect("the game");
            world.resource_mut::<Messages<FromClient<Ask>>>().update();
        };
        let told = |world: &mut World| -> Vec<(Entity, Tell)> {
            world
                .resource_mut::<Messages<ToClients<Tell>>>()
                .drain()
                .filter_map(|tell| match tell.targets {
                    SendTargets::Single(ClientId::Client(device)) => Some((device, tell.message)),
                    _ => None,
                })
                .filter(|(_, tell)| matches!(tell, Tell::Grip(_) | Tell::PutBack { .. }))
                .collect()
        };
        frame(&mut world);
        told(&mut world);
        let arrival = world.get::<Body>(bodies[4]).expect("their body").arrival;
        ask(&mut world, 4, Ask::Use(Use::Grip));
        frame(&mut world);
        let said = told(&mut world);
        let pull = said
            .iter()
            .find_map(|(_, tell)| match tell {
                Tell::Grip(pull) => Some(*pull),
                _ => None,
            })
            .expect("told");
        assert_eq!((pull.by, pull.seat), (0, 4), "whoever asked is carried, to their teammate");
        assert!(pull.from().distance(far) < 0.02, "{} from {far}", pull.from());
        assert!(pull.to().xz().distance(world.resource::<Arenas>().games[&5].at[0].xz()) < GRIP_NEAR + 1e-3, "by their teammate: {}", pull.to());
        for seat in people {
            assert!(said.iter().any(|(device, tell)| *device == devices[&seat] && matches!(tell, Tell::Grip(told) if *told == pull)), "seat {seat}'s device: {said:?}");
        }
        let put_back = said.iter().position(|(device, tell)| *device == devices[&4] && matches!(tell, Tell::PutBack { .. })).expect("put back");
        let grip = said.iter().position(|(device, tell)| *device == devices[&4] && matches!(tell, Tell::Grip(_))).expect("told");
        assert!(put_back < grip, "put back first");
        let Tell::PutBack { arrival: now, spot } = said[put_back].1 else {
            unreachable!();
        };
        assert_ne!(now, arrival, "whatever their device sent from before is dropped");
        assert_eq!(world.get::<Body>(bodies[4]).expect("their body").arrival, now);
        assert!(spot.translation().distance(pull.from()) < 0.02);
        // The server moves their body meanwhile; a fall their device says
        // they took is none.
        let mut frames = 0;
        let mut last = spot.translation();
        loop {
            if frames == 8 {
                ask(&mut world, 4, Ask::Respawn);
            }
            frame(&mut world);
            frames += 1;
            let game = &world.resource::<Arenas>().games[&5];
            let (gripped, alive) = (game.gripped(4), game.alive(4));
            assert!(alive, "no death of it");
            let here = world.get::<Spot>(bodies[4]).expect("their body");
            if gripped {
                assert!(here.translation().distance(last) > 1e-3 || frames < 2, "moved by the server");
                assert!(!here.still);
            }
            last = here.translation();
            if !gripped {
                assert!(here.still, "down, still");
                assert!(here.translation().distance(pull.to()) < 0.02, "{} by {}", here.translation(), pull.to());
                break;
            }
            assert!(frames < 100);
        }
        assert!(told(&mut world).is_empty(), "told once");
    }
}
