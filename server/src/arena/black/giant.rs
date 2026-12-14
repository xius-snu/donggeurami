//! Giant Potion on the server (since 2026-12-13; Hajun's sheet: "when u
//! drink it, for 10 second, ur two times as big, your punches knock 2x as
//! far, you take half the knockback, and u have 50 extra hp, but ur speed
//! is 0.8x"). Its rules are `roundtown_net::bridge_wars::black::giant`'s.
//!
//! It is drunk as a potion is, `Use::Potion(Utility::Giant)`, which
//! `Outfits::drink` takes off its button and sets `Kit::giant_until` for
//! (`hear` for a person, `play_bot`'s `Order::drink` for a seat of the
//! computer's: the same function, `Outfits::drink`). What being a giant
//! does here:
//!
//! - its health, here, frame by frame ([`Game::giant_step`]): 50 more as
//!   it is drunk, whoever drank it, and what is over 100 gone as it ends
//!   (`rules::grown`, `rules::shrunk`); every heal stops at 100 and takes
//!   nothing from a giant (`rules::mended`, where the healing potion and
//!   the heal pool are given, `arena.rs`);
//! - the knock, in `Game::harm` (`arena.rs`): a giant's blow twice as far
//!   (a person's device told so, `Tell::Knocked::giant`), a giant of the
//!   computer's knocked half as far here, a person by their own device;
//! - the pace of the computer's players, in their brain
//!   (`roundtown_net::bots`), as a person's is their own device's;
//! - its size, nothing here: every device draws it by the kit.
//!
//! Nothing of it is sent but the kit, as every potion's (`Outfits`), and
//! the health (`ArenaRound`, in whole points, up to 150).

use super::super::*;
use roundtown_net::bridge_wars::black::giant as rules;

/// What a game keeps of its Giant Potions: until when each seat was last
/// seen to be a giant (`Kit::giant_until`, 0 for not one), to tell a
/// drink and an end from what the kit says now.
#[derive(Default, Debug)]
pub(in crate::arena) struct State {
    until: [u16; ARENA_SEATS],
}

/// What of a Giant Potion its room is told, out of `Game::events`: nothing
/// of its own (the kit and the health go as everything's do).
#[derive(Clone, Debug)]
pub(in crate::arena) enum Happened {}

impl Game {
    /// Whether whoever is in `seat` is a giant now: never a zombie, which
    /// has no kit.
    pub(in crate::arena) fn giant(&self, seat: usize) -> bool {
        self.outfits.kits.get(seat).is_some_and(|kit| kit.giant(self.elapsed))
    }

    /// A frame of the fight, `dt` seconds, for its Giant Potions: whoever
    /// has drunk one since the last frame has 50 more health (to 150);
    /// whoever has stopped being one, its while up or dead, has what is
    /// over 100 gone.
    pub(in crate::arena) fn giant_step(&mut self, dt: f32) {
        let _ = dt;
        for seat in 0..self.seats.len().min(ARENA_SEATS) {
            let until = if self.giant(seat) { self.outfits.kit(seat).giant_until } else { 0 };
            let was = self.black.giant.until[seat];
            if until == was {
                continue;
            }
            self.black.giant.until[seat] = until;
            if until > was && self.alive(seat) {
                let before = self.health[seat];
                self.health[seat] = rules::grown(before);
                info!("Bridge Wars game {}: seat {seat} is a giant until {until} s, health {before:.0} to {:.0}", self.id, self.health[seat]);
            } else if until == 0 {
                self.health[seat] = rules::shrunk(self.health[seat]);
                debug!("Bridge Wars game {}: seat {seat} is no longer a giant, health {:.0}", self.id, self.health[seat]);
            }
        }
    }
}

/// Carries out what `happened` with the world in hand, for the room of
/// `game`: nothing (it has nothing of its own to say).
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
    use super::super::super::tests::full_game;
    use super::*;
    use roundtown_net::Kit;

    /// A game well into its fight, `seats` each holding a Giant Potion.
    fn holding(seats: &[usize]) -> Game {
        let mut game = full_game();
        game.elapsed = 100.0;
        for &seat in seats {
            game.outfits.kits[seat] = Kit::default().holding(Utility::Giant, 1);
        }
        game
    }

    #[test]
    fn drunk_by_a_person_or_the_computer_it_gives_fifty_more_and_takes_over_a_hundred_back_at_its_end() {
        // Seat 0 a person's, seat 1 the computer's: both drink it through
        // the one function (`Outfits::drink`), as `hear` and `play_bot` do.
        let mut game = holding(&[0, 1, 2]);
        assert!(!game.bot[0] && game.bot[1]);
        game.health[1] = 60.0;
        game.health[2] = 20.0;
        for seat in [0, 1, 2] {
            assert_eq!(game.outfits.drink(seat, Utility::Giant, game.elapsed), Some(Utility::Giant));
        }
        game.step(0.05);
        assert_eq!((game.health[0], game.health[1], game.health[2]), (150.0, 110.0, 70.0));
        assert!(game.giant(0) && game.giant(1) && !game.giant(3));
        // Hit while it lasts, from 150; healed, never over 100 and never
        // less than it has.
        game.health[0] = 140.0;
        game.health[2] = 64.0;
        assert_eq!(rules::mended(game.health[0], HEALTH * HEALING), 140.0);
        // Its while up (10 s, to the whole second): over 100 gone, the
        // rest kept.
        game.elapsed = 100.0 + rules::GIANT_SECS + 1.0;
        game.step(0.05);
        assert!(!game.giant(0) && !game.giant(1));
        assert_eq!((game.health[0], game.health[1], game.health[2]), (HEALTH, HEALTH, 64.0));
        // And nothing more frame after frame.
        game.health[2] = 63.0;
        game.step(0.05);
        assert_eq!(game.health[2], 63.0);
    }

    #[test]
    fn a_second_drunk_while_the_first_lasts_gives_fifty_more_again_and_death_ends_it() {
        let mut game = holding(&[1]);
        game.outfits.drink(1, Utility::Giant, game.elapsed);
        game.step(0.05);
        game.health[1] = 70.0;
        // A Lucky Box's (or one bought again: one to a button, its while
        // on an empty one) drunk 3 s on.
        game.outfits.kits[1] = Kit { giant_until: game.outfits.kits[1].giant_until, ..Kit::default().holding(Utility::Giant, 1) };
        game.elapsed += 3.0;
        assert_eq!(game.outfits.drink(1, Utility::Giant, game.elapsed), Some(Utility::Giant));
        game.step(0.05);
        assert_eq!(game.health[1], 120.0);
        // Killed a giant: no longer one, and up again with a person's 100.
        game.die(1);
        game.step(0.05);
        assert!(!game.giant(1));
        assert_eq!((game.outfits.kits[1].giant_until, game.health[1]), (0, 0.0));
        for _ in 0..200 {
            game.step(0.05);
            if game.health[1] > 0.0 {
                break;
            }
        }
        assert_eq!(game.health[1], HEALTH, "stood again as anyone");
    }

    #[test]
    fn its_blows_knock_twice_as_far_and_it_is_knocked_half_as_far() {
        let push = |game: &Game, seat: usize| game.squad.bot(seat).expect("the computer's").body.shove.length();
        let lift = |game: &Game, seat: usize| game.squad.bot(seat).expect("the computer's").body.lift;
        // As anyone: seat 0 punches seat 1, the computer's.
        let mut plain = holding(&[]);
        plain.stand(1);
        let from = Spot::of(plain.at[1] + Vec3::X * 2.0, Quat::IDENTITY);
        plain.wound(1, 0, from, false);
        let once = push(&plain, 1);
        assert!((once - KNOCK_BACK).abs() < 0.01, "{once}");
        // A giant's punch: twice as far along, as high.
        let mut giant = holding(&[0]);
        giant.outfits.drink(0, Utility::Giant, giant.elapsed);
        giant.stand(1);
        giant.wound(1, 0, from, false);
        assert!((push(&giant, 1) - 2.0 * KNOCK_BACK).abs() < 0.01, "{}", push(&giant, 1));
        assert_eq!(lift(&giant, 1), lift(&plain, 1));
        // A giant of the computer's punched: half as far.
        let mut hit = holding(&[1]);
        hit.outfits.drink(1, Utility::Giant, hit.elapsed);
        hit.stand(1);
        hit.wound(1, 0, from, false);
        assert!((push(&hit, 1) - 0.5 * KNOCK_BACK).abs() < 0.01, "{}", push(&hit, 1));
        // A person hit by a giant is told so, their own device knocking
        // them twice as far (and halving it, if they are one).
        hit.wound(0, 1, from, false);
        assert!(
            matches!(hit.events.as_slice(), [.., Event::Knocked { seat: 0, giant: true, blown: false, .. }]),
            "{:?}",
            hit.events
        );
        // But a giant's fireball knocks as anyone's.
        hit.events.clear();
        hit.harm(0, 1, from, false, 5.0, Weapon::Fireball);
        assert!(matches!(hit.events.as_slice(), [.., Event::Knocked { seat: 0, giant: false, blown: true, .. }]), "{:?}", hit.events);
    }

    /// (The checker's, 2026-12-14: offline a giant's punch knocks a zombie
    /// of sudden death twice as far, through the body the device draws;
    /// the server knocked it as anyone's.)
    #[test]
    fn its_punch_knocks_a_zombie_of_sudden_death_twice_as_far_as_anyone_s() {
        use super::super::super::tests::risen;
        let knocked = |giant: bool| {
            let mut game = holding(&[0]);
            if giant {
                game.outfits.drink(0, Utility::Giant, game.elapsed);
            }
            risen(&mut game, 1);
            let zombie = ARENA_SEATS;
            let from = Spot::of(game.at[zombie] + Vec3::X * 2.0, Quat::IDENTITY);
            game.wound(zombie, 0, from, false);
            game.horde.body(0).expect("risen").shove.length()
        };
        let (person, giant) = (knocked(false), knocked(true));
        assert!(person > 0.1, "{person}");
        assert!((giant - 2.0 * person).abs() < 1e-3, "{giant} of {person}");
    }

    /// (The checker's, 2026-12-14.) The heal pool on a giant, where the
    /// server gives it: over 100 kept, and under it healed up to 100 and
    /// no further.
    #[test]
    fn the_heal_pool_never_takes_from_a_giant_and_stops_at_100() {
        let mut game = holding(&[0]);
        assert!(!game.bot[0]);
        game.outfits.drink(0, Utility::Giant, game.elapsed);
        let island = game.layout().islands[usize::from(arena_team(0))];
        game.at[0] = Vec3::new(island.x, game.at[0].y, island.y);
        game.outfits.teams[usize::from(arena_team(0))].heal_pool = true;
        game.step(0.05);
        assert_eq!(game.health[0], 150.0);
        game.health[0] = 140.0;
        game.since_hit[0] = 0.0;
        for _ in 0..60 {
            game.step(0.05);
        }
        assert!(game.giant(0));
        assert_eq!(game.health[0], 140.0, "a heal took from a giant");
        game.health[0] = 98.0;
        game.since_hit[0] = 0.0;
        for _ in 0..60 {
            game.step(0.05);
        }
        assert_eq!(game.health[0], HEALTH, "healed up to 100 and no further");
    }
}
