//! The sound effects' own way out to the device (since 2026-12-02).
//!
//! Bevy's audio, which plays the music, opens the device for music: half a
//! tenth of a second at a time (rodio's "aim for 50ms of audio",
//! `DeviceSinkBuilder::from_device`), and on Android without asking for the
//! low delay a game's sounds want (cpal 0.17 sets no performance mode on
//! its AAudio stream, which is then the phone's ordinary, slower way out,
//! with twice that again kept in hand). A sound played through it is heard
//! a tenth of a second and more after it is asked for, whatever the game
//! does: Hajun's "it plays after a certain delay after input".
//!
//! So the effects have an output of their own, opened for as little delay
//! as the device will give:
//!
//! * **Android**: AAudio itself (`ndk::audio`, which cpal is built on), in
//!   its low latency mode, at the device's own rate (none is asked for, so
//!   that nothing is resampled on the way), two bursts in hand, which is
//!   what Google's own Oboe keeps; one more whenever it runs dry
//!   ([`Output::tend`]).
//! * **Everywhere else**: cpal, the library Bevy's audio opens its own with,
//!   asked for about five thousandths of a second at a time.
//!
//! The device asks it for sound on a thread of its own, and is given what
//! the mixer has ([`Sounding::fill`]). **Never seen on a phone as this is
//! written**: what was opened is said in the log as it opens.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use super::mixer::{Mixer, Sounding};

/// The output, open. It is kept by the thread that opened it (neither
/// library's stream may be handed to another), and closed as it is dropped.
pub(crate) struct Output {
    stream: device::Stream,
    lost: Arc<AtomicBool>,
    running: bool,
    /// What was opened, for the log.
    pub(crate) opened: String,
}

impl Output {
    /// Opens the device for what `mixer` has, and starts it.
    pub(crate) fn open(mixer: &Arc<Mixer>) -> Result<Output, String> {
        let lost = Arc::new(AtomicBool::new(false));
        let (stream, opened) = device::open(mixer, &lost)?;
        Ok(Output {
            stream,
            lost,
            running: true,
            opened,
        })
    }

    /// Whether the device has gone from under it (headphones put in or
    /// taken out, another device chosen): to be opened again.
    pub(crate) fn lost(&self) -> bool {
        self.lost.load(Ordering::Relaxed)
    }

    /// Whether it is sounding, not paused.
    pub(crate) fn running(&self) -> bool {
        self.running
    }

    /// Has it sound (`on`) or be still: still, the device asks it for
    /// nothing, and its thread sleeps.
    pub(crate) fn run(&mut self, on: bool) {
        if self.running == on {
            return;
        }
        if self.stream.run(on) {
            self.running = on;
        } else {
            // It would not: gone, as far as anyone can tell.
            self.lost.store(true, Ordering::Relaxed);
        }
    }

    /// Looked at now and then: if it has run dry since the last look, it
    /// keeps a little more in hand, and says so.
    pub(crate) fn tend(&mut self) -> Option<String> {
        self.stream.tend()
    }

    /// How long after it is given a sound the device says it plays it, in
    /// thousandths of a second, where the device says.
    pub(crate) fn delay_ms(&self) -> Option<f32> {
        self.stream.delay_ms()
    }
}

#[cfg(not(target_os = "android"))]
mod device {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
    use cpal::{BufferSize, OutputCallbackInfo, SampleFormat, StreamConfig, SupportedBufferSize};

    use super::{Mixer, Sounding};

    /// How much sound the device is asked to take at a time, in seconds:
    /// about five thousandths, where it will.
    const AT_A_TIME: f32 = 0.005;

    pub(super) struct Stream {
        stream: cpal::Stream,
        /// What the device last said of its own delay, in millionths of a
        /// second; nothing said, `u32::MAX`.
        delay: Arc<AtomicU32>,
    }

    pub(super) fn open(mixer: &Arc<Mixer>, lost: &Arc<AtomicBool>) -> Result<(Stream, String), String> {
        let device = cpal::default_host().default_output_device().ok_or("no device to play through")?;
        let supported = device.default_output_config().map_err(|error| error.to_string())?;
        let (channels, rate, format) = (supported.channels(), supported.sample_rate(), supported.sample_format());
        let wanted = ((rate as f32 * AT_A_TIME) as u32).next_power_of_two();
        let wanted = match supported.buffer_size() {
            SupportedBufferSize::Range { min, max } => wanted.clamp(*min, (*max).max(*min)),
            SupportedBufferSize::Unknown => wanted,
        };
        // So little at a time, or, should the device not have that, as it
        // likes.
        let mut failed = String::new();
        for size in [BufferSize::Fixed(wanted), BufferSize::Default] {
            let config = StreamConfig {
                channels,
                sample_rate: rate,
                buffer_size: size,
            };
            let delay = Arc::new(AtomicU32::new(u32::MAX));
            let built = build(&device, &config, format, mixer, lost, &delay).and_then(|stream| {
                stream.play().map_err(|error| error.to_string())?;
                Ok(stream)
            });
            match built {
                Ok(stream) => {
                    let opened = format!("cpal, {rate} Hz, {channels} channels, {format:?}, {size:?} frames at a time");
                    return Ok((Stream { stream, delay }, opened));
                }
                Err(error) => failed = error,
            }
        }
        Err(failed)
    }

    fn build(
        device: &cpal::Device,
        config: &StreamConfig,
        format: SampleFormat,
        mixer: &Arc<Mixer>,
        lost: &Arc<AtomicBool>,
        delay: &Arc<AtomicU32>,
    ) -> Result<cpal::Stream, String> {
        let mut sounding = Sounding::new(mixer.clone());
        let (channels, rate) = (usize::from(config.channels), config.sample_rate);
        let lost = lost.clone();
        // Run dry, it clicks and goes on; anything else, and the device is
        // gone from under it.
        let on_error = move |error: cpal::StreamError| {
            if error != cpal::StreamError::BufferUnderrun {
                lost.store(true, Ordering::Relaxed);
            }
        };
        let delay = delay.clone();
        let note = move |info: &OutputCallbackInfo| {
            let stamp = info.timestamp();
            if let Some(after) = stamp.playback.duration_since(&stamp.callback) {
                delay.store(after.as_micros().min(u128::from(u32::MAX - 1)) as u32, Ordering::Relaxed);
            }
        };
        let stream = match format {
            SampleFormat::F32 => device.build_output_stream(
                config,
                move |out: &mut [f32], info: &OutputCallbackInfo| {
                    note(info);
                    sounding.fill(out, channels, rate);
                },
                on_error,
                None,
            ),
            SampleFormat::I16 => {
                let mut mixed: Vec<f32> = Vec::new();
                device.build_output_stream(
                    config,
                    move |out: &mut [i16], info: &OutputCallbackInfo| {
                        note(info);
                        mixed.resize(out.len(), 0.0);
                        sounding.fill(&mut mixed, channels, rate);
                        for (to, from) in out.iter_mut().zip(&mixed) {
                            *to = (from * f32::from(i16::MAX)) as i16;
                        }
                    },
                    on_error,
                    None,
                )
            }
            other => return Err(format!("the device takes {other:?} samples, which nothing here makes")),
        };
        stream.map_err(|error| error.to_string())
    }

    impl Stream {
        pub(super) fn run(&self, on: bool) -> bool {
            if on { self.stream.play().is_ok() } else { self.stream.pause().is_ok() }
        }

        pub(super) fn tend(&mut self) -> Option<String> {
            None
        }

        pub(super) fn delay_ms(&self) -> Option<f32> {
            let delay = self.delay.load(Ordering::Relaxed);
            (delay != u32::MAX).then(|| delay as f32 / 1000.0)
        }
    }
}

#[cfg(target_os = "android")]
mod device {
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering};

    use ndk::audio::{
        AudioCallbackResult, AudioDirection, AudioFormat, AudioPerformanceMode, AudioSharingMode, AudioStream, AudioStreamBuilder,
    };

    use super::{Mixer, Sounding};

    /// How many bursts of sound are kept in hand at first: two, which is
    /// what Oboe keeps, the least that does not run dry on a phone that
    /// keeps its time.
    const BURSTS: i32 = 2;

    pub(super) struct Stream {
        stream: AudioStream,
        /// How many frames the device takes at a time, how many are kept in
        /// hand, and how many times it had run dry when last looked at.
        burst: i32,
        size: i32,
        ran_dry: i32,
    }

    pub(super) fn open(mixer: &Arc<Mixer>, lost: &Arc<AtomicBool>) -> Result<(Stream, String), String> {
        let mut sounding = Sounding::new(mixer.clone());
        let lost = lost.clone();
        let stream = AudioStreamBuilder::new()
            .map_err(|error| error.to_string())?
            .direction(AudioDirection::Output)
            // What cpal does not ask for: the phone's quick way out.
            .performance_mode(AudioPerformanceMode::LowLatency)
            .sharing_mode(AudioSharingMode::Shared)
            .format(AudioFormat::PCM_Float)
            .channel_count(2)
            // (No rate asked for: the device's own, with nothing resampled
            // on the way, which the quick way out wants.)
            .data_callback(Box::new(move |stream, data, frames| {
                let (channels, rate) = (stream.channel_count(), stream.sample_rate());
                if data.is_null() || frames <= 0 || channels <= 0 || rate <= 0 {
                    return AudioCallbackResult::Continue;
                }
                // SAFETY: AAudio hands the callback `frames` frames of the
                // stream's own format and channels to fill, which were asked
                // for as floats and are looked at once it is open (below).
                let out = unsafe { std::slice::from_raw_parts_mut(data.cast::<f32>(), frames as usize * channels as usize) };
                sounding.fill(out, channels as usize, rate as u32);
                AudioCallbackResult::Continue
            }))
            .error_callback(Box::new(move |_, _| lost.store(true, Ordering::Relaxed)))
            .open_stream()
            .map_err(|error| error.to_string())?;
        if stream.format() != AudioFormat::PCM_Float {
            return Err(format!("AAudio opened it as {:?}, not as floats", stream.format()));
        }
        let burst = stream.frames_per_burst().max(1);
        let size = stream.set_buffer_size_in_frames(burst * BURSTS).unwrap_or_else(|_| stream.buffer_size_in_frames());
        stream.request_start().map_err(|error| error.to_string())?;
        let rate = stream.sample_rate().max(1);
        let opened = format!(
            "AAudio, {:?}, {:?}, {rate} Hz, {} channels, {burst} frames a burst, {size} in hand of {} ({:.1} ms)",
            stream.performance_mode(),
            stream.sharing_mode(),
            stream.channel_count(),
            stream.buffer_capacity_in_frames(),
            size as f32 * 1000.0 / rate as f32,
        );
        Ok((
            Stream {
                stream,
                burst,
                size,
                ran_dry: 0,
            },
            opened,
        ))
    }

    impl Stream {
        pub(super) fn run(&self, on: bool) -> bool {
            if on { self.stream.request_start().is_ok() } else { self.stream.request_pause().is_ok() }
        }

        /// Run dry since it was last looked at: one burst more in hand, up
        /// to all the room there is (Oboe's own way with it).
        pub(super) fn tend(&mut self) -> Option<String> {
            let ran_dry = self.stream.x_run_count();
            if ran_dry <= self.ran_dry {
                return None;
            }
            self.ran_dry = ran_dry;
            let room = self.stream.buffer_capacity_in_frames();
            if self.size >= room {
                return None;
            }
            let wanted = (self.size + self.burst).min(room);
            self.size = self.stream.set_buffer_size_in_frames(wanted).unwrap_or(self.size);
            Some(format!("ran dry {ran_dry} times in all: {} frames in hand now", self.size))
        }

        pub(super) fn delay_ms(&self) -> Option<f32> {
            let rate = self.stream.sample_rate().max(1);
            Some(self.size as f32 * 1000.0 / rate as f32)
        }
    }
}
