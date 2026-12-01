//! Sound effects (since 2026-12-01; Hajun: "im gonna add sound effects like
//! for sword swing and walking. i need you to first make the system so that
//! the sound effect can be stacked on top of the music without
//! interference, and also sound effect to be repeated very fast at every
//! click like for sword so that each sword swing sound effect will just play
//! independently without pausing the previous sword swing sound effect").
//!
//! **Each play is a sound of its own**: anything writes a [`PlaySfx`], as
//! often as it likes, and each becomes a player of its own that takes itself
//! away once it has played through (`PlaybackSettings::DESPAWN`). Ten swings
//! in a second are ten sounds over each other, none cut short by the next.
//! **Over the music, not in its way**: the music is two players of its own
//! (`sound::Music`), which nothing here touches, and Bevy mixes every player
//! into what is heard; the music's bar is the music's alone, and the sound
//! effects' bar ([`super::Audio::effects`]) is theirs, as loud as its
//! square, as the music's (`loudness`).
//!
//! **The effects** (Hajun, the same evening: "use punch for when ur
//! punching/swinging sword, use splat when u get squashed by bus, use
//! walking everytime ur walking. use fireball for when u use fireball.
//! these sound effect should be used everywhere its fit not just in
//! bridgewars"), your own alone: [`PUNCH`] at every punch thrown, a fist's
//! or a sword's, in the town and in every game (`Swung`); [`STEP`] at every
//! foot coming down as you walk or run, anywhere (`animate_walk`, by
//! [`footfalls`]); [`FIREBALL`] at every fireball thrown, Bridge Wars' and
//! Last Stand's (`arena::Used`); and [`SPLAT`] as a bus runs you over, in
//! Bridge Wars, where buses do (`arena::squash`).
//!
//! Mine: each play's pitch a little up or down, by as much as its effect
//! says ([`Effect::vary`]), so that a sound heard over and over is not the
//! same twice; no more than [`MOST_AT_ONCE`] of one effect at once, the
//! oldest stopped for another, so that a finger held on a button can never
//! pile sounds up on a phone; every effect loaded as the app opens, so that
//! the first is not late; and nothing played at all with the bar at nothing,
//! nor in a copy run hidden on the desktop (`RT_BACKGROUND`).

use bevy::audio::Volume;
use bevy::prelude::*;

use super::{Audio, loudness};

/// A sound effect: its file, under `assets/`; how loud it plays with the
/// sound effects' bar all the way along, of how loud it was made; and how
/// far its pitch (and pace with it) is thrown up or down at each play, as a
/// share (0.05: up to a twentieth either way).
pub(crate) struct Effect {
    pub(crate) file: &'static str,
    pub(crate) volume: f32,
    pub(crate) vary: f32,
}

/// Hajun's, in `assets/sounds/sfx/` (out of git, as the music is), each as
/// loud as goes with the music, mine (the music being -33 dBFS on average,
/// its loudest about -15): a punch, `punch.wav`, a seventh of a second as
/// loud as a file can be all through, at a quarter of itself (-12 dBFS at
/// its loudest); a step, `walking.wav`, quiet already (-15), at a little
/// over half (-20), under the music's loudest; a fireball, `fireball.wav`,
/// at a third (-10); and the splat, `splat.wav`, at a little under half
/// (-8), the loudest of them, a bus having run you over.
pub(crate) const PUNCH: Effect = Effect {
    file: "sounds/sfx/punch.wav",
    volume: 0.25,
    vary: 0.06,
};
pub(crate) const STEP: Effect = Effect {
    file: "sounds/sfx/walking.wav",
    volume: 0.55,
    vary: 0.08,
};
pub(crate) const FIREBALL: Effect = Effect {
    file: "sounds/sfx/fireball.wav",
    volume: 0.33,
    vary: 0.03,
};
pub(crate) const SPLAT: Effect = Effect {
    file: "sounds/sfx/splat.wav",
    volume: 0.47,
    vary: 0.0,
};

/// Every sound effect there is, loaded as the app opens. Each is a `const`
/// of its own here, written with a [`PlaySfx`] wherever it is to be heard.
pub(crate) const EFFECTS: &[&Effect] = &[&PUNCH, &STEP, &FIREBALL, &SPLAT];

/// How many times a foot comes down as a stride goes from `before` to
/// `after`, in the radians the walk is posed by (`animate_walk`: a leg
/// swings as the sine of it): once at each of its furthest out and back,
/// where it is set down, a half turn apart.
pub(crate) fn footfalls(before: f32, after: f32) -> u32 {
    let down = |phase: f32| ((phase - std::f32::consts::FRAC_PI_2) / std::f32::consts::PI).floor();
    (down(after) - down(before)).max(0.0) as u32
}

/// Play this effect, once, now: written from anywhere, as often as wanted
/// (`MessageWriter<PlaySfx>`), each a sound of its own.
#[derive(Message, Clone, Copy)]
pub(crate) struct PlaySfx(pub(crate) &'static Effect);

/// The most of one effect sounding at once: another stops the oldest.
const MOST_AT_ONCE: usize = 8;

/// The effects, loaded and kept loaded, by file.
#[derive(Resource, Default)]
struct Loaded(Vec<(&'static str, Handle<AudioSource>)>);

/// A sound effect sounding: which, and when it began, in seconds of the
/// app's own clock.
#[derive(Component)]
struct Sounding {
    file: &'static str,
    began: f64,
}

/// `heard`: whether anything is to be heard at all (Bevy's audio in, and
/// not a hidden run); otherwise what is written is read by nobody.
pub(super) fn plugin(app: &mut App, heard: bool) {
    app.add_message::<PlaySfx>();
    if !heard {
        return;
    }
    app.init_resource::<Loaded>()
        .add_systems(Startup, load)
        .add_systems(Update, (hear_what_you_do, play).chain());
}

/// Your punches, fists' and swords', and your fireballs, as they are
/// thrown: each a sound (your steps are `animate_walk`'s to say, and a bus
/// running you over `arena::squash`'s).
fn hear_what_you_do(
    mut swung: MessageReader<crate::Swung>,
    mut used: MessageReader<crate::arena::Used>,
    mut sounds: MessageWriter<PlaySfx>,
) {
    for _ in swung.read() {
        sounds.write(PlaySfx(&PUNCH));
    }
    for used in used.read() {
        if matches!(used, crate::arena::Used::Fireball { .. }) {
            sounds.write(PlaySfx(&FIREBALL));
        }
    }
}

fn load(assets: Res<AssetServer>, mut loaded: ResMut<Loaded>) {
    for effect in EFFECTS {
        loaded.0.push((effect.file, assets.load(effect.file)));
    }
}

/// Every effect asked for this frame, each a player of its own, as loud as
/// its bar says, its pitch thrown; with too many of it sounding already, the
/// oldest of them stopped first.
fn play(
    mut asked: MessageReader<PlaySfx>,
    audio: Res<Audio>,
    loaded: Res<Loaded>,
    assets: Option<Res<AssetServer>>,
    time: Res<Time<Real>>,
    sounding: Query<(Entity, &Sounding)>,
    mut commands: Commands,
) {
    let bar = loudness(audio.effects);
    if bar <= 0.0 {
        asked.clear();
        return;
    }
    let now = time.elapsed_secs_f64();
    let mut alive: Vec<(Entity, &'static str, f64)> = sounding.iter().map(|(entity, sound)| (entity, sound.file, sound.began)).collect();
    for &PlaySfx(effect) in asked.read() {
        let handle = loaded
            .0
            .iter()
            .find(|(file, _)| *file == effect.file)
            .map(|(_, handle)| handle.clone())
            .or_else(|| assets.as_ref().map(|assets| assets.load(effect.file)));
        let Some(handle) = handle else {
            continue;
        };
        // Too many of it at once: the oldest of it stops.
        let mine: Vec<usize> = (0..alive.len()).filter(|&at| alive[at].1 == effect.file).collect();
        if mine.len() >= MOST_AT_ONCE
            && let Some(&oldest) = mine.iter().min_by(|&&a, &&b| alive[a].2.total_cmp(&alive[b].2))
        {
            commands.entity(alive[oldest].0).try_despawn();
            alive.swap_remove(oldest);
        }
        let speed = 1.0 + effect.vary * (fastrand::f32() * 2.0 - 1.0);
        let entity = commands
            .spawn((
                Name::new("Sound effect"),
                Sounding {
                    file: effect.file,
                    began: now,
                },
                AudioPlayer::new(handle),
                PlaybackSettings::DESPAWN.with_volume(Volume::Linear(effect.volume * bar)).with_speed(speed),
            ))
            .id();
        alive.push((entity, effect.file, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::PlaybackMode;

    const SWISH: Effect = Effect {
        file: "sounds/swish.wav",
        volume: 0.8,
        vary: 0.05,
    };
    const THUD: Effect = Effect {
        file: "sounds/thud.wav",
        volume: 1.0,
        vary: 0.0,
    };

    fn app(effects: f32) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(Audio {
                effects,
                ..Audio::default()
            })
            .insert_resource(Loaded(vec![(SWISH.file, Handle::default()), (THUD.file, Handle::default())]))
            .add_message::<PlaySfx>()
            .add_systems(Update, play);
        app
    }

    fn ask(app: &mut App, effect: &'static Effect, times: usize) {
        for _ in 0..times {
            app.world_mut().write_message(PlaySfx(effect));
        }
        app.update();
    }

    fn sounding(app: &mut App, effect: &Effect) -> Vec<(f32, f32, PlaybackMode)> {
        let world = app.world_mut();
        let mut found = world.query::<(&Sounding, &PlaybackSettings)>();
        found
            .iter(world)
            .filter(|(sound, _)| sound.file == effect.file)
            .map(|(_, settings)| {
                let Volume::Linear(volume) = settings.volume else {
                    panic!("as loud as a share of it");
                };
                (volume, settings.speed, settings.mode)
            })
            .collect()
    }

    #[test]
    fn every_swing_is_a_sound_of_its_own_and_none_cuts_another_short() {
        let mut app = app(1.0);
        // Three swings in a frame, and two the next: five sounds, each its
        // own player, which takes itself away once it has played.
        ask(&mut app, &SWISH, 3);
        ask(&mut app, &SWISH, 2);
        let sounds = sounding(&mut app, &SWISH);
        assert_eq!(sounds.len(), 5);
        for (volume, speed, mode) in sounds {
            assert!((volume - SWISH.volume).abs() < 1e-6);
            assert!((speed - 1.0).abs() <= SWISH.vary + 1e-6);
            assert!(matches!(mode, PlaybackMode::Despawn));
        }
        // Another effect meanwhile is its own again, and stops none of them.
        ask(&mut app, &THUD, 1);
        assert_eq!((sounding(&mut app, &SWISH).len(), sounding(&mut app, &THUD).len()), (5, 1));
        assert_eq!(sounding(&mut app, &THUD)[0].1, 1.0, "not varied");
    }

    #[test]
    fn a_finger_held_down_piles_up_no_more_than_so_many_of_one_the_newest_kept() {
        let mut app = app(1.0);
        ask(&mut app, &THUD, 1);
        // Twenty swings, a frame apart, each begun at that frame's time.
        let mut begun = Vec::new();
        for _ in 0..20 {
            ask(&mut app, &SWISH, 1);
            begun.push(app.world().resource::<Time<Real>>().elapsed_secs_f64());
        }
        assert!(begun.windows(2).all(|two| two[0] < two[1]), "a frame apart, each its own time");
        assert_eq!(sounding(&mut app, &SWISH).len(), MOST_AT_ONCE);
        assert_eq!(sounding(&mut app, &THUD).len(), 1, "another effect's is its own");
        // The ones kept are the newest: the last so many begun.
        let world = app.world_mut();
        let mut kept: Vec<f64> = world.query::<&Sounding>().iter(world).filter(|sound| sound.file == SWISH.file).map(|sound| sound.began).collect();
        kept.sort_by(f64::total_cmp);
        assert_eq!(kept, begun[begun.len() - MOST_AT_ONCE..]);
    }

    #[test]
    fn a_foot_comes_down_twice_a_stride_at_its_furthest_out_and_back() {
        use std::f32::consts::{FRAC_PI_2, PI};
        // From standing, a quarter of a stride is the first foot down.
        assert_eq!(footfalls(0.0, FRAC_PI_2 - 0.01), 0);
        assert_eq!(footfalls(0.0, FRAC_PI_2 + 0.01), 1);
        // A whole stride, two; and a frame never sets one down twice.
        assert_eq!(footfalls(0.3, 0.3 + 2.0 * PI), 2);
        let mut phase = 0.0;
        let mut steps = 0;
        for _ in 0..1000 {
            let next = phase + 0.05;
            steps += footfalls(phase, next);
            phase = next;
        }
        assert_eq!(steps, ((phase - FRAC_PI_2) / PI).floor() as u32 + 1);
        // Standing still, none.
        assert_eq!(footfalls(1.0, 1.0), 0);
    }

    #[test]
    fn every_effect_decodes_short_and_is_on_the_list() {
        use bevy::audio::{Decodable, Source};
        for effect in EFFECTS {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(effect.file);
            let bytes = std::fs::read(&file).expect("the effect's file");
            let decoder = AudioSource { bytes: bytes.into() }.decoder();
            let (channels, rate) = (decoder.channels().get(), decoder.sample_rate().get());
            let seconds = decoder.count() as f32 / f32::from(channels) / rate as f32;
            assert!((0.05..3.0).contains(&seconds), "{} is {seconds} s", effect.file);
            assert!(effect.volume > 0.0 && effect.volume <= 1.0 && effect.vary < 0.2);
        }
    }

    #[test]
    fn the_sound_effects_bar_sets_how_loud_and_at_nothing_none_plays() {
        let mut half = app(0.5);
        ask(&mut half, &THUD, 1);
        assert!((sounding(&mut half, &THUD)[0].0 - 0.25).abs() < 1e-6, "half way along is a quarter");
        let mut none = app(0.0);
        ask(&mut none, &SWISH, 4);
        assert!(sounding(&mut none, &SWISH).is_empty());
    }
}
