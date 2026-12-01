//! What the town sounds like: its music (Hajun, 2026-10-30, "Pelican Breeze
//! - An Evening at the Bar" everywhere; off from 2026-11-02; since
//! 2026-12-01 "Cafe Bossa", Hajun: "add cafe bossa music as the background
//! music for the lobby"; and since later that day "Milk Tea" first, "also
//! add the music Milk Tea, make it the default music", with "Old Bike").
//!
//! The music plays from the start and round again whenever it ends, **in
//! the town** (and at home): in any game it waits where it was, and goes on
//! from there once you are back. It goes quiet while the app is in the
//! background too: a phone keeps playing what an app has going after it has
//! been put away, and the game is not drawn then.
//!
//! **Which music, and how loud, are yours** (since 2026-12-01; Hajun: "put
//! an audio panel maybe right side of controls. and put a music selector,
//! and put a music volume and a sound effects bar that u can drag from
//! 0~100%"): the settings' Audio tab (`settings`) changes [`Audio`], which
//! is kept on this device (`audio.json`) and which the music follows as it
//! changes. The sound effects' bar is kept with it for the sounds to come:
//! the music is all the game plays for now.
//!
//! The town's buses had an engine for an evening, heard from where each bus
//! was, until Hajun had it taken out ("remove engine sound just keep music");
//! its loop went from `assets/` on 2026-12-01, with Pelican Breeze.

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::Player;
use crate::island::Venue;

/// A piece of music there is to choose, under `assets/`; and how loud it
/// plays with the music's bar all the way along, of how loud it was made:
/// -30 dBFS on average, as loud as Hajun had Pelican Breeze (0.25 of its
/// -17.9, after 0.5 was too loud on 2026-10-30). Its name on the screen is
/// the file's ([`Track::title`]).
pub(crate) struct Track {
    pub(crate) file: &'static str,
    volume: f32,
}

/// Every piece of music there is, in the order the arrows go through them,
/// by name. Each one's own loudness, for its `volume`
/// (`tests::how_loud_each_piece_of_music_is`): Cafe Bossa -15.7 dBFS on
/// average, louder than Pelican Breeze, so 0.19 of it; Milk Tea -21.4, 0.37;
/// Old Bike -17.3, 0.23.
pub(crate) const TRACKS: &[Track] = &[
    Track {
        file: "sounds/Cafe Bossa.mp3",
        volume: 0.19,
    },
    Track {
        file: "sounds/Milk Tea.mp3",
        volume: 0.37,
    },
    Track {
        file: "sounds/Old Bike.mp3",
        volume: 0.23,
    },
];

/// The music played until another is chosen (Hajun, later on 2026-12-01:
/// "make it the default music"; Cafe Bossa until then).
const FIRST: &str = "sounds/Milk Tea.mp3";

impl Track {
    /// Its name: the file's, less the folder it is in and what kind of file
    /// it is ("Cafe Bossa").
    pub(crate) fn title(&self) -> &'static str {
        let name = self.file.rsplit('/').next().unwrap_or(self.file);
        name.rsplit_once('.').map_or(name, |(name, _)| name)
    }
}

/// Whether the music plays at all: on again since 2026-12-01, with Cafe
/// Bossa (off from 2026-11-02, Hajun: "just disable the music from playing
/// temporarily"). Off, the game makes no sound and Bevy's audio is left out
/// (`plugins`, in `lib.rs`).
pub(crate) const PLAYING: bool = true;

/// Where [`Audio`] is kept, beside the profile.
const FILE: &str = "audio.json";

/// How long after the last change to [`Audio`] it is written down, in
/// seconds: a finger dragging a bar changes it every frame.
const KEEP_AFTER: f64 = 0.6;

/// What you have chosen to hear, in the settings' Audio tab: which music
/// (its file, [`TRACKS`]), and how far along the music's bar and the sound
/// effects' are, each from 0 to 1 (100%). Kept on this device.
#[derive(Resource, Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Audio {
    pub(crate) track: String,
    pub(crate) music: f32,
    pub(crate) effects: f32,
}

impl Default for Audio {
    /// The music played first ([`FIRST`]), as loud as it is made to play,
    /// and the sound effects too: the bars all the way along.
    fn default() -> Self {
        Self {
            track: FIRST.to_owned(),
            music: 1.0,
            effects: 1.0,
        }
    }
}

impl Audio {
    /// The music chosen; the one played first ([`FIRST`]), if what was
    /// chosen is gone.
    pub(crate) fn track(&self) -> &'static Track {
        TRACKS
            .iter()
            .find(|track| track.file == self.track)
            .or_else(|| TRACKS.iter().find(|track| track.file == FIRST))
            .unwrap_or(&TRACKS[0])
    }

    /// Chooses the music `by` on from the one chosen (back, for under 0),
    /// round from the last to the first.
    pub(crate) fn step(&mut self, by: i32) {
        let at = TRACKS.iter().position(|track| track.file == self.track).unwrap_or(0) as i32;
        let next = (at + by).rem_euclid(TRACKS.len() as i32) as usize;
        TRACKS[next].file.clone_into(&mut self.track);
    }

    /// How loud the music plays, of how loud its file was made.
    fn music_volume(&self) -> f32 {
        self.track().volume * loudness(self.music)
    }

    /// How loud a sound effect plays, of how loud it was made: for the
    /// sounds to come.
    #[allow(dead_code)]
    pub(crate) fn effects_volume(&self) -> f32 {
        loudness(self.effects)
    }
}

/// How loud a bar `share` of the way along (0 to 1) plays, of all the way:
/// as its square, so that its middle is about half as loud to the ear (a
/// quarter, -12 dB) and not barely quieter than its end, as half would be.
/// Mine.
pub(crate) fn loudness(share: f32) -> f32 {
    share.clamp(0.0, 1.0).powi(2)
}

/// The music playing, and which it is.
#[derive(Component)]
struct Music(&'static str);

pub(crate) fn plugin(app: &mut App) {
    // What you chose, as it was kept: the settings' Audio tab shows it
    // whether or not anything plays.
    app.insert_resource(load().unwrap_or_default())
        .add_systems(Update, keep);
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
        .add_systems(Update, (follow, play_again, hush).chain());
}

/// Played once, not looped: Bevy loops a sound by keeping every sample of it
/// as it goes, 56 MB for Pelican Breeze, so the music is started over
/// instead (`play_again`), from the file.
fn play_music(audio: Res<Audio>, assets: Res<AssetServer>, mut commands: Commands) {
    spawn_music(&audio, &assets, &mut commands);
}

fn spawn_music(audio: &Audio, assets: &AssetServer, commands: &mut Commands) {
    let track = audio.track();
    commands.spawn((
        Name::new("Music"),
        Music(track.file),
        AudioPlayer::new(assets.load(track.file)),
        PlaybackSettings::ONCE.with_volume(Volume::Linear(audio.music_volume())),
    ));
}

/// The music as you choose it: another piece from its start, chosen in the
/// settings; and as loud as its bar says, as it is dragged, which it plays
/// at again when it starts over.
fn follow(
    audio: Res<Audio>,
    assets: Res<AssetServer>,
    mut music: Query<(Entity, &Music, &mut PlaybackSettings, Option<&mut AudioSink>)>,
    mut commands: Commands,
) {
    if !audio.is_changed() || audio.is_added() {
        return;
    }
    let volume = Volume::Linear(audio.music_volume());
    for (entity, playing, mut settings, sink) in &mut music {
        if playing.0 != audio.track().file {
            commands.entity(entity).despawn();
            spawn_music(&audio, &assets, &mut commands);
            continue;
        }
        if settings.volume != volume {
            settings.volume = volume;
        }
        if let Some(mut sink) = sink
            && sink.volume() != volume
        {
            sink.set_volume(volume);
        }
    }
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
/// lobby; or while its bar is down to nothing, which then costs nothing to
/// play; and plays it again, from where it was, once you are back.
fn hush(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut away: Local<bool>,
    audio: Res<Audio>,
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
    let quiet = *away || elsewhere || audio.music <= 0.0;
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

/// What was chosen, as the file has it, if there is one that reads.
fn load() -> Option<Audio> {
    let path = crate::map::data_file(FILE)?;
    let text = std::fs::read_to_string(&path).ok()?;
    match serde_json::from_str::<Audio>(&text) {
        Ok(audio) => Some(audio),
        Err(error) => {
            warn!("{} does not read ({error}): begun afresh", path.display());
            None
        }
    }
}

/// Keeps what is chosen for the next run, once it has stopped changing for
/// a moment ([`KEEP_AFTER`]): written beside the file and renamed over it,
/// as the colours painted with are.
fn keep(audio: Res<Audio>, time: Res<Time<Real>>, mut since: Local<Option<f64>>) {
    let now = time.elapsed_secs_f64();
    if audio.is_changed() && !audio.is_added() {
        *since = Some(now);
    }
    let Some(changed) = *since else {
        return;
    };
    if now - changed < KEEP_AFTER {
        return;
    }
    *since = None;
    let Some(path) = crate::map::data_file(FILE) else {
        return;
    };
    let written = path
        .parent()
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| serde_json::to_string(&*audio).map_err(std::io::Error::other))
        .and_then(|text| {
            let partial = path.with_extension("json.new");
            std::fs::write(&partial, text)?;
            std::fs::rename(&partial, &path)
        });
    if let Err(error) = written {
        warn!("could not keep the sound's settings in {}: {error}", path.display());
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::{AudioSource, Decodable, Source};

    #[test]
    fn every_piece_of_music_decodes() {
        for track in TRACKS {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(track.file);
            let bytes = std::fs::read(&file).expect("the music's file");
            let decoder = AudioSource { bytes: bytes.into() }.decoder();
            let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
            let samples = decoder.count();
            let seconds = samples as f32 / f32::from(channels) / rate as f32;
            assert!(seconds > 60.0, "{} decoded to {seconds} s", track.file);
        }
    }

    /// For a piece of music put into `assets/sounds/`, how long it is, how
    /// loud on average, and what `volume` on [`TRACKS`] plays it at -30
    /// dBFS on average, as loud as the rest: `cargo test --lib
    /// how_loud_each_piece_of_music_is -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn how_loud_each_piece_of_music_is() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("sounds");
        for entry in std::fs::read_dir(&folder).expect("assets/sounds") {
            let path = entry.expect("a file").path();
            let Ok(bytes) = std::fs::read(&path) else {
                continue;
            };
            let decoder = AudioSource { bytes: bytes.into() }.decoder();
            let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
            let samples: Vec<f32> = decoder.collect();
            let mean = samples.iter().map(|sample| f64::from(*sample).powi(2)).sum::<f64>() / samples.len().max(1) as f64;
            let average = 10.0 * mean.log10();
            let seconds = samples.len() as f32 / f32::from(channels) / rate as f32;
            println!(
                "{}: {seconds:.1} s, {average:.2} dBFS on average, volume {:.3} for -30",
                path.display(),
                10f64.powf((-30.0 - average) / 20.0)
            );
        }
    }

    #[test]
    fn the_music_is_heard_in_the_town_and_at_home_and_nowhere_else() {
        assert!(heard_in(Venue::Town) && heard_in(Venue::Home));
        for venue in [Venue::Arena, Venue::BlendIn, Venue::KnockOff, Venue::BridgeRace, Venue::LastStand, Venue::Lobby, Venue::Plot(0)] {
            assert!(!heard_in(venue), "{venue:?}");
        }
    }

    #[test]
    fn a_track_is_called_by_its_file_and_the_arrows_go_round_them_all() {
        let titles: Vec<&str> = TRACKS.iter().map(Track::title).collect();
        assert_eq!(titles, ["Cafe Bossa", "Milk Tea", "Old Bike"]);
        // Milk Tea first, until another is chosen.
        let mut audio = Audio::default();
        assert_eq!(audio.track().title(), "Milk Tea");
        // On from it, round from the last to the first.
        audio.step(1);
        assert_eq!(audio.track().title(), "Old Bike");
        audio.step(1);
        assert_eq!(audio.track().title(), "Cafe Bossa");
        audio.step(-1);
        assert_eq!(audio.track().title(), "Old Bike");
        for by in [1, -1, TRACKS.len() as i32 + 1] {
            let was = audio.track().file;
            audio.step(by);
            audio.step(-by);
            assert_eq!(audio.track().file, was);
        }
        // One that is gone is the first, Milk Tea.
        audio.track = "sounds/gone.mp3".into();
        assert_eq!(audio.track().file, FIRST);
    }

    #[test]
    fn the_bars_go_from_nothing_to_as_loud_as_the_music_is_made_to_play() {
        assert_eq!((loudness(0.0), loudness(1.0)), (0.0, 1.0));
        assert!((loudness(0.5) - 0.25).abs() < 1e-6);
        assert_eq!((loudness(-1.0), loudness(2.0)), (0.0, 1.0));
        let audio = Audio::default();
        assert!((audio.music_volume() - audio.track().volume).abs() < 1e-6);
    }

    #[test]
    fn what_was_chosen_reads_back_and_a_file_short_of_anything_is_the_rest_as_they_begin() {
        let chosen = Audio {
            track: TRACKS[0].file.into(),
            music: 0.35,
            effects: 0.8,
        };
        let text = serde_json::to_string(&chosen).expect("written");
        assert_eq!(serde_json::from_str::<Audio>(&text).expect("read"), chosen);
        let short: Audio = serde_json::from_str(r#"{"music":0.5}"#).expect("read");
        assert_eq!((short.music, short.effects, short.track.as_str()), (0.5, 1.0, FIRST));
    }
}
