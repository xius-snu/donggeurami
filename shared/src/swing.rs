//! How often a punch may be thrown: seven times a second (since
//! 2026-12-14, protocol 37).
//!
//! Hajun, of a program that taps for you held over the sword's button in
//! Bridge Wars: "put the server attack speed limit to my like top 95%
//! fastness speed as the limit so u cannot attack faster than that even if
//! u tap faster". He tapped it out on his own phone that day, 1,471
//! presses of one thumb in fourteen bursts: 5.9 to 6.7 a second kept up,
//! the fastest whole second 9, and the fastest twentieth of his presses
//! 126 ms after the one before, which is 8 a second; and then: "i think it
//! should be like 7 a second cap".
//!
//! One number, [`EVERY`], and two halves:
//!
//! - **On a device** ([`Pace`]) a swing is thrown no sooner than [`EVERY`]
//!   after the last. A press that comes sooner is not lost (28% of his own
//!   came sooner than a seventh of a second after the one before): it
//!   waits, one press at most, and is thrown the moment it may be. Whoever
//!   taps faster than seven a second swings seven a second, at any frame
//!   rate, and something that taps for you does no more than a thumb.
//! - **On the server** ([`Swings`]) every swing is told as it is thrown,
//!   landed or not ([`crate::Ask::Swing`]), and no blow counts that is not
//!   of a swing the server's own count ([`Meter`]) let through: an app
//!   that is not the game's own throws them no faster either. The count is
//!   of swings as they arrive, which a network bunches up, so it has a few
//!   in hand ([`IN_HAND`]) and nobody's swing is refused for their
//!   connection's sake.
//!
//! What no count of swings does: a blow on one body already counts no
//! oftener than twice a second (`HURT_TIME`), so tapping faster never did
//! more damage. It threw the first swing that could count sooner, and that
//! is what this levels. An app that is not the game's own may still throw
//! each of its seven at the best moment.

use crate::Spot;

/// The least time between two swings of one person's, in seconds: seven a
/// second (Hajun's, 2026-12-14).
pub const EVERY: f32 = 1.0 / 7.0;

/// How many swings the server has in hand for each person: as many may
/// arrive at once before any is refused, and one more is in hand every
/// [`EVERY`]. Four, which is over half a second of them: a device throws
/// them no closer than [`EVERY`], two together at most after a frame that
/// took longer than that, and what bunches them up after is the network,
/// a packet lost and sent again. A person's swings held up longer than
/// that have one refused, which costs them nothing: a body they land on
/// together takes one blow of them anyway. (Mine.)
pub const IN_HAND: f32 = 4.0;

/// How long after a swing was heard a blow of it is still taken, in
/// seconds. A device tells a swing and what it landed on in the same
/// frame, in order, so they come together but for a packet lost between
/// them. (Mine.)
pub const FRESH: f64 = 1.0;

/// How one device paces its own swings.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace {
    /// When the last swing was thrown, in the device's seconds, or when it
    /// was owed if it had waited. None thrown yet.
    last: Option<f64>,
    /// A press came too soon, and waits to be thrown.
    held: bool,
}

impl Pace {
    /// A frame at `now`, in the device's seconds, with the button `pressed`
    /// in it or not: whether a swing is thrown in it.
    ///
    /// A swing that waited is counted from the moment it was owed, not
    /// from the frame that came round to it, so that seven a second is
    /// seven a second on a device drawing 30 frames as on one drawing 120
    /// (counted from the frame, each would wait for the frame after: 6.7 a
    /// second at 120 and 6 at 30). No more than one [`EVERY`] is ever owed
    /// back so, however long a frame took.
    pub fn frame(&mut self, now: f64, pressed: bool) -> bool {
        if !pressed && !self.held {
            return false;
        }
        let every = f64::from(EVERY);
        let due = self.last.map_or(f64::NEG_INFINITY, |last| last + every);
        if now < due {
            self.held = true;
            return false;
        }
        self.last = Some(if self.held { due.max(now - every) } else { now });
        self.held = false;
        true
    }

    /// Whether a press waits to be thrown.
    pub fn waits(&self) -> bool {
        self.held
    }

    /// The press that waited is forgotten: whoever pressed can throw no
    /// punch now (a window is up, they are dead, in a car), and it is not
    /// thrown for them later.
    pub fn let_go(&mut self) {
        self.held = false;
    }
}

/// The server's count of one person's swings as they arrive: [`IN_HAND`]
/// of them in hand, one more every [`EVERY`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    in_hand: f32,
    /// When it was last counted, in the server's seconds.
    at: f64,
}

impl Default for Meter {
    fn default() -> Self {
        Self { in_hand: IN_HAND, at: 0.0 }
    }
}

impl Meter {
    /// A swing has arrived at `now`, in the server's seconds: whether it
    /// counts.
    pub fn take(&mut self, now: f64) -> bool {
        let since = (now - self.at).max(0.0);
        self.at = self.at.max(now);
        self.in_hand = (self.in_hand + (since / f64::from(EVERY)) as f32).min(IN_HAND);
        if self.in_hand < 1.0 {
            return false;
        }
        self.in_hand -= 1.0;
        true
    }
}

/// What a swing landed on, as its device says.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Blow {
    /// Somebody: a swing lands on one body, the nearest in its range.
    Body,
    /// Something that stands: an anchor, a sentry, a unit. As many as were
    /// in its range.
    Thing,
}

/// One swing as the server heard it.
#[derive(Clone, Copy, Debug)]
pub struct Swing {
    /// When it was heard, in the server's seconds.
    pub heard: f64,
    /// Where its thrower stood and which way they faced, as their device
    /// says ([`crate::Ask::Swing`]).
    pub spot: Spot,
    /// The moment of the server's time everyone else stood at as its
    /// thrower's device drew them, as that device says.
    pub seen: f64,
    /// The count let it through.
    counts: bool,
    /// It has landed on its one body.
    body: bool,
}

/// One person's swings as the server hears them: the count of them, the
/// last one heard, which a blow told has to be of, and for reading a game
/// back by, how many were heard, how many of those the count refused, and
/// how many blows were told that were of no swing.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swings {
    meter: Meter,
    last: Option<Swing>,
    pub heard: u32,
    pub refused: u32,
    pub strays: u32,
}

impl Swings {
    /// A swing told, heard at `now` in the server's seconds: whether it
    /// counts.
    pub fn hear(&mut self, now: f64, spot: Spot, seen: f64) -> bool {
        let counts = self.meter.take(now);
        self.heard = self.heard.saturating_add(1);
        self.refused = self.refused.saturating_add(u32::from(!counts));
        self.last = Some(Swing {
            heard: now,
            spot,
            seen: if seen.is_finite() { seen } else { 0.0 },
            counts,
            body: false,
        });
        counts
    }

    /// A blow told at `now`: the swing it is of, if it is of one that
    /// counts. The last swing heard, no longer than [`FRESH`] ago, and for
    /// a blow on a body, one that has landed on no body yet.
    pub fn lands(&mut self, now: f64, blow: Blow) -> Option<Swing> {
        let of = self.last.as_mut().filter(|swing| {
            swing.counts && now - swing.heard <= FRESH && !(blow == Blow::Body && swing.body)
        });
        let Some(swing) = of else {
            self.strays = self.strays.saturating_add(1);
            return None;
        };
        swing.body |= blow == Blow::Body;
        Some(*swing)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// How many swings a device throws in `secs` drawing `fps` frames a
    /// second, with a press in each frame `presses` says, by the frame's
    /// time; and the longest any press waited.
    fn swung(fps: f64, secs: f64, mut presses: impl FnMut(f64) -> bool) -> (u32, f64) {
        let mut pace = Pace::default();
        let (mut count, mut pressed_at, mut longest) = (0, None, 0.0_f64);
        for frame in 0..(secs * fps) as u32 {
            let now = 100.0 + f64::from(frame) / fps;
            let pressed = presses(now - 100.0);
            if pressed && !pace.waits() {
                pressed_at = Some(now);
            }
            if pace.frame(now, pressed) {
                count += 1;
                longest = longest.max(now - pressed_at.take().unwrap_or(now));
            }
        }
        (count, longest)
    }

    #[test]
    fn tapping_faster_than_seven_a_second_swings_seven_a_second_at_any_frame_rate() {
        // A press in every frame, as fast as anything can tap: ten seconds
        // of it is seventy swings, give or take the one at either end,
        // whatever the device draws. (Counted from the frame it was thrown
        // in rather than from when it was owed, 120 frames a second would
        // make 67 of them and 30 would make 60.)
        for fps in [240.0, 120.0, 90.0, 60.0, 45.0, 30.0, 20.0] {
            let (count, _) = swung(fps, 10.0, |_| true);
            assert!((70..=71).contains(&count), "{count} swings in ten seconds at {fps} frames a second");
        }
        // And so with twenty presses a second, or fifty.
        for taps in [8.0, 20.0, 50.0] {
            let mut next = 0.0;
            let (count, _) = swung(120.0, 10.0, |now| {
                let pressed = now >= next;
                if pressed {
                    next += 1.0 / taps;
                }
                pressed
            });
            assert!((70..=71).contains(&count), "{count} swings in ten seconds of {taps} presses a second");
        }
    }

    #[test]
    fn a_thumb_slower_than_that_swings_once_for_every_press() {
        // Hajun's own pace, a press every 150 ms, with now and then one
        // that comes sooner than a swing may (his fastest twentieth came
        // 126 ms after the one before, his fastest hundredth 108): every
        // press is a swing, and none waits longer than a twentieth of a
        // second for it.
        let gaps = [0.150, 0.142, 0.158, 0.126, 0.167, 0.150, 0.108, 0.175, 0.142, 0.150, 0.133, 0.158];
        let (mut next, mut index, mut presses) = (0.0, 0, 0);
        let (count, longest) = swung(120.0, 30.0, |now| {
            let pressed = now >= next;
            if pressed {
                next += gaps[index % gaps.len()];
                index += 1;
                presses += 1;
            }
            pressed
        });
        assert_eq!(count, presses, "every press is a swing");
        assert!(longest < 0.05, "a press waited {longest} s");
    }

    #[test]
    fn a_press_that_comes_too_soon_waits_and_is_thrown_once() {
        let mut pace = Pace::default();
        assert!(pace.frame(10.0, true), "the first press swings at once");
        // Too soon, twice over: one waits, the other is nothing.
        assert!(!pace.frame(10.05, true) && pace.waits());
        assert!(!pace.frame(10.10, true) && pace.waits());
        // Nothing is thrown until a seventh of a second after the first.
        assert!(!pace.frame(10.14, false));
        assert!(pace.frame(10.15, false), "thrown as soon as it may be, with nothing pressed");
        assert!(!pace.waits());
        // Once: the frame after throws nothing.
        assert!(!pace.frame(10.16, false));
        // It was counted from when it was owed, 10 and a seventh: the next
        // may come a seventh after that, which is before a seventh after
        // the frame that threw it.
        assert!(!pace.frame(10.28, true));
        assert!(pace.frame(10.29, false));
        // A press that waits is let go of when no punch can be thrown, and
        // is not thrown later.
        assert!(!pace.frame(10.30, true) && pace.waits());
        pace.let_go();
        assert!(!pace.frame(10.50, false));
        // A long frame owes one swing back and no more: two together, then
        // a seventh of a second between them again.
        let mut pace = Pace::default();
        assert!(pace.frame(20.0, true));
        assert!(!pace.frame(20.01, true));
        assert!(pace.frame(21.0, true), "the one that waited through a frame of a second");
        assert!(pace.frame(21.01, true), "and one more, owed back");
        assert!(!pace.frame(21.02, true));
        assert!(!pace.frame(21.14, false));
        assert!(pace.frame(21.16, false));
    }

    #[test]
    fn the_server_counts_seven_a_second_with_four_in_hand() {
        let every = f64::from(EVERY);
        // As a device throws them at its fastest: every one counts, for a
        // minute, and for a frame's difference either way.
        let mut meter = Meter::default();
        for swing in 0..420 {
            let jitter = if swing % 2 == 0 { 0.008 } else { -0.008 };
            assert!(meter.take(50.0 + f64::from(swing) * every + jitter), "swing {swing}");
        }
        // Fifty a second for ten seconds: the four in hand, and seven a
        // second after.
        let mut meter = Meter::default();
        let counted = (0..500).filter(|&swing| meter.take(50.0 + f64::from(swing) / 50.0)).count();
        assert!((73..=75).contains(&counted), "{counted} of 500 counted");
        // Held up by the network and let go together, three at a time and
        // four at a time, every one of a device's fastest still counts.
        for together in [3, 4] {
            let mut meter = Meter::default();
            for bunch in 0..40 {
                let arrives = 50.0 + f64::from(bunch) * every * f64::from(together);
                for swing in 0..together {
                    assert!(meter.take(arrives), "swing {swing} of bunch {bunch}, {together} together");
                }
            }
        }
        // Eight at once: four count.
        let mut meter = Meter::default();
        assert_eq!((0..8).filter(|_| meter.take(50.0)).count(), 4);
        // And the clock going back refills nothing.
        assert!(!meter.take(49.0));
    }

    #[test]
    fn a_blow_counts_only_as_one_of_a_swing_told() {
        let (spot, mut swings) = (Spot::default(), Swings::default());
        // Told of no swing: nothing.
        assert!(swings.lands(10.0, Blow::Body).is_none());
        assert!(swings.lands(10.0, Blow::Thing).is_none());
        assert_eq!(swings.strays, 2);
        // A swing, and its blow: on one body, and on as many things as it
        // reached.
        assert!(swings.hear(10.0, spot, 9.8));
        assert!(swings.lands(10.0, Blow::Body).is_some_and(|swing| swing.seen == 9.8));
        assert!(swings.lands(10.0, Blow::Body).is_none(), "one body to a swing");
        assert!(swings.lands(10.0, Blow::Thing).is_some());
        assert!(swings.lands(10.0, Blow::Thing).is_some());
        // The blow of a swing may come a little after it, and not long
        // after.
        assert!(swings.hear(11.0, spot, 10.8));
        assert!(swings.lands(11.0 + FRESH - 0.01, Blow::Body).is_some());
        assert!(swings.hear(13.0, spot, 12.8));
        assert!(swings.lands(13.0 + FRESH + 0.01, Blow::Body).is_none());
        // A swing the count refused has no blow: the fifth and after of
        // nine told at once.
        let mut swings = Swings::default();
        let landed = (0..9).filter(|_| swings.hear(20.0, spot, 19.8) && swings.lands(20.0, Blow::Body).is_some()).count();
        assert_eq!((landed, swings.heard, swings.refused), (4, 9, 5));
        assert!(swings.lands(20.0, Blow::Body).is_none());
        // A moment that is no number is taken for none.
        assert!(swings.hear(30.0, spot, f64::NAN));
        assert!(swings.lands(30.0, Blow::Thing).is_some_and(|swing| swing.seen == 0.0));
    }
}
