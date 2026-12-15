//! The scene an iPhone or an iPad shows the game in (since 2026-12-15;
//! Hajun: "my friend who uses iphone 17 pro max just downloaded build 100
//! for the first time from testflight, and when he tried to open it, it
//! crashed ... meanwhile i think it works fine on my gf iphone 16 pro max
//! ... fix this crash bug. and make it crashless throughout mobile devices
//! iphone/ipads").
//!
//! **Why.** Since iOS 13 UIKit shows an app's windows in *scenes*, and an
//! app that said nothing of scenes was let run as one window on the whole
//! screen, with a line in the phone's own log, since iOS 26, that it soon
//! would not be. From iOS 27 it is not: an app **built with Xcode 27** (the
//! iOS 27 SDK) that has not taken scenes up is stopped by UIKit as it opens
//! (a trap in `_UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption`;
//! Apple's TN3187), **on iOS 27 alone**: iOS 26 has no such rule, and runs
//! the very same build. Codemagic builds with the newest Xcode there is
//! (`xcode: latest`, `codemagic.yaml`), and winit 0.30, which starts UIKit
//! for Bevy, knows nothing of scenes. So the one build opened on an iPhone
//! on iOS 26 and was stopped on one on iOS 27, whatever the model (my
//! reading of what Hajun told: neither phone's crash report nor its iOS
//! version was seen here).
//!
//! **What.** `mobile/ios/Info.plist` says the game has one scene
//! (`UIApplicationSceneManifest`), whose delegate is of a class of the
//! game's own, [`DELEGATE`], which UIKit makes by name as the scene comes
//! and which keeps the scene (`ios::connected`). winit makes its window
//! with `initWithFrame:`, in no scene, and a window in no scene is never
//! shown in an app that has scenes. So the game's window is put into the
//! scene, made as big as it is, the key window, and drawn (`ios::put`).
//! **The delegate does it, on a timer of its own** (`look_soon`), and only
//! from that timer, where winit takes the events the window gives as it is
//! put (between two turns of the run loop it panics at one): as the scene
//! comes, and every 30 ms after until winit has made the window, which it
//! does as the app becomes active, on
//! `UIApplicationDidBecomeActiveNotification` (which UIKit posts in an app
//! of scenes too). Nothing of Bevy's could: on an iPhone Bevy runs a frame
//! only once the window has been drawn, and a window in no scene never is.
//! The window is found in `bevy_winit`'s own map of winit's windows, by the
//! view in its raw handle, or by the view's controller among the app's
//! windows, should UIKit not have put the view in it yet
//! (`ios::the_window`). Again into the next scene, should UIKit let the
//! scene go (it may, the app long in the background) and give another; and
//! once a second, while frames run, the game itself looks that it is still
//! in its scene and as big as it (`ios::show_the_window`). Should UIKit
//! never make the delegate, the game's own look finds the scene among the
//! app's (`UIApplication.connectedScenes`), but has no frame to look in:
//! that is a black screen, and the log says which.
//!
//! Every platform but those two: nothing.
//!
//! **What the phone's `log.txt` says of it** (`log_file`): "the game's
//! scene: UIKit may make its delegate" as the app opens; "the game's scene
//! has come, 956 by 440 points"; "the game's window is in its scene, 956 by
//! 440 points". A black screen with the first line and not the others is
//! a scene that never came, or a delegate never made; with the second and
//! "still looked for" after it, a window winit never made or that was not
//! found.
//!
//! **Never run on an iPhone or an iPad as this is written** (there is no
//! Mac here, and no iPhone attached): read off winit's source, the
//! bindings' (`objc2-ui-kit`) and Apple's documents, and type-checked
//! (`mobile/ios/check_on_windows.sh`). Codemagic's simulator workflow, on
//! the newest iOS it has, is the first place it can be seen to work.

use bevy::prelude::*;

/// The class UIKit makes the scene's delegate of, by this name, as
/// `mobile/ios/Info.plist` has it (`UISceneDelegateClassName`; a test holds
/// the two together).
#[cfg_attr(not(target_os = "ios"), allow(dead_code))]
pub(crate) const DELEGATE: &str = "RoundTownSceneDelegate";

/// On an iPhone or an iPad: the delegate's class made known before UIKit
/// begins, which looks for it by name as the scene comes, and the game's
/// own look, once frames run, that its window is still in its scene.
/// Nothing anywhere else.
pub(crate) fn plugin(app: &mut App) {
    #[cfg(target_os = "ios")]
    {
        ios::ready();
        app.add_systems(First, ios::show_the_window);
    }
    #[cfg(not(target_os = "ios"))]
    let _ = app;
}

/// The iPhone's and the iPad's side. **Never run here**: an iPhone build is
/// only type-checked on Windows.
#[cfg(target_os = "ios")]
mod ios {
    use std::cell::{Cell, RefCell};
    use std::panic::{AssertUnwindSafe, catch_unwind};

    use bevy::ecs::system::NonSendMarker;
    use bevy::prelude::*;
    use bevy::window::{PrimaryWindow, RawHandleWrapper};
    use objc2::rc::Retained;
    use objc2::runtime::{AnyObject, NSObject, NSObjectProtocol};
    use objc2::{ClassType, DeclaredClass, declare_class, msg_send, mutability, sel};
    use objc2_foundation::MainThreadMarker;
    use objc2_ui_kit::{
        UIApplication, UICoordinateSpace, UIScene, UISceneActivationState, UISceneConnectionOptions,
        UISceneDelegate, UISceneSession, UIView, UIWindow, UIWindowScene, UIWindowSceneDelegate,
        UIWindowSceneSessionRoleApplication,
    };
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    /// Seconds between the delegate's looks for the game's window while its
    /// scene is there and the window not yet, or not yet in it...
    const SOON: f64 = 0.03;
    /// ...for so many looks, some nine seconds...
    const QUICK_LOOKS: u32 = 300;
    /// ...and then unhurriedly, for as long as it takes.
    const LATER: f64 = 0.5;
    /// After so many looks, some three seconds, the log says the window is
    /// not there yet.
    const SAY_AFTER: u32 = 100;
    /// Seconds between the game's own looks, once it runs frames, that its
    /// window is still in its scene and as big as it.
    const STILL_THERE: f32 = 1.0;

    thread_local! {
        /// The scene UIKit has the game in, from its coming to its going.
        /// The main thread's, as UIKit's own things are.
        static SCENE: RefCell<Option<Retained<UIWindowScene>>> = const { RefCell::new(None) };
        /// Whether the delegate has a look waiting to be had (`look_again`).
        static WAITING: Cell<bool> = const { Cell::new(false) };
        /// How many looks it has had since it last found the window in place.
        static LOOKS: Cell<u32> = const { Cell::new(0) };
    }

    declare_class!(
        /// UIKit's delegate for the game's scene, made by UIKit by its name
        /// ([`super::DELEGATE`], in `Info.plist`) as the scene comes.
        struct SceneDelegate;

        // SAFETY: NSObject has no rules for what is made of it; the
        // delegate is the main thread's, as UIKit's own are, and has
        // nothing to drop, so UIKit's own `alloc` and `init` make it whole.
        unsafe impl ClassType for SceneDelegate {
            type Super = NSObject;
            type Mutability = mutability::MainThreadOnly;
            const NAME: &'static str = super::DELEGATE;
        }

        impl DeclaredClass for SceneDelegate {
            type Ivars = ();
        }

        unsafe impl SceneDelegate {
            /// A look for the game's window that `look_in` asked for.
            #[method(roundTownLookAgain)]
            fn look_again(&self) {
                guarded("a look for its window", || self.looked());
            }
        }

        unsafe impl NSObjectProtocol for SceneDelegate {}

        unsafe impl UISceneDelegate for SceneDelegate {
            #[method(scene:willConnectToSession:options:)]
            fn will_connect(&self, scene: &UIScene, session: &UISceneSession, _options: &UISceneConnectionOptions) {
                guarded("its coming", || {
                    if connected(scene, session) {
                        self.look_soon();
                    }
                });
            }

            #[method(sceneDidDisconnect:)]
            fn did_disconnect(&self, scene: &UIScene) {
                guarded("its going", || disconnected(scene));
            }

            #[method(sceneWillEnterForeground:)]
            fn will_enter_foreground(&self, _scene: &UIScene) {
                guarded("its coming to the front", || self.look_soon());
            }

            #[method(sceneDidBecomeActive:)]
            fn did_become_active(&self, _scene: &UIScene) {
                guarded("its becoming active", || self.look_soon());
            }
        }

        unsafe impl UIWindowSceneDelegate for SceneDelegate {}
    );

    impl SceneDelegate {
        /// Has a look for the game's window as the run loop next turns, and
        /// then every 30 ms until it is in its scene ([`look`]).
        ///
        /// The delegate does this itself, on a timer of its own, because
        /// nothing else would: winit makes the window as the app becomes
        /// active, in no scene and so not on the screen, and Bevy runs a
        /// frame on an iPhone only once the window has been drawn
        /// (`bevy_winit`'s `ran_update_since_last_redraw`, which only a
        /// `drawRect:` of winit's view clears), so that no system of the
        /// game's would ever run to put it there. And it does it from the
        /// timer alone, never as UIKit calls it: what the window does as it
        /// is put (made the key window, resized) winit takes as events, and
        /// winit takes an event as a timer fires but panics at one between
        /// two turns of the run loop (`try_user_callback_transition`).
        fn look_soon(&self) {
            LOOKS.with(|looks| looks.set(0));
            self.look_in(0.0);
        }

        /// Asks for a look in `delay` seconds, unless one is waiting.
        fn look_in(&self, delay: f64) {
            if WAITING.with(|waiting| waiting.replace(true)) {
                return;
            }
            // SAFETY: NSObject's own, which keeps the delegate until it has
            // asked, and asks in the run loop's default mode, where winit
            // takes events; the selector is the delegate's own, taking
            // nothing and giving nothing, as `performSelector:` wants of one
            // with no object.
            unsafe {
                let _: () = msg_send![
                    self,
                    performSelector: sel!(roundTownLookAgain),
                    withObject: std::ptr::null::<AnyObject>(),
                    afterDelay: delay
                ];
            }
        }

        /// The look asked for: done if the window is in its scene, and
        /// otherwise again in a moment, for as long as there is a scene.
        fn looked(&self) {
            WAITING.with(|waiting| waiting.set(false));
            if look() {
                LOOKS.with(|looks| looks.set(0));
                return;
            }
            // No scene, nothing to put it in: the next scene's coming looks.
            if SCENE.with(|kept| kept.borrow().is_none()) {
                return;
            }
            let looks = LOOKS.with(|looks| {
                looks.set(looks.get().saturating_add(1));
                looks.get()
            });
            if looks == SAY_AFTER {
                warn!("the game's scene has come and its window is not in it yet: still looked for");
            }
            self.look_in(if looks < QUICK_LOOKS { SOON } else { LATER });
        }
    }

    /// Makes the delegate's class known to the Objective-C runtime, where
    /// UIKit looks it up by name as the scene comes: before `App::run`,
    /// which is where winit starts UIKit.
    pub(super) fn ready() {
        let class = SceneDelegate::class();
        info!("the game's scene: UIKit may make its delegate, {}", class.name());
    }

    /// Runs what UIKit asked of the delegate without letting a panic out of
    /// it: a panic out of a call from Objective-C ends the app. The panic
    /// itself is in the log already (`log_file`).
    fn guarded(what: &str, run: impl FnOnce()) {
        if catch_unwind(AssertUnwindSafe(run)).is_err() {
            error!("the game's scene: a panic in {what}, let go");
        }
    }

    /// Whether `session` is the app's own kind of scene, not one of an
    /// external display's, which is left to the system to mirror the
    /// screen on.
    fn of_the_app(session: &UISceneSession) -> bool {
        // SAFETY: the session's own name for its kind, and UIKit's for the
        // app's own; both there for as long as the app is.
        unsafe { *session.role() == *UIWindowSceneSessionRoleApplication }
    }

    /// `scene` has come: kept, should it be the app's own window scene, and
    /// whether it was.
    fn connected(scene: &UIScene, session: &UISceneSession) -> bool {
        if !of_the_app(session) {
            // SAFETY: as in `of_the_app`.
            info!("the game's scene: UIKit offered one of another kind ({}), left alone", unsafe { session.role() });
            return false;
        }
        if !scene.is_kind_of::<UIWindowScene>() {
            warn!("the game's scene: UIKit offered one that is no window's, left alone");
            return false;
        }
        // SAFETY: a window's scene, as just asked of it.
        let scene: Retained<UIWindowScene> = unsafe { Retained::cast(scene.retain()) };
        // SAFETY: the main thread's scene, as UIKit calls its delegate on.
        let size = unsafe { scene.coordinateSpace() }.bounds().size;
        info!("the game's scene has come, {:.0} by {:.0} points", size.width, size.height);
        SCENE.with(|kept| kept.replace(Some(scene)));
        true
    }

    /// `scene` has gone: let go of, should it be the game's. The window
    /// waits in no scene for the next.
    fn disconnected(scene: &UIScene) {
        let ours = SCENE.with(|kept| {
            let mut kept = kept.borrow_mut();
            let ours = kept.as_deref().is_some_and(|ours| std::ptr::eq::<UIScene>(&**ours, scene));
            if ours {
                *kept = None;
            }
            ours
        });
        if ours {
            info!("the game's scene has gone: its window waits for the next");
        }
    }

    /// The scene to put the window into: the one UIKit gave the delegate,
    /// or, should it never have made one, the app's own among those it has,
    /// one in front first.
    fn the_scene(main: MainThreadMarker) -> Option<Retained<UIWindowScene>> {
        if let Some(scene) = SCENE.with(|kept| kept.borrow().clone()) {
            return Some(scene);
        }
        let application = UIApplication::sharedApplication(main);
        let mut found: Option<(Retained<UIWindowScene>, bool)> = None;
        // SAFETY: the app's scenes, each read and only the one kept.
        unsafe {
            for scene in application.connectedScenes().iter() {
                if !scene.is_kind_of::<UIWindowScene>() || !of_the_app(&scene.session()) {
                    continue;
                }
                let in_front = scene.activationState() == UISceneActivationState::ForegroundActive;
                if found.as_ref().is_none_or(|(_, before)| in_front && !before) {
                    found = Some((Retained::cast(scene.retain()), in_front));
                }
            }
        }
        found.map(|(scene, _)| scene)
    }

    /// The window winit made for the game, and the view the game is drawn
    /// in: the view and its controller in winit's raw handle, in
    /// `bevy_winit`'s own map of winit's windows, which is there whether a
    /// frame has run or not (None while the map is being changed); and the
    /// window the view is in, or, should UIKit not have put it in one yet
    /// (it may do that only as the window is shown, which a window in no
    /// scene never is), the window among the app's whose root view
    /// controller is winit's.
    fn the_window(main: MainThreadMarker) -> Option<(Retained<UIWindow>, Retained<UIView>)> {
        let (view, controller) = bevy::winit::WINIT_WINDOWS.with(|all| {
            let all = all.try_borrow().ok()?;
            all.windows.values().find_map(|window| {
                let RawWindowHandle::UiKit(handle) = window.window_handle().ok()?.as_raw() else {
                    return None;
                };
                // SAFETY: winit's view, kept by its window, which the map
                // borrowed here keeps; asked on the main thread, as UIKit
                // wants.
                let view: &UIView = unsafe { handle.ui_view.cast::<UIView>().as_ref() };
                Some((view.retain(), handle.ui_view_controller))
            })
        })?;
        if let Some(window) = view.window() {
            return Some((window, view));
        }
        let controller = controller?.as_ptr().cast_const();
        #[allow(deprecated)]
        let windows = UIApplication::sharedApplication(main).windows();
        let window = windows.iter().find(|window| {
            window
                .rootViewController()
                .is_some_and(|root| std::ptr::eq(Retained::as_ptr(&root).cast::<std::ffi::c_void>(), controller))
        })?;
        Some((window.retain(), view))
    }

    /// Puts the game's window into its scene, if both are there, and says
    /// whether they were.
    fn look() -> bool {
        let Some(main) = MainThreadMarker::new() else {
            return false;
        };
        let Some((window, view)) = the_window(main) else {
            return false;
        };
        let Some(scene) = the_scene(main) else {
            return false;
        };
        put(&window, &view, &scene);
        true
    }

    /// Puts `window` into `scene`, as big as the scene, and shows it, the
    /// key window, with its `view` to be drawn; whatever of that it is
    /// already is left as it is, and it is never made the key window but
    /// as it is put in a scene or found hidden. Says so in the log as it is
    /// put in a scene.
    fn put(window: &UIWindow, view: &UIView, scene: &UIWindowScene) {
        // SAFETY: the main thread's window, view and scene, as UIKit's own
        // are.
        unsafe {
            let there = window.windowScene().is_some_and(|its| std::ptr::eq::<UIWindowScene>(&*its, scene));
            if !there {
                window.setWindowScene(Some(scene));
            }
            let bounds = scene.coordinateSpace().bounds();
            if window.frame() != bounds {
                window.setFrame(bounds);
            }
            if !there || window.isHidden() {
                window.makeKeyAndVisible();
                // Drawn, so that winit says so and Bevy runs its frames.
                view.setNeedsDisplay();
                info!(
                    "the game's window is in its scene, {:.0} by {:.0} points",
                    bounds.size.width, bounds.size.height
                );
            }
        }
    }

    /// The game's own look that its window is still in its scene and as big
    /// as it ([`look`]), once a second while it runs frames, and as the
    /// window is made: should UIKit have left it a size the scene no longer
    /// is, an iPad's window being changed in size, say. It is the
    /// delegate's to put it there in the first place (`look_soon`).
    ///
    /// The window is the main thread's, where winit keeps it and UIKit
    /// wants it asked: hence the marker, though every schedule runs there
    /// as it is (`one_thread_per_world`).
    pub(super) fn show_the_window(
        _on_the_main_thread: NonSendMarker,
        time: Res<Time<Real>>,
        made: Query<(), (With<PrimaryWindow>, Changed<RawHandleWrapper>)>,
        mut wait: Local<f32>,
    ) {
        *wait -= time.delta_secs();
        if made.is_empty() && *wait > 0.0 {
            return;
        }
        *wait = STILL_THERE;
        look();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `Info.plist` with nothing between its tags: what it says, however it
    /// is laid out.
    fn plist() -> String {
        let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/mobile/ios/Info.plist"))
            .expect("mobile/ios/Info.plist");
        let mut bare = String::new();
        for line in text.lines() {
            bare.push_str(line.trim());
        }
        bare
    }

    #[test]
    fn the_iphone_has_one_scene_whose_delegate_is_the_game_s() {
        let plist = plist();
        // The scene's say, and the one kind of scene the app has, its own.
        assert!(plist.contains("<key>UIApplicationSceneManifest</key><dict>"), "no scene manifest");
        assert!(
            plist.contains("<key>UIApplicationSupportsMultipleScenes</key><false/>"),
            "one scene, not several"
        );
        assert!(plist.contains("<key>UIWindowSceneSessionRoleApplication</key><array><dict>"));
        // Its delegate by the name the game makes it under.
        assert!(
            plist.contains(&format!("<key>UISceneDelegateClassName</key><string>{DELEGATE}</string>")),
            "Info.plist names another delegate than {DELEGATE}"
        );
        assert!(plist.contains("<key>UISceneClassName</key><string>UIWindowScene</string>"));
        // No storyboard: winit makes the window, and the scene would make
        // one of its own over it.
        assert!(!plist.contains("UISceneStoryboardFile") && !plist.contains("UIMainStoryboardFile"));
        // Said once, and not commented out: a comment holds no key.
        assert_eq!(plist.matches("<key>UIApplicationSceneManifest</key>").count(), 1);
        let uncommented = {
            let mut kept = String::new();
            let mut rest = plist.as_str();
            while let Some(start) = rest.find("<!--") {
                kept.push_str(&rest[..start]);
                rest = rest[start..].split_once("-->").map_or("", |(_, after)| after);
            }
            kept.push_str(rest);
            kept
        };
        assert!(uncommented.contains(&format!("<string>{DELEGATE}</string>")));
    }
}
