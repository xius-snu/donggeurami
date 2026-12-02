//! The sound effects' mixer (since 2026-12-02; Hajun: "make the sound system
//! more robust - all the sounds seem very slightly delayed compared to when i
//! want them started - it need to be exact timing and instant").
//!
//! A sound effect is decoded once, as the app opens, into its samples
//! ([`Sound`]); playing it is handing the output a [`Voice`] of it
//! ([`Mixer::start`]), which the output takes up the next time the device
//! asks it for sound ([`Sounding::fill`], every few thousandths of a second)
//! and plays from its first sample. Nothing is decoded, opened or looked up
//! as a sound is asked for, and nothing waits for a frame of the game.
//!
//! **Each voice is its own**: they are summed, and none stops another, but
//! that more than [`MOST_AT_ONCE`] of one effect fade the oldest out, and
//! more than [`MOST_VOICES`] at all drop it. Summed to more than the device
//! can play, they are bent under it, not cut off flat ([`tame`]).
//!
//! **Never late**: a sound the device has not taken up within
//! [`STALE_SECS`] of its being asked for is not played at all, and what was
//! sounding as the device stopped asking (the output asleep, the app put
//! away) is over, not gone on with when it asks again.
//!
//! **Nothing here waits or allocates on the device's thread**: the voices
//! asked for are taken with a lock that is only tried (held by the game for
//! the moment of a push; missed, they are taken at the next asking), into
//! room kept from the start, and a sound's samples are shared, never copied
//! or freed there.

use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// The most of one effect sounding at once: another fades the oldest out, so
/// that a finger held on a button never piles sounds up.
pub(crate) const MOST_AT_ONCE: usize = 8;

/// The most voices sounding at all: another drops the oldest.
const MOST_VOICES: usize = 48;

/// How long a voice stopped for another takes to fade to nothing, in
/// seconds: cut off at once, it would click.
const FADE_SECS: f32 = 0.004;

/// How long after it is asked for a sound may still be begun, and how long
/// the device may go without asking before what was sounding is over, in
/// seconds: a sound heard a quarter of a second late is a mistake, and none
/// is better.
const STALE_SECS: f32 = 0.25;

/// How loud what is summed may be, of as loud as the device can play,
/// before it is bent under that ([`tame`]).
const KNEE: f32 = 0.7;

/// `sample`, no louder than the device can play: as it is up to [`KNEE`],
/// and past that bent toward all the way, which it never reaches, so that
/// sounds over each other get no louder than a device can play without the
/// crackle of being cut off flat.
fn tame(sample: f32) -> f32 {
    let loud = sample.abs();
    if loud <= KNEE {
        return sample;
    }
    if !sample.is_finite() {
        return 0.0;
    }
    let room = 1.0 - KNEE;
    (KNEE + room * ((loud - KNEE) / room).tanh()).copysign(sample)
}

/// Where a sound begins, in its file: at the first sample this much of its
/// loudest, and a moment before it, in seconds, over which it comes up from
/// nothing. What is before that is the quiet a file may have at its head
/// (an MP3 always some; of Hajun's, the splat's is a sixth of a second and a
/// step's a fiftieth, the last 5 ms of that a hiss under a hundredth of the
/// step), which is left out, so that a sound is heard as it is asked for.
const BEGINS_AT: f32 = 0.05;
const LEAD_IN: f32 = 0.001;

/// A sound, decoded: every frame of it, left and right, at the rate it was
/// made at.
pub(crate) struct Sound {
    frames: Box<[[f32; 2]]>,
    rate: u32,
    /// How much of the head of its file was quiet and is left out, in
    /// seconds.
    pub(crate) lead: f32,
}

impl Sound {
    /// The sound of `samples`, `channels` to a frame, at `rate` frames a
    /// second, from where it begins ([`BEGINS_AT`]).
    pub(crate) fn decoded(samples: &[f32], channels: usize, rate: u32) -> Sound {
        let rate = rate.max(1);
        let all: Vec<[f32; 2]> = samples
            .chunks_exact(channels.max(1))
            .map(|frame| match frame {
                [left, right, ..] => [*left, *right],
                [both] => [*both, *both],
                [] => [0.0, 0.0],
            })
            .collect();
        let loud = |frame: &[f32; 2]| frame[0].abs().max(frame[1].abs());
        let peak = all.iter().map(loud).fold(0.0f32, f32::max);
        let begins = all.iter().position(|frame| peak > 0.0 && loud(frame) >= peak * BEGINS_AT).unwrap_or(0);
        let from = begins.saturating_sub((LEAD_IN * rate as f32) as usize);
        let mut frames: Box<[[f32; 2]]> = all[from..].into();
        // Begun part way into its file, it comes up over the moment before
        // its sound, not from the middle of a wave, which would click.
        if from > 0 {
            let over = begins - from;
            for (index, frame) in frames.iter_mut().take(over).enumerate() {
                let share = index as f32 / over as f32;
                *frame = [frame[0] * share, frame[1] * share];
            }
        }
        Sound {
            frames,
            rate,
            lead: from as f32 / rate as f32,
        }
    }

    /// How long it is, in seconds.
    pub(crate) fn seconds(&self) -> f32 {
        self.frames.len() as f32 / self.rate as f32
    }
}

/// A sound sounding: which, of which effect, how loud and at what pitch,
/// how far through it is (in its own frames), whether it is fading out
/// (frames left, of how many), and when it was asked for.
pub(crate) struct Voice {
    sound: Arc<Sound>,
    kind: u16,
    gain: f32,
    pitch: f32,
    at: f64,
    fade: Option<(u32, u32)>,
    asked: Instant,
}

impl Voice {
    /// Adds what comes next of it to `out`, frames of `channels` at `rate`.
    fn mix(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        let frames = &self.sound.frames;
        let step = f64::from(self.pitch) * f64::from(self.sound.rate) / f64::from(rate);
        for frame in out.chunks_exact_mut(channels) {
            let index = self.at as usize;
            let Some(&now) = frames.get(index) else {
                break;
            };
            let next = frames.get(index + 1).copied().unwrap_or([0.0; 2]);
            let along = (self.at - index as f64) as f32;
            let mut gain = self.gain;
            if let Some((left, of)) = &mut self.fade {
                if *left == 0 {
                    break;
                }
                gain *= *left as f32 / (*of).max(1) as f32;
                *left -= 1;
            }
            let left = (now[0] + (next[0] - now[0]) * along) * gain;
            let right = (now[1] + (next[1] - now[1]) * along) * gain;
            if channels == 1 {
                frame[0] += (left + right) * 0.5;
            } else {
                frame[0] += left;
                frame[1] += right;
            }
            self.at += step;
        }
    }

    /// Whether it has played through, or faded out.
    fn over(&self) -> bool {
        self.at as usize >= self.sound.frames.len() || self.fade.is_some_and(|(left, _)| left == 0)
    }
}

/// What the game and the output share: the voices asked for and not yet
/// taken up; for telling how prompt it is, how many have been taken up
/// and how long they waited, in all and at the worst, in millionths of a
/// second, and how many were not played for being too late; and how many
/// times the device has asked for sound at all.
#[derive(Default)]
pub(crate) struct Mixer {
    fresh: Mutex<Vec<Voice>>,
    taken: AtomicU64,
    waited: AtomicU64,
    worst: AtomicU32,
    late: AtomicU32,
    asked: AtomicU32,
}

/// How prompt the output has been: how many sounds it took up, how long
/// after they were asked for, on average and at the worst, in thousandths
/// of a second, and how many it did not play for being too late.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Prompt {
    pub(crate) taken: u64,
    pub(crate) mean_ms: f32,
    pub(crate) worst_ms: f32,
    pub(crate) late: u32,
}

impl Mixer {
    /// Plays `sound`, one of effect `kind`, at `gain` and `pitch`: heard
    /// from the next time the device asks for sound.
    pub(crate) fn start(&self, sound: &Arc<Sound>, kind: u16, gain: f32, pitch: f32) {
        self.start_asked(sound, kind, gain, pitch, Instant::now());
    }

    /// [`Mixer::start`], asked for at `asked`.
    fn start_asked(&self, sound: &Arc<Sound>, kind: u16, gain: f32, pitch: f32, asked: Instant) {
        let voice = Voice {
            sound: sound.clone(),
            kind,
            gain,
            pitch: pitch.max(0.05),
            at: 0.0,
            fade: None,
            asked,
        };
        if let Ok(mut fresh) = self.fresh.lock() {
            // (With nothing taking them up, not a pile of them.)
            if fresh.len() >= MOST_VOICES {
                fresh.remove(0);
            }
            fresh.push(voice);
        }
    }

    /// How many times the device has asked an output of this for sound, in
    /// all, round from the most a number holds to nothing again. An output
    /// that runs is asked every few thousandths of a second: one whose count
    /// stands still is not sounding, whatever it says of itself
    /// (`effects::Pulse`).
    pub(crate) fn asked(&self) -> u32 {
        self.asked.load(Ordering::Relaxed)
    }

    /// How prompt the output has been since this was last asked, if it was
    /// asked for anything.
    pub(crate) fn promptness(&self) -> Option<Prompt> {
        let taken = self.taken.swap(0, Ordering::Relaxed);
        let waited = self.waited.swap(0, Ordering::Relaxed);
        let worst = self.worst.swap(0, Ordering::Relaxed);
        let late = self.late.swap(0, Ordering::Relaxed);
        (taken > 0 || late > 0).then(|| Prompt {
            taken,
            mean_ms: waited as f32 / taken.max(1) as f32 / 1000.0,
            worst_ms: worst as f32 / 1000.0,
            late,
        })
    }
}

/// The output's own side of it: the voices sounding. The device's thread
/// has it, and nothing else.
pub(crate) struct Sounding {
    mixer: Arc<Mixer>,
    voices: Vec<Voice>,
    /// When the device last asked for sound.
    asked: Option<Instant>,
}

impl Sounding {
    pub(crate) fn new(mixer: Arc<Mixer>) -> Self {
        Self {
            mixer,
            voices: Vec::with_capacity(MOST_VOICES + 1),
            asked: None,
        }
    }

    /// What the device plays next: `out`, frames of `channels` samples at
    /// `rate` frames a second, filled with every voice summed, those asked
    /// for since the last time from their first sample.
    pub(crate) fn fill(&mut self, out: &mut [f32], channels: usize, rate: u32) {
        self.fill_at(out, channels, rate, Instant::now());
    }

    /// [`Sounding::fill`], the device asking at `now`.
    fn fill_at(&mut self, out: &mut [f32], channels: usize, rate: u32, now: Instant) {
        out.fill(0.0);
        self.mixer.asked.fetch_add(1, Ordering::Relaxed);
        if channels == 0 || rate == 0 {
            return;
        }
        // Not asked for a while: what was sounding then is over.
        let stale = Duration::from_secs_f32(STALE_SECS);
        if self.asked.replace(now).is_some_and(|last| now.saturating_duration_since(last) > stale) {
            self.voices.clear();
        }
        self.take_up(rate, now);
        if self.voices.is_empty() {
            return;
        }
        for voice in &mut self.voices {
            voice.mix(out, channels, rate);
        }
        self.voices.retain(|voice| !voice.over());
        for sample in out.iter_mut() {
            *sample = tame(*sample);
        }
    }

    /// Takes up the voices asked for, if the game is not that moment asking
    /// for one; but not one asked for too long ago to be begun now.
    fn take_up(&mut self, rate: u32, now: Instant) {
        let Ok(mut fresh) = self.mixer.fresh.try_lock() else {
            return;
        };
        for voice in fresh.drain(..) {
            let waited = now.saturating_duration_since(voice.asked);
            if waited.as_secs_f32() > STALE_SECS {
                self.mixer.late.fetch_add(1, Ordering::Relaxed);
                continue;
            }
            let same = self.voices.iter().filter(|other| other.kind == voice.kind && other.fade.is_none()).count();
            if same >= MOST_AT_ONCE
                && let Some(oldest) = self.voices.iter_mut().find(|other| other.kind == voice.kind && other.fade.is_none())
            {
                let frames = ((FADE_SECS * rate as f32) as u32).max(1);
                oldest.fade = Some((frames, frames));
            }
            if self.voices.len() >= MOST_VOICES {
                self.voices.remove(0);
            }
            let waited = waited.as_micros().min(u128::from(u32::MAX)) as u32;
            self.mixer.taken.fetch_add(1, Ordering::Relaxed);
            self.mixer.waited.fetch_add(u64::from(waited), Ordering::Relaxed);
            self.mixer.worst.fetch_max(waited, Ordering::Relaxed);
            self.voices.push(voice);
        }
    }

    /// How many voices are sounding.
    #[cfg(test)]
    fn sounding(&self) -> usize {
        self.voices.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A sound of `frames` frames at `rate`, every sample `level`.
    fn flat(frames: usize, rate: u32, level: f32) -> Arc<Sound> {
        Arc::new(Sound::decoded(&vec![level; frames * 2], 2, rate))
    }

    fn output() -> (Arc<Mixer>, Sounding) {
        let mixer = Arc::new(Mixer::default());
        (mixer.clone(), Sounding::new(mixer))
    }

    #[test]
    fn a_sound_asked_for_is_in_the_very_next_buffer_from_its_first_sample() {
        let (mixer, mut out) = output();
        let mut buffer = [9.0f32; 16];
        // Nothing asked for: nothing. (And each asking of the device's is
        // counted, by which an output that has stopped is known.)
        assert_eq!(mixer.asked(), 0);
        out.fill(&mut buffer, 2, 48_000);
        assert_eq!(buffer, [0.0; 16]);
        assert_eq!(mixer.asked(), 1);
        // Asked for: all of the next buffer, from its first frame, as loud
        // as asked.
        mixer.start(&flat(100, 48_000, 0.5), 0, 0.5, 1.0);
        out.fill(&mut buffer, 2, 48_000);
        assert!(buffer.iter().all(|sample| (sample - 0.25).abs() < 1e-6), "{buffer:?}");
        let prompt = mixer.promptness().expect("taken up");
        assert!(prompt.taken == 1 && prompt.worst_ms < 200.0 && prompt.late == 0, "{prompt:?}");
        assert!(mixer.promptness().is_none(), "counted once");
    }

    #[test]
    fn sounds_are_summed_and_none_cuts_another_short() {
        let (mixer, mut out) = output();
        let mut buffer = [0.0f32; 8];
        // One of twelve frames; a buffer of four on, another over it.
        mixer.start(&flat(12, 48_000, 0.2), 0, 1.0, 1.0);
        out.fill(&mut buffer, 2, 48_000);
        assert!(buffer.iter().all(|sample| (sample - 0.2).abs() < 1e-6));
        mixer.start(&flat(4, 48_000, 0.1), 1, 1.0, 1.0);
        out.fill(&mut buffer, 2, 48_000);
        assert!(buffer.iter().all(|sample| (sample - 0.3).abs() < 1e-6), "{buffer:?}");
        assert_eq!(out.sounding(), 1, "the short one has played through");
        // The first plays on to its own end, and is gone.
        out.fill(&mut buffer, 2, 48_000);
        assert!(buffer.iter().all(|sample| (sample - 0.2).abs() < 1e-6));
        out.fill(&mut buffer, 2, 48_000);
        assert_eq!((buffer, out.sounding()), ([0.0; 8], 0));
        // And however many, never louder than the device can play, nor cut
        // off flat at it: bent under it.
        for _ in 0..6 {
            mixer.start(&flat(4, 48_000, 0.4), 2, 1.0, 1.0);
        }
        out.fill(&mut buffer, 2, 48_000);
        assert!(buffer.iter().all(|sample| *sample > 0.99 && *sample < 1.0), "{buffer:?}");
        // Up to the knee a sample is as it was; past it, it goes on rising,
        // more and more slowly; and the same the other way.
        assert_eq!((tame(0.3), tame(-0.7), tame(0.0)), (0.3, -0.7, 0.0));
        assert!(tame(0.8) > 0.79 && tame(0.8) < 0.8 && tame(1.0) < 0.93 && tame(1.5) > tame(1.0) && tame(40.0) <= 1.0);
        assert_eq!((tame(-1.2), tame(f32::NAN), tame(f32::INFINITY)), (-tame(1.2), 0.0, 0.0));
    }

    #[test]
    fn a_sound_is_never_begun_late_nor_gone_on_with_after_the_device_stopped_asking() {
        let (mixer, mut out) = output();
        let mut buffer = [0.0f32; 8];
        let begun = Instant::now();
        let secs = |secs: f32| begun + Duration::from_secs_f32(secs);
        // Asked for and taken up a fifth of a second on: begun, late as it
        // is. Asked for and not taken up for three tenths: not played.
        mixer.start_asked(&flat(8, 48_000, 0.4), 0, 1.0, 1.0, begun);
        out.fill_at(&mut buffer, 2, 48_000, secs(0.2));
        assert!(buffer.iter().all(|sample| *sample == 0.4));
        mixer.start_asked(&flat(8, 48_000, 0.2), 1, 1.0, 1.0, secs(0.2));
        out.fill_at(&mut buffer, 2, 48_000, secs(0.3));
        assert!(buffer.iter().all(|sample| (*sample - 0.6).abs() < 1e-6), "{buffer:?}");
        assert_eq!(out.sounding(), 1, "the first has played through");
        mixer.start_asked(&flat(8, 48_000, 0.5), 2, 1.0, 1.0, secs(0.05));
        out.fill_at(&mut buffer, 2, 48_000, secs(0.36));
        assert!(buffer.iter().all(|sample| *sample == 0.2), "the second alone, the third too late: {buffer:?}");
        assert_eq!(out.sounding(), 0);
        let prompt = mixer.promptness().expect("said");
        assert_eq!((prompt.taken, prompt.late), (2, 1));
        assert!((prompt.worst_ms - 200.0).abs() < 1.0 && (prompt.mean_ms - 150.0).abs() < 1.0, "{prompt:?}");
        // The device stops asking mid-sound, the output asleep, and asks
        // again a second on: what was sounding is over.
        mixer.start_asked(&flat(48_000, 48_000, 0.5), 3, 1.0, 1.0, secs(0.4));
        out.fill_at(&mut buffer, 2, 48_000, secs(0.4));
        assert_eq!((buffer[0], out.sounding()), (0.5, 1));
        out.fill_at(&mut buffer, 2, 48_000, secs(1.4));
        assert_eq!((buffer, out.sounding()), ([0.0; 8], 0));
    }

    #[test]
    fn more_than_so_many_of_one_fade_the_oldest_out_and_another_effect_s_are_let_be() {
        let (mixer, mut out) = output();
        let rate = 48_000;
        let mut buffer = vec![0.0f32; 2 * 480];
        let long = flat(48_000, rate, 0.01);
        mixer.start(&long, 7, 1.0, 1.0);
        for _ in 0..MOST_AT_ONCE {
            mixer.start(&long, 3, 1.0, 1.0);
            out.fill(&mut buffer, 2, rate);
        }
        assert_eq!(out.sounding(), MOST_AT_ONCE + 1);
        // One more of it: the oldest of it fades, within its few
        // thousandths of a second, and is gone; the other effect's plays on.
        mixer.start(&long, 3, 1.0, 1.0);
        out.fill(&mut buffer, 2, rate);
        assert_eq!(out.sounding(), MOST_AT_ONCE + 1, "eight of the one, and the other");
        let first = buffer[0];
        let faded = buffer[2 * (FADE_SECS * rate as f32) as usize + 2];
        assert!((first - 0.10).abs() < 1e-4 && (faded - 0.09).abs() < 1e-4, "{first} then {faded}");
        assert!(buffer.windows(4).all(|pair| pair[2] <= pair[0] + 1e-6), "it fades, it does not click");
    }

    #[test]
    fn a_sound_made_at_another_rate_or_played_at_another_pitch_takes_as_long_as_it_should() {
        // A tenth of a second made at 44.1 kHz, out at 48: a tenth of a
        // second still, 4,800 frames.
        let lasts = |sound: &Arc<Sound>, pitch: f32| {
            let (mixer, mut out) = output();
            mixer.start(sound, 0, 1.0, pitch);
            let mut buffer = vec![0.0f32; 2 * 48_000];
            out.fill(&mut buffer, 2, 48_000);
            buffer.chunks_exact(2).take_while(|frame| frame[0] != 0.0).count()
        };
        let sound = flat(4_410, 44_100, 0.5);
        assert!((sound.seconds() - 0.1).abs() < 1e-3);
        assert!((4_798..=4_801).contains(&lasts(&sound, 1.0)), "{}", lasts(&sound, 1.0));
        // A twentieth higher, a twentieth sooner over.
        let quick = lasts(&sound, 1.05);
        assert!((4_568..=4_573).contains(&quick), "{quick}");
        // To a device of one channel, both sides as one.
        let (mixer, mut out) = output();
        mixer.start(&Arc::new(Sound::decoded(&[0.2, 0.6, 0.2, 0.6], 2, 48_000)), 0, 1.0, 1.0);
        let mut mono = [0.0f32; 1];
        out.fill(&mut mono, 1, 48_000);
        assert!((mono[0] - 0.4).abs() < 1e-6);
    }

    #[test]
    fn the_quiet_at_the_head_of_a_file_is_left_out_and_a_sound_of_one_channel_is_on_both_sides() {
        // 480 frames of nothing (a hundredth of a second), then the sound.
        let mut samples = vec![0.0f32; 480];
        samples.extend([0.001, 0.5, -0.8, 0.3]);
        let sound = Sound::decoded(&samples, 1, 48_000);
        // From a thousandth of a second before the first of it that is a
        // twentieth of its loudest, the hiss before that (0.001) left out
        // with the quiet; and what is kept of the quiet comes up from
        // nothing.
        assert!((sound.lead - (481.0 - 48.0) / 48_000.0).abs() < 1e-6, "{}", sound.lead);
        assert_eq!(sound.frames.len(), samples.len() - (481 - 48));
        assert_eq!((sound.frames[0], sound.frames[48]), ([0.0, 0.0], [0.5, 0.5]));
        let rising = Sound::decoded(&[vec![0.0; 100], vec![0.01; 48], vec![1.0; 4]].concat(), 1, 48_000);
        assert_eq!(rising.frames[0], [0.0, 0.0]);
        assert!((rising.frames[24][0] - 0.005).abs() < 1e-6 && rising.frames[48] == [1.0, 1.0], "{:?}", &rising.frames[..50]);
        // One that begins at once is whole; one of nothing at all, too.
        assert_eq!(Sound::decoded(&[0.5, 0.5, 0.1, 0.1], 2, 48_000).lead, 0.0);
        assert_eq!(Sound::decoded(&[0.0; 8], 2, 48_000).frames.len(), 4);
    }
}
