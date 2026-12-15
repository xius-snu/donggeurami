# Shipping 동그라미타운 to the App Store

Written 2026-09-21, when the Windows and Android builds were already working
and iOS was an empty directory. Read this before changing anything under
`mobile/ios` or in `codemagic.yaml`.

**The one constraint everything follows from: an iOS binary can only be
produced on macOS.** There is no cross-compiler and no Windows path. Apple's
linker, `actool`, `codesign` and `xcodebuild` are all macOS-only, and the App
Store will not accept a bundle assembled any other way.

So the question is never "how do I build iOS on Windows", it is "whose Mac".
The answer here is Codemagic's, for the length of each build.

---

## The route

```
  Windows (you)        GitHub          Codemagic (macOS)         Apple
  -------------        ------          -----------------         -----
  edit Rust       -->  git push  -->   rustup + cargo
  edit project.yml                     xcodegen generate
                                       xcodebuild archive
                                       codesign      <---- certificate +
                                       build .ipa           profile, minted
                                             |              via the API key
                                             |                     |
                                        TestFlight  <--------------+
                                             |
                                        your iPhone
```

**You never need a Mac, not even once.** The part people assume requires one —
creating a signing certificate, which normally means generating a certificate
signing request in Keychain Access — is done for you: an App Store Connect API
key lets Codemagic create both the distribution certificate and the
provisioning profile on Apple's servers.

GitHub is in the picture only because Codemagic builds from a git remote. It is
not doing any building. GitHub Actions could host the Mac instead, but its
macOS runners bill at 10x the Linux rate on private repos and you would have to
assemble the signing dance (fastlane match, or manual keychain work) by hand.
Codemagic does that part as a build setting. You already have an account there;
use it.

---

## Part 1 — Apple, in a browser (~10 minutes, once)

### 1.1 Register the App ID

developer.apple.com/account -> **Certificates, Identifiers & Profiles** ->
**Identifiers** -> **+** -> *App IDs* -> *App*.

- Description: `Donggeurami Town`
- Bundle ID: **Explicit**, `town.donggeurami.app`
- Capabilities: none. The game has no push, no iCloud, no sign-in.

`town.donggeurami.app` matches the Android `applicationId` exactly. It is baked
into `mobile/ios/project.yml` and `codemagic.yaml`, two lines each; change it
in both or not at all. `mobile/ios/Info.plist` reads
`$(PRODUCT_BUNDLE_IDENTIFIER)` and never carries the literal.
**It cannot be changed after 1.3.**

The plain `town.donggeurami` was the first choice and is now permanently
unusable. It was attached to an app record that was later deleted, and Apple
retires a bundle ID the moment a record claims it — deleting the app does not
give it back, and it will never reappear in the **New App** dropdown no matter
how long you wait or whether the identifier still exists under **Identifiers**.
There is no appeal and no workaround; a new identifier is the only route, which
is what the `.app` suffix is. Do not delete an app record you might want the ID
for again.

`bundleIdPrefix` in `project.yml` deliberately stays `town.donggeurami`:
XcodeGen only applies it to targets that have no explicit
`PRODUCT_BUNDLE_IDENTIFIER`, and it is still a true prefix of the new ID.

### 1.2 The App Store Connect API key — already done

This account already ships another app through Codemagic, and the Developer
Portal integration is **team-level**: the key added for that app authorises
this one too. Codemagic also holds the private key for the distribution
certificate from that app, and a distribution certificate is shared across all
apps on the account, so it is reused rather than minting a second one against
Apple's per-account limit.

**But a working key and certificate are not enough, and this is the trap.** The
`ios_signing` block in `codemagic.yaml` does not ask Apple for anything. It is
a lookup over the signing files already stored in **Team settings** -> **Code
signing identities**, and a *provisioning profile is per bundle ID* even though
the certificate is not. The other app having shipped successfully proves the
key, the role and the certificate all work, and proves nothing whatsoever about
this app.

So before the first TestFlight build, generate the profile once: Codemagic ->
**Team settings** -> **Code signing identities** -> **iOS provisioning
profiles**, using the API key, bundle ID `town.donggeurami.app`, type **App
Store**. Skipping this fails the build inside Codemagic's own signing step,
before any script runs, with a single line and no other log output:

```
No matching profiles found for bundle identifier "town.donggeurami.app"
and distribution type "app_store"
```

That message names profiles, so it reads like an Apple permissions problem. It
is not. Do not go audit the key role, the identifier or the certificate — they
are almost certainly fine. The alternative, if you would rather the build be
self-sufficient, is the CLI path in the note at the end of this section.

One thing worth checking rather than assuming, at appstoreconnect.apple.com ->
**Users and Access** -> **Integrations**: the key needs the **App Manager**
role. *Developer* cannot create provisioning profiles, and the build dies at
the signing step with an error that never mentions the role.

(If the key ever has to be replaced: create it under **Team Keys** -> **+**,
download the `.p8` immediately — Apple shows it exactly once — and keep the
Issuer ID from the top of the page and the Key ID from the row with it.)

### 1.3 Create the app record

appstoreconnect.apple.com -> **Apps** -> **+** -> **New App**

- Platform: iOS
- Name: `Donggeurami Town`. The store name must be unique across the entire
  App Store. `CFBundleDisplayName` in `mobile/ios/Info.plist` was set to match
  it, so the home screen label and the store listing agree. They are allowed to
  differ — Apple does not object — but if you ever want them to, change the
  plist rather than the record: renaming the record is the harder side.

  Android still labels the icon `동그라미타운`
  (`mobile/android/app/src/main/AndroidManifest.xml`). The two platforms
  deliberately disagree; there is no Play listing yet to match.
- Primary language: English (U.S.). This matches the `en` that
  `$(DEVELOPMENT_LANGUAGE)` resolves to for `CFBundleDevelopmentRegion`.
- Bundle ID: `town.donggeurami.app`, the identifier from 1.1
- SKU: `donggeurami-town-001`

Registered 2026-09-21. None of this is visible from the repo, which is why it
is written down: the record is the thing `submit_to_testflight` uploads into.

Without this record the build still compiles and signs, but the TestFlight
upload at the end fails — there is nowhere to put it.

---

## Part 2 — Codemagic, in a browser (~2 minutes, once)

1. **Connect the repository** and add it as a new app. Codemagic finds
   `codemagic.yaml` at the repo root by itself; there is nothing to configure
   in the UI. The Developer Portal integration of the account the app is in
   (your personal account, or a team) applies automatically — apps do not
   each get their own, but an app sees only its own account's keys.
2. **Match the key name.** `integrations.app_store_connect` in
   `codemagic.yaml` is a lookup by *name* into that account's settings ->
   **Integrations** -> **Developer Portal** -> **Manage keys**. It is the name,
   not the Key ID. Getting this wrong fails the build immediately, before any
   compiling, which at least makes it cheap to discover:

   ```
   App Store Connect integration "codemagicflutter" does not exist
   ```

   Here the key is named **`xius`** (Key ID `V7LWVPD7Z9`). Until 2026-10-08
   the file said `codemagicflutter`, a name taken for the Flutter app's key on
   the belief that the integration was shared; the app's account has no key
   by that name, and the 1.0.1 build stopped on the line above. Renaming a
   key in Codemagic would break any other app that names it.
3. **Add the signing secret.** In the app's settings -> **Environment
   variables**: name `CERTIFICATE_PRIVATE_KEY`, group `code-signing`,
   **Secret** ticked, and as the value the whole of a private key made once
   with

   ```
   ssh-keygen -t rsa -b 2048 -m PEM -f ios_distribution_private_key -q -N ""
   ```

   BEGIN and END lines included. The first build mints an Apple Distribution
   certificate from it and later builds reuse that one. Keep the file: a new
   key means another certificate, and Apple allows three.

---

## Part 3 — GitHub (once)

The repo has no commits yet. From the project root:

```bash
git add -A
git commit -m "Windows, Android and iOS builds"
git branch -M main
git remote add origin https://github.com/<your-account>/RoundTown.git
git push -u origin main
```

Private is fine — Codemagic builds private repos on the free tier.

`.gitignore` already keeps `target/`, the `.exe` and the `.apk` out. Run
`git status` before the first push anyway; a 100 MB APK in git history is not
worth the cleanup.

---

## Part 4 — The first build

In Codemagic, pick the **iOS · TestFlight** workflow and press *Start new
build*. Expect **15–25 minutes** the first time — it is compiling Bevy from
scratch. Later builds reuse the cached `target/` and take a few minutes.

When it finishes, the build appears in App Store Connect -> your app ->
**TestFlight**, in *Processing* for another 5–30 minutes. Add yourself under
**Internal Testing** and it shows up in the TestFlight app on your phone.

After that, releases are tag-driven:

```bash
git tag ios-1.0.1 && git push origin ios-1.0.1
```

### Before a tag: type-check it on the PC

The Windows PC cannot build the app, but since 2026-11-15 it can check that
it compiles, in a minute and a half, where a failed Codemagic build costs
its minutes and a round trip:

```bash
bash mobile/ios/check_on_windows.sh
```

That is `cargo check --target aarch64-apple-ios` of the binary and profile
`build_rust.sh` builds. Every line the iPhone compiles is type- and
borrow-checked, the ones behind `target_os = "ios"` among them, which no
other build on the PC reads. **Nothing is linked, signed, bundled or run**:
a pass says the Rust compiles, not that the app works.

Until then it was held that this could not be done, because three crates
compile a little C for the iPhone as they are built (blake3, ring,
tracing-oslog) and want Apple's compiler and SDK. `cargo check` never links
what they compile, so `mobile/ios/stand_in_cc.rs` stands in for the
compiler and the archiver and makes empty ones. A crate that read Apple's
headers as it was built (bindgen) would end this; none does (the audio's
bindings are objc2's, written out).

It keeps its own `target` in the temporary folder (some 700 MB, safe to
delete), so the game's own is not disturbed. First used before
`ios-1.0.2-16`, the first iOS build in 37 commits: no errors.

---

## How the build actually works

Worth understanding, because it is not the arrangement most iOS tutorials
describe.

**The app target compiles nothing.** Bevy 0.19 builds iOS apps as a plain Rust
*binary*, not as a static library that Xcode links — see
`examples/mobile/build_rust_deps.sh` upstream, which `mobile/ios/build_rust.sh`
follows. `cargo build --target aarch64-apple-ios --bin donggeurami_town_pc`
produces a finished Mach-O executable, `lipo` copies it to
`$TARGET_BUILD_DIR/$EXECUTABLE_PATH`, and Xcode's only jobs are wrapping it in
a bundle, copying the assets, compiling the icon, signing and packaging.

Three consequences that look like bugs but are not:

- **There is no dSYM.** Xcode never ran a link step, so `dsymutil` has nothing
  to read. TestFlight crash reports will not be symbolicated. Apple treats a
  missing dSYM as a warning, not a rejection.
- **`#[bevy_main]` does nothing on iOS.** In Bevy 0.19.1 that macro only emits
  the Android `android_main` entry point. Older Bevy versions also emitted a
  `main_rs` symbol for an Objective-C shim to call; that is gone, and it is not
  needed, because a Rust `bin` already has a real C `main`. UIKit gets started
  from inside `EventLoop::run`, by winit.
- **`assets/` is a folder reference, not a group.** The tree is copied verbatim
  to `RoundTown.app/assets/`, which is exactly where Bevy looks: `bevy_asset`'s
  `get_base_path()` returns `current_exe()`'s parent, and on iOS that is the
  bundle root. This also ships the `.blend` sources, about 700 KB, the same way
  the APK does. Filter them in `project.yml` if that ever matters.

**The `.xcodeproj` is generated, not committed.** `mobile/ios/project.yml` is
89 readable lines; the `project.pbxproj` it expands to is 300 lines of plist
that cannot be meaningfully reviewed from Windows. `xcodegen generate` runs on
the build machine. The only thing a committed project would add is signing
configuration, which Codemagic rewrites at build time anyway.

**The SDK requirement is satisfied for free.** Since 2026-04-28 Apple rejects
uploads not built with the iOS 26 SDK. `rustc` takes the SDK from `$SDKROOT`
and the minimum OS from `$IPHONEOS_DEPLOYMENT_TARGET`, both exported by Xcode,
and records them in the binary's `LC_BUILD_VERSION`. `environment.xcode` is set
to `latest` rather than pinned for exactly this reason — the requirement moves
every year.

---

## Screenshots and the rest of the listing

Run the **iOS · Simulator smoke test + store screenshots** workflow. It boots a
6.9" iPhone and a 13" iPad simulator, installs the app, lets it render, and
returns PNGs at the two sizes App Store Connect still demands — **2868×1320**
and **2752×2064** in landscape, from which Apple scales every smaller device.
The rotation direction is a guess; `mobile/ios/simulator_screenshots.sh` says
how to flip it if the world comes out upside down.

It also captures the app's stdout to `screenshots/*.log`. That is the iOS
equivalent of the `adb logcat -d | grep RustStdoutStderr` loop in
`RENDERING.md`, and it is how you learn that the game panicked on launch
instead of guessing from a black screenshot.

**Treat a clean simulator run as "it starts", not "it renders correctly."** The
simulator's Metal is not the phone's Metal. `RENDERING.md` is a long argument
for trusting hardware over inference, and it applies here too. Bevy itself
takes different paths on the two: GPU light clustering, and cube-array shadow
maps, only on a device.

**On the phone itself, the game keeps a log you can read** (since 1.0.2,
`src/log_file.rs`): `log.txt` in its Documents, which the Files app shows
under On My iPhone -> Donggeurami Town (`UIFileSharingEnabled` in
`Info.plist`). It is the last launch's log, from the GPU Bevy found to every
warning, and any panic with the thread it happened on; share it from Files.
Nothing else is in Documents: the town save and the device's secret are in
Library.

Still to fill in by hand, in App Store Connect:

| Item | Notes |
|---|---|
| Privacy policy URL | **Required for every app.** This is the item that most often blocks a first submission. Since 2026-10-08 the game plays online and keeps an account for every device (`SERVER.md`), so the policy has to say what is kept and why; `MULTIPLAYER.md`, "Before a public online release", lists what Korea's privacy law asks of it. |
| App Privacy | No longer *Data Not Collected* (that was true while the game had no networking). Online it keeps, per device: an account id, a generated name, coins and their history, and what is built in House Builder, all to run the game, none for tracking. |
| Age rating | The questionnaire. Online, players see each other's generated names and houses: answer its user-content questions accordingly. |
| Category | Games, then likely Adventure or Casual |
| Description, keywords, support URL | Free text |
| Export compliance | **Answered by hand on every upload, for now.** `ITSAppUsesNonExemptEncryption` was `false` in `Info.plist`, written while the game used no encryption beyond Apple's own. Since 2026-10-08 it encrypts with code of its own: TLS through rustls for the login, and ChaCha20-Poly1305 through netcode for the game's packets. So from 1.0.1 the key is left out (Hajun's call, 2026-10-08), and each build waits in TestFlight as *Missing Compliance*, unavailable to testers, until the questions are answered on its page (TestFlight -> the build -> *Manage*). Standard algorithms in a game usually qualify for the mass-market exemption, but that is a legal answer to get right, not to guess (`MULTIPLAYER.md` also notes France). Once it is settled, put the key back in `Info.plist` with that answer so uploads stop asking. |

When TestFlight looks right on the phone, flip `submit_to_app_store` to `true`
in `codemagic.yaml`, or press *Submit for Review* in App Store Connect. A first
review is typically 24–48 hours.

---

## Pushes (since 2026-11-27)

The app asks Apple for a push token (`src/push.rs`, `mod ios`): a delegate
of its own for UIKit, winit setting none, and `UNUserNotificationCenter`'s
question, the first time you stand in the town online. It is signed with
`aps-environment` (`mobile/ios/RoundTown.entitlements`, named by
`project.yml`'s `CODE_SIGN_ENTITLEMENTS`), so **before the next `ios-*`
tag**, at developer.apple.com: Identifiers, `town.donggeurami.app`, tick
**Push Notifications**, save; Profiles, delete the App Store profile of
`town.donggeurami.app`, for Codemagic's `fetch-signing-files --create` to
make one with push in it. Otherwise the build stops at signing, the
profile lacking the entitlement. **Done on 2026-11-28** (by an agent of
Hajun's, from instructions written here), after a build started by hand
in Codemagic on the 27th failed to archive: Push Notifications on (no
Broadcast), the profile "Donggeurami Town ios_app_store ..." removed, and
a key "RoundTown APNs" (Sandbox & Production, team scoped) made and put
on the VM. Two older APNs keys of the account and an iOS Development
profile "donggeurami", invalid since, were left as they were. The key the server pushes with is a Key of
its own there (Keys, + , Apple Push Notifications service): `SERVER.md`,
"Pushes". The code is type-checked here and has never run: ask for the
phone's `log.txt` first ("Apple has given this phone its token", or why
not).

## The sounds (since 2026-12-02)

Hajun, 2026-12-02: "the sound effects and the music too, they work
perfectly on android, but not on iphone - i dont hear the music or the sfx
at all". Two things, the first certain and the second likely; the whole
account is at the top of `docs/town.md`.

**1. The iPhone's app had no sounds in it.** The music and the sound
effects are kept out of git (`.gitignore`: the repository is public, and
nobody has said they may be handed on), the APK is built on the PC that
has them, and this build is made from the repository. `assets/` goes into
the app as a folder, whatever is in it, so the app was built without
complaint and played nothing.

So the sounds are in the repository **locked**, `mobile/ios/sounds/`, and
the TestFlight workflow opens them into `assets/sounds/` as its second
step, "Open the game's sounds" (`mobile/ios/unlock_sounds.sh`), before
anything is compiled:

- Each sound is locked under a key of its own, made as it is locked and
  kept nowhere (AES-256), and that key is locked to the **public half of
  the key the app is signed with** (RSA, 2,048 bits;
  `mobile/ios/sounds/key.pub.pem`, which is no secret). Only its private
  half opens them, which is `CERTIFICATE_PRIVATE_KEY`, the one secret this
  build has had since its first day. Nothing new to set up in Codemagic.
- `mobile/ios/sounds/list` names each sound by its SHA-256 and where it
  goes; the step checks every one against it as it comes out, and **stops
  the build** if the key is another, or a sound does not come out as it
  went in. A build that went on without them would look finished.
- **After putting in or changing a sound** (`assets/sounds/`, on the PC):
  `bash mobile/ios/lock_sounds.sh`, and commit `mobile/ios/sounds/`. Only
  what changed is locked again. A unit test fails until then
  (`sound::tests::the_sounds_locked_for_the_iphone_are_the_ones_here`).
- The simulator workflow has no key and opens nothing: it is silent, and
  is for pictures.
- Tried on the PC with the key's own file, as a file and as the variable
  Codemagic has it in: all nine come out byte for byte. **Not tried:**
  Codemagic's own machine (the Mac's `openssl` is LibreSSL, the PC's
  OpenSSL 3; the script keeps to what both have), and that the key
  Codemagic holds is the one on the PC (`ios_distribution_private_key`,
  made the day signing was set up, 2026-10-08). If it is not, the step
  says so in the build's first minutes, and the way out is in the table
  below.

**2. The phone was told nothing of the game's sound.** An app that names
no audio session has Apple's "solo ambient", which is silent while the
switch on the phone's side is at silent, and cpal, which both of the
game's outputs are opened by, names none. The game now says **playback,
mixed with others** before anything opens the device (`src/sound/session.rs`,
`sound::session::Ready`, put before Bevy's audio in `plugins`): heard
whatever the switch says, at the phone's volume, other apps' sound playing
on, which is how it is on Android. `session::HEARD_ON_SILENT`, off, makes
it "ambient", which the switch silences, as it does most iPhone games:
Hajun's to say. The app has no leave to play in the background and does
not.

What the phone answered is in `log.txt` as the app opens:

```
the iPhone's sound: AVAudioSessionCategoryPlayback (options 0x1), 48000 Hz, 2 channels, ...ms at a time ..., the phone's volume at 60%, nothing else playing, out by Speaker
the sound effects play straight out: cpal, 48000 Hz, 2 channels, F32, Fixed(256) frames at a time
the music is taken up to play: Milk Tea (Town)
```

A sound whose file is not in the app is Bevy's `Path not found:
.../sounds/...` there, and no "taken up" line. **None of this has run on
an iPhone**: it is type-checked (`check_on_windows.sh`), and the rest is
read off the bindings and Apple's documents.

**Not done: the music after a call.** A call, an alarm or Siri takes the
phone's sound and stops the app's outputs. The sound effects' output is
the game's own: it is started again as the app comes back to the front,
and opened again if the device stops asking it for sound
(`effects::Pulse`). The music's is Bevy's, which gives no way to start it
again, so the music may stay silent after a call until the app is opened
afresh. Mending that means the music going out by the game's own output.

## The scene (since 2026-12-15)

Hajun, 2026-12-15: "my friend who uses iphone 17 pro max just downloaded
build 100 for the first time from testflight, and when he tried to open
it, it crashed and gave the notification like donggeurami town crashed
would u like to share with the developer thing. meanwhile i think it works
fine on my gf iphone 16 pro/max ... fix this crash bug. and make it
crashless throughout mobile devices iphone/ipads"; and "my gf's phone is
iphone 16 pro max".

**The likeliest reason** (no crash report, no `log.txt` and neither
phone's iOS version were seen here): **Codemagic's `xcode: latest` has
been Xcode 27.2 since 2026-11-29** (Codemagic's "What's new"; build 54
of 2026-11-18 was still built with the iOS 26.5 SDK, `docs/building.md`).
An app built with the iOS 27 SDK that has not taken up UIKit's scenes
is stopped by UIKit as it opens **on iOS 27** ("UIScene life cycle is
required for apps built with this SDK", a trap in
`_UIApplicationEvaluateRuntimeIssueForNoSceneLifecycleAdoption`; Apple's
TN3187); iOS 26 opens the same build. winit 0.30, which starts UIKit for
Bevy, has no scenes, and `Info.plist` said nothing of them. So build 100,
if it was built after 2026-11-29, is stopped on any iPhone or iPad on iOS
27 and opens on any on iOS 26: the friend's on 27 and the girlfriend's on
26 would be that. **Should the 16 Pro Max be on iOS 27 with build 100 on
it, this is not the reason**: ask for `log.txt` off the 17 Pro Max (it is
written up to the trap) and TestFlight's crash report.

**What was done** (`src/scene.rs`, `mobile/ios/Info.plist`; type-checked
here and **run nowhere**):

- `Info.plist` has a `UIApplicationSceneManifest`: one scene of the app's
  own kind (`UIApplicationSupportsMultipleScenes` false: an iPad opens no
  second window of it), no storyboard, its delegate
  `RoundTownSceneDelegate`, a class of the game's own that `scene::plugin`
  makes known to the Objective-C runtime early in `main`, before
  `App::run`, where winit starts UIKit, which makes the delegate by that
  name. A test holds the name and the file together.
- winit makes its window with `initWithFrame:`, in no scene, and a window
  in no scene is never shown in an app of scenes. **The delegate puts it
  into the scene** (`put`): as big as the scene, the key window, its view
  to be drawn. It looks as the scene comes, comes to the front and becomes
  active, and every 30 ms after (every half second after nine seconds)
  until winit has made the window, which it does as the app becomes active
  (`UIApplicationDidBecomeActiveNotification`, which UIKit posts in an app
  of scenes too). It looks on a timer of its own
  (`performSelector:withObject:afterDelay:`), and only from that timer:
  winit takes what the window does as it is put (made the key window,
  resized) as events, and panics at one that comes between two turns of
  the run loop (`try_user_callback_transition`), which a timer never does.
  **Nothing of Bevy's could do it**: on an iPhone Bevy runs a frame only
  once the window has been drawn (`bevy_winit`'s
  `ran_update_since_last_redraw`, cleared only by a `RedrawRequested`,
  which winit sends on iOS only from its view's `drawRect:`), and a window
  in no scene is never drawn: a system of the game's would have run once,
  before the window was made, and the screen stayed black. The window is
  found in `bevy_winit`'s map of winit's windows (`WINIT_WINDOWS`), frame
  or no frame: the window the view in its raw handle is in, or, should
  UIKit not have put the view in a window yet (it may do that only as the
  window is shown), the window among the app's whose root view controller
  is the handle's. Into the next scene should UIKit let the scene go and
  give another, the app long in the background; and once a second while
  frames run the game itself looks that the window is in its scene and as
  big as it (`ios::show_the_window`).
- Every call UIKit makes of the delegate runs under `catch_unwind`: a
  panic out of a call from Objective-C ends the app.
- **An Objective-C exception nobody caught is written into `log.txt`**
  (`log_file::exceptions`, the same day): its name, its reason and where
  it was thrown, and then it is handed on, the app ending as it would
  have. UIKit's traps, iOS 27's among them, are no exceptions: only
  TestFlight's crash reports have those.

**What `log.txt` says of it**: "the game's scene: UIKit may make its
delegate, RoundTownSceneDelegate" as the app opens; "the game's scene has
come, 956 by 440 points"; "the game's window is in its scene, 956 by 440
points". A black screen with the first line and not the second is a scene
that never came or a delegate never made; with the second and "still
looked for", a window winit never made, or one not found.

**iPads**: from the iOS 27 SDK on `UIRequiresFullScreen` is ignored
(TN3192): an iPad shows the game in a window of any size and shape,
narrower than it is tall too, which UIKit sizes as the scene. Looked
through for what would end the game in such a window: every `clamp`
whose bounds come from the screen keeps its upper bound from going under
its lower, every division by the window's size is guarded or in a test,
and no texture is sized from the window (a zero or a huge one would have
Bevy quit). How the town and the buttons look in a tall window was not
looked at.

**Checked**: the iPhone's type-check (`mobile/ios/check_on_windows.sh`)
of the code as it stands, no warning from the new code; the test that
holds `Info.plist` and the delegate's name together, passing on the
desktop (`cargo test --lib scene::`); `Info.plist` read by Python's
`plistlib`; the simulator's script read by `bash -n`; winit's,
`bevy_winit`'s and the bindings' sources read for every call and every
order of events above. **Not checked**: anything run, on a simulator, an
iPhone or an iPad. **Codemagic's simulator workflow is the first place
it can be seen** (`ios-simulator`, started by hand on a pushed commit:
an iPhone 17 Pro Max and an iPad Pro 13-inch on the newest runtime, iOS
27, which keeps the trap). Since that day its script
(`simulator_screenshots.sh`) says whether the game still runs after its
25 seconds and keeps, beside the pictures, the game's `log.txt`
(`<device>-game.log`), what the system logged of it
(`<device>-system.log`, where UIKit's trap says "UIScene life cycle is
required"), and any crash report (`<device>-crash-*.log`): Bevy's log
goes to the system's on iOS, not to the console the script kept alone
until then. Its pictures should show the town, its `-game.log` the three
lines. Then a TestFlight build on the friend's phone: `ios-1.0.2-19`, or
one started by hand on the pushed commit, as build 100 most likely was;
Hajun's to start either way.

**My calls**: the delegate's own timer and its 30 ms; one scene; the
size looked at once a second, not every frame; and not pinning
`codemagic.yaml` to `xcode: 26.x` instead, which would have kept the
trap away until April 2027, when an upload has to be built with Xcode 27
(`docs/building.md`). Pinning it is the way back should the scene not
work on a phone: a build by hand with Xcode 26 opens on iOS 27.

## When it breaks

| Symptom | Cause |
|---|---|
| `env: bash\r: No such file or directory` | A script was checked out with CRLF. `.gitattributes` pins `*.sh` to LF; confirm it was committed. |
| `ld: library 'System' not found` | Xcode's toolchain shadowed the system `cc`. `build_rust.sh` resets `PATH` for exactly this (rust-lang/rust#80817) — check that reset survived an edit. |
| `No matching profiles found for bundle identifier` | The App ID from 1.1 was never registered, or the API key has *Developer* rather than *App Manager*. |
| `does not contain a scheme named "RoundTown"` | `xcodegen generate` did not run, or the `schemes:` block was deleted. Schemes Xcode auto-creates are per-user and invisible to `xcodebuild`. |
| `Invalid Bundle. ... does not contain a bundle executable` | `lipo` wrote somewhere other than the archive. `$TARGET_BUILD_DIR` is the correct variable for both normal and archive builds, but upstream Bevy only ever exercises the normal one — this is the least-proven line in the pipeline. |
| `ITMS-91053: Missing API declaration` | A required-reason API Apple found in the binary is missing from `PrivacyInfo.xcprivacy`. The mail names the category; add it with the matching reason code. `NSPrivacyAccessedAPICategoryUserDefaults` / `CA92.1` is the likely next one. |
| `90474` ... `you need to include all of the ... orientations to support iPad multitasking` | `UIRequiresFullScreen` came out of `Info.plist`. A landscape-only iPad app has to opt out of multitasking with it. From the iOS 27 SDK on it no longer opts out (TN3192), and the iPad has to take every orientation. |
| The build stops at **Open the game's sounds**: `locked to another key than the one this build has` | Codemagic's `CERTIFICATE_PRIVATE_KEY` is not the key whose public half is `mobile/ios/sounds/key.pub.pem` (the PC's `ios_distribution_private_key`). Give the build that key too: Codemagic, the app's Environment variables, a new one named `RT_SOUNDS_KEY` in the group `code-signing`, marked Secret, the whole of the PC's key file pasted in, BEGIN and END lines included. The script looks at it first. Nothing else changes; the app is still signed with the other. |
| The build stops at **Open the game's sounds**: `did not come out as it went in`, or `is on the list and not in` | A sound was locked and not all of `mobile/ios/sounds/` committed. On the PC: `bash mobile/ios/lock_sounds.sh`, commit that folder whole, build again. |
| The app is silent, or has no music, or no effects | Ask for `log.txt` before anything ("The sounds", above, has the three lines to look for). `Path not found` for a sound: built without it (was it a build of the workflow with the key, from a commit that has the step?). `the phone's volume at 0%`: the phone is turned down. No `the iPhone's sound` line at all: the app is older than 2026-12-02. |
| Crashes the moment it opens ("Donggeurami Town crashed", TestFlight asking to share), on iOS 27 alone | Built with Xcode 27 (Codemagic's `latest` since 2026-11-29) with no `UIApplicationSceneManifest` in `Info.plist` (TN3187). "The scene", above: never take it out. |
| Opens on a black screen, since 2026-12-15 | The window not put into its scene: `log.txt`'s three lines ("The scene", above). |
| Build stuck in *Processing* | Normal. 5–30 minutes. |
| Runs in the simulator, dies on the phone | The hard case, because reading device logs normally needs a Mac. Without one: App Store Connect -> TestFlight -> **Crashes**, and since 1.0.2 the game's own `log.txt`, below. |
| Opens on a black screen and stays open | A panic on the render thread: Bevy asks to quit, iOS refuses, and the app stops with nothing drawn. A login with no join in the server's log is this. Open **Files -> On My iPhone -> Donggeurami Town -> `log.txt`** (on a Korean iPhone: **파일 -> 둘러보기 -> 나의 iPhone -> Donggeurami Town -> log**): the last launch's log, with any panic and the thread it was on. 1.0.1 to 1.0.3 did this on Hajun's iPhone (2026-10-08): "can only access UIView on the main thread", from the render world run on one thread (`one_thread_per_world`), which on Apple platforms it no longer is (`RENDERING.md`). The simulator workflow would have shown it too, as `target_os` is `ios` there as well: run it after any change to threads or executors. |

---

## Do not

- **Do not remove `NoIndirectDrawing`** from the camera spawn. `RENDERING.md`
  records what it cost to find out why it is there. On Metal it is probably
  unnecessary, and it does give up GPU culling — but "probably" is the word
  that wasted two days on Android. If you want it gone on iOS, prove it on a
  device first.
- **Do not add `#[cfg(target_os = "ios")]` to `src/sky.rs`.** One shared
  rendering path across all three platforms is the rule that made the APK
  correct. iOS does not get an exception.
- **Do not turn on `recognize_pinch_gesture` or `recognize_rotation_gesture`**
  in `window_settings`. A UIKit recognizer cancels the touches it recognizes
  its gesture in, and a thumb on the stick with another on the jump button
  reads as a pinch or a turn: the stick went dead until lifted, and a
  running jump onto the fountain fell short (1.0.2 build 15; found in
  winit's source, both off in the builds after it). Pinching zooms through
  the game's own two-finger reading, as on Android.
- **Do not commit a sound as it is**, nor the private key, nor print the
  key in a build's log. The repository is public: the sounds are in it
  only locked (`mobile/ios/sounds/`, "The sounds" above), and what opens
  them is the key the app is signed with.
- **Do not commit the generated `.xcodeproj`.** It will drift from
  `project.yml`, and then nobody can tell which one is authoritative.
- **Do not edit `CFBundleVersion` by hand.** CI overwrites it with the
  Codemagic build number, the only value guaranteed to keep increasing.
  `CFBundleShortVersionString` is the one you bump for a release.
- **Do not upload a portrait screenshot.** App Store Connect rejects dimensions
  that are not on its list, and the game is landscape-only.

---

## Cost

The free Codemagic tier is **500 macOS minutes a month**, roughly 20 cold
builds and many more warm ones — `$HOME/.cargo`, `$HOME/.rustup` and `target/`
are all cached between builds. That is why the TestFlight workflow is
tag-triggered rather than push-triggered: a cold build on every commit would
burn the month in a week. Apple's side is the $99/year developer program you
already have.
