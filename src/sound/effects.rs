//! Sound effects (since 2026-12-01; Hajun: "im gonna add sound effects like
//! for sword swing and walking. i need you to first make the system so that
//! the sound effect can be stacked on top of the music without
//! interference, and also sound effect to be repeated very fast at every
//! click like for sword so that each sword swing sound effect will just play
//! independently without pausing the previous sword swing sound effect").
//!
//! **Heard the moment it is asked for** (since 2026-12-02; Hajun: "make the
//! sound system more robust - all the sounds seem very slightly delayed
//! compared to when i want them started - it need to be exact timing and
//! instant ... the sfx that related to ur punchinig/fireball they all have
//! delay compared to the input ... make that instant"). [`play`] is called
//! where the thing happens, in the system that makes it happen, and hands
//! the effect's samples, decoded as the app opened, straight to the effects'
//! own output (`mixer`, `out`), which the device asks for sound every few
//! thousandths of a second. Until then each play was a `PlaySfx` message,
//! read at the end of the frame, made an entity of, taken up by Bevy's audio
//! after that, decoded from its file again, and played through the music's
//! output, which keeps a tenth of a second and more in hand (`out` says
//! why): late by all of that. What is left is the device's own.
//!
//! **Each play is a sound of its own** over the music, which is Bevy's own
//! players on another output and is not touched: ten swings in a second are
//! ten sounds over each other, none cut short by the next. The sound
//! effects' bar ([`super::Audio::effects`]) is how loud, as its square, as
//! the music's (`loudness`).
//!
//! **The effects** (Hajun, 2026-12-01: "use punch for when ur
//! punching/swinging sword, use splat when u get squashed by bus, use
//! walking everytime ur walking. use fireball for when u use fireball.
//! these sound effect should be used everywhere its fit not just in
//! bridgewars"), your own alone: [`PUNCH`] at every punch thrown with a bare
//! fist and [`SWORD`] at every swing with a sword in your hand ("add
//! sword_swing.mp3 for when ur holding a sword and swinging, rather than
//! punch sfx"), in the town and in every game (`start_punch`, as the
//! button goes down); [`COLLECT`] as what you pick up flies to you ("use
//! item_collect when ur collecting item like silver/gold/sapphire/amethyst";
//! `loot::take`); [`FIREBALL`] as a fireball leaves your hand, Bridge Wars'
//! and Last Stand's (`utility::throw`); [`SPLAT`] as a bus runs you over
//! (`arena::squash`); and [`STEP`] as each foot of yours comes down
//! ([`Steps`]).
//!
//! **Your steps are your legs'** (since 2026-12-02; Hajun: "i want the
//! footstep sound effect to match exactly with the footstep animation. so
//! that each foot cycle peak(?) swing is the time when the footstep is
//! played ... no matter what speed u walking. also when ur jump running, it
//! should play the sfx each time u touch the floor - right now jump walknig
//! barely produces any sfx"): one as your stride comes to each of its
//! furthest, a leg all the way forward and the other all the way back,
//! which is where a foot is set down ([`footfalls`], off the very number the
//! legs are posed by, `WalkCycle::phase`); and one each time you come down
//! out of the air (`PlayerJump::touch_down`), which hopping along is every
//! hop, off again before your feet have settled or not. For a day they went
//! by a beat of their own, a quarter of a second, which was no pace your
//! legs had, and none at all was heard in the air, which hopping along you
//! never left as that told it.
//!
//! **An output that has stopped is not played into** (since 2026-12-02, with
//! the iPhone's sound, `session`; mine): one that runs is asked for sound by
//! the device every few thousandths of a second, so one that has gone a
//! second unasked has been stopped from outside, as an iPhone stops an app's
//! for a call or an alarm and does not start it again ([`Pulse`]). It is
//! opened again, and until the device asks the new one the effects go by
//! Bevy's audio, late and heard, where they would have gone unheard into
//! nothing.
//!
//! Mine: each play's pitch a little up or down, by as much as its effect
//! says ([`Effect::vary`]), so that a sound heard over and over is not the
//! same twice; no more than eight of one effect at once, the oldest faded
//! out for another (`mixer::MOST_AT_ONCE`); the quiet at the head of a file
//! left out (`mixer::Sound::decoded`); nothing played at all with the bar at
//! nothing, the output then asleep; and none in a copy run hidden on the
//! desktop (`RT_BACKGROUND`), but to time it, at nothing
//! (`RT_SOUND_PROBE=1`).

use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use bevy::audio::{AudioSource, Decodable, Source, Volume};
use bevy::prelude::*;
use bevy::window::AppLifecycle;

use super::mixer::{Mixer, Sound};
use super::out::Output;
use super::{Audio, loudness, session};
use crate::Player;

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
/// its loudest about -15; `sound::tests::how_loud_each_piece_of_music_is`
/// measures a file): a punch, `punch.wav`, a seventh of a second as loud as
/// a file can be all through, at a quarter of itself (-12 dBFS at its
/// loudest); the sword's swing, `sword_swing.mp3`, quiet (-8.6 at its
/// loudest), at 0.7 (-11.7, about the punch's); what you pick up,
/// `item_collect.mp3`, a tenth of a second as loud as a file can be, at a
/// fifth (-14), being heard the oftenest; a step, `walking_2.mp3` (-8.6 at
/// its loudest), at 0.27 (-20), under the music's loudest; a fireball,
/// `fireball.wav`, at a third (-10); and the splat, `splat.wav`, at a
/// little under half (-8), the loudest of them, a bus having run you over.
pub(crate) static PUNCH: Effect = Effect {
    file: "sounds/sfx/punch.wav",
    volume: 0.25,
    vary: 0.06,
};
pub(crate) static SWORD: Effect = Effect {
    file: "sounds/sfx/sword_swing.mp3",
    volume: 0.7,
    vary: 0.06,
};
pub(crate) static COLLECT: Effect = Effect {
    file: "sounds/sfx/item_collect.mp3",
    volume: 0.2,
    vary: 0.04,
};
pub(crate) static STEP: Effect = Effect {
    file: "sounds/sfx/walking_2.mp3",
    volume: 0.27,
    vary: 0.06,
};
pub(crate) static FIREBALL: Effect = Effect {
    file: "sounds/sfx/fireball.wav",
    volume: 0.33,
    vary: 0.03,
};
pub(crate) static SPLAT: Effect = Effect {
    file: "sounds/sfx/splat.wav",
    volume: 0.47,
    vary: 0.0,
};

/// Every sound effect there is, decoded as the app opens.
pub(crate) static EFFECTS: [&Effect; 6] = [&PUNCH, &SWORD, &COLLECT, &STEP, &FIREBALL, &SPLAT];

/// Whether the effects have their own output (`out`): off, every one goes
/// through Bevy's audio, the music's output, as they all did until
/// 2026-12-02, a tenth of a second and more late.
pub(crate) const STRAIGHT_OUT: bool = true;

/// How long you have to have been off the ground for coming down to be
/// heard, in seconds: a jump is seven tenths of one, a step down off a kerb
/// a tenth; the ground dipping under a walk is no landing.
const LANDED_AFTER: f32 = 0.09;

/// The least time from one step heard to the next, in seconds: a foot set
/// down the moment after you landed is the landing, heard once. Under the
/// quickest stride there is (a run with a speed potion, a step every 0.12
/// s).
const STEP_GAP: f32 = 0.085;

/// How long an output that runs may go without the device asking it for
/// sound before it is taken for stopped, in seconds: it is asked every few
/// thousandths of one.
const STALLED_AFTER: f64 = 1.0;

/// Whether the device goes on asking the effects' output for sound: how many
/// times it had asked when last looked at (`Mixer::asked`), when that last
/// moved or the output was last set going, in seconds of the app's clock,
/// and how many times in a row the output has been found stopped and opened
/// again without the device asking it for anything since.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) struct Pulse {
    asked: u32,
    since: f64,
    stalls: u32,
}

impl Pulse {
    /// Looked at each frame, at `now`: `running`, whether the output is
    /// open, awake and not known to be gone, and `was`, whether it was at
    /// the last look; `asked`, how many times the device has asked for sound
    /// in all. Whether it has stopped: run all of [`STALLED_AFTER`] and not
    /// been asked once, which is said once for each such stretch.
    ///
    /// An output asleep is not asked, and is nothing wrong; nor is one only
    /// now set going found stopped for however long the app was put away
    /// before.
    pub(crate) fn stopped(&mut self, now: f64, was: bool, running: bool, asked: u32) -> bool {
        let moved = asked != self.asked;
        if running && moved {
            self.stalls = 0;
        }
        if !running || !was || moved {
            self.asked = asked;
            self.since = now;
            return false;
        }
        if now - self.since < STALLED_AFTER {
            return false;
        }
        self.stalls += 1;
        self.since = now;
        true
    }

    /// Whether what is played may be handed to the output: not while one
    /// opened in place of a stopped one has yet to be asked for anything.
    pub(crate) fn sounding(&self) -> bool {
        self.stalls == 0
    }

    /// How long to leave it before opening the output again, in seconds,
    /// having found it stopped: at once the first time, then every two
    /// seconds, and after five of those every half minute, for as long as
    /// it takes (a call may be a long one).
    pub(crate) fn wait(&self) -> f64 {
        match self.stalls {
            0 | 1 => 0.0,
            2..=6 => 2.0,
            _ => 30.0,
        }
    }
}

/// What [`play`] goes by, the whole app's: the mixer the effects' output
/// plays; each effect's sound, once it is decoded, in [`EFFECTS`]' order;
/// how loud the bar has them, as a share (its bits); whether the output is
/// open and sounding; whether everything is played at nothing, to time it
/// unheard; and what could not go straight out and waits for Bevy's audio.
struct Shared {
    mixer: Arc<Mixer>,
    bank: Vec<OnceLock<Arc<Sound>>>,
    level: AtomicU32,
    live: AtomicBool,
    unheard: bool,
    late: Mutex<Vec<&'static Effect>>,
}

static SHARED: OnceLock<Shared> = OnceLock::new();

/// What was played on this thread, by file: for tests to look at.
#[cfg(test)]
thread_local! {
    static PLAYED: std::cell::RefCell<Vec<&'static str>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Plays `effect`, once, now: called from anywhere, as often as wanted, each
/// a sound of its own, heard from the next time the device asks for sound.
/// (With no sound at all, a hidden run or a test, nothing; nor before its
/// file is read, under the opening's cover, or without its file at all.)
pub(crate) fn play(effect: &'static Effect) {
    #[cfg(test)]
    PLAYED.with(|played| played.borrow_mut().push(effect.file));
    let Some(shared) = SHARED.get() else {
        return;
    };
    let level = f32::from_bits(shared.level.load(Ordering::Relaxed));
    if level <= 0.0 {
        return;
    }
    let Some((index, sound)) = EFFECTS
        .iter()
        .position(|other| other.file == effect.file)
        .and_then(|index| shared.bank.get(index)?.get().map(|sound| (index, sound)))
    else {
        return;
    };
    if shared.unheard {
        info!("sound effect asked for: {}", effect.file);
    }
    if shared.live.load(Ordering::Relaxed) {
        let pitch = 1.0 + effect.vary * (fastrand::f32() * 2.0 - 1.0);
        let gain = if shared.unheard { 0.0 } else { effect.volume * level };
        shared.mixer.start(sound, index as u16, gain, pitch);
    } else if let Ok(mut late) = shared.late.lock() {
        // No output of their own (it would not open, or is off,
        // `STRAIGHT_OUT`): through Bevy's, at the end of the frame
        // ([`play_late`]).
        late.push(effect);
    }
}

/// Which sound a swing of yours is: the sword's with one in your hand, a
/// punch with a bare fist.
pub(crate) fn swing(armed: bool) -> &'static Effect {
    if armed { &SWORD } else { &PUNCH }
}

/// How many times a foot comes down as a stride goes from `before` to
/// `after`, in the radians the legs are posed by (`animate_walk`: each
/// swings as the sine of it): once at each of its furthest, forward and
/// back, a half turn apart, which is where the forward foot is set down.
pub(crate) fn footfalls(before: f32, after: f32) -> u32 {
    let down = |phase: f32| ((phase - std::f32::consts::FRAC_PI_2) / std::f32::consts::PI).floor();
    (down(after) - down(before)).max(0.0) as u32
}

/// Your steps, as they are heard: where your stride was a frame ago, how
/// long since the last step heard, in seconds, and how many times you had
/// come down out of the air when last looked at.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) struct Steps {
    phase: f32,
    since: f32,
    landings: Option<u32>,
}

impl Default for Steps {
    fn default() -> Self {
        Self {
            phase: 0.0,
            since: STEP_GAP,
            landings: None,
        }
    }
}

impl Steps {
    /// Whether a step of yours is heard this frame, `dt` long: your stride
    /// now at `phase`, walking (`moving`) or not; `aloft` seconds off the
    /// ground (none, standing on it); `landed`, how many times you have
    /// come down out of the air and how long you had been up the last time
    /// (`PlayerJump`); `riding` in your car, where nothing is.
    ///
    /// Coming down is heard, having been up a moment ([`LANDED_AFTER`]);
    /// and a foot set down, on the ground and walking, as the stride comes
    /// to one of its furthest ([`footfalls`]), but not on the heels of
    /// another step ([`STEP_GAP`]). One a frame, however long the frame.
    pub(crate) fn heard(&mut self, dt: f32, phase: f32, moving: bool, aloft: f32, landed: (u32, f32), riding: bool) -> bool {
        let was = std::mem::replace(&mut self.phase, phase);
        let (landings, up_for) = landed;
        // (The first look counts nothing: a body is new, not come down.)
        let down = self.landings.replace(landings).is_some_and(|seen| seen != landings);
        if self.since < STEP_GAP {
            self.since += dt;
        }
        if riding {
            return false;
        }
        let came_down = down && up_for >= LANDED_AFTER;
        let set_down = moving && aloft <= 0.0 && footfalls(was, phase) > 0;
        let step = (came_down || set_down) && self.since >= STEP_GAP;
        if step {
            self.since = 0.0;
        }
        step
    }
}

/// The effects' files, loaded and kept loaded, in [`EFFECTS`]' order.
#[derive(Resource, Default)]
struct Loaded(Vec<Handle<AudioSource>>);

/// The effects' output, and how it is kept: when it was last tried for, in
/// seconds of the app's clock, and how often in a row it would not open;
/// whether the app is put away, and whether it has come to the front at all
/// yet; when how prompt it is was last said; whether the output was running
/// at the last look, and whether the device goes on asking it for sound
/// ([`Pulse`]); and whether an iPhone last asked for its sound would not
/// give it (`session::wake`).
#[derive(Default)]
struct Device {
    out: Option<Output>,
    try_at: f64,
    refused: u32,
    away: bool,
    fronted: bool,
    said_at: f64,
    ran: bool,
    pulse: Pulse,
    kept_from: bool,
}

/// `heard`: whether effects are played at all (there is sound, and this is
/// not a hidden run). `unheard`: all the same in a hidden run, at nothing,
/// to time them (`RT_SOUND_PROBE`). Never in a test, which has no business
/// with the PC's speakers.
pub(super) fn plugin(app: &mut App, heard: bool, unheard: bool) {
    if !(heard || unheard) || cfg!(test) {
        return;
    }
    let _ = SHARED.set(Shared {
        mixer: Arc::new(Mixer::default()),
        bank: EFFECTS.iter().map(|_| OnceLock::new()).collect(),
        level: AtomicU32::new(1.0f32.to_bits()),
        live: AtomicBool::new(false),
        unheard,
        late: Mutex::new(Vec::new()),
    });
    // The output is kept by the thread that opens it, which is this one, the
    // game's own: neither library's stream may go to another.
    app.init_resource::<Loaded>()
        .insert_non_send(Device::default())
        .add_systems(Startup, load)
        .add_systems(Update, hear_your_steps.after(crate::animate_walk))
        // What is left to Bevy's audio is made before it takes up what is
        // to play (after the transforms): heard from this frame.
        .add_systems(
            PostUpdate,
            (decode, tend, hear_what_you_pick_up, play_late).chain().before(bevy::transform::TransformSystems::Propagate),
        );
}

fn load(assets: Res<AssetServer>, mut loaded: ResMut<Loaded>) {
    loaded.0 = EFFECTS.iter().map(|effect| assets.load(effect.file)).collect();
}

/// Decodes each effect as its file has loaded, once, into the samples the
/// output plays (`mixer::Sound`): a second and a half of sound at the most,
/// done under the opening's cover.
fn decode(loaded: Res<Loaded>, sources: Res<Assets<AudioSource>>, time: Res<Time<Real>>, mut done: Local<bool>) {
    let Some(shared) = SHARED.get().filter(|_| !*done) else {
        return;
    };
    let mut all = true;
    for (index, handle) in loaded.0.iter().enumerate() {
        let Some(slot) = shared.bank.get(index).filter(|slot| slot.get().is_none()) else {
            continue;
        };
        let Some(source) = sources.get(handle) else {
            all = false;
            continue;
        };
        let decoder = source.decoder();
        let (channels, rate) = (usize::from(decoder.channels().get()), decoder.sample_rate().get());
        let samples: Vec<f32> = decoder.collect();
        let sound = Sound::decoded(&samples, channels, rate);
        debug!(
            "{}: {:.2} s of sound, {:.0} ms of quiet at its head left out",
            EFFECTS[index].file,
            sound.seconds(),
            sound.lead * 1000.0
        );
        let _ = slot.set(Arc::new(sound));
    }
    // (A file that is not there never loads: not looked for for ever.)
    *done = all || time.elapsed_secs() > 60.0;
}

/// Asks an iPhone for its sound again (`session::wake`; nothing anywhere
/// else), and says so in the log where it will not give it: once, for as
/// long as it goes on not giving it (`kept_from`, whoever asks keeps).
fn wake(kept_from: &mut bool) {
    match session::wake() {
        Ok(()) => *kept_from = false,
        Err(error) => {
            if !std::mem::replace(kept_from, true) {
                warn!("the iPhone will not give the game its sound back ({error}): asked again as the sound effects' output is tried again");
            }
        }
    }
}

/// Keeps the effects' output: opened as the app opens, and again whenever
/// the device goes from under it (tried once a second, then every five) or
/// stops asking it for sound ([`Pulse`]); asleep while the app is put away
/// or the bar is at nothing; and as loud as the bar says. Now and then, how
/// prompt it has been.
fn tend(mut device: NonSendMut<Device>, mut lifecycle: MessageReader<AppLifecycle>, audio: Res<Audio>, time: Res<Time<Real>>) {
    let Some(shared) = SHARED.get() else {
        return;
    };
    let now = time.elapsed_secs_f64();
    for event in lifecycle.read() {
        match event {
            AppLifecycle::WillSuspend | AppLifecycle::Suspended => device.away = true,
            AppLifecycle::WillResume | AppLifecycle::Running => {
                // Come to the front, the first time or again: an iPhone is
                // asked for its sound before the output is set going below
                // (a call or an alarm may have had it meanwhile), and an
                // output waiting to be tried again is tried now.
                if device.away || !device.fronted {
                    wake(&mut device.kept_from);
                    device.try_at = device.try_at.min(now);
                }
                device.away = false;
                device.fronted = true;
            }
            AppLifecycle::Idle => {}
        }
    }
    if audio.is_changed() {
        shared.level.store(loudness(audio.effects).to_bits(), Ordering::Relaxed);
    }
    if device.out.as_ref().is_some_and(Output::lost) {
        warn!("the sound effects' output has gone from under them: opening it again");
        device.out = None;
        device.try_at = now;
    }
    let wanted = STRAIGHT_OUT && !device.away && audio.effects > 0.0;
    if device.out.is_none() && wanted && now >= device.try_at {
        // (After one that would not open, or stopped: an iPhone asked for
        // its sound again first.)
        if device.refused > 0 || !device.pulse.sounding() {
            wake(&mut device.kept_from);
        }
        match Output::open(&shared.mixer) {
            Ok(out) => {
                // (Said each time but in a long run of outputs that stop,
                // one after another: twice a minute would fill the log.)
                if device.pulse.wait() < 30.0 {
                    info!("the sound effects play straight out: {}", out.opened);
                    if let Some(phone) = session::said() {
                        info!("{phone}");
                    }
                }
                device.out = Some(out);
                device.refused = 0;
            }
            Err(error) => {
                if device.refused == 0 {
                    warn!("the sound effects have no output of their own ({error}): they play through the music's, late");
                }
                device.refused += 1;
                device.try_at = now + if device.refused < 5 { 1.0 } else { 5.0 };
            }
        }
    }
    if let Some(out) = &mut device.out {
        out.run(wanted);
        if let Some(what) = out.tend() {
            info!("the sound effects' output {what}");
        }
    }
    // Running, is it asked for sound? One that is not has been stopped from
    // outside: let go of, and another opened in its place.
    let running = device.out.as_ref().is_some_and(|out| out.running() && !out.lost());
    let was = std::mem::replace(&mut device.ran, running);
    let unsure = !device.pulse.sounding();
    if device.pulse.stopped(now, was, running, shared.mixer.asked()) {
        if !unsure {
            warn!("the device has stopped asking the sound effects' output for sound: opening another, and the effects through the music's until it is asked");
        }
        device.out = None;
        device.ran = false;
        device.try_at = now + device.pulse.wait();
    } else if unsure && device.pulse.sounding() {
        info!("the device asks the sound effects' output for sound again");
    }
    let live = device.ran && device.pulse.sounding();
    if shared.live.load(Ordering::Relaxed) != live {
        shared.live.store(live, Ordering::Relaxed);
    }
    // How prompt: every few seconds in which anything was played.
    if now - device.said_at >= 5.0 {
        device.said_at = now;
        if let Some(prompt) = shared.mixer.promptness() {
            let delay = device.out.as_ref().and_then(Output::delay_ms);
            let said = format!(
                "{} sound effects taken up {:.1} ms after they were asked for, {:.1} at the worst, {} too late to play; the device {}",
                prompt.taken,
                prompt.mean_ms,
                prompt.worst_ms,
                prompt.late,
                delay.map_or("does not say how far ahead it is given them".to_owned(), |delay| format!("is given them {delay:.1} ms ahead"))
            );
            if shared.unheard || prompt.late > 0 {
                info!("{said}");
            } else {
                debug!("{said}");
            }
        }
    }
}

/// Your steps: each foot as it is set down, and each coming down out of the
/// air ([`Steps::heard`]). After the legs have been posed for the frame
/// (`animate_walk`), by the very stride they were posed by.
fn hear_your_steps(
    me: Query<(&crate::WalkCycle, &crate::PlayerJump), With<Player>>,
    driving: Res<crate::drive::Driving>,
    time: Res<Time>,
    mut steps: Local<Steps>,
) {
    let Ok((walk, jump)) = me.single() else {
        return;
    };
    let landed = (jump.landings, jump.up_for);
    if steps.heard(time.delta_secs(), walk.phase, walk.speed > 0.04, jump.aloft, landed, driving.in_a_car()) {
        play(&STEP);
    }
}

/// What you pick up as it is taken and flies to you (`loot::take`, which
/// everything picked up goes by, in every game, online and off): one sound
/// a frame, however many fly to you in it, a pad's worth taken at once being
/// one pick-up and not a pile of them (mine); none for what flies to anyone
/// else.
fn hear_what_you_pick_up(taken: Query<&crate::loot::Flying, Added<crate::loot::Flying>>, me: Query<Entity, With<Player>>) {
    let Ok(you) = me.single() else {
        return;
    };
    if taken.iter().any(|flying| flying.to() == Some(you)) {
        play(&COLLECT);
    }
}

/// What could not go straight out ([`play`]: the effects with no output of
/// their own) is played through Bevy's audio, the music's output, as every
/// effect was until 2026-12-02: a player of its own each, which takes
/// itself away once it has played; from where its sound begins.
fn play_late(audio: Res<Audio>, loaded: Res<Loaded>, mut commands: Commands) {
    let Some(shared) = SHARED.get() else {
        return;
    };
    let late = match shared.late.lock() {
        Ok(mut late) if !late.is_empty() => std::mem::take(&mut *late),
        _ => return,
    };
    let bar = loudness(audio.effects);
    if bar <= 0.0 || shared.unheard {
        return;
    }
    for effect in late {
        let Some(index) = EFFECTS.iter().position(|other| other.file == effect.file) else {
            continue;
        };
        // (Asked for only once decoded, so its file is read.)
        let (Some(handle), Some(sound)) = (loaded.0.get(index), shared.bank.get(index).and_then(OnceLock::get)) else {
            continue;
        };
        let pitch = 1.0 + effect.vary * (fastrand::f32() * 2.0 - 1.0);
        commands.spawn((
            Name::new("Sound effect"),
            AudioPlayer::new(handle.clone()),
            PlaybackSettings {
                start_position: (sound.lead > 0.0).then(|| std::time::Duration::from_secs_f32(sound.lead)),
                ..PlaybackSettings::DESPAWN.with_volume(Volume::Linear(effect.volume * bar)).with_speed(pitch)
            },
        ));
    }
}

/// What has been played on this thread since this was last asked, by file:
/// for tests, here and of whatever plays a sound.
#[cfg(test)]
pub(crate) fn played() -> Vec<&'static str> {
    PLAYED.with(|played| std::mem::take(&mut *played.borrow_mut()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;

    #[test]
    fn a_swing_with_a_sword_in_your_hand_is_the_sword_s_and_without_a_punch() {
        assert_eq!((swing(true).file, swing(false).file), (SWORD.file, PUNCH.file));
        // Asked for, each is played then, and as often as asked.
        played();
        for _ in 0..3 {
            play(swing(true));
        }
        play(&FIREBALL);
        assert_eq!(played(), [SWORD.file, SWORD.file, SWORD.file, FIREBALL.file]);
    }

    #[test]
    fn what_you_pick_up_is_heard_once_a_frame_and_what_others_do_not() {
        let mut world = World::new();
        let you = world.spawn(crate::Player).id();
        let bot = world.spawn_empty().id();
        // (Registered once, so that what it has seen it has seen.)
        let listen = world.register_system(hear_what_you_pick_up);
        played();
        // A pad's worth flying to you at once: one sound.
        for _ in 0..12 {
            let thing = world.spawn_empty().id();
            crate::loot::take(&mut world.commands(), thing, Some(you));
        }
        world.flush();
        world.run_system(listen).expect("heard");
        assert_eq!(played(), [COLLECT.file]);
        // Nothing new: nothing heard. One to a bot, and one to nobody: no.
        world.run_system(listen).expect("heard");
        for to in [Some(bot), None] {
            let thing = world.spawn_empty().id();
            crate::loot::take(&mut world.commands(), thing, to);
        }
        world.flush();
        world.run_system(listen).expect("heard");
        assert!(played().is_empty());
    }

    #[test]
    fn a_foot_comes_down_twice_a_stride_at_its_furthest_forward_and_back() {
        use std::f32::consts::{FRAC_PI_2, PI};
        // From standing, a quarter of a stride is the first foot down.
        assert_eq!(footfalls(0.0, FRAC_PI_2 - 0.01), 0);
        assert_eq!(footfalls(0.0, FRAC_PI_2 + 0.01), 1);
        // A whole stride, two; standing still, none; the stride begun again
        // from its start as you stop, none.
        assert_eq!(footfalls(0.3, 0.3 + 2.0 * PI), 2);
        assert_eq!(footfalls(1.0, 1.0), 0);
        assert_eq!(footfalls(40.0, 0.0), 0);
    }

    /// Your steps over `secs` of walking with the stride going at `pace`
    /// radians a second from standing, a frame every `frame` seconds: when
    /// each was heard, and where the stride was then.
    fn walked(pace: f32, frame: f32, secs: f32) -> Vec<(f32, f32)> {
        let mut steps = Steps::default();
        let (mut now, mut phase, mut heard) = (0.0f32, 0.0f32, Vec::new());
        while now < secs {
            now += frame;
            phase += pace * frame;
            if steps.heard(frame, phase, true, 0.0, (0, 0.0), false) {
                heard.push((now, phase));
            }
        }
        heard
    }

    #[test]
    fn your_steps_are_heard_as_your_legs_come_to_their_furthest_whatever_your_pace() {
        use std::f32::consts::{FRAC_PI_2, PI};
        // A walk in the town with the stick all the way (13.3 radians a
        // second), Bridge Wars' run, the stick a third of the way, and a run
        // with a speed potion; at 120 frames a second and at 30.
        for pace in [13.3f32, 19.0, 4.7, 26.6] {
            for frame in [1.0 / 120.0, 1.0 / 30.0] {
                let heard = walked(pace, frame, 4.0);
                // Every foot set down in those four seconds, and no more.
                let feet = ((pace * 4.0 - FRAC_PI_2) / PI).floor() as usize + 1;
                assert!(heard.len().abs_diff(feet) <= 1, "pace {pace}: {} steps for {feet} feet", heard.len());
                // Each in the frame the stride passed its furthest: no more
                // than a frame of stride past it.
                for (at, phase) in &heard {
                    let past = (phase - FRAC_PI_2).rem_euclid(PI);
                    assert!(past <= pace * frame + 1e-3, "pace {pace} at {at}: {past} past the furthest");
                }
            }
        }
        // The first as the first leg is all the way out, a quarter of a
        // stride from standing: a ninth of a second into a walk.
        let first = walked(13.3, 1.0 / 120.0, 1.0)[0].0;
        assert!((first - FRAC_PI_2 / 13.3).abs() < 0.01, "{first}");
    }

    #[test]
    fn coming_down_out_of_the_air_is_heard_each_time_and_a_step_in_the_air_is_not() {
        let frame = 1.0 / 120.0;
        // Hopping along: seven tenths of a second up, down, and up again,
        // whether your feet settle for the frame you come down in (`settles`)
        // or you are off again from a hair over the ground without their
        // settling at all, as with the jump pressed on the way down. Each
        // coming down is heard; none of the strides gone through in the air.
        for settles in [true, false] {
            let mut steps = Steps::default();
            let (mut phase, mut landings, mut heard) = (0.0f32, 0u32, 0);
            assert!(!steps.heard(frame, phase, true, 0.0, (landings, 0.0), false));
            for _hop in 0..5 {
                let mut up = 0.0;
                while up < 0.7 {
                    up += frame;
                    phase += 19.0 * frame;
                    assert!(!steps.heard(frame, phase, true, up, (landings, 0.7), false), "in the air");
                }
                landings += 1;
                phase += 19.0 * frame;
                let aloft = if settles { 0.0 } else { frame };
                heard += u32::from(steps.heard(frame, phase, true, aloft, (landings, up), false));
            }
            assert_eq!(heard, 5, "settling: {settles}");
        }
        // Down for good and walking on: the foot set down the moment after
        // is the landing, not another step; the next is.
        let mut steps = Steps::default();
        assert!(!steps.heard(frame, 0.0, true, 0.5, (3, 0.0), false));
        assert!(steps.heard(frame, 1.5, true, 0.0, (4, 0.5), false), "the landing");
        let (mut phase, mut since, mut next) = (1.5f32, 0.0, Vec::new());
        while next.len() < 2 {
            since += frame;
            phase += 19.0 * frame;
            if steps.heard(frame, phase, true, 0.0, (4, 0.5), false) {
                next.push(since);
            }
        }
        assert!(next[0] >= STEP_GAP && next[1] - next[0] > 0.15, "{next:?}");
        // The ground dipping under a walk for a frame or two is no landing,
        // nor is being off again the frame after a jump; standing, a jump on
        // the spot comes down heard; the first look at a body counts nothing
        // it did before; and in your car nothing is heard.
        let mut steps = Steps::default();
        assert!(!steps.heard(frame, 0.1, true, 0.0, (0, 0.0), false));
        assert!(!steps.heard(frame, 0.1, true, 0.0, (1, 0.02), false));
        assert!(steps.heard(frame, 0.1, false, 0.0, (2, 0.7), false));
        let mut steps = Steps::default();
        assert!(!steps.heard(frame, 0.1, false, 0.0, (7, 0.7), false));
        let mut steps = Steps::default();
        assert!(!steps.heard(frame, 0.1, false, 0.0, (0, 0.0), true));
        assert!(!steps.heard(frame, 0.1, false, 0.0, (1, 0.7), true));
        assert!(!steps.heard(frame, 2.0, true, 0.0, (1, 0.7), true));
    }

    #[test]
    fn every_effect_decodes_to_a_short_sound_that_begins_at_once() {
        for effect in EFFECTS {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(effect.file);
            let bytes = std::fs::read(&file).expect("the effect's file");
            let decoder = AudioSource { bytes: bytes.into() }.decoder();
            let (channels, rate) = (usize::from(decoder.channels().get()), decoder.sample_rate().get());
            let samples: Vec<f32> = decoder.collect();
            let whole = samples.len() as f32 / channels as f32 / rate as f32;
            let sound = Sound::decoded(&samples, channels, rate);
            assert!((0.05..3.0).contains(&sound.seconds()), "{} is {} s", effect.file, sound.seconds());
            assert!((sound.seconds() + sound.lead - whole).abs() < 1e-3, "{}", effect.file);
            assert!(effect.volume > 0.0 && effect.volume <= 1.0 && effect.vary < 0.2);
        }
        // The splat's file has a sixth of a second of nothing at its head,
        // which is not played; the punch's none.
        let lead = |effect: &Effect| {
            let file = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(effect.file);
            let decoder = AudioSource { bytes: std::fs::read(&file).expect("its file").into() }.decoder();
            let (channels, rate) = (usize::from(decoder.channels().get()), decoder.sample_rate().get());
            Sound::decoded(&decoder.collect::<Vec<f32>>(), channels, rate).lead
        };
        assert!((lead(&SPLAT) - 0.164).abs() < 0.003, "{}", lead(&SPLAT));
        assert_eq!(lead(&PUNCH), 0.0);
    }

    #[test]
    fn an_output_the_device_has_stopped_asking_is_found_out_and_one_asleep_is_not() {
        // Sounding: asked every frame, for a minute. Never stopped. (A frame
        // a 128th of a second, which a number holds exactly.)
        let frame = 1.0 / 128.0;
        let mut pulse = Pulse::default();
        let (mut now, mut asked) = (0.0f64, 0u32);
        assert!(!pulse.stopped(now, false, true, asked), "only now set going");
        for _ in 0..7_680 {
            now += frame;
            asked += 1;
            assert!(!pulse.stopped(now, true, true, asked));
        }
        assert!(pulse.sounding());
        // The device stops asking (a call takes an iPhone's sound): found
        // out a second on, once, and what is played is no longer handed it.
        let mut found = Vec::new();
        for index in 0..192 {
            now += frame;
            if pulse.stopped(now, true, true, asked) {
                found.push(index);
            }
        }
        assert_eq!(found, [127], "a second on, and once");
        assert!(!pulse.sounding());
        assert_eq!(pulse.wait(), 0.0, "another opened at once");
        // The one opened in its place is not trusted until it is asked for
        // something, and then is.
        assert!(!pulse.stopped(now, false, true, asked));
        assert!(!pulse.sounding());
        now += 0.01;
        assert!(!pulse.stopped(now, true, true, asked + 3));
        assert!(pulse.sounding());
        // One after another that is never asked: left two seconds each, and
        // after five of those half a minute.
        let mut pulse = Pulse::default();
        let mut waits = Vec::new();
        let mut now = 0.0;
        for _ in 0..9 {
            assert!(!pulse.stopped(now, false, true, 7));
            now += STALLED_AFTER;
            assert!(pulse.stopped(now, true, true, 7));
            waits.push(pulse.wait());
            now += pulse.wait();
        }
        assert_eq!(waits, [0.0, 2.0, 2.0, 2.0, 2.0, 2.0, 30.0, 30.0, 30.0]);
        // Asleep (the app put away, the bar at nothing), an output is asked
        // for nothing and nothing is wrong, however long; and woken an hour
        // on it is not found stopped for that hour.
        let mut pulse = Pulse::default();
        assert!(!pulse.stopped(0.0, false, true, 0));
        assert!(!pulse.stopped(0.5, true, true, 40));
        assert!(!pulse.stopped(0.6, true, false, 41), "put to sleep, one last asking on its way");
        assert!(!pulse.stopped(3_600.0, false, true, 41), "woken");
        assert!(!pulse.stopped(3_600.5, true, true, 41), "not yet a second unasked");
        assert!(!pulse.stopped(3_600.6, true, true, 60));
        assert!(pulse.sounding());
        // A frame that takes three seconds is no stop: the device asked
        // meanwhile.
        assert!(!pulse.stopped(3_603.6, true, true, 600));
        assert!(pulse.sounding());
    }

    /// Where each effect's sound comes, for setting how much of its head is
    /// left out: `cargo test --lib where_each_effect_s_sound_comes --
    /// --ignored --nocapture`.
    #[test]
    #[ignore]
    fn where_each_effect_s_sound_comes() {
        let folder = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join("sounds").join("sfx");
        for entry in std::fs::read_dir(&folder).expect("the folder") {
            let path = entry.expect("a file").path();
            let decoder = AudioSource { bytes: std::fs::read(&path).expect("its file").into() }.decoder();
            let (channels, rate) = (usize::from(decoder.channels().get()), decoder.sample_rate().get());
            let samples: Vec<f32> = decoder.collect();
            let loud: Vec<f32> = samples.chunks_exact(channels).map(|frame| frame.iter().fold(0.0f32, |most, sample| most.max(sample.abs()))).collect();
            let peak = loud.iter().copied().fold(0.0f32, f32::max);
            let at = |share: f32| loud.iter().position(|level| *level >= peak * share).unwrap_or(0) as f32 / rate as f32 * 1000.0;
            println!(
                "{}: {rate} Hz, {channels} ch; reaches 1% of its loudest {:.1} ms in, 5% {:.1}, 10% {:.1}, 25% {:.1}, 50% {:.1}, all {:.1}",
                path.file_name().unwrap().to_string_lossy(),
                at(0.01),
                at(0.05),
                at(0.1),
                at(0.25),
                at(0.5),
                at(1.0)
            );
        }
    }

    #[test]
    fn a_bus_running_you_over_and_a_fireball_thrown_are_heard_as_they_happen() {
        // (The systems that make them happen call `play` themselves:
        // `arena::squash::run_over`, `utility::throw`, `start_punch`. Here,
        // that a system's call is heard in the frame it is made.)
        let mut world = World::new();
        played();
        world.run_system_once(|| play(&SPLAT)).expect("run");
        assert_eq!(played(), [SPLAT.file]);
    }
}
