//! The Black Market's things on the server (since 2026-12-13; Hajun: "black
//! market item - 4 of these items should be chosen at random on each game
//! with no separate anouncement"): what is asked of each of the nine goes
//! to a function of its own, in a file of its own (`black/<thing>.rs`),
//! each its lane's to fill; the frame is `bmcore`'s.
//!
//! What a game's stall sells is decided as the game is made
//! ([`thrown_stock`]: all eight since 2026-12-15, four thrown until then)
//! and kept in its outfits, which sell nothing else of the nine
//! (`Outfits::sold`); each device is told it with its seat (`Tell::Seated`,
//! `Tell::Back`).

use super::*;

mod dart;
mod emp;
mod giant;
mod graveyard;
mod grip;
mod knight;
mod lucky;
mod rc;
mod slam;
// The Knight's and the Graveyard's zombies' blows (the `minions` lane's).
mod walkers;

/// What a game keeps of each of the nine, each its own (`State` in each
/// thing's file).
#[derive(Default, Debug)]
pub(super) struct Black {
    // Ground Slam.
    pub(super) slam: slam::State,
    // RC Bomb.
    pub(super) rc: rc::State,
    // Sleep Dart.
    pub(super) dart: dart::State,
    // EMP.
    pub(super) emp: emp::State,
    // Graveyard.
    pub(super) graveyard: graveyard::State,
    // Knight.
    pub(super) knight: knight::State,
    // Giant Potion.
    pub(super) giant: giant::State,
    // Lucky Box.
    pub(super) lucky: lucky::State,
    // Life Grip.
    pub(super) grip: grip::State,
}

/// What of one of the nine its game's room is told ([`Event::Black`]),
/// each thing's own, carried out by that thing's `flush`. (A thing whose
/// lane has not filled it says nothing yet: its variant is never made.)
#[derive(Clone, Debug)]
#[allow(dead_code)]
pub(super) enum Happened {
    // Ground Slam.
    Slam(slam::Happened),
    // RC Bomb.
    Rc(rc::Happened),
    // Sleep Dart.
    Dart(dart::Happened),
    // EMP.
    Emp(emp::Happened),
    // Graveyard.
    Graveyard(graveyard::Happened),
    // Knight.
    Knight(knight::Happened),
    // Giant Potion.
    Giant(giant::Happened),
    // Lucky Box.
    Lucky(lucky::Happened),
    // Life Grip.
    Grip(grip::Happened),
}

/// What of the nine a game made from `seed` sells: the test knob's
/// (`RT_ARENA_STOCK`, never on the VM), or the game's own
/// (`black::stock`): since 2026-12-15 all eight, no die thrown
/// (`black::ALL_SOLD`), and with that off four thrown by dice of their own
/// from the seed, so that everything else the game throws from it is as
/// it was (mine).
pub(super) fn thrown_stock(seed: u64) -> roundtown_net::bridge_wars::black::Stock {
    roundtown_net::bridge_wars::black::stock_knob().unwrap_or_else(|| {
        let mut dice = fastrand::Rng::with_seed(seed ^ 0xb1ac_3a2c_e7_u64);
        roundtown_net::bridge_wars::black::stock(&mut || dice.f32())
    })
}

/// `used`, its `far` (if it has one) held to the Ground Slam's reach, the
/// Graveyard's too, `SLAM_NEAREST` to `SLAM_FURTHEST`: a device clamps it
/// as it aims, and the server takes no device's word for it, as it takes
/// none for a stick of dynamite's (`Lob::thrown`). Without it, a device
/// built otherwise could ask a slam 500 m off (the checker's, 2026-12-13).
fn within_reach(used: Use) -> Use {
    use roundtown_net::bridge_wars::black::slam::{SLAM_FURTHEST, SLAM_NEAREST};
    match used {
        Use::Slam { heading, far } => Use::Slam { heading, far: far.clamp(SLAM_NEAREST, SLAM_FURTHEST) },
        Use::Graveyard { heading, far } => Use::Graveyard { heading, far: far.clamp(SLAM_NEAREST, SLAM_FURTHEST) },
        used => used,
    }
}

impl Game {
    /// The one in `seat`, standing at `at`, has used one of the nine as
    /// `used` says: a person's device asking it ([`hear`]) or a bot's
    /// brain (`Order::black`). Whether it was used. Handed, each to its
    /// own function, only while the fight is on, for someone alive and not
    /// lying flat who holds one, every number in it a number, a `far`
    /// within its reach ([`within_reach`]), and never a
    /// Knight while theirs lives (Hajun: "stays alive for 60s ... or until
    /// it dies"; the button does nothing meanwhile, mine).
    pub(super) fn use_black(&mut self, seat: usize, at: Vec3, used: Use) -> bool {
        if !used.black()
            || !used.sane()
            || !at.is_finite()
            || seat >= self.seats.len()
            || !self.playing()
            || !self.alive(seat)
            || self.flat[seat] > 0.0
        {
            return false;
        }
        let kit = self.outfits.kit(seat);
        if kit.held(used.utility()) == 0 || (used == Use::Knight && kit.knighted(self.elapsed)) {
            return false;
        }
        match within_reach(used) {
            // Ground Slam: the `slam` lane's.
            Use::Slam { heading, far } => self.use_slam(seat, at, heading, far),
            // RC Bomb: the `rc` lane's.
            Use::Rc => self.use_rc(seat, at),
            // Sleep Dart: the `dart` lane's.
            Use::Dart { heading } => self.use_dart(seat, at, heading),
            // EMP: the `emp` lane's.
            Use::Emp => self.use_emp(seat, at),
            // Graveyard: the `minions` lane's.
            Use::Graveyard { heading, far } => self.use_graveyard(seat, at, heading, far),
            // Knight: the `minions` lane's.
            Use::Knight => self.use_knight(seat, at),
            // Lucky Box: `bmcore`'s, whole.
            Use::LuckyBox { slot } => self.use_lucky(seat, at, usize::from(slot)),
            // Life Grip: the `grip` lane's.
            Use::Grip => self.use_grip(seat, at),
            // (The Giant Potion is drunk as a potion is, and the rest are
            // the islands' shops'.)
            _ => false,
        }
    }

    /// A frame of the fight, `dt` seconds, for each of the nine.
    pub(super) fn black_step(&mut self, dt: f32) {
        // Ground Slam.
        self.slam_step(dt);
        // RC Bomb.
        self.rc_step(dt);
        // Sleep Dart.
        self.dart_step(dt);
        // EMP.
        self.emp_step(dt);
        // Graveyard.
        self.graveyard_step(dt);
        // Knight.
        self.knight_step(dt);
        // Giant Potion.
        self.giant_step(dt);
        // Lucky Box.
        self.lucky_step(dt);
        // Life Grip.
        self.grip_step(dt);
    }
}

/// Carries out what one of the nine has had `happened`, by its own
/// `flush`, for the room of `game` ([`flush`]).
pub(super) fn flush(
    commands: &mut Commands,
    tells: &mut MessageWriter<ToClients<Tell>>,
    bodies: &mut Bodies,
    game: &mut Game,
    now: f64,
    happened: Happened,
) {
    match happened {
        // Ground Slam.
        Happened::Slam(happened) => slam::flush(commands, tells, bodies, game, now, happened),
        // RC Bomb.
        Happened::Rc(happened) => rc::flush(commands, tells, bodies, game, now, happened),
        // Sleep Dart.
        Happened::Dart(happened) => dart::flush(commands, tells, bodies, game, now, happened),
        // EMP.
        Happened::Emp(happened) => emp::flush(commands, tells, bodies, game, now, happened),
        // Graveyard.
        Happened::Graveyard(happened) => graveyard::flush(commands, tells, bodies, game, now, happened),
        // Knight.
        Happened::Knight(happened) => knight::flush(commands, tells, bodies, game, now, happened),
        // Giant Potion.
        Happened::Giant(happened) => giant::flush(commands, tells, bodies, game, now, happened),
        // Lucky Box.
        Happened::Lucky(happened) => lucky::flush(commands, tells, bodies, game, now, happened),
        // Life Grip.
        Happened::Grip(happened) => grip::flush(commands, tells, bodies, game, now, happened),
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::full_game;
    use super::*;
    use roundtown_net::bridge_wars::black::{ALL_SOLD, THROWN, every, stock_named};

    #[test]
    fn a_game_sells_all_eight_at_its_black_stall_alone_or_four_thrown_from_its_seed() {
        // Since 2026-12-15 every game all eight (`ALL_SOLD`); with that off,
        // four different ones of the nine, one game's from its seed, the
        // next game's another four more often than not.
        let stocks: Vec<_> = (0..40u64).map(thrown_stock).collect();
        for stock in &stocks {
            assert!(stock.iter().all(|utility| utility.black()), "{stock:?}");
            assert_eq!(stock.len(), if ALL_SOLD { every().len() } else { THROWN }, "{stock:?}");
        }
        assert_eq!(thrown_stock(7), thrown_stock(7));
        if ALL_SOLD {
            assert!(stocks.iter().all(|stock| *stock == every()));
        } else {
            assert!(stocks.iter().filter(|stock| **stock != stocks[0]).count() > 30);
        }
        // The game's own, in its outfits.
        let mut game = full_game();
        assert_eq!(game.outfits.stock, Some(thrown_stock(7)));
        // Sold at the stall alone, and of the nine only its four.
        game.outfits.stock = stock_named("slam,dart,emp,knight");
        let stall = game.layout().black_market;
        // (In skulls since 2026-12-15, `black::skulls`; in amethyst with
        // that off.)
        let (bare, none) = (roundtown_net::Kit::default(), roundtown_net::Upgrades::default());
        let cost = |utility: Utility| price(Ware::Utility(utility), &bare, &none).expect("sold");
        let paid_in = cost(Utility::Slam).0;
        game.purses[0] = Purse::default();
        game.purses[0][paid_in.index()] = 20;
        assert!(!game.buy(0, Ware::Utility(Utility::Slam), game.layout().shops[0]), "away from the stall");
        assert!(!game.buy(0, Ware::Utility(Utility::Grip), stall), "not this game's");
        assert!(game.buy(0, Ware::Utility(Utility::Slam), stall));
        assert!(game.buy(0, Ware::Utility(Utility::Dart), stall + Vec2::new(2.0, 1.0)));
        assert_eq!(game.purses[0][paid_in.index()], 20 - cost(Utility::Slam).1 - cost(Utility::Dart).1);
        assert_eq!((game.outfits.kit(0).held(Utility::Slam), game.outfits.kit(0).held(Utility::Dart)), (1, 1));
        assert_eq!(THROWN, 4);
    }

    #[test]
    fn a_slam_or_a_graveyard_is_handed_on_within_its_reach_whatever_the_device_says() {
        use roundtown_net::bridge_wars::black::slam::{SLAM_FURTHEST, SLAM_NEAREST, SLAM_TAP};
        // A device built otherwise asks one 500 m off, or behind it: the
        // thing's own function is handed the furthest, or the nearest.
        for (asked, handed) in [
            (500.0, SLAM_FURTHEST),
            (f32::MAX, SLAM_FURTHEST),
            (-3.0, SLAM_NEAREST),
            (0.0, SLAM_NEAREST),
            (SLAM_TAP, SLAM_TAP),
            (6.11, 6.11),
        ] {
            assert_eq!(within_reach(Use::Slam { heading: 1.0, far: asked }), Use::Slam { heading: 1.0, far: handed });
            assert_eq!(
                within_reach(Use::Graveyard { heading: -2.0, far: asked }),
                Use::Graveyard { heading: -2.0, far: handed }
            );
        }
        // The rest have no reach to hold.
        for used in [Use::Rc, Use::Dart { heading: 0.5 }, Use::Emp, Use::Knight, Use::LuckyBox { slot: 3 }, Use::Grip] {
            assert_eq!(within_reach(used), used);
        }
    }

    #[test]
    fn a_lucky_box_opened_gives_one_of_the_other_eight_and_tells_its_opener_and_the_rest_do_nothing_yet() {
        let mut game = full_game();
        let at = game.at[0];
        game.outfits.kits[0] = Kit::default().holding(Utility::Fireball, 1).holding(Utility::LuckyBox, 1);
        game.events.clear();
        assert!(game.use_black(0, at, Use::LuckyBox { slot: 1 }));
        let kit = game.outfits.kit(0);
        assert_eq!(kit.held(Utility::LuckyBox), 0);
        let got = kit.slots[1].expect("what it gave, on the box's button").utility;
        assert!(got.black() && got != Utility::LuckyBox, "{got:?}");
        assert!(
            matches!(
                game.events.as_slice(),
                [Event::Black(Happened::Lucky(lucky::Happened::Opened { seat: 0, got: given }))] if *given == got
            ),
            "{:?}",
            game.events
        );
        // None left, nothing.
        game.events.clear();
        assert!(!game.use_black(0, at, Use::LuckyBox { slot: 1 }));
        assert!(game.events.is_empty());
        // Nor anything for the dead, nor a heading that is no number.
        game.outfits.kits[0] = Kit::default().holding(Utility::LuckyBox, 1);
        assert!(!game.use_black(0, at, Use::Slam { heading: f32::NAN, far: 4.0 }));
        game.health[0] = 0.0;
        assert!(!game.use_black(0, at, Use::LuckyBox { slot: 0 }));
        assert_eq!(game.outfits.kit(0).held(Utility::LuckyBox), 1);
    }
}
