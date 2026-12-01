//! What the town sounds like: its music (Hajun, 2026-10-30, "Pelican Breeze
//! - An Evening at the Bar" everywhere; off from 2026-11-02; since
//! 2026-12-01 "Cafe Bossa", Hajun: "add cafe bossa music as the background
//! music for the lobby").
//!
//! The music plays from the start and round again whenever it ends, **in
//! the town** (and at home): in any game it waits where it was, and goes on
//! from there once you are back. It goes quiet while the app is in the
//! background too: a phone keeps playing what an app has going after it has
//! been put away, and the game is not drawn then.
//!
//! The town's buses had an engine for an evening, heard from where each bus
//! was, until Hajun had it taken out ("remove engine sound just keep music");
//! its loop went from `assets/` on 2026-12-01, with Pelican Breeze.

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use crate::Player;
use crate::island::Venue;

/// The music, under `assets/`.
pub(crate) const MUSIC: &str = "sounds/Cafe Bossa.mp3";

/// Whether the music plays at all: on again since 2026-12-01, with Cafe
/// Bossa (off from 2026-11-02, Hajun: "just disable the music from playing
/// temporarily"). Off, the game makes no sound and Bevy's audio is left out
/// (`plugins`, in `lib.rs`).
pub(crate) const PLAYING: bool = true;

/// How loud the music plays, of how loud it was made: -30 dBFS on average,
/// as loud as Hajun had Pelican Breeze (0.25 of its -17.9, after 0.5 was too
/// loud on 2026-10-30). Cafe Bossa's own is -15.7, louder: 0.19 of it.
const MUSIC_VOLUME: f32 = 0.19;

/// The music playing.
#[derive(Component)]
struct Music;

pub(crate) fn plugin(app: &mut App) {
    // With the music off the game makes no sound at all, and Bevy's audio
    // is left out with it (`main`, in `lib.rs`): no output is opened on the
    // device to play silence into. Nothing here would find anything to do.
    // Nor does a copy run hidden on the desktop to be tried out
    // (`RT_BACKGROUND`) play it, on the speakers of whoever is at work on
    // the PC meanwhile.
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if crate::in_the_background() {
        return;
    }
    if !PLAYING {
        return;
    }
    app.add_systems(Startup, play_music)
        .add_systems(Update, (play_again, hush));
}

/// Played once, not looped: Bevy loops a sound by keeping every sample of it
/// as it goes, 56 MB for this one, so the music is started over instead
/// (`play_again`), from the file.
fn play_music(assets: Res<AssetServer>, mut commands: Commands) {
    if !PLAYING {
        return;
    }
    commands.spawn((
        Name::new("Music"),
        Music,
        AudioPlayer::new(assets.load(MUSIC)),
        PlaybackSettings::ONCE.with_volume(Volume::Linear(MUSIC_VOLUME)),
    ));
}

/// Starts the music over once it has ended: without its sink, Bevy plays it
/// again from the start.
fn play_again(music: Query<(Entity, &AudioSink), With<Music>>, mut commands: Commands) {
    for (entity, sink) in &music {
        if sink.empty() {
            commands.entity(entity).remove::<AudioSink>();
        }
    }
}

/// Pauses the music while the app is in the background, or you are
/// anywhere but the town (or at home): in a game, or in House Builder's
/// lobby; and plays it again, from where it was, once you are back.
fn hush(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut away: Local<bool>,
    me: Query<&Venue, With<Player>>,
    music: Query<&AudioSink, With<Music>>,
) {
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => *away = true,
            AppLifecycle::WillResume | AppLifecycle::Running => *away = false,
            AppLifecycle::Idle => {}
        }
    }
    // (Under the opening's cover, before there is a body of yours, it is
    // the town that is coming.)
    let elsewhere = me.single().is_ok_and(|venue| !heard_in(*venue));
    let quiet = *away || elsewhere;
    for sink in &music {
        if sink.is_paused() != quiet {
            if quiet {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}

/// Whether the music is heard where you are: in the town, and at home.
fn heard_in(venue: Venue) -> bool {
    matches!(venue, Venue::Town | Venue::Home)
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::{AudioSource, Decodable, Source};

    #[test]
    fn the_music_decodes() {
        let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(MUSIC);
        let bytes = std::fs::read(&file).expect("the music's file");
        let decoder = AudioSource { bytes: bytes.into() }.decoder();
        let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
        let samples = decoder.count();
        let seconds = samples as f32 / f32::from(channels) / rate as f32;
        assert!(seconds > 180.0, "the music decoded to {seconds} s");
    }

    #[test]
    fn the_music_is_heard_in_the_town_and_at_home_and_nowhere_else() {
        assert!(heard_in(Venue::Town) && heard_in(Venue::Home));
        for venue in [Venue::Arena, Venue::BlendIn, Venue::KnockOff, Venue::BridgeRace, Venue::LastStand, Venue::Lobby, Venue::Plot(0)] {
            assert!(!heard_in(venue), "{venue:?}");
        }
    }
}
