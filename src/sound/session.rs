//! What an iPhone is told of the game's sound (since 2026-12-02; Hajun:
//! "the sound effects and the music too, they work perfectly on android, but
//! not on iphone - i dont hear the music or the sfx at all").
//!
//! An iPhone plays an app's sound as the app's *audio session* says, and an
//! app that says nothing has the session Apple gives it, "solo ambient":
//! silent whenever the switch on the phone's side is at silent (or Silent
//! Mode is on, where there is no switch), which is how most people carry a
//! phone, and stopping whatever else was playing as it starts. Nothing the
//! game's sound goes out by says anything: cpal 0.17's iPhone side, under
//! Bevy's audio and under the sound effects' own output (`out`), opens the
//! device and never names a category nor asks for the session. So with
//! everything else right the game was still silent on such a phone. (What
//! was wrong first was that the iPhone's app had no sounds in it at all:
//! `mobile/ios/lock_sounds.sh`.)
//!
//! So the game says, before anything of it opens the device ([`Ready`]):
//! **playback, mixed with others** ([`HEARD_ON_SILENT`]). Heard whatever the
//! switch says, as loud as the phone's volume buttons have it, and whatever
//! else is playing plays on: which is how it is on an Android phone, where
//! the game's sound is the media's and not the ringer's, and takes nobody
//! else's away. The app has no leave to play in the background, and does
//! not: put away, it is stopped as every app is, and its music is paused
//! besides (`hush`).
//!
//! **And asked for again** ([`wake`]) each time the app comes to the front,
//! and before the sound effects' output is opened again after it has
//! stopped: a call or an alarm takes the phone's sound from an app, and
//! the phone does not give it back by itself.
//!
//! Everywhere else all of this is nothing: there is no such thing to say.
//!
//! **Never run on an iPhone as this is written** (there is no Mac here, and
//! no iPhone attached): read off the bindings' own source and Apple's
//! documents, and type-checked (`mobile/ios/check_on_windows.sh`). What the
//! phone answered is in its log as the app opens, "the iPhone's sound: ..."
//! (`log.txt` in the app's Documents, which the Files app shows): ask for
//! that before guessing at a silent iPhone.
//!
//! **Not done: the music after a call.** What takes the sound stops both of
//! the app's outputs. The sound effects' is the game's own and is started
//! again (`effects::tend`); the music's is Bevy's, which keeps it to itself
//! (`bevy_audio::AudioOutput`), so after a call or an alarm the music may
//! stay silent until the app is opened afresh. Having the music go out by
//! the game's own output too would mend that.

use bevy::prelude::*;

/// Whether the game is heard with an iPhone's switch at silent: on (mine,
/// Hajun having asked for the iPhone to sound as his Android phone does,
/// which plays the game whatever its ringer is at). Off, the session is
/// "ambient", which the switch silences, as it does most iPhone games; the
/// rest is the same either way, other apps' sound playing on under the
/// game's.
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(crate) const HEARD_ON_SILENT: bool = true;

/// Put into Bevy's plugins just before its audio (`plugins`, in `lib.rs`):
/// an iPhone is told what the game's sound is before anything opens the
/// device to play, and after Bevy's log is up, so that what the phone
/// answered is in its `log.txt`.
pub(crate) struct Ready;

impl Plugin for Ready {
    fn build(&self, _app: &mut App) {
        #[cfg(target_os = "ios")]
        phone::begin();
    }
}

/// Asks an iPhone for its sound again, which costs nothing where the game
/// has it already; what the phone said, where it would not give it. Nothing
/// anywhere else.
pub(crate) fn wake() -> Result<(), String> {
    #[cfg(target_os = "ios")]
    return phone::wake();
    #[cfg(not(target_os = "ios"))]
    Ok(())
}

/// How an iPhone has the game's sound now, in a line for the log; nothing
/// to say anywhere else.
pub(crate) fn said() -> Option<String> {
    #[cfg(target_os = "ios")]
    return Some(phone::said());
    #[cfg(not(target_os = "ios"))]
    None
}

/// The iPhone's side. **Never run here**: an iPhone build is only
/// type-checked on Windows, and what this does is read off the bindings'
/// own source (`objc2-avf-audio`, the crate cpal reaches the session by)
/// and Apple's documents.
#[cfg(target_os = "ios")]
mod phone {
    use bevy::log::{info, warn};
    use objc2::rc::autoreleasepool;
    use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryAmbient, AVAudioSessionCategoryOptions, AVAudioSessionCategoryPlayback};

    /// Says what kind of sound the game's is, asks for the phone's sound,
    /// and writes down what the phone made of it. As the app's plugins are
    /// built, which is before UIKit has begun, so in a pool of its own.
    pub(super) fn begin() {
        autoreleasepool(|_| {
            // SAFETY: the app's one audio session, which is there for as
            // long as the app is and may be spoken to from any thread.
            let session = unsafe { AVAudioSession::sharedInstance() };
            // SAFETY: Apple's own names for the kinds of sound, which are
            // there for as long as the app is.
            let (category, options) = if super::HEARD_ON_SILENT {
                (unsafe { AVAudioSessionCategoryPlayback }, AVAudioSessionCategoryOptions::MixWithOthers)
            } else {
                (unsafe { AVAudioSessionCategoryAmbient }, AVAudioSessionCategoryOptions::empty())
            };
            match category {
                Some(category) => {
                    // SAFETY: one of the session's own categories, with an
                    // option that goes with it.
                    if let Err(error) = unsafe { session.setCategory_withOptions_error(category, options) } {
                        warn!(
                            "the iPhone would not have the game's sound as it was asked ({}: {error}): it is as an app's that says nothing, silent with the phone's switch at silent",
                            error.code()
                        );
                    }
                }
                None => warn!("this iPhone has no name for the game's kind of sound: it is as an app's that says nothing, silent with the phone's switch at silent"),
            }
            // SAFETY: the session's own, asked of it on the thread the app
            // began on.
            if let Err(error) = unsafe { session.setActive_error(true) } {
                warn!(
                    "the iPhone has not given the game its sound yet ({}: {error}): asked for again as the app comes to the front",
                    error.code()
                );
            }
            info!("{}", describe(&session));
        });
    }

    pub(super) fn wake() -> Result<(), String> {
        autoreleasepool(|_| {
            // SAFETY: as in `begin`.
            let session = unsafe { AVAudioSession::sharedInstance() };
            // SAFETY: as in `begin`.
            unsafe { session.setActive_error(true) }.map_err(|error| format!("{}: {error}", error.code()))
        })
    }

    pub(super) fn said() -> String {
        autoreleasepool(|_| {
            // SAFETY: as in `begin`.
            let session = unsafe { AVAudioSession::sharedInstance() };
            describe(&session)
        })
    }

    /// How the phone has the game's sound, in a line: its kind, how fast and
    /// how much at a time the phone asks for it, how loud the phone is
    /// turned, and where it comes out (the kind of thing, "Speaker", not
    /// the name of anyone's headphones).
    fn describe(session: &AVAudioSession) -> String {
        // SAFETY: the session's own answers, each read and not kept.
        unsafe {
            let outputs = session.currentRoute().outputs();
            let by: Vec<String> = (0..outputs.count()).map(|index| outputs.objectAtIndex(index).portType().to_string()).collect();
            format!(
                "the iPhone's sound: {} (options {:#x}), {:.0} Hz, {} channels, {:.1} ms at a time and {:.1} ms on its way out, the phone's volume at {:.0}%, {}, out by {}",
                session.category(),
                session.categoryOptions().bits(),
                session.sampleRate(),
                session.outputNumberOfChannels(),
                session.IOBufferDuration() * 1000.0,
                session.outputLatency() * 1000.0,
                session.outputVolume() * 100.0,
                if session.isOtherAudioPlaying() { "something else playing too" } else { "nothing else playing" },
                if by.is_empty() { "nothing".to_owned() } else { by.join(", ") },
            )
        }
    }
}
