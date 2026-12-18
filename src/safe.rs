//! The part of the screen that nothing of the phone's own is over: its safe
//! area (since 2026-11-14; Hajun: "in my mobile Samsung phone, the chat box
//! is covered slightly, uh, and the input field too, by the, uh, small
//! camera hole. Uh, so I guess I need the UI elements to use the OS safe
//! area, so that the left margin is just for the UI elements is shifted to
//! the safe area so it's not covered").
//!
//! The game is drawn edge to edge, under the camera's hole too
//! (`MainActivity.applyImmersive`: the window lies in the display's cutout
//! along its short edges). Held on its side, the phone has the hole half
//! way down its left edge, or its right one, turned the other way up. How
//! far in from each of those edges the hole reaches is Android's to say
//! (the display's cutout, in the window's insets), and `MainActivity` hands
//! it over ([`INSETS`]), as it does the keyboard's height.
//!
//! **What moves** ([`KeepsClear`]): what stands [`hud::EDGE`] in from the
//! side of the screen, which is where the hole is: the bar across the top
//! (your name and your balance, or in Bridge Wars your health and what you
//! hold, on the left; the buttons down the right edge, or the minimap) and
//! the chat. Each is moved in until it is [`CLEAR`] of the hole's side of
//! the safe area, by a margin, and no further: on a screen with no hole, or
//! one whose hole ends short of them, they are where they were. **What does
//! not**: the stick and the buttons round the jump button, which stand 7
//! and 6 parts in a hundred of the screen's width in, where a hole in the
//! edge of a phone ends 3 or 4 in (reckoned from how tall a status bar is,
//! not measured on one), and a thumb knows where they are; and whatever
//! comes up in the middle of the screen.
//!
//! **An iPhone says too** (since 2026-11-15; Hajun: "for android the OS
//! safe area thing is working fine, but for iphone 16 pro, the camera hole
//! is not just a circle but a bar so it also covers the amethyst icon and
//! the chat text as well in the brdidge wars game. check for ios"). Until
//! then it was never asked, and nothing moved on one. Its island is a bar,
//! as long as a third of the screen's short side, half way down the left
//! edge or the right one, and iOS's safe area begins the same way in from
//! both of those edges whichever the island is on (62 points on a 16 Pro,
//! whose island ends 51 in), so on an iPhone both sides are moved in.
//!
//! **And UIKit is asked itself, and not believed below what an island
//! needs** (since 2026-12-18; Hajun: "i noticed that on my friend's iphone
//! 16 pro max, the skull icon is hidden behind the notch, so i cant see it.
//! also on my friends iphone 17 pro max, the chat is also hidden behind the
//! top bar/notch. fix this. make it so across all devices, there is no
//! hidden, essential piece like that"). Both lie where only a safe area of
//! nothing leaves them, half way down the left edge: what was read for
//! the island from 2026-11-15 to then, winit's "inner" position of the
//! window against its "outer", taken into the screen's own coordinates,
//! was never seen to say anything on an iPhone, and said nothing on
//! those two. Now the view the game is drawn in, winit's, is asked for its
//! safe area, and its window for its own, in their own points, with
//! nothing between ([`read_uikit`]); and an iPhone with Face ID, a notch
//! or an island at one end, lying on its side, is held to at least the
//! deepest safe area Apple gives any of them on both sides, whatever is
//! said ([`IPHONE_SIDES`], [`from_uikit`]): iOS 26 is known to say a safe
//! area wrong as an app opens, until the phone is turned or put away.
//!
//! **Two things follow from a safe area as deep as that.** The right end
//! of the bar across the top is moved in no further than there is room for
//! ([`RightRoom`]): moved the whole way it ran into the things to say,
//! fanned out of the speech bubble, and what is at that end of it (the
//! buttons down the right edge, or the minimap) is above where an island
//! lies and, moved as far as it is, clear of the notch older iPhones have.
//! And the chat's small button moves ([`StepsIn`]), which hangs out of the
//! right of the box round the jump button, nearer the edge than the rest
//! of it, and half way down, where an island on the right lies: it steps
//! in, and no further than keeps it clear of the buttons about it.
//!
//! On desktop there is no hole, and `RT_SAFE_AREA=<left>,<right>`, in
//! logical pixels, makes one up to look at.

use bevy::ecs::system::NonSendMarker;
use bevy::prelude::*;
use bevy::window::PrimaryWindow;

use crate::hud;

/// How far inside the safe area's edge what is moved keeps, as a share of
/// the short side of the screen: the hole is round, and the safe area ends
/// at the hole's very edge.
const CLEAR: f32 = 1.5;
/// The most of the screen's width a hole is believed to take up on one
/// side, as a share of it: whatever says more is taken to say this.
const MOST: f32 = 0.2;
/// How often an iPhone's view is asked what its safe area is, in seconds:
/// as often as Android's activity says ([`INSETS`]). It is the same held
/// either way up, so there is nothing to catch quickly; it is asked again
/// at all because the view may not know it yet when it is first asked,
/// or know it wrong (iOS 26, until the phone is turned or put away).
const ASKED_EVERY: f32 = 0.3;
/// The least an iPhone with Face ID, a notch or an island at one end of
/// its screen, lying on its side, has its safe area begin in from either
/// side, in points, whatever its UIKit says ([`from_uikit`]): the deepest
/// Apple gives any of them that way (the Air's 68; 62 on a 16 Pro or Pro
/// Max and the 17s, which an island ends some 51 in on; 59 on a 14 Pro to
/// a 16; 44 to 50 on those with a notch, 30 or so deep), so that nothing
/// kept clear is under one on any of them, should UIKit say less or
/// nothing. Mine, since 2026-12-18: on those that say less, what is moved
/// stands that much further in than their own safe area wants, 18 points
/// at the most.
const IPHONE_SIDES: f32 = 68.0;
/// How many times as long as it is wide the screen of an iPhone with Face
/// ID is at the least: every one since the X is 2.16; those with a home
/// button, and no notch or island, 1.78.
const LONG: f32 = 2.0;

/// How far in from the left and the right of the screen the safe area
/// begins, in the window's logical pixels: nothing where there is no hole.
#[derive(Resource, Default, Clone, Copy, PartialEq, Debug)]
pub(crate) struct SafeArea {
    pub left: f32,
    pub right: f32,
}

/// Something laid out [`hud::EDGE`] in from the left of the screen, the
/// right, or both, which is kept clear of the camera's hole
/// ([`keep_clear`]): its node is given a margin on either side, and has to
/// have none of its own there.
#[derive(Component, Default)]
pub(crate) struct KeepsClear;

/// How far at the most something [`KeepsClear`] is moved in from the right,
/// where there is something further in for it to run into: `vw` parts in a
/// hundred of the screen's width and `vmin` of its short side, and not at
/// all where that comes to less than nothing. Without one it is moved as
/// far as the safe area says.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct RightRoom {
    pub vw: f32,
    pub vmin: f32,
}

impl RightRoom {
    /// The room there is on a screen `width` across, whose short side is
    /// `vmin`, in logical pixels.
    fn most(&self, width: f32, vmin: f32) -> f32 {
        (width * self.vw / 100.0 + vmin * self.vmin / 100.0).max(0.0)
    }
}

/// Something that stands by the right of the screen where it is put, not
/// [`hud::EDGE`] in, and steps in from there when the safe area reaches it
/// ([`keep_clear`]): `vw` parts in a hundred of the screen's width and
/// `vmin` of its short side in from the right (less than nothing: out past
/// what it is measured from), and moved, by a margin on its right, until it
/// is [`CLEAR`] of the safe area's edge or has gone `most` shares of the
/// short side, whichever comes first. Its node has to have no margin of its
/// own there.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct StepsIn {
    pub vw: f32,
    pub vmin: f32,
    pub most: f32,
}

impl StepsIn {
    /// How far it steps in on a screen `width` across, whose short side is
    /// `vmin`, for a safe area that begins `inset` in from the right, all in
    /// logical pixels: nothing with no hole, or with one that ends short of
    /// it.
    fn in_by(&self, inset: f32, width: f32, vmin: f32) -> f32 {
        let inset = inset.clamp(0.0, width * MOST);
        if inset <= 0.0 {
            return 0.0;
        }
        let stands = width * self.vw / 100.0 + vmin * self.vmin / 100.0;
        (inset + vmin * CLEAR / 100.0 - stands).clamp(0.0, (vmin * self.most / 100.0).max(0.0))
    }
}

pub(crate) fn plugin(app: &mut App) {
    app.insert_resource(asked_for()).add_systems(Update, keep_clear);
    #[cfg(target_os = "android")]
    app.add_systems(PreUpdate, read);
    #[cfg(target_os = "ios")]
    app.add_systems(PreUpdate, read_uikit);
}

/// The safe area a desktop is told to make up, for looking at what a hole
/// does: `RT_SAFE_AREA=<left>,<right>`, in logical pixels. None anywhere
/// else, until the phone says ([`read`]).
fn asked_for() -> SafeArea {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    if let Ok(asked) = std::env::var("RT_SAFE_AREA") {
        let mut sides = asked.split(',').map(|side| side.trim().parse::<f32>().unwrap_or(0.0).max(0.0));
        return SafeArea {
            left: sides.next().unwrap_or(0.0),
            right: sides.next().unwrap_or(0.0),
        };
    }
    SafeArea::default()
}

/// How far in from the left and the right of the screen the display's
/// cutout reaches, on Android, in the screen's own pixels: what
/// `MainActivity` reads off the window's insets and hands over through
/// [`safe_insets`], every third of a second while the game is up, so that
/// a phone turned the other way up moves the margin to the other side.
/// Numbers only, as the keyboard's height is handed over
/// (`signup::IME_INSET`).
#[cfg(target_os = "android")]
static INSETS: [std::sync::atomic::AtomicI32; 2] =
    [std::sync::atomic::AtomicI32::new(0), std::sync::atomic::AtomicI32::new(0)];

/// `MainActivity.safeInsets(int, int)`: the activity, on its own thread,
/// saying how far in the camera's hole reaches from the left and from the
/// right. JNI finds it by this name.
#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
pub extern "C" fn Java_town_donggeurami_MainActivity_safeInsets(
    _env: *mut std::ffi::c_void,
    _class: *mut std::ffi::c_void,
    left: i32,
    right: i32,
) {
    INSETS[0].store(left, std::sync::atomic::Ordering::Relaxed);
    INSETS[1].store(right, std::sync::atomic::Ordering::Relaxed);
}

/// The safe area, on Android: what the activity last said ([`INSETS`]), in
/// the screen's pixels, which the game draws fewer of (`RENDER_SCALE`),
/// brought to the window's logical pixels as the keyboard's height is
/// (`signup::read_keyboard`). The log is told what it is to begin with and
/// each time it changes (`adb logcat`, "safe area"): the first thing to
/// read if something is still under the hole on a phone.
#[cfg(target_os = "android")]
fn read(mut area: ResMut<SafeArea>, windows: Query<&Window, With<PrimaryWindow>>, mut said: Local<bool>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let pixels = |side: usize| INSETS[side].load(std::sync::atomic::Ordering::Relaxed).max(0);
    let logical = |side: usize| pixels(side) as f32 * crate::RENDER_SCALE / window.scale_factor();
    let now = SafeArea {
        left: logical(0),
        right: logical(1),
    };
    if !*said || *area != now {
        *said = true;
        info!(
            "the safe area begins {} px in from the left and {} from the right ({} and {} of the screen's own)",
            now.left,
            now.right,
            pixels(0),
            pixels(1)
        );
    }
    area.set_if_neq(now);
}

/// What an iPhone's or an iPad's UIKit says of the view the game is drawn
/// in ([`read_uikit`]), in points: how wide and how tall it is; how far in
/// from its left and from its right its safe area begins, by the view's
/// own say and by its window's; and whether the device is an iPhone, by
/// UIKit's word for it (its idiom), not an iPad or a Mac.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
struct Told {
    width: f32,
    height: f32,
    view: (f32, f32),
    window: (f32, f32),
    phone: bool,
}

impl Told {
    /// Whether this is an iPhone with Face ID, and so a notch or an island
    /// at one end of its screen, lying on its side: an iPhone whose view,
    /// the whole screen, is wider than tall by [`LONG`] at the least.
    fn island_at_an_end(&self) -> bool {
        self.phone && self.height > 0.0 && self.width >= self.height * LONG
    }
}

/// The safe area, on an iPhone or an iPad: what UIKit says of the view the
/// game is drawn in, winit's, and of its window ([`Told`]), asked
/// [`ASKED_EVERY`] so often, the deeper of the two taken on each side, and
/// an iPhone with Face ID held to [`IPHONE_SIDES`] at the least on both
/// ([`from_uikit`]). Since 2026-12-18 (the module's words have why); from
/// 2026-11-15 the window was asked through winit (its "inner" position
/// against its "outer", which on iOS are its safe area's and its own,
/// taken into the screen's own coordinates), which no iPhone was ever
/// seen to answer, and two said nothing to.
///
/// The view is the main thread's, where winit keeps it and UIKit wants it
/// asked: hence the marker, though every schedule runs there as it is
/// (`one_thread_per_world`). The log is told what UIKit said, and what the
/// game goes by, to begin with and each time either changes (the iPhone's
/// `log.txt`, "the safe area begins"): the first thing to read if
/// something is still under an island.
///
/// Only what UIKit is asked is the iPhone's alone to compile ([`ios`]).
/// **Not yet run on an iPhone or an iPad.**
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
fn read_uikit(
    _on_the_main_thread: NonSendMarker,
    time: Res<Time<Real>>,
    mut wait: Local<f32>,
    mut said: Local<Option<(Told, SafeArea)>>,
    mut area: ResMut<SafeArea>,
    windows: Query<(Entity, &Window), With<PrimaryWindow>>,
) {
    *wait -= time.delta_secs();
    if *wait > 0.0 {
        return;
    }
    *wait = ASKED_EVERY;
    let Ok((entity, window)) = windows.single() else {
        return;
    };
    #[cfg(target_os = "ios")]
    let told = ios::ask(entity);
    #[cfg(not(target_os = "ios"))]
    let told: Option<Told> = {
        let _ = entity;
        None
    };
    let Some(told) = told else {
        return;
    };
    let now = from_uikit(told, window.width());
    if *said != Some((told, now)) {
        *said = Some((told, now));
        info!(
            "the safe area begins {} px in from the left and {} from the right (UIKit says the view is {} by {} points, its safe area {} and {} in from its left and its right, its window's {} and {}; {})",
            now.left,
            now.right,
            told.width,
            told.height,
            told.view.0,
            told.view.1,
            told.window.0,
            told.window.1,
            if told.island_at_an_end() {
                format!("an iPhone with an island or a notch at one end, held to {IPHONE_SIDES} at the least")
            } else if told.phone {
                "an iPhone with neither".to_string()
            } else {
                "no iPhone".to_string()
            },
        );
    }
    area.set_if_neq(now);
}

/// The safe area a window `width` logical pixels across goes by, from what
/// UIKit `told` of the view it is drawn in: on each side the deeper of the
/// view's say and its window's, and on an iPhone with Face ID lying on its
/// side ([`Told::island_at_an_end`]) never less than [`IPHONE_SIDES`] on
/// either, its island being at one end or the other, which UIKit does not
/// say. Brought to logical pixels as shares of the view's width, which is
/// the window's: Bevy has the window the whole screen (winit's `Resized`
/// is the whole view). A view that says nonsense, or is not there yet, has
/// none; and nothing said is less than nothing.
fn from_uikit(told: Told, width: f32) -> SafeArea {
    // Written so that a NaN fails it too.
    if !(told.width > 0.0 && told.height > 0.0 && width > 0.0) {
        return SafeArea::default();
    }
    let least = if told.island_at_an_end() { IPHONE_SIDES } else { 0.0 };
    let side = |view: f32, window: f32| {
        let said = [view, window].into_iter().filter(|said| said.is_finite()).fold(0.0_f32, f32::max);
        said.max(least).min(told.width) * width / told.width
    };
    SafeArea {
        left: side(told.view.0, told.window.0),
        right: side(told.view.1, told.window.1),
    }
}

/// What an iPhone's or an iPad's UIKit is asked. **Never run here**: it is
/// only type-checked on Windows (`mobile/ios/check_on_windows.sh`).
#[cfg(target_os = "ios")]
mod ios {
    use bevy::prelude::*;
    use objc2::ClassType;
    use objc2_foundation::MainThreadMarker;
    use objc2_ui_kit::{UIDevice, UIEdgeInsets, UIUserInterfaceIdiom, UIView};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    use super::Told;

    /// What UIKit says of the view winit draws the window `entity` in, and
    /// of the window that view is in: found in `bevy_winit`'s own map of
    /// winit's windows, by the view in its raw handle, as the game's scene
    /// finds it (`scene`). None until winit has made it, or off the main
    /// thread; a view in no window yet has a window's say of nothing.
    pub(super) fn ask(entity: Entity) -> Option<Told> {
        let main = MainThreadMarker::new()?;
        let view = bevy::winit::WINIT_WINDOWS.with(|all| {
            let all = all.try_borrow().ok()?;
            let window = all.get_window(entity)?;
            let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else {
                return None;
            };
            // SAFETY: winit's view, kept by its window, which the map
            // borrowed here keeps; asked on the main thread, as UIKit
            // wants, and kept by what is returned.
            let view: &UIView = unsafe { handle.ui_view.cast::<UIView>().as_ref() };
            Some(view.retain())
        })?;
        let sides = |insets: UIEdgeInsets| (insets.left as f32, insets.right as f32);
        let size = view.bounds().size;
        Some(Told {
            width: size.width as f32,
            height: size.height as f32,
            view: sides(view.safeAreaInsets()),
            window: view.window().map_or((0.0, 0.0), |window| sides(window.safeAreaInsets())),
            phone: UIDevice::currentDevice(main).userInterfaceIdiom() == UIUserInterfaceIdiom::Phone,
        })
    }
}

/// How much further in than [`hud::EDGE`] something by the side of a
/// screen `width` across, whose short side is `vmin`, has to stand to be
/// [`CLEAR`] of a safe area that begins `inset` in from that side, all in
/// logical pixels: nothing with no hole, or with one that ends short of
/// it.
fn further_in(inset: f32, width: f32, vmin: f32) -> f32 {
    let inset = inset.clamp(0.0, width * MOST);
    if inset <= 0.0 {
        return 0.0;
    }
    (inset + vmin * (CLEAR - hud::EDGE) / 100.0).max(0.0)
}

/// Keeps whatever [`KeepsClear`] clear of the camera's hole, by a margin on
/// each side, and whatever [`StepsIn`] by one on its right: written as the
/// safe area changes, as the window's size does, and on whatever has just
/// been put up, and not otherwise.
fn keep_clear(
    area: Res<SafeArea>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut nodes: Query<(&mut Node, Option<&RightRoom>), With<KeepsClear>>,
    mut stepping: Query<(&StepsIn, &mut Node), Without<KeepsClear>>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let (width, vmin) = (window.width(), window.width().min(window.height()));
    let left = Val::Px(further_in(area.left, width, vmin).round());
    let whole = further_in(area.right, width, vmin);
    for (mut node, room) in &mut nodes {
        let right = Val::Px(room.map_or(whole, |room| whole.min(room.most(width, vmin))).round());
        if node.margin.left != left || node.margin.right != right {
            node.margin.left = left;
            node.margin.right = right;
        }
    }
    for (steps, mut node) in &mut stepping {
        let in_by = Val::Px(steps.in_by(area.right, width, vmin).round());
        if node.margin.right != in_by {
            node.margin.right = in_by;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_by_the_edge_is_moved_just_clear_of_the_hole_and_no_further() {
        // A phone lying on its side, 2,340 by 1,080 logical pixels at one to
        // one: the short side is 1,080, and the edge is 43.2 in.
        let (width, vmin) = (2340.0, 1080.0);
        let edge = vmin * hud::EDGE / 100.0;
        let clear = vmin * CLEAR / 100.0;
        // No hole: nothing moves, and what a margin of nothing is has to be
        // what a node has to begin with, so that it is not written.
        assert_eq!(further_in(0.0, width, vmin), 0.0);
        assert_eq!(Val::Px(0.0), UiRect::default().left);
        // A hole that ends 75 in: what was 43.2 in is now clear of it.
        let moved = edge + further_in(75.0, width, vmin);
        assert!((moved - (75.0 + clear)).abs() < 1e-3, "{moved}");
        // One that ends well short of the edge's own margin moves nothing.
        assert_eq!(further_in(edge - clear - 1.0, width, vmin), 0.0);
        // And the deeper the hole, the further in, never the other way.
        let mut last = 0.0;
        for inset in 0..300 {
            let extra = further_in(inset as f32, width, vmin);
            assert!(extra >= last, "{inset}: {extra} after {last}");
            last = extra;
        }
        // Something absurd is not believed past a fifth of the screen.
        assert!(further_in(1.0e6, width, vmin) <= width * MOST);
        // The stick and the buttons round the jump button are left where
        // they are, being further in than a hole reaches: one as deep as
        // this, 75 of 2,340, ends 3.2 parts in a hundred of the width in.
        assert!(crate::STICK_LEFT_VW > 5.0 && crate::JUMP_RIGHT_VW > 5.0);
    }

    /// What UIKit says of an iPhone or an iPad `width` by `height` points,
    /// with the same safe area, `inset` in, by the view's say and its
    /// window's.
    fn told(width: f32, height: f32, inset: f32, phone: bool) -> Told {
        Told {
            width,
            height,
            view: (inset, inset),
            window: (inset, inset),
            phone,
        }
    }

    #[test]
    fn uikit_s_safe_area_is_taken_and_an_iphone_with_an_island_never_below_what_one_needs() {
        let both = |area: SafeArea, inset: f32| (area.left - inset).abs() < 1e-3 && (area.right - inset).abs() < 1e-3;
        // A 16 Pro Max or a 17 Pro Max lying on its side, 956 by 440
        // points: its safe area, 62 in from both sides, is held to the
        // least any such iPhone has, and so is what Hajun's friends' two
        // did, saying nothing.
        for inset in [62.0, 0.0, 20.0] {
            let area = from_uikit(told(956.0, 440.0, inset, true), 956.0);
            assert!(both(area, IPHONE_SIDES), "{inset}: {area:?}");
        }
        // The view not in its window yet, or the window not saying: the
        // deeper of the two is taken, side by side.
        let mut half = told(874.0, 402.0, 0.0, true);
        half.window = (80.0, 0.0);
        half.view = (0.0, 75.0);
        assert_eq!(from_uikit(half, 874.0), SafeArea { left: 80.0, right: 75.0 });
        // The Air, 912 by 420, says 68; one saying more is believed.
        assert!(both(from_uikit(told(912.0, 420.0, 68.0, true), 912.0), 68.0));
        assert!(both(from_uikit(told(956.0, 440.0, 90.0, true), 956.0), 90.0));
        // The least is every iPhone with an island's: the deepest Apple
        // gives, and well past where an island ends (some 51 in).
        assert!(IPHONE_SIDES >= 68.0 && IPHONE_SIDES < 80.0);
        // An iPhone with a home button, 667 by 375, has no island and no
        // safe area at its ends: none.
        assert_eq!(from_uikit(told(667.0, 375.0, 0.0, true), 667.0), SafeArea::default());
        // Nor an iPad, of any size or shape its window is, a long one too.
        for (width, height) in [(1366.0, 1024.0), (1180.0, 820.0), (900.0, 400.0)] {
            assert_eq!(from_uikit(told(width, height, 0.0, false), width), SafeArea::default());
        }
        // Nor an iPhone standing up, as one may be for a moment as the app
        // opens (the game lies on its side): nothing at its sides.
        assert_eq!(from_uikit(told(440.0, 956.0, 0.0, true), 440.0), SafeArea::default());
        // Points are brought to the window's logical pixels as shares of
        // its width.
        assert!(both(from_uikit(told(956.0, 440.0, 62.0, true), 1912.0), IPHONE_SIDES * 2.0));
        // A view that is not there yet, or says nonsense, has none; and a
        // side said less than nothing is nothing, but for the least.
        assert_eq!(from_uikit(told(0.0, 0.0, 62.0, true), 956.0), SafeArea::default());
        assert_eq!(from_uikit(told(f32::NAN, 440.0, 62.0, true), 956.0), SafeArea::default());
        assert_eq!(from_uikit(told(1366.0, 1024.0, -30.0, false), 1366.0), SafeArea::default());
        assert_eq!(from_uikit(told(1366.0, 1024.0, f32::NAN, false), 1366.0), SafeArea::default());
        assert!(both(from_uikit(told(956.0, 440.0, -30.0, true), 956.0), IPHONE_SIDES));
    }

    #[test]
    fn on_an_iphone_the_bar_and_the_chat_stand_clear_of_the_island_on_both_sides() {
        // A 16 Pro, 874 by 402 points, and a 16 or 17 Pro Max, 956 by 440:
        // an island ends some 51 points in from the side it is on, and
        // iOS's safe area 62 in from both; whatever UIKit says, or none.
        for (width, vmin) in [(874.0, 402.0), (956.0, 440.0)] {
            let island = 51.0;
            let edge = vmin * hud::EDGE / 100.0;
            for said in [62.0, 0.0] {
                let area = from_uikit(told(width, vmin, said, true), width);
                for inset in [area.left, area.right] {
                    let stands = edge + further_in(inset, width, vmin);
                    // Inside the safe area, and so well clear of the
                    // island.
                    assert!(stands > 62.0 && stands > island + 15.0, "{width}, {said}: {stands}");
                    // And not a tenth of the way across the screen for it.
                    assert!(stands < width * 0.1, "{width}, {said}: {stands}");
                }
            }
        }
    }

    #[test]
    fn android_draws_the_game_under_a_cutout_on_a_short_edge_alone() {
        // What is read of a camera's hole is how far it reaches in from the
        // left and the right (`MainActivity.tellSafeInsets`), held on its
        // side: the short edges, where a phone's is. A cutout on a long
        // edge, the top held so (a Galaxy Tab S8 Ultra's notch), Android
        // leaves outside the window, which `MainActivity.applyImmersive`
        // asks for (SHORT_EDGES). But an app that targets Android 15 (SDK
        // 35) and up is drawn under every cutout on Android 15 whatever it
        // asks (Android's own documents: SHORT_EDGES is taken as ALWAYS),
        // and nothing at the top of the screen would be kept clear of one.
        // Since 2026-12-18 (Hajun: "make it so across all devices, there is
        // no hidden, essential piece like that"): this says so before it
        // can happen.
        let root = env!("CARGO_MANIFEST_DIR");
        let gradle = std::fs::read_to_string(format!("{root}/mobile/android/app/build.gradle")).expect("build.gradle");
        let target: u32 = gradle
            .lines()
            .find_map(|line| line.trim().strip_prefix("targetSdk "))
            .and_then(|sdk| sdk.trim().parse().ok())
            .expect("targetSdk in build.gradle");
        assert!(
            target < 35,
            "targetSdk {target}: Android 15 draws the game under a cutout on any edge, a tablet's at the top too. Hand the \
             top and bottom insets over from MainActivity.tellSafeInsets and keep what is along the top clear of them \
             (src/safe.rs) before raising it"
        );
        let activity = std::fs::read_to_string(format!("{root}/mobile/android/app/src/main/java/town/donggeurami/MainActivity.java"))
            .expect("MainActivity.java");
        assert!(activity.contains("LAYOUT_IN_DISPLAY_CUTOUT_MODE_SHORT_EDGES"));
        assert!(!activity.contains("LAYOUT_IN_DISPLAY_CUTOUT_MODE_ALWAYS"));
        assert!(activity.contains("getSafeInsetLeft()") && activity.contains("getSafeInsetRight()"));
    }

    #[test]
    fn the_right_of_the_bar_is_moved_in_no_further_than_its_room() {
        // The room the bar has on its right, as `hud` gives it: on a 16 Pro,
        // 874 by 402 points, some 18 points, where the safe area asks 52 of
        // what stands at the edge.
        let room = hud::bar_room();
        let (width, vmin) = (874.0, 402.0);
        let (asked, most) = (further_in(62.0, width, vmin), room.most(width, vmin));
        assert!(asked > 50.0 && most > 15.0 && most < 22.0, "{asked} asked, {most} the most");
        // (That what stands at that end is clear of a notch by then is
        // `hud`'s to say, which knows where it stands.)
        // A hole no deeper than a phone's round one is given all it asks.
        assert!(further_in(75.0, 2340.0, 1080.0) < room.most(2340.0, 1080.0));
        // Where there is no room there is none, never less.
        assert_eq!(room.most(1024.0, 768.0), 0.0);
    }

    #[test]
    fn the_chat_s_button_steps_in_from_an_island_and_no_further_than_it_may() {
        let button = StepsIn {
            vw: crate::JUMP_RIGHT_VW,
            vmin: hud::CHAT_BUTTON.0,
            most: hud::CHAT_STEPS_IN,
        };
        // On a 16 Pro it stands 44.4 points in from the right, under an
        // island on that side, which ends 51 in.
        let (width, vmin, island) = (874.0, 402.0, 51.0);
        let stands = width * button.vw / 100.0 + vmin * button.vmin / 100.0;
        assert!(stands < island, "{stands}");
        // The safe area, 62 in, asks for more than it may go: it goes as
        // far as it may, and that is clear of the island.
        let stepped = button.in_by(62.0, width, vmin);
        assert!((stepped - vmin * button.most / 100.0).abs() < 1e-3, "{stepped}");
        assert!(stands + stepped > island + 3.0, "{}", stands + stepped);
        // No hole, no step; and a hole that ends short of it, as a phone's
        // round one does (75 of 2,340: the button stands 119 in), none.
        assert_eq!(button.in_by(0.0, width, vmin), 0.0);
        assert_eq!(button.in_by(75.0, 2340.0, 1080.0), 0.0);
        // A hole a little deeper than the button stands moves it just clear
        // of it, as the bar is moved.
        let clear = 1080.0 * CLEAR / 100.0;
        let just = button.in_by(110.0, 2340.0, 1080.0);
        assert!((2340.0 * button.vw / 100.0 + 1080.0 * button.vmin / 100.0 + just - (110.0 + clear)).abs() < 1e-2, "{just}");
        // Deeper is further in, never the other way, and never past the
        // most.
        let mut last = 0.0;
        for inset in 0..400 {
            let step = button.in_by(inset as f32, 2340.0, 1080.0);
            assert!(step >= last && step <= 1080.0 * button.most / 100.0 + 1e-3, "{inset}: {step} after {last}");
            last = step;
        }
    }
}
