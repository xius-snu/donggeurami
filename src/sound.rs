//! What the game sounds like: its music (Hajun, 2026-10-30, "Pelican Breeze
//! - An Evening at the Bar" everywhere; off from 2026-11-02; since
//! 2026-12-01 "Cafe Bossa", Hajun: "add cafe bossa music as the background
//! music for the lobby"; since later that day "Milk Tea" first, "also add
//! the music Milk Tea, make it the default music", with "Old Bike"; and
//! since the evening the town's music and the games' apart, "overall make
//! the music a bit quieter, also only use old bike and milk tea as the music
//! option in the lobby, and use cafe bossa music for the bgm in the
//! minigames"; and Old Bike in the games after all, "actually remove cafe
//! bokka music, instead just use old bike music for the minigames").
//!
//! **In the town** (and at home) the music chosen plays, Milk Tea or Old
//! Bike ([`TRACKS`]); **in a game**, any of them, Old Bike
//! ([`GAME_MUSIC`]), on a player of its own. Each plays from its start and round again whenever it
//! ends, and waits where it was while you are where the other plays, to go
//! on from there once you are back. Both go quiet while the app is in the
//! background: a phone keeps playing what an app has going after it has
//! been put away, and the game is not drawn then.
//!
//! **Which music, and how loud, are yours** (since 2026-12-01; Hajun: "put
//! an audio panel maybe right side of controls. and put a music selector,
//! and put a music volume and a sound effects bar that u can drag from
//! 0~100%"): the settings' Audio tab (`settings`) changes [`Audio`], which
//! is kept on this device (`audio.json`) and which the music follows as it
//! changes. The sound effects' bar is kept with it ([`effects`]).
//!
//! **Sound effects**, each play a sound of its own over the music, are
//! [`effects`]'s, and go out by a way of their own, opened for as little
//! delay as the device gives (`mixer`, `out`, since 2026-12-02): the music
//! alone is Bevy's audio's.
//!
//! **On an iPhone** (since 2026-12-02; Hajun: "they work perfectly on
//! android, but not on iphone - i dont hear the music or the sfx at all"):
//! its app is built from the repository, which has the sounds only locked
//! (`mobile/ios/lock_sounds.sh`: run it after changing one, and a test here
//! says when it has not been), and the phone is told what kind of sound the
//! game's is, heard with its switch at silent ([`session`]).
//!
//! The town's buses had an engine for an evening, heard from where each bus
//! was, until Hajun had it taken out ("remove engine sound just keep music");
//! its loop went from `assets/` on 2026-12-01, with Pelican Breeze.

pub(crate) mod effects;
mod mixer;
mod out;
pub(crate) mod session;

use bevy::audio::Volume;
use bevy::prelude::*;
use bevy::window::AppLifecycle;
use serde::{Deserialize, Serialize};

use crate::Player;
use crate::island::Venue;

/// How loud the music plays with its bar all the way along, on average, in
/// dBFS, every piece alike: -33 since the evening of 2026-12-01 (Hajun:
/// "overall make the music a bit quieter"), -30 until then, which was as
/// loud as Hajun had Pelican Breeze (0.25 of its -17.9, after 0.5 was too
/// loud on 2026-10-30). Three decibels quieter is about seven tenths as
/// loud: "a bit", mine.
const LEVEL: f32 = -33.0;

/// A piece of music, under `assets/`, and how loud it was made, on average,
/// in dBFS (`tests::how_loud_each_piece_of_music_is`): what it plays at
/// follows from that ([`Track::volume`]). Its name on the screen is the
/// file's ([`Track::title`]).
pub(crate) struct Track {
    pub(crate) file: &'static str,
    average: f32,
}

/// The music there is to choose for the town, in the order the arrows go
/// through it, by name.
pub(crate) const TRACKS: &[Track] = &[
    Track {
        file: "sounds/Milk Tea.mp3",
        average: -21.43,
    },
    Track {
        file: "sounds/Old Bike.mp3",
        average: -17.32,
    },
];

/// The music in every game: Bridge Wars and its waiting room, Knock Off,
/// Blend In, Bridge Race, Last Stand, House Builder. Old Bike since the
/// night of 2026-12-01; Cafe Bossa (-15.71 dBFS on average) for an hour
/// until then, which Hajun took out of `assets/sounds/` with it.
pub(crate) const GAME_MUSIC: Track = Track {
    file: "sounds/Old Bike.mp3",
    average: -17.32,
};

/// The town's music until another is chosen (Hajun, later on 2026-12-01:
/// "make it the default music"; Cafe Bossa until then).
const FIRST: &str = "sounds/Milk Tea.mp3";

/// Every piece of music the game plays, the town's and the games', each
/// file once (Old Bike is both).
pub(crate) fn all_music() -> impl Iterator<Item = &'static Track> {
    let games: &'static Track = &GAME_MUSIC;
    TRACKS.iter().chain(std::iter::once(games).filter(|games| TRACKS.iter().all(|track| track.file != games.file)))
}

impl Track {
    /// Its name: the file's, less the folder it is in and what kind of file
    /// it is ("Milk Tea").
    pub(crate) fn title(&self) -> &'static str {
        let name = self.file.rsplit('/').next().unwrap_or(self.file);
        name.rsplit_once('.').map_or(name, |(name, _)| name)
    }

    /// How loud it plays with the music's bar all the way along, of how
    /// loud it was made: what brings it to [`LEVEL`] on average.
    fn volume(&self) -> f32 {
        10f32.powf((LEVEL - self.average) / 20.0)
    }
}

/// Whether the music plays at all: on again since 2026-12-01 (off from
/// 2026-11-02, Hajun: "just disable the music from playing temporarily").
pub(crate) const PLAYING: bool = true;

/// Whether the game makes any sound, music or effects: with none, Bevy's
/// audio is left out (`plugins`, in `lib.rs`), and nothing opens the
/// device's sound to play silence into.
pub(crate) fn any() -> bool {
    PLAYING || !effects::EFFECTS.is_empty()
}

/// Where [`Audio`] is kept, beside the profile.
const FILE: &str = "audio.json";

/// How long after the last change to [`Audio`] it is written down, in
/// seconds: a finger dragging a bar changes it every frame.
const KEEP_AFTER: f64 = 0.6;

/// What you have chosen to hear, in the settings' Audio tab: the town's
/// music (its file, [`TRACKS`]), and how far along the music's bar and the
/// sound effects' are, each from 0 to 1 (100%). Kept on this device.
#[derive(Resource, Clone, PartialEq, Debug, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Audio {
    pub(crate) track: String,
    pub(crate) music: f32,
    pub(crate) effects: f32,
}

impl Default for Audio {
    /// The town's music played first ([`FIRST`]), as loud as music plays,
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
    /// The town's music chosen; the one played first ([`FIRST`]), if what
    /// was chosen is not to be had (Cafe Bossa, chosen in APK 72, is played
    /// nowhere since).
    pub(crate) fn track(&self) -> &'static Track {
        TRACKS
            .iter()
            .find(|track| track.file == self.track)
            .or_else(|| TRACKS.iter().find(|track| track.file == FIRST))
            .unwrap_or(&TRACKS[0])
    }

    /// Chooses the town's music `by` on from the one playing (back, for
    /// under 0), round from the last to the first.
    pub(crate) fn step(&mut self, by: i32) {
        let playing = self.track().file;
        let at = TRACKS.iter().position(|track| track.file == playing).unwrap_or(0) as i32;
        let next = (at + by).rem_euclid(TRACKS.len() as i32) as usize;
        TRACKS[next].file.clone_into(&mut self.track);
    }

    /// How loud `track` plays as its bar says, of how loud its file was
    /// made.
    fn volume_of(&self, track: &Track) -> f32 {
        track.volume() * loudness(self.music)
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

/// Where a piece of music plays: the town's, or the games'.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Place {
    Town,
    Games,
}

/// Where your music is the town's: in the town, and at home; anywhere else
/// is a game's.
fn place_of(venue: Venue) -> Place {
    match venue {
        Venue::Town | Venue::Home => Place::Town,
        _ => Place::Games,
    }
}

/// A piece of music playing, which it is, and where it is heard.
#[derive(Component)]
struct Music {
    track: &'static Track,
    place: Place,
}

pub(crate) fn plugin(app: &mut App) {
    // What you chose, as it was kept: the settings' Audio tab shows it
    // whether or not anything plays.
    app.insert_resource(load().unwrap_or_default())
        .add_systems(Update, keep);
    // A copy run hidden on the desktop to be tried out (`RT_BACKGROUND`)
    // plays nothing, on the speakers of whoever is at work on the PC
    // meanwhile; and with no sound at all Bevy's audio is left out (`any`,
    // `plugins` in `lib.rs`).
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    let hidden = crate::in_the_background();
    #[cfg(any(target_os = "android", target_os = "ios"))]
    let hidden = false;
    // (But to time the sound effects in such a run, `RT_SOUND_PROBE=1`:
    // their output is opened and every one of them played at nothing.)
    let probed = hidden && std::env::var("RT_SOUND_PROBE").is_ok_and(|said| !matches!(said.trim(), "" | "0" | "off"));
    effects::plugin(app, any() && !hidden, any() && probed);
    if hidden || !PLAYING {
        return;
    }
    app.add_systems(Startup, play_music)
        .add_systems(Update, (follow, play_again, hush, say_it_plays).chain());
}

/// The town's music and the games', each played once and started over as it
/// ends rather than looped: Bevy loops a sound by keeping every sample of it
/// as it goes, 56 MB for Pelican Breeze, so it is started over instead
/// (`play_again`), from the file. Only the one where you are is heard
/// ([`hush`]).
fn play_music(audio: Res<Audio>, assets: Res<AssetServer>, mut commands: Commands) {
    spawn_music(&audio, audio.track(), Place::Town, &assets, &mut commands);
    spawn_music(&audio, &GAME_MUSIC, Place::Games, &assets, &mut commands);
}

fn spawn_music(audio: &Audio, track: &'static Track, place: Place, assets: &AssetServer, commands: &mut Commands) {
    commands.spawn((
        Name::new("Music"),
        Music { track, place },
        AudioPlayer::new(assets.load(track.file)),
        // Paused until the frame after, when where you are says which is
        // heard ([`hush`]): never both at once.
        PlaybackSettings::ONCE.with_volume(Volume::Linear(audio.volume_of(track))).paused(),
    ));
}

/// The music as you choose it: another piece for the town, chosen in the
/// settings, from its start, the one before it stopped as it goes; and as
/// loud as its bar says, as it is dragged, which each plays at again when
/// it starts over.
fn follow(
    audio: Res<Audio>,
    assets: Res<AssetServer>,
    mut music: Query<(Entity, &Music, &mut PlaybackSettings, Option<&mut AudioSink>)>,
    mut commands: Commands,
) {
    if !audio.is_changed() || audio.is_added() {
        return;
    }
    for (entity, playing, mut settings, sink) in &mut music {
        if playing.place == Place::Town && playing.track.file != audio.track().file {
            // Taken away, a sound stops: Bevy never leaves one playing
            // unowned (rodio's `Player`, dropped, is stopped).
            commands.entity(entity).despawn();
            spawn_music(&audio, audio.track(), Place::Town, &assets, &mut commands);
            continue;
        }
        let volume = Volume::Linear(audio.volume_of(playing.track));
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

/// Starts a piece over once it has ended: without its sink, Bevy plays it
/// again from the start (paused, for [`hush`] to say whether it is heard).
fn play_again(music: Query<(Entity, &AudioSink), With<Music>>, mut commands: Commands) {
    for (entity, sink) in &music {
        if sink.empty() {
            commands.entity(entity).remove::<AudioSink>();
        }
    }
}

/// Plays the music of where you are, the town's or the games', and pauses
/// the other where it is; pauses both while the app is in the background,
/// or while the music's bar is down to nothing, which then costs nothing to
/// play.
fn hush(
    mut lifecycle: MessageReader<AppLifecycle>,
    mut away: Local<bool>,
    audio: Res<Audio>,
    me: Query<&Venue, With<Player>>,
    music: Query<(&Music, &AudioSink)>,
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
    let here = me.single().map_or(Place::Town, |venue| place_of(*venue));
    for (playing, sink) in &music {
        let quiet = *away || audio.music <= 0.0 || playing.place != here;
        if sink.is_paused() != quiet {
            if quiet {
                sink.pause();
            } else {
                sink.play();
            }
        }
    }
}

/// Says in the log that a piece of music has been taken up to play, each
/// time one is (as the app opens, and as a piece starts over): a phone that
/// is silent has only its log to say how far its sound got (an iPhone's
/// `log.txt`), and a piece whose file is not in the app is never taken up.
fn say_it_plays(music: Query<&Music, Added<AudioSink>>) {
    for playing in &music {
        info!("the music is taken up to play: {} ({:?})", playing.track.title(), playing.place);
    }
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

    /// The music in `file`: how long it is, in seconds, and how loud it was
    /// made, on average, in dBFS.
    fn measure(file: &std::path::Path) -> (f32, f64) {
        let bytes = std::fs::read(file).expect("the music's file");
        let decoder = AudioSource { bytes: bytes.into() }.decoder();
        let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
        let samples: Vec<f32> = decoder.collect();
        let mean = samples.iter().map(|sample| f64::from(*sample).powi(2)).sum::<f64>() / samples.len().max(1) as f64;
        (samples.len() as f32 / f32::from(channels) / rate as f32, 10.0 * mean.log10())
    }

    #[test]
    fn every_piece_of_music_decodes_and_is_as_loud_as_its_line_says() {
        for track in all_music() {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(track.file);
            let (seconds, average) = measure(&file);
            assert!(seconds > 60.0, "{} decoded to {seconds} s", track.file);
            assert!((average - f64::from(track.average)).abs() < 0.1, "{} is {average:.2} dBFS on average", track.file);
        }
    }

    /// For a piece of music put into `assets/sounds/`, or a sound effect
    /// into `assets/sounds/sfx/`, how long it is and how loud it was made,
    /// on average, for its line on [`TRACKS`], and at its loudest:
    /// `cargo test --lib how_loud_each_piece_of_music_is -- --ignored
    /// --nocapture`.
    #[test]
    #[ignore]
    fn how_loud_each_piece_of_music_is() {
        let sounds = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("sounds");
        for folder in [sounds.clone(), sounds.join("sfx")] {
            let Ok(entries) = std::fs::read_dir(&folder) else {
                continue;
            };
            for entry in entries {
                let path = entry.expect("a file").path();
                if !path.is_file() {
                    continue;
                }
                let (seconds, average) = measure(&path);
                let bytes = std::fs::read(&path).expect("the file");
                let decoder = AudioSource { bytes: bytes.into() }.decoder();
                let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
                let samples: Vec<f32> = decoder.collect();
                let peak = samples.iter().fold(0.0f32, |most, sample| most.max(sample.abs()));
                // Where its sound begins: the first sample a hundredth of
                // its loudest (a sound effect is played from just short of
                // that, `mixer::Sound::decoded`).
                let begins = samples.iter().position(|sample| sample.abs() >= peak * 0.01).unwrap_or(0) / usize::from(channels);
                println!(
                    "{}: {seconds:.2} s, average: {average:.2}, loudest {:.2} dBFS, begins {:.1} ms in",
                    path.display(),
                    20.0 * peak.max(1e-9).log10(),
                    begins as f32 / rate as f32 * 1000.0
                );
            }
        }
    }

    /// The iPhone's app is built from the repository (Codemagic), which has
    /// the sounds only locked, `mobile/ios/sounds/`: every sound the game
    /// plays has to be locked there as it is here, or that app plays
    /// without it and says nothing. `bash mobile/ios/lock_sounds.sh` locks
    /// what has changed.
    #[test]
    fn the_sounds_locked_for_the_iphone_are_the_ones_here() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let locked = root.join("mobile").join("ios").join("sounds");
        let list = std::fs::read_to_string(locked.join("list")).expect("mobile/ios/sounds/list");
        let size = |file: String| std::fs::metadata(locked.join(file)).map_or(0, |file| file.len());
        let sounds = all_music().map(|track| track.file).chain(effects::EFFECTS.iter().map(|effect| effect.file));
        for file in sounds {
            let bytes = std::fs::read(root.join("assets").join(file)).expect("the sound's file");
            let hash: String = ring::digest::digest(&ring::digest::SHA256, &bytes).as_ref().iter().map(|byte| format!("{byte:02x}")).collect();
            assert!(
                list.lines().any(|line| line.trim_end() == format!("{hash}  {file}")),
                "{file} is not locked for the iPhone's build as it is here: run `bash mobile/ios/lock_sounds.sh`"
            );
            // Locked, it is as long as itself made up to the next sixteen
            // bytes (AES in blocks), and its own key 256 (locked to a key
            // of 2,048 bits).
            let name = &hash[..24];
            assert_eq!(size(format!("{name}.locked")), (bytes.len() as u64 / 16 + 1) * 16, "{file}: run `bash mobile/ios/lock_sounds.sh`");
            assert_eq!(size(format!("{name}.key")), 256, "{file}: run `bash mobile/ios/lock_sounds.sh`");
        }
        // And nothing is listed there twice, nor anything that is not under
        // `sounds/`, which is all the build's script will open.
        let paths: Vec<&str> = list.lines().filter_map(|line| line.trim_end().split_once("  ")).map(|(_, path)| path).collect();
        assert!(paths.iter().all(|path| path.starts_with("sounds/") && !path.contains("..")), "{paths:?}");
        let mut once = paths.clone();
        once.sort_unstable();
        once.dedup();
        assert_eq!(once.len(), paths.len(), "{paths:?}");
    }

    #[test]
    fn the_town_has_its_music_and_every_game_old_bike() {
        assert_eq!((place_of(Venue::Town), place_of(Venue::Home)), (Place::Town, Place::Town));
        for venue in [Venue::Arena(roundtown_net::ArenaMap::Town), Venue::Arena(roundtown_net::ArenaMap::Mars), Venue::BlendIn, Venue::KnockOff, Venue::BridgeRace, Venue::LastStand, Venue::Lobby, Venue::Plot(0)] {
            assert_eq!(place_of(venue), Place::Games, "{venue:?}");
        }
        assert_eq!(GAME_MUSIC.title(), "Old Bike");
        // Cafe Bossa is played nowhere; and every file is the music once.
        let files: Vec<&str> = all_music().map(|track| track.file).collect();
        assert_eq!(files, ["sounds/Milk Tea.mp3", "sounds/Old Bike.mp3"]);
    }

    #[test]
    fn the_town_s_music_is_milk_tea_or_old_bike_and_the_arrows_go_round_them() {
        let titles: Vec<&str> = TRACKS.iter().map(Track::title).collect();
        assert_eq!(titles, ["Milk Tea", "Old Bike"]);
        // Milk Tea first, until another is chosen.
        let mut audio = Audio::default();
        assert_eq!(audio.track().title(), "Milk Tea");
        audio.step(1);
        assert_eq!(audio.track().title(), "Old Bike");
        audio.step(1);
        assert_eq!(audio.track().title(), "Milk Tea");
        audio.step(-1);
        assert_eq!(audio.track().title(), "Old Bike");
        // One not to be had, Cafe Bossa chosen in APK 72, is Milk Tea, and
        // the arrows go on from it.
        audio.track = "sounds/Cafe Bossa.mp3".into();
        assert_eq!(audio.track().file, FIRST);
        audio.step(1);
        assert_eq!(audio.track().title(), "Old Bike");
    }

    #[test]
    fn every_piece_plays_three_decibels_quieter_than_it_did_and_the_bars_turn_it_down() {
        // -33 dBFS on average, every piece: Old Bike at 0.164 of itself,
        // where it was 0.23 (-30).
        for track in all_music() {
            let level = track.average + 20.0 * track.volume().log10();
            assert!((level - LEVEL).abs() < 1e-3, "{}", track.file);
        }
        assert!((GAME_MUSIC.volume() - 0.164).abs() < 0.001, "{}", GAME_MUSIC.volume());
        assert_eq!((loudness(0.0), loudness(1.0)), (0.0, 1.0));
        assert!((loudness(0.5) - 0.25).abs() < 1e-6);
        assert_eq!((loudness(-1.0), loudness(2.0)), (0.0, 1.0));
        let half = Audio {
            music: 0.5,
            ..Audio::default()
        };
        assert!((half.volume_of(&GAME_MUSIC) - 0.25 * GAME_MUSIC.volume()).abs() < 1e-6);
    }

    #[test]
    fn what_was_chosen_reads_back_and_a_file_short_of_anything_is_the_rest_as_they_begin() {
        let chosen = Audio {
            track: TRACKS[1].file.into(),
            music: 0.35,
            effects: 0.8,
        };
        let text = serde_json::to_string(&chosen).expect("written");
        assert_eq!(serde_json::from_str::<Audio>(&text).expect("read"), chosen);
        let short: Audio = serde_json::from_str(r#"{"music":0.5}"#).expect("read");
        assert_eq!((short.music, short.effects, short.track.as_str()), (0.5, 1.0, FIRST));
    }
}
