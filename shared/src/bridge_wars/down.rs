//! Lying down in Bridge Wars, of three kinds (since 2026-12-13, for the
//! Black Market): run over by a bus, as since 2026-11-16 (Hajun: "the bus
//! 'squishes' that person, so the person is squashed on the road for 10
//! second"); slammed by a Ground Slam, for 2 s; and asleep from a Sleep
//! Dart, for 5 s, on the back, woken by any damage (Hajun's
//! `bridgewarsgameevent.md`). One rule for all three, which both hosts go
//! through whenever anyone is laid down: a player, one of sudden death's
//! zombies, or a walking unit ([`super::units`]). Whoever lies down, of
//! whatever kind, does nothing until they are up, is hit as anyone is and
//! is knocked nowhere: what each host already did for whoever a bus had
//! flattened.

use serde::{Deserialize, Serialize};

/// How someone lies down: what laid them there.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Down {
    /// A bus ran them over ([`super::SQUASH_SECS`]): face down.
    #[default]
    RunOver,
    /// A Ground Slam came down by them: face down, as a bus leaves
    /// someone (the integrator's, `ITEMS.md`: "lies flat for 2 s, as a bus
    /// leaves someone").
    Slammed,
    /// A Sleep Dart: on the back, until the while is over or any damage
    /// wakes them.
    Asleep,
}

/// How someone lies: as what, and for how much longer, in seconds (none:
/// up). Both hosts keep one for everyone who can be laid down and change
/// it only through [`Lying::lay`], [`Lying::wake`] and [`Lying::tick`],
/// so that neither writes a while by hand.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct Lying {
    pub kind: Down,
    pub left: f32,
}

impl Lying {
    /// How they lie, if they do.
    pub fn how(&self) -> Option<Down> {
        (self.left > 0.0).then_some(self.kind)
    }

    /// Lays them down as `kind` for `secs`, by the one rule: whoever is up
    /// lies down; asleep and put to sleep again, they sleep until the later
    /// end ("someone asleep hit by another dart sleeps 5 s from then");
    /// asleep and run over or slammed, they are woken by it and lie flat
    /// for that while alone (mine: the sleep is over); flat and put to
    /// sleep, nothing changes (mine: a dart never lengthens a while that
    /// nothing wakes from); flat and flattened again, the later end, and
    /// the kind whose end that is. Whether anything changed.
    pub fn lay(&mut self, kind: Down, secs: f32) -> bool {
        if secs <= 0.0 {
            return false;
        }
        let was = *self;
        match self.how() {
            None => *self = Lying { kind, left: secs },
            Some(Down::Asleep) if kind == Down::Asleep => self.left = self.left.max(secs),
            Some(Down::Asleep) => *self = Lying { kind, left: secs },
            Some(_) if kind == Down::Asleep => {}
            Some(_) => {
                if secs > self.left {
                    *self = Lying { kind, left: secs };
                }
            }
        }
        *self != was
    }

    /// Whoever sleeps is awake (any damage wakes them, before it is
    /// taken): up at once. Whether they were asleep; nobody flat is woken.
    pub fn wake(&mut self) -> bool {
        if self.how() != Some(Down::Asleep) {
            return false;
        }
        self.left = 0.0;
        true
    }

    /// `dt` seconds of it gone by.
    pub fn tick(&mut self, dt: f32) {
        if self.left > 0.0 {
            self.left = (self.left - dt).max(0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lying(kind: Down, left: f32) -> Lying {
        Lying { kind, left }
    }

    #[test]
    fn whoever_is_up_lies_down_as_they_are_laid() {
        for kind in [Down::RunOver, Down::Slammed, Down::Asleep] {
            let mut up = Lying::default();
            assert_eq!(up.how(), None);
            assert!(up.lay(kind, 3.0));
            assert_eq!(up, lying(kind, 3.0));
            assert_eq!(up.how(), Some(kind));
        }
        let mut up = Lying::default();
        assert!(!up.lay(Down::Slammed, 0.0), "for no while is not down");
        assert_eq!(up.how(), None);
    }

    #[test]
    fn asleep_and_put_to_sleep_again_sleeps_until_the_later_end() {
        let mut asleep = lying(Down::Asleep, 1.0);
        assert!(asleep.lay(Down::Asleep, 5.0));
        assert_eq!(asleep, lying(Down::Asleep, 5.0));
        assert!(!asleep.lay(Down::Asleep, 2.0), "a shorter sleep changes nothing");
        assert_eq!(asleep, lying(Down::Asleep, 5.0));
    }

    #[test]
    fn asleep_and_run_over_or_slammed_lies_flat_for_that_while_alone() {
        for kind in [Down::RunOver, Down::Slammed] {
            let mut asleep = lying(Down::Asleep, 4.5);
            assert!(asleep.lay(kind, 2.0));
            assert_eq!(asleep, lying(kind, 2.0), "the sleep is over, not the later end");
        }
    }

    #[test]
    fn flat_and_put_to_sleep_stays_as_it_was() {
        for kind in [Down::RunOver, Down::Slammed] {
            let mut flat = lying(kind, 1.0);
            assert!(!flat.lay(Down::Asleep, 5.0));
            assert_eq!(flat, lying(kind, 1.0));
        }
    }

    #[test]
    fn flat_and_flattened_again_keeps_the_later_end_and_its_kind() {
        let mut run_over = lying(Down::RunOver, 8.0);
        assert!(!run_over.lay(Down::Slammed, 2.0), "a slam under a bus's while changes nothing");
        assert_eq!(run_over, lying(Down::RunOver, 8.0));
        let mut slammed = lying(Down::Slammed, 1.5);
        assert!(slammed.lay(Down::RunOver, 10.0));
        assert_eq!(slammed, lying(Down::RunOver, 10.0));
        let mut slammed = lying(Down::Slammed, 0.5);
        assert!(slammed.lay(Down::Slammed, 2.0));
        assert_eq!(slammed, lying(Down::Slammed, 2.0));
    }

    #[test]
    fn waking_wakes_a_sleeper_and_nobody_flat() {
        let mut asleep = lying(Down::Asleep, 3.0);
        assert!(asleep.wake());
        assert_eq!(asleep.how(), None);
        assert!(!asleep.wake(), "nobody is woken twice");
        for kind in [Down::RunOver, Down::Slammed] {
            let mut flat = lying(kind, 3.0);
            assert!(!flat.wake());
            assert_eq!(flat, lying(kind, 3.0));
        }
        assert!(!Lying::default().wake());
    }

    #[test]
    fn a_while_runs_out_and_they_are_up() {
        let mut slammed = lying(Down::Slammed, 2.0);
        slammed.tick(1.5);
        assert_eq!(slammed.how(), Some(Down::Slammed));
        slammed.tick(1.0);
        assert_eq!(slammed.how(), None);
        assert_eq!(slammed.left, 0.0);
    }
}
