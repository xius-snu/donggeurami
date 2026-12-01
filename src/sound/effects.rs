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
//! bridgewars"), your own alone: [`PUNCH`] at every punch thrown with a bare
//! fist, in the town and in every game (`Swung`), and [`SWORD`] at every
//! swing with a sword in your hand, Bridge Wars', Blend In's and Last
//! Stand's (`arena::Wears`; since later that evening, Hajun: "add
//! sword_swing.mp3 for when ur holding a sword and swinging, rather than
//! punch sfx"); [`COLLECT`] as what you pick up flies to you, a silver, a
//! gold, a sapphire, an amethyst, off a pad or where someone died, in
//! Bridge Wars and Last Stand (`loot::take`; "use item_collect when ur
//! collecting item like silver/gold/sapphire/amethyst"); [`STEP`] at a
//! steady beat as you walk or run, anywhere (`animate_walk`, by
//! [`step_due`]); [`FIREBALL`] at every fireball thrown, Bridge Wars' and
//! Last Stand's (`arena::Used`); and [`SPLAT`] as a bus runs you over, in
//! Bridge Wars, where buses do (`arena::squash`).
//!
//! **Not late** (Hajun, having heard them in APK 73: "for the sfx, u need to
//! start the sound a bit faster? or start the sound at a bit later? it
//! feels a bit late. also walking sfx should be consistent rhythm and faster
//! rhythm"): each effect is started in the frame it is asked for, before
//! Bevy's audio takes up what is to play (a frame later until then), and
//! from where its sound begins, past the quiet at the head of its file
//! ([`Effect::skip`]: the splat's was a sixth of a second); and your steps
//! go by a beat of their own ([`STEP_EVERY`]), not by your legs.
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
/// sound effects' bar all the way along, of how loud it was made; how far
/// its pitch (and pace with it) is thrown up or down at each play, as a
/// share (0.05: up to a twentieth either way); and how much of the head of
/// its file it plays from past, in seconds, the quiet there being before
/// its sound begins (`sound::tests::how_loud_each_piece_of_music_is` says
/// where its sound begins, a hundredth of its loudest).
pub(crate) struct Effect {
    pub(crate) file: &'static str,
    pub(crate) volume: f32,
    pub(crate) vary: f32,
    pub(crate) skip: f32,
}

/// Hajun's, in `assets/sounds/sfx/` (out of git, as the music is), each as
/// loud as goes with the music, mine (the music being -33 dBFS on average,
/// its loudest about -15): a punch, `punch.wav`, a seventh of a second as
/// loud as a file can be all through, at a quarter of itself (-12 dBFS at
/// its loudest); a step, `walking.wav`, quiet already (-15), at a little
/// over half (-20), under the music's loudest; a fireball, `fireball.wav`,
/// at a third (-10); and the splat, `splat.wav`, at a little under half
/// (-8), the loudest of them, a bus having run you over.
/// Where each begins: the punch and the sword at once; a step 16.5 ms in,
/// the fireball 1 ms, the splat 165 ms, each played from a little short of
/// that.
/// The sword's swing, `sword_swing.mp3`, quiet (-8.6 dBFS at its loudest),
/// at 0.7 (-11.7, about the punch's). A step since later that night,
/// `walking_2.mp3` (Hajun: "instead of walking.wav lets try
/// walking_2.mp3"), louder than `walking.wav` was (-8.6 at its loudest, -15
/// that), at 0.27, as loud as a step was (-20). What you pick up, `item_collect.mp3`,
/// a tenth of a second as loud as a file can be, at a fifth (-14), quieter
/// than a punch, being heard the oftenest.
pub(crate) const PUNCH: Effect = Effect {
    file: "sounds/sfx/punch.wav",
    volume: 0.25,
    vary: 0.06,
    skip: 0.0,
};
pub(crate) const SWORD: Effect = Effect {
    file: "sounds/sfx/sword_swing.mp3",
    volume: 0.7,
    vary: 0.06,
    skip: 0.0,
};
pub(crate) const COLLECT: Effect = Effect {
    file: "sounds/sfx/item_collect.mp3",
    volume: 0.2,
    vary: 0.04,
    skip: 0.0,
};
pub(crate) const STEP: Effect = Effect {
    file: "sounds/sfx/walking_2.mp3",
    volume: 0.27,
    vary: 0.06,
    skip: 0.015,
};
pub(crate) const FIREBALL: Effect = Effect {
    file: "sounds/sfx/fireball.wav",
    volume: 0.33,
    vary: 0.03,
    skip: 0.0,
};
pub(crate) const SPLAT: Effect = Effect {
    file: "sounds/sfx/splat.wav",
    volume: 0.47,
    vary: 0.0,
    skip: 0.163,
};

/// Every sound effect there is, loaded as the app opens. Each is a `const`
/// of its own here, written with a [`PlaySfx`] wherever it is to be heard.
pub(crate) const EFFECTS: &[&Effect] = &[&PUNCH, &SWORD, &COLLECT, &STEP, &FIREBALL, &SPLAT];

/// The beat your steps go by, in seconds from one to the next, walking or
/// running, however far the stick is pushed: about four a second (mine, of
/// "consistent rhythm and faster rhythm"; by the stride until then, 2.4 a
/// second at a walk with the stick all the way, fewer with it less, 3.5 at
/// Bridge Wars' run).
pub(crate) const STEP_EVERY: f32 = 0.26;

/// Whether a step of yours is heard this frame, `dt` long, `until` being
/// the time left to it: at once as you set off, and then on the beat
/// ([`STEP_EVERY`]) for as long as you are `moving`; held while you are not
/// `afoot`, in the air, to go on as you come down; and none twice in one
/// frame, however long.
pub(crate) fn step_due(until: &mut f32, dt: f32, moving: bool, afoot: bool) -> bool {
    if !moving {
        *until = 0.0;
        return false;
    }
    if !afoot {
        return false;
    }
    *until -= dt;
    if *until > 0.0 {
        return false;
    }
    *until += STEP_EVERY;
    if *until <= 0.0 {
        *until = STEP_EVERY;
    }
    true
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
    // After everything of the frame that asks for one, and before Bevy's
    // audio takes up what is to play (after the transforms, as it is):
    // heard from this frame.
    app.init_resource::<Loaded>()
        .add_systems(Startup, load)
        .add_systems(
            PostUpdate,
            (hear_what_you_do, hear_what_you_pick_up, play).chain().before(bevy::transform::TransformSystems::Propagate),
        );
}

/// Your punches and swings, and your fireballs, as they are thrown: each a
/// sound, a sword's swing with one in your hand and a punch without (your
/// steps are `animate_walk`'s to say, and a bus running you over
/// `arena::squash`'s).
fn hear_what_you_do(
    mut swung: MessageReader<crate::Swung>,
    mut used: MessageReader<crate::arena::Used>,
    me: Query<Option<&crate::arena::Wears>, With<crate::Player>>,
    mut sounds: MessageWriter<PlaySfx>,
) {
    let armed = me.single().ok().flatten().is_some_and(|wears| wears.sword > 0);
    for _ in swung.read() {
        sounds.write(PlaySfx(if armed { &SWORD } else { &PUNCH }));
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

/// What you pick up as it is taken and flies to you (`loot::take`, which
/// everything picked up goes by, in every game, online and off): one sound
/// a frame, however many fly to you in it, a pad's worth taken at once being
/// one pick-up and not a pile of them (mine); none for what flies to anyone
/// else.
fn hear_what_you_pick_up(
    taken: Query<&crate::loot::Flying, Added<crate::loot::Flying>>,
    me: Query<Entity, With<crate::Player>>,
    mut sounds: MessageWriter<PlaySfx>,
) {
    let Ok(you) = me.single() else {
        return;
    };
    if taken.iter().any(|flying| flying.to() == Some(you)) {
        sounds.write(PlaySfx(&COLLECT));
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
                PlaybackSettings {
                    start_position: (effect.skip > 0.0).then(|| std::time::Duration::from_secs_f32(effect.skip)),
                    ..PlaybackSettings::DESPAWN.with_volume(Volume::Linear(effect.volume * bar)).with_speed(speed)
                },
            ))
            .id();
        alive.push((entity, effect.file, now));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::audio::PlaybackMode;
    use bevy::ecs::message::Messages;
    use bevy::ecs::system::RunSystemOnce;

    const SWISH: Effect = Effect {
        file: "sounds/swish.wav",
        volume: 0.8,
        vary: 0.05,
        skip: 0.0,
    };
    const THUD: Effect = Effect {
        file: "sounds/thud.wav",
        volume: 1.0,
        vary: 0.0,
        skip: 0.1,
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
        // Another effect meanwhile is its own again, and stops none of them;
        // played from past the quiet at its head.
        ask(&mut app, &THUD, 1);
        assert_eq!((sounding(&mut app, &SWISH).len(), sounding(&mut app, &THUD).len()), (5, 1));
        assert_eq!(sounding(&mut app, &THUD)[0].1, 1.0, "not varied");
        let world = app.world_mut();
        let starts: Vec<Option<std::time::Duration>> = world.query::<&PlaybackSettings>().iter(world).map(|settings| settings.start_position).collect();
        assert_eq!(starts.iter().filter(|start| start.is_some_and(|start| (start.as_secs_f32() - 0.1).abs() < 1e-6)).count(), 1);
        assert_eq!(starts.iter().filter(|start| start.is_none()).count(), 5);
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
    fn your_steps_go_at_once_as_you_set_off_and_then_on_a_steady_beat() {
        let frame = 1.0 / 120.0;
        let mut until = 0.0;
        // Setting off: a step at once.
        assert!(step_due(&mut until, frame, true, true));
        // Then on the beat: the same time apart, to the frame, for three
        // seconds of it, 120 frames a second or 30.
        for frame in [1.0 / 120.0, 1.0 / 30.0] {
            let (mut now, mut last, mut gaps) = (0.0f32, 0.0f32, Vec::new());
            let mut until = 0.0;
            while now < 3.0 {
                if step_due(&mut until, frame, true, true) {
                    gaps.push(now - last);
                    last = now;
                }
                now += frame;
            }
            let beats = &gaps[1..];
            assert!(beats.len() >= 10, "{} steps in three seconds", gaps.len());
            assert!(beats.iter().all(|gap| (gap - STEP_EVERY).abs() <= frame + 1e-4), "{beats:?}");
        }
        // In the air, none, and the beat held; come down, on it goes.
        let mut until = 0.1;
        assert!(!step_due(&mut until, 0.2, true, false));
        assert!((until - 0.1).abs() < 1e-6);
        assert!(step_due(&mut until, 0.15, true, true));
        // Stopped, none; set off again, a step at once.
        assert!(!step_due(&mut until, frame, false, true));
        assert!(step_due(&mut until, frame, true, true));
        // A long frame is one step, not a run of them.
        let mut until = 0.0;
        assert!(step_due(&mut until, 2.0, true, true));
        assert!(!step_due(&mut until, frame, true, true));
    }

    #[test]
    fn a_swing_with_a_sword_in_your_hand_is_the_sword_s_and_without_a_punch() {
        let heard = |sword: Option<u8>| {
            let mut world = World::new();
            world.init_resource::<Messages<crate::Swung>>();
            world.init_resource::<Messages<crate::arena::Used>>();
            world.init_resource::<Messages<PlaySfx>>();
            let you = world.spawn(crate::Player).id();
            if let Some(sword) = sword {
                world.entity_mut(you).insert(crate::arena::Wears {
                    sword,
                    shield: 0,
                    unseen: false,
                    fast: false,
                    leaping: false,
                });
            }
            world.write_message(crate::Swung {
                at: Vec2::ZERO,
                feet: 0.0,
                facing: Vec2::Y,
            });
            world.write_message(crate::arena::Used::Fireball { heading: 0.0 });
            world.run_system_once(hear_what_you_do).expect("heard");
            let mut reader = world.resource_mut::<Messages<PlaySfx>>().get_cursor();
            let messages = world.resource::<Messages<PlaySfx>>();
            reader.read(messages).map(|PlaySfx(effect)| effect.file).collect::<Vec<_>>()
        };
        assert_eq!(heard(Some(1)), [SWORD.file, FIREBALL.file]);
        assert_eq!(heard(Some(0)), [PUNCH.file, FIREBALL.file], "no sword: a bare fist");
        assert_eq!(heard(None), [PUNCH.file, FIREBALL.file], "in the town, a fist");
    }

    #[test]
    fn what_you_pick_up_is_heard_once_a_frame_and_what_others_do_not() {
        let mut world = World::new();
        world.init_resource::<Messages<PlaySfx>>();
        let you = world.spawn(crate::Player).id();
        let bot = world.spawn_empty().id();
        // (Registered once, so that what it has seen it has seen.)
        let listen = world.register_system(hear_what_you_pick_up);
        let heard = |world: &mut World| {
            world.run_system(listen).expect("heard");
            let mut messages = world.resource_mut::<Messages<PlaySfx>>();
            let files: Vec<&str> = messages.drain().map(|PlaySfx(effect)| effect.file).collect();
            files
        };
        // A pad's worth flying to you at once: one sound.
        for _ in 0..12 {
            let thing = world.spawn_empty().id();
            crate::loot::take(&mut world.commands(), thing, Some(you));
        }
        world.flush();
        assert_eq!(heard(&mut world), [COLLECT.file]);
        // Nothing new: nothing heard. One to a bot, and one to nobody: no.
        assert!(heard(&mut world).is_empty());
        for to in [Some(bot), None] {
            let thing = world.spawn_empty().id();
            crate::loot::take(&mut world.commands(), thing, to);
        }
        world.flush();
        assert!(heard(&mut world).is_empty());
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
            assert!((0.0..seconds / 2.0).contains(&effect.skip), "{} skips {} of its {seconds} s", effect.file, effect.skip);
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
