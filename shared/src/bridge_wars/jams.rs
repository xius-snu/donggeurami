//! Things switched off for a while in Bridge Wars (since 2026-12-13, for
//! the Black Market's EMP; Hajun's `bridgewarsgameevent.md`: "every enemy
//! sentry, anchor lasers, traps, blindtraps that ever get inside the emp
//! radius are disabled until the 8 second timer is up + 5 more second. the
//! traps become visible too for the duration"): a sentry, by its number; a
//! team's anchor's laser; a trap, by its number; and a team's island's
//! blindness trap. Each is off until a time by the host's clock and on
//! again by itself; what switches it off, and for how long, is the EMP's
//! own (the `emp` lane's).
//!
//! Each of the four is asked in the one place it acts, on both hosts
//! ([`super::Sentries::step_with`], [`super::Wards::shoot_with`],
//! [`super::Snares::step_with`], [`super::Outfits::tick_with`]): a sentry
//! or a laser that is off shoots nobody and saves no shot up; a trap or a
//! blindness trap that is off holds or blinds nobody and is not used up.

/// How long after it is on again a sentry or an anchor's laser waits before
/// it may shoot, in seconds: a moment to come back, so that the end of a jam
/// is not a shot that very frame (mine).
pub const JAM_WAKES: f32 = 0.5;

/// What can be switched off: a sentry by its number
/// ([`super::Placed::id`]), a team's anchor's laser, a trap by its number
/// ([`super::Laid::id`]), and a team's island's blindness trap.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Jam {
    Sentry(u32),
    Laser(u8),
    Snare(u32),
    Blind(u8),
}

/// What is off, and until when, by the host's clock in seconds (the
/// server's `Game::now()`, a device's town clock, which online is the
/// server's): the server's online, and the device's own in a game played
/// offline, as the [`super::Snares`] are. A device online follows what the
/// server says ([`Jams::follow`]).
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Jams {
    now: f64,
    off: Vec<(Jam, f64)>,
}

impl Jams {
    /// The host's clock is `now`: whatever was off until then is on again.
    pub fn tick(&mut self, now: f64) {
        self.now = now;
        self.off.retain(|(_, until)| *until > now);
    }

    /// Switches `what` off until `until`: if it is off already, until the
    /// later of the two ends.
    pub fn off(&mut self, what: Jam, until: f64) {
        if until <= self.now {
            return;
        }
        match self.off.iter_mut().find(|(jam, _)| *jam == what) {
            Some((_, end)) => *end = end.max(until),
            None => self.off.push((what, until)),
        }
    }

    /// Until when `what` is off, if it is.
    pub fn until(&self, what: Jam) -> Option<f64> {
        self.off.iter().find(|(jam, until)| *jam == what && *until > self.now).map(|(_, until)| *until)
    }

    /// Whether the sentry numbered `id` is off: it shoots nobody.
    pub fn sentry_off(&self, id: u32) -> bool {
        self.until(Jam::Sentry(id)).is_some()
    }

    /// Whether `team`'s anchor's laser is off: it zaps nobody.
    pub fn laser_off(&self, team: u8) -> bool {
        self.until(Jam::Laser(team)).is_some()
    }

    /// Whether the trap numbered `id` is off: it holds nobody who walks
    /// onto it, and is not used up.
    pub fn snare_off(&self, id: u32) -> bool {
        self.until(Jam::Snare(id)).is_some()
    }

    /// Whether `team`'s island's blindness trap is off: it blinds nobody,
    /// and is not used up.
    pub fn blind_off(&self, team: u8) -> bool {
        self.until(Jam::Blind(team)).is_some()
    }

    /// What the room is sent of it ([`crate::Jammed`]): every sentry,
    /// laser and trap that is off, with until when, each in order, so that
    /// two of them compare. A blindness trap's is the server's alone.
    pub fn shown(&self) -> crate::Jammed {
        let mut jammed = crate::Jammed::default();
        for &(what, until) in &self.off {
            if until <= self.now {
                continue;
            }
            match what {
                Jam::Sentry(id) => jammed.sentries.push((id, until)),
                Jam::Laser(team) => jammed.lasers.push((team, until)),
                Jam::Snare(id) => jammed.snares.push((id, until)),
                Jam::Blind(_) => {}
            }
        }
        jammed.sentries.sort_by_key(|(id, _)| *id);
        jammed.lasers.sort_by_key(|(team, _)| *team);
        jammed.snares.sort_by_key(|(id, _)| *id);
        jammed
    }

    /// A device online: what is off is what the server has said
    /// ([`crate::Jammed`]), and no more.
    pub fn follow(&mut self, told: &crate::Jammed) {
        self.off.retain(|(jam, _)| matches!(jam, Jam::Blind(_)));
        self.off.extend(told.sentries.iter().map(|&(id, until)| (Jam::Sentry(id), until)));
        self.off.extend(told.lasers.iter().map(|&(team, until)| (Jam::Laser(team), until)));
        self.off.extend(told.snares.iter().map(|&(id, until)| (Jam::Snare(id), until)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_off_is_off_until_its_time_and_on_again_by_itself() {
        let mut jams = Jams::default();
        jams.tick(100.0);
        jams.off(Jam::Sentry(4), 113.0);
        jams.off(Jam::Laser(2), 105.0);
        jams.off(Jam::Snare(9), 108.0);
        jams.off(Jam::Blind(1), 110.0);
        assert!(jams.sentry_off(4) && jams.laser_off(2) && jams.snare_off(9) && jams.blind_off(1));
        assert!(!jams.sentry_off(5) && !jams.laser_off(1) && !jams.snare_off(4) && !jams.blind_off(2), "nothing else");
        assert_eq!(jams.until(Jam::Sentry(4)), Some(113.0));
        jams.tick(106.0);
        assert!(!jams.laser_off(2), "on again by itself");
        assert!(jams.sentry_off(4) && jams.snare_off(9));
        jams.tick(113.0);
        assert!(!jams.sentry_off(4) && !jams.snare_off(9) && !jams.blind_off(1));
        assert_eq!(jams, Jams { now: 113.0, off: Vec::new() }, "forgotten once on");
    }

    #[test]
    fn switched_off_again_it_keeps_the_later_end() {
        let mut jams = Jams::default();
        jams.tick(10.0);
        jams.off(Jam::Laser(0), 23.0);
        jams.off(Jam::Laser(0), 15.0);
        assert_eq!(jams.until(Jam::Laser(0)), Some(23.0));
        jams.off(Jam::Laser(0), 30.0);
        assert_eq!(jams.until(Jam::Laser(0)), Some(30.0));
        jams.off(Jam::Laser(3), 9.0);
        assert!(!jams.laser_off(3), "a time already past switches nothing off");
    }

    #[test]
    fn the_room_is_sent_the_sentries_lasers_and_traps_in_order_and_a_device_follows_it() {
        let mut jams = Jams::default();
        jams.tick(50.0);
        jams.off(Jam::Snare(7), 60.0);
        jams.off(Jam::Sentry(3), 63.0);
        jams.off(Jam::Snare(2), 61.0);
        jams.off(Jam::Laser(1), 62.0);
        jams.off(Jam::Blind(0), 62.0);
        let shown = jams.shown();
        assert_eq!(shown.sentries, vec![(3, 63.0)]);
        assert_eq!(shown.lasers, vec![(1, 62.0)]);
        assert_eq!(shown.snares, vec![(2, 61.0), (7, 60.0)]);
        let mut device = Jams::default();
        device.tick(50.0);
        device.off(Jam::Sentry(99), 70.0);
        device.follow(&shown);
        assert!(device.sentry_off(3) && device.laser_off(1) && device.snare_off(2) && device.snare_off(7));
        assert!(!device.sentry_off(99), "only what the server says");
        assert_eq!(device.shown(), shown);
        jams.tick(70.0);
        assert_eq!(jams.shown(), crate::Jammed::default(), "and empties");
    }
}
