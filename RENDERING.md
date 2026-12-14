# Rendering notes — matching the APK to the Windows build

Written 2026-09-21 after three wrong fixes and one right one. Read this before
changing anything about materials, transparency, colour or the camera's render
settings. It will save you a day.

Engine: Bevy 0.19.1. Device the Android findings come from: **Galaxy S26 Ultra
(SM-S948N), Adreno 840 / SM8850, Vulkan, Android 16.**

---

## The one rule

**Windows and Android run the same rendering code.** `src/sky.rs` has zero
`#[cfg(target_os = ...)]` in it and should stay that way. The sea, sky, clouds
and sun are identical code on both platforms, using real `AlphaMode::Blend` and
`AlphaMode::Add`.

(When this was written there was also a day–night cycle, with a moon and stars.
It was taken out on 2026-09-23, the sun fixed at mid-morning, and came back on
2026-10-16 with street lamps lit through the night: "Night and the street
lamps", below.)

There is exactly **one** Android-specific rendering line in the whole project:

```rust
// src/lib.rs, in the camera spawn
#[cfg(any(target_os = "android", target_os = "ios"))]
NoIndirectDrawing,
```

Do not remove it. Everything else about mobile rendering follows from that.
(On the desktop, `RT_PREPROCESSING=gpu` puts the same on its camera, to draw
as the phones do, and `RT_PREPROCESSING=cpu` draws as Bevy has an Adreno 730
or older draw: "Not every GPU is drawn the same way", below.)

---

## Why `NoIndirectDrawing` is load-bearing

Bevy logs this on the Adreno 840 at startup:

```
INFO bevy_render::batching::gpu_preprocessing: GPU preprocessing is fully supported on this device.
```

So Bevy drives its render phases with indirect draws and GPU culling. The driver
accepts all of it and then **silently drops everything queued into the sorted
`Transparent3d` phase.** The opaque phase draws perfectly. The result is a scene
with no water, no clouds, no sun/moon glow and no stars, and a sky that is just
`ClearColor`.

The thing that makes this so expensive to diagnose: **logcat is completely
clean.** No validation error, no wgpu error, no naga warning, no pipeline
creation failure. The pipelines compile, the render pass is recorded, the draws
produce nothing. You cannot find this by reading the engine source, because from
the engine's side everything is correct.

Bevy already carries workarounds for exactly this class of bug — see
`is_non_supported_android_device` in
`bevy_render-0.19.1/src/batching/gpu_preprocessing.rs`, which disables GPU
preprocessing for Adreno ≤730 and Mali drivers <48. The Adreno 840 is not on that
list but has the same problem. If a newer chip shows the same symptom, this is
the first thing to try. The GPUs on that list draw a third way, the processor
working out where every mesh is, which neither the PC nor the S26 takes: it is
what Hajun's Galaxy Tab S8 Ultra drew by when it showed only faces (2026-12-10,
below).

`NoIndirectDrawing` (`bevy::render::view::NoIndirectDrawing`) drops the camera
back to direct draws. Bevy's docs note it "generally reduces rendering
performance" because it gives up GPU culling. At this scene's size — ~144 cloud
puffs, a handful of meshes, two directional lights — that is not measurable. If the world grows a lot, revisit whether it can be scoped more
narrowly. It must be added **when the camera is first spawned**; adding or
removing it later is documented as unspecified behaviour.

---

## Ruled out on device — do not re-test these

Each of these was tested on the actual phone by installing a build and taking a
screenshot. They are **not** the problem, and two of them cost a wasted build
each:

| Suspect | Verdict |
|---|---|
| MSAA | 4× MSAA works fine once indirect drawing is off. Android uses the same `Msaa::Sample4` default as Windows. No `Msaa::Off`, no FXAA needed. |
| `AlphaMode::Add` | Works. It is ordinary premultiplied blending, not a special GPU feature. |
| `cull_mode: None` / `double_sided: true` | Fine. The original build drew opaque water with both set. |
| Tonemapping | LUTs are `include_bytes!`-embedded at compile time, so there is no Android asset-loading difference. |
| sRGB surface format | Bevy explicitly prefers `Rgba8UnormSrgb`/`Bgra8UnormSrgb` and adds an sRGB view format otherwise. Gamma matches. |
| Directional light limits | `MAX_DIRECTIONAL_LIGHTS` (10) and `MAX_CASCADES_PER_LIGHT` (4) are only reduced under WebGL, never Android. |
| GPU clustering | Bevy disables it on all Android and falls back to CPU clustering. Expected and logged. It only affects point and spot lights. (For a while each tree carried a `PointLight`; that was removed on 2026-09-26. Point lights came back on 2026-10-16, one to each street lamp, lit at night: the CPU path with lights in it is untested on the phone — that is where to look if their lighting looks wrong on device.) |

---

## Bevy 0.19 facts worth knowing

Things that are easy to get wrong and hard to notice:

**`unlit = true` ignores `emissive` completely.** In `bevy_pbr/src/render/pbr.wgsl`
the unlit branch is `out.color = pbr_input.material.base_color;` — emissive is
only applied inside `apply_pbr_lighting`, which unlit skips. Several materials in
`sky.rs` still set `emissive` on unlit materials; those assignments do
nothing. Harmless, but don't tune them expecting a result. For an unlit material,
**`base_color` is the whole story.**

**Unlit is still tonemapped.** The camera is not HDR, so tonemapping runs in
every material's fragment shader (`TONEMAP_IN_SHADER`), unlit ones and the
fountain's own shader included, and Bevy's default, TonyMcMapface, shows a
`base_color` of white as a light grey, about 0.8 in sRGB. To come out white,
an unlit colour has to be several times over 1 in linear: `sky.rs` drew the
clouds and the sun's disc at five times their colour (`UNLIT_GAIN`; until
2026-12-02, since when the sky has shaders of its own that draw the screen's
colours as they are, "The sky's shaders", below), and
`fountain.rs` its running water at two and a half (`WATER_GAIN`). Until
2026-10-13 they were drawn at their colours, and the clouds were grey.

**A lit material's `emissive` is taken down by the camera's exposure.** In
`pbr_functions.wgsl`, `emissive_light * mix(1.0, view.exposure, emissive.a)`:
with the alpha at 1, as `LinearRgba::rgb` makes it, it is multiplied by the
exposure, which at Bevy's default EV100 of 9.7 is about 0.001. So a bulb has
to glow at thousands to show: `lamps::BULB_GLOW` is 4,000, four times its
colour on screen. Scaling a `LinearRgba` by a number scales its alpha too,
which then lands in that `mix`: build it with `LinearRgba::rgb` instead.

**`AlphaMode::AlphaToCoverage` is drawn in the opaque phase, and writes depth.**
With MSAA on, the fragment's alpha decides how many of the pixel's samples it
covers (four steps with 4x MSAA), and the resolve averages them: see-through
without sorting, and where two such surfaces overlap only the nearer shows.
`see_through.rs` draws what is in the way of the camera so since 2026-10-13
(blended until then, which showed every overlapping face). Two catches: with
MSAA off it is `Mask(0.5)`, all or nothing; and with a base colour texture
Bevy sharpens the alpha (`pbr_fragment.wgsl`, "Sharpen alpha edges"), so a
material-wide alpha goes all or nothing too, so a textured material fades
blended instead: of the shop's pieces, the Soft Couch, which had a palette
texture (2026-10-13; the Cabinet had one too, until it was taken out of the
game on 2026-10-16) until 2026-11-24, when its model was given a plain
material. The 59 things the shop has sold since 2026-11-25 (Hajun's
downloads, `assets/mybuilds/newones/`) are each coloured by a palette
picture, and the pack's cars too, but none of them fades: furniture stays
as it is in the way since 2026-11-24 (`see_through::FURNITURE`), and a car
is never in a house. Not yet seen on the Adreno.

**`AlphaMode::Add` is premultiplied blending, not a separate blend state.** It
compiles to `BlendState::PREMULTIPLIED_ALPHA_BLENDING` and the shader writes
alpha 0 (`pbr_functions.wgsl::premultiply_alpha`), which turns
`src + (1-0)*dst` into plain addition. No extension, no downlevel flag, one
colour attachment, so no `INDEPENDENT_BLEND` requirement either.

**The GPU blends in linear space.** If you ever composite a translucent colour by
hand, convert to linear first, mix, and emit `Color::linear_rgb`. Mixing the sRGB
component values directly lands on a visibly different colour.

**`ClearColor` is not tonemapped, but fragments are.** So a translucent surface
blended over the sky is a tonemapped colour over a non-tonemapped one. Exact
colorimetric matching of a hand-composited approximation is not achievable;
approximate and move on.

---

## Anti-patterns — what an earlier attempt did, and why it looked wrong

If you find yourself reaching for any of these, stop. They were all in the
codebase at one point and they were the cause of the original "the APK looks
wrong" report:

- **An opaque haze dome around the camera.** A `uv_ball(170)` squashed to
  `y * 0.34`, unlit and opaque, spawned at the origin. The camera sits inside it,
  so it replaces the entire sky. At noon its colour computes to roughly
  `srgb(0.76, 0.86, 0.79)` — pale grey-green. **This is what "the sky is greyish"
  meant.** It also occludes the distant ocean and z-fights the sun disc, which
  both sit at the same 170-unit radius.
- **Giant opaque "sun wash" spheres** of radius 46 and 105 parented to the sun,
  to fake a glow. They flatten the whole area around the sun into a disc of
  washed-out colour.
- **Opaque water with a pre-baked colour.** Correct as a last resort, wrong as a
  default — see below.
- **Cranking `base_color` 3–6× brighter in linear space on mobile**, and making
  stars 6× larger and opaque. These were compensating for the missing transparent
  pass, not for any real brightness difference.

All of these were written to work around the transparent pass being dropped. The
actual fix for that is one line; none of this is needed.

---

## If you ever genuinely need an opaque fallback

On a device where `NoIndirectDrawing` does not help and the transparent pass is
truly unusable, the working approach is to composite against the sky up front and
draw in the opaque phase. This shipped once and worked. Keep these details:

- Composite in **linear** space (see above).
- For an additive shell, a desktop sphere with `cull_mode: None` shows **both**
  faces and each one adds, so the baked colour must add **twice** to match.
- **Nested glow shells need front-face culling.** An opaque shell wrapped around
  the sun sits in front of it and hides it. Set
  `cull_mode: Some(Face::Front)` so only the far side of the sphere draws — at
  181 and 187 units versus the sun's 162 — and the sun disc then covers the
  middle of it, leaving a ring. That is how you rebuild a layered glow out of
  opaque geometry.
- Accept the limits honestly: water will not show the island's submerged wall,
  and clouds will occlude the sun and stars instead of tinting them.

This code is deleted from the repo. It is in git history and in this note; do not
resurrect it unless a device actually needs it.

---

## Verifying on device — do this instead of guessing

This loop is what found the bug in three cycles after two days of wrong
inference. It is fast: about 6 s for cargo, 2 s for gradle.

```bash
# build, strip, package
cargo ndk -t arm64-v8a -P 26 -o mobile/android/app/src/main/jniLibs \
    build --profile release-android --lib
llvm-strip -o tmp.so mobile/android/app/src/main/jniLibs/arm64-v8a/libdonggeurami_town.so
# replace the .so with tmp.so, then:
cmd //c "mobile\android\gradlew.bat -p mobile\android assembleRelease"
cp mobile/android/app/build/outputs/apk/release/app-release.apk donggeurami_town-release.apk

# install, launch, look
adb install -r donggeurami_town-release.apk
adb logcat -c
adb shell am start -n town.donggeurami.app/town.donggeurami.MainActivity
adb exec-out screencap -p > shot.png     # then read the PNG
```

- **The launch component is not `<package>/.MainActivity`.** `applicationId` is
  `town.donggeurami.app` but the Java package is still `town.donggeurami`, so
  `am start` needs both halves spelled out, as above. A relative `.MainActivity`
  resolves against the application ID and fails with
  `Error type 3 ... does not exist`. `adb uninstall` and `adb shell pm clear`
  take the application ID alone.
- **Drive the camera with `adb shell input swipe`.** A swipe outside the stick
  and jump circles is the look control. Swiping **up** tilts the view up toward
  the sky; swiping horizontally orbits. Screen is 3120×1440 in landscape.
- **Read Bevy's own log lines** with
  `adb logcat -d | grep RustStdoutStderr`. `AdapterInfo`, the clustering line and
  the GPU preprocessing line all print at INFO and tell you which paths are
  active. So does the game's own, once (`drivers::say_how_it_is_drawn`):
  "drawn by Adreno (TM) 840 (Vulkan, driver ...): the GPU works out where every
  mesh is, each drawn as asked for; the bones in a storage buffer, read through
  a struct".

---

## Measuring performance on the phone

Measured 2026-09-27 on the same SM-S948N, at 1440×3120 with 4× MSAA. The
things that looked like the obvious tools did not work:

- **Bevy's per-pass GPU timers (`RenderDiagnosticsPlugin`) are meaningless on
  the Adreno.** Every render pass reads about 0.0005 ms: a tiling GPU does the
  real work after the timestamps are written. Only compute passes and the
  final upscaling blit (0.33 ms) read true. Measure a feature by switching it
  off and comparing, not by its timer.
- **`dumpsys SurfaceFlinger --latency` returns no frames on Android 16.** Use
  timestats instead: `--timestats -clear -enable`, play for a while, then
  `--timestats -dump` and read the block for
  `SurfaceView[town.donggeurami.app/…]`. Its `present2present` histogram is
  the frame pacing (at 120 fps, `8ms` is on time and `12ms` a late frame).
- **GPU load and clock:** `/sys/class/kgsl/kgsl-3d0/gpu_busy_percentage` and
  `clock_mhz` (the maximum is 1300). **CPU per thread:**
  `/proc/<pid>/task/*/stat`, fields 14–15, at 100 ticks a second.
- **Temperatures:** `dumpsys thermalservice`, the *Current temperatures from
  HAL* block. The block printed before it is a stale cache.
- **The phone has to be unlocked with the game in front.** A locked phone
  draws nothing, and every number reads idle. `settings put global
  stay_on_while_plugged_in 7` keeps it awake for a session; put it back to 0.
- **Charging heats it.** Plugged in and after a few minutes at 120 fps, Android
  caps the GPU at about 750 MHz even while it is 98% busy. Numbers from a cool
  phone and a hot one are not comparable, so note the temperature with each.

What it found, at 120 fps: the GPU is the limit. Its work per frame, roughly
(busy × clock ÷ frame rate, from runs at different temperatures):

| Setting | GPU work per frame |
|---|---|
| Four shadow maps (Bevy's default) | ~7.4 M cycles |
| **Two shadow maps (what `sky.rs` uses)** | **~4.4 M** |
| 2× MSAA instead of 4× | ~6.1 M |
| 1024² shadow maps instead of 2048² | ~6.7 M |

Also found: asking Android for the 1080×2340 display mode through
`preferredDisplayModeId` is ignored (the game stays at 1440×3120; since
2026-10-03 `MainActivity` shrinks the game's own surface with
`setFixedSize` instead, on trial and not yet measured), and
`ClusterConfig::None` on the camera crashes Bevy 0.19 on its first frame
("clustering dummy texture"), where `ClusterConfig::Single` works.

---

## The iPhone's black screen: the render world on one thread (2026-10-08)

iOS 1.0.1 to 1.0.3 opened on a black screen and stayed there. The phone's own
`log.txt` (Files app, `src/log_file.rs`) had it in one line:

```
PANIC on the unnamed thread: ... raw-window-metal ...: can only access UIView on the main thread
  ... wgpu_hal::metal ... create_surface
  ... bevy_render::view::window::create_surfaces
  ... SingleThreadedExecutor ... PipelinedRenderingPlugin (the render thread)
```

`create_surfaces`, which makes the window's surface, has to run on the main
thread on iOS and macOS (it takes a `NonSendMarker` there and nowhere else),
as it touches the window's UIView. With pipelined rendering the render world
runs on a thread of its own, and Bevy's multi-threaded executor hands such a
system back to the main thread. `one_thread_per_world` in `src/lib.rs` had put
every schedule of the render world on the single-threaded executor, which
runs everything on the thread it is on: the render thread. It panicked on the
first frame; `renderer_extract` found it gone and asked the app to quit;
winit ignores that on iOS ("`ControlFlow::Exit` ignored on iOS"); and the app
stopped, still open, having drawn nothing. Android and Windows have no such
system, which is why they ran. The render world now keeps Bevy's executor on
Apple platforms.

Before the log there were two guesses. The server's log showed the iPhone
making its account at the login, a thread of its own started on the first
frame, and never joining the game, which the main loop does a moment later:
a render thread dying on its first frame, rightly read. Its cause was guessed
to be GPU light clustering, which Bevy 0.19 runs on an iPhone but neither on
Android nor in the iOS simulator (`make_global_cluster_settings` in
`bevy_pbr/src/cluster/mod.rs`), and 1.0.2 turned it off, to no effect. It
stays off, on every platform (`cluster_lights_on_the_cpu`): the world has no
light to cluster, only the sun and the fill, which are directional, so on the
CPU it is nothing at all, where the GPU still ran compute and raster passes
for it every frame.

**A device-only failure: get the device's log before guessing.** It took one
build to add the log and one look at it, after two builds of inference.

---

## Mirrors: tried and taken out (2026-10-02)

A reflecting mirror was built and worked on desktop: a second camera behind
the glass, opposite your eye, with an off-axis projection cut to the glass
and the glass as its near plane, drawing into a small HDR texture laid on the
glass, and switched on only while the glass was in sight. Hajun had it taken
out as too costly for the phone, before it was measured there.

The cost that decided it: **Bevy 0.19 gives every active camera its own sun
shadow maps** (`Cascades` in `bevy_light/src/cascade.rs` is per view), and
there is no setting to turn them off for one camera. So any second camera
that draws the world — a mirror, a portal, a picture-in-picture — adds the
two shadow maps again, roughly the 3 M cycles a frame that going from four
maps to two saved, on top of drawing the scene again. Weigh that before
adding one. The code is not in git history (it was never committed).

---

## Colour: taking out the grey (2026-10-13)

Hajun found the whole world "slightly greyish blue", "like i have a mobile
privacy screen filter": not their models' colours, the light and the sky.
Seen on the desktop build, not yet on a phone. What it was:

- **The fill light cancelled the sun.** The sun, 7,000 lux of a warm white,
  and the fill, 3,600 lux of pale blue from above, lit a white surface facing
  up to (2.39, 2.49, 2.48) in linear, a cool grey; and nearly everything on
  screen faces up: paving, roads, roofs. Now the sun is 7,800 lux, the fill
  2,000 and the ambient light 445 (from 340): the same surface comes to
  (2.32, 2.32, 2.19), a little warm of white, and only what faces away from
  the sun is cool. Measured on screenshots, the paving went from (189, 192,
  193) to (188, 188, 185), and seen from above, in the shade of the trees,
  from (160, 165, 170) to (155, 158, 158).
- **The clouds were grey and the sun a dull mustard**: unlit, and still
  tonemapped (above). Now drawn at five times their colours.
- **The sea showed a steel grey.** At 0.58 alpha, what is behind it, the
  pale sky, made up nearly half of it. Now (0.10, 0.40, 0.56) at 0.70.
- **The sky** went from (0.53, 0.80, 0.92) to (0.55, 0.82, 0.97), a little
  brighter and no bluer.

Tried and turned down, the same day:

- **A deeper blue sky**, (0.40, 0.68, 1.0). Hajun saw it in a test window and
  found it "too blue".
- **Other tonemappers.** Under the same light, the grass that TonyMcMapface
  shows as (93, 207, 75) came out (35, 234, 23) under KhronosPbrNeutral,
  (52, 226, 45) with none at all, (64, 221, 57) under
  SomewhatBoringDisplayTransform, and (127, 217, 83) under ACES Fitted, which
  also took the red house from (149, 75, 75) to (117, 38, 41). They change
  how every model looks, which was not what Hajun was asking about.
  TonyMcMapface stays.
- **`ColorGrading::post_saturation` at 1.25** turned the grass neon too.

How it was compared: a throwaway module behind an environment variable set
each look at runtime (the lights, `ClearColor`, the camera's `Tonemapping`,
`Exposure` and `ColorGrading`, the sea's and the clouds' materials) and had
the game save a screenshot of each from the same few views in one run
(`Screenshot::primary_window()` with `save_to_disk`), then contact sheets and
the average colour of a few patches of each picture. A change of tonemapper
recompiles every pipeline: give it three seconds before the screenshot.

---

## Night and the street lamps (2026-10-16)

Hajun asked for the day and night back, with the town's new street lamps lit
"for close to normal visibility during night", and the lamp in the shop.
`sky.rs` has the day, `lamps.rs` the lamps. Seen on the desktop build in
scripted runs (the game saving its own screenshots at a pinned
`RT_TIME_OF_DAY`), not yet on a phone.

- **Noon is the 2026-10-13 light, exactly**: the sun at 45° and 40° round,
  7,800 lux, the fill at 2,000, the ambient at 445, the same sky and clouds
  (`sky::tests::noon_is_the_town_as_hajun_chose_its_light`). The sun is
  over 30° from a tenth of the day to nine tenths, so most of the day looks
  like that.
- **One light is the sun's and the moon's.** Directional lights are drawn
  for every pixel, clustered or not, so a third one for the moon would have
  cost the day as much as the night. One of them is always under the
  horizon, its light out, when the other is up.
- **The lamps have to come on before the light goes.** First tried coming on
  as the sun went from 6° up to 2° under the horizon, the middle of the
  sunset came out darker than midnight: the sky's light gone, the lamps
  barely on, while at midnight they were full. They come on from 11° to the
  horizon instead.
- **The night's light**: the moon at 320 lux, a blue fill at 130 and the
  ambient at 55, about a twentieth of the noon sky's light on the ground.
  450, 160 and 70 were tried first: the town was lit all over like a bright
  moonlit evening, and the lamps' pools hardly stood out.
- **Cost, on the laptop** (RTX 5070, 120 fps, the town from the spawn): the
  GPU 8% busy at noon, 12-14% at midnight with the lamps reaching 20 m, and
  11-12% with them reaching 16 m, which looked the same side by side; 23.5,
  29 and 27 W. The CPU the same day and night, about half a core (Bevy
  sorting 24 lights into its clusters costs nothing that shows). On the
  phone, where the GPU is what limits 120 frames a second, the night will
  cost more than the day; not measured.
- **The camera's clusters.** It had `ClusterConfig::Single`, one cell, while
  there was no light to sort; with one cell every pixel would light itself
  with every lamp in sight. It has Bevy's default grid now.
- **Things that looked like bugs and were not:**
  a lamp's pole right by the camera, between it and you, fades
  (`see_through`; in the town until 2026-10-25, when fading was kept to
  houses in House Builder) and fills a strip of the screen with a faint column; the
  low sun at sunset makes a glare on the grass straight under it, which is
  the grass's own gloss (roughness 0.5); and on the paving by the inner
  road, under a lamp low over it, two of the paving's faces meet in a faint
  straight line: their normals differ a little, which the sun, from higher
  up, never shows.

---

## The world in one pass (2026-11-15)

`src/pass.rs` draws the solid things and the see-through things in one
render pass, and lets the four samples a pixel and the depth go at its end,
where Bevy 0.19 draws them in two passes and keeps both between and after
(`docs/rendering-and-frame-rate.md`, first entry, has why, and what was
compared). On the desktop the picture is the same. **It has not been seen
on the phone**, and a GPU that draws a tile at a time, a phone's, is the
only kind it changes anything for.

What to look for on the device, by day and at night, in the town and in a
game of Bridge Wars:

- the sea, the pond, the clouds, the sun's glow, the fountain's water, the
  punch's range and a potion's sparks all there: they are the see-through
  things, the ones the Adreno dropped once, for another reason (above);
- no black, stale or flickering squares anywhere (a tile whose picture was
  not kept);
- the buttons and the chat over the world as before.

If any of it is wrong, `pass::ONE_PASS = false` gives Bevy's two passes
back: try that before blaming anything else. To see what it saves, the
loop above ("Measuring performance on the phone"): `gpu_busy_percentage`
by `clock_mhz` over the frame rate, with `ONE_PASS` on and off, at the same
temperature.

What comes with it:

- Anything that reads the depth, or the four samples, after the world is
  drawn has to be looked at in `pass.rs` first: a second camera on the
  window, depth of field, Bevy's atmosphere, screen-space reflections, a
  depth prepass read back. A material with Transmission and
  order-independent transparency are seen to (`pass::apart`: Bevy's two
  passes come back for a frame that has either).
- The samples are let go only where there are samples: with MSAA off, what
  the pass draws into is the picture itself, and it is kept.

---

## The sky's shaders, the haze, and shadows to choose (2026-12-02)

`docs/rendering-and-frame-rate.md`, first entry, has what was built and why:
the sky, the clouds and the stars are three meshes with a shader each
(`src/sky/dome.rs`, `dome.wgsl`, `clouds.wgsl`, `stars.wgsl`), the camera has
Bevy's fog (`sky::haze`), the night is lit three and a half times as brightly,
and the sun and the moon cast shadows if the settings' Graphics tab says so.
**Seen on Hajun's phone since APK 78, in one picture of his** (2026-12-02,
by day, Shadows on): the sky, the clouds, the haze along the horizon, the
sea going into it and the sun's shadows all drawn as on the PC, and one
thing wrong, a black dotted line up the sky, which is in "Found on the
way" below. Nothing has been measured there: not the frame rate, nor the
heat. For a day, 2026-12-03 (APK 80 and 81), the clouds were drawn flat, as
a picture's are, and the sunset and the sunrise violet and pink (Hajun's
`skyclouddesign.jpg`); he did not care for those clouds and wanted the
sky's colours back. **Since 2026-12-04 each cloud is one card with a
picture of a whole soft cloud on it, baked ahead of time, and the sky's
colours are APK 79's again** (the entry at the top of
`docs/rendering-and-frame-rate.md`, APK 82): **none of that seen on a
phone**.

What to look for on the device, by day, at sunset and at night, in the town
and in a game of Bridge Wars:

- **That the sky is there at all**: a blue that deepens upward over a pale
  horizon, not one flat colour. It is one solid box round the camera
  (`dome::Dome`), drawn with the solid things, which the Adreno has always
  drawn. If the sky is one flat colour, the box is not being drawn: what
  shows then is `ClearColor`, kept at the low sky's colour for that case, and
  the game plays on so. The phone's log has "the sky is hung: ..." once its
  meshes are made, and a shader that did not compile says so there
  (`adb logcat -d | grep RustStdoutStderr`).
- **Clouds and stars**: each one mesh in the sorted see-through phase, the
  phase the Adreno dropped without `NoIndirectDrawing`. **Since 2026-12-04
  a cloud is one flat card facing the eye with a picture of a whole cloud
  on it** (`src/sky/clouds.rs`, `clouds.wgsl`, `clouds.png`): soft heaps on
  flat feet, their edges fading into the sky, shaded in three soft tones;
  white by day with a pale blue shade, peach at sunset, mauve before dawn,
  a slate blue at night; smaller ones higher up and pale round puffs
  overhead. Look that **every cloud is a cloud and none a grey or black
  shape of eight corners** (a card showing whole would mean its picture
  was not read: it is the first picture the sky's shaders read that is
  opened from a PNG compiled in, plain numbers with three smaller sizes
  made by us), that **no cloud has a straight edge or a faint box round
  it** (a neighbour's dots read at a card's edge), that **the far banks do
  not glitter as they drift** (their smaller sizes), and that **nothing
  on a cloud is black**. By night stars that twinkle, none of them in
  front of a cloud or of the moon.
- **A bubble against the sea** (since later on 2026-12-02,
  `src/sky/first.rs`): in a house at the town's edge, with the sea behind
  the bubble over a thing of yours, the bubble is drawn whole and the sea
  not over it; and the shore, the pond and the fountain are as they were.
- **The horizon**: the far sea goes into the sky with no hard line, and no
  band of another colour between the two. (The sky's horizon is the fog's own
  colour put through the camera's tonemapping, the call the fountain's shader
  makes: `tone_mapping` in `dome.wgsl`.) Since later on 2026-12-02 the pale
  haze over it is a thin line, three degrees (`dome::HAZE_REACH`), and the
  sky is blue from there up: walking about, with only the low sky on the
  screen, it is blue and not white.
- **No steps in the sky's colour** (it is dithered), and no squares.
- **No black line up the sky** right opposite the sun, from the horizon to
  the top of it (there was one in APK 78: "Found on the way", below), and
  no black dot on a cloud.
- **Bridge Wars from overhead**: under the islands the light blue it was by
  day, a deep blue at night (a purple at sunset and sunrise for a day,
  APK 80 and 81; the sky's colours of APK 79 again since 2026-12-04), and
  no cloud or star under them.
- **The opening**: black until the town fades in, with no flash of sky first
  (`dome::cover`).
- **With Shadows on** (Settings, Graphics): shadows under people, lamps and
  houses, none from the sea, the clouds or a bubble over someone's head, and
  whether 120 frames a second are kept, cool and warm (above, "Measuring
  performance on the phone": two shadow maps were the costliest thing the
  game drew).

How to turn each off, a line each, if any of it is wrong there:

- the haze: `sky::HAZE = false` (no fog on the camera; the far sea ends in an
  edge again);
- the clouds, or the stars: leave their `commands.spawn` out of `dome::hang`
  (the clouds are also the settings' own to turn off: Graphics, Clouds);
- the wisps of high cloud: `dome::WISPS = false` (off for a day,
  2026-12-03, and on again since); the cloud that was a heart went with
  the balls and the lobes it was made of (`38c82bf` has it);
- the whole of it: leave `dome::plugin(app)` out of `sky::plugin`. The sky is
  then `ClearColor`, the low sky's colour of the time of day, with nothing in
  it; the balls it was made of until now are in git before this commit;
- shadows: on as the game comes since 2026-12-12 (Hajun's; off from
  2026-10-03 until then), off by the settings' Graphics tab, or for
  everyone who has not chosen by `shadows: false` in
  `settings::Graphics::default`.

Found on the way, of the phone and of Bevy 0.19:

- **On the phone a power of a number under nothing is no number at all,
  and is drawn black; the PC draws it as if nothing were wrong.** So is
  `normalize` of what has no length. (WGSL leaves both to the GPU.) The
  sky's shader raised `around`, how far round from the sun's side a dot of
  the sky is, to a power; right opposite the sun that is nothing but for
  rounding, and on Hajun's phone the rounding put it a hair under in some
  dots: a black line one dot wide, in dots, up the sky from the horizon
  there, moving as the camera turned (his picture, 2026-12-02, APK 78).
  **In any shader: floor what is raised to a power over nothing
  (`max(x, 0.00001)`), and divide by `max(length(v), 0.001)` where a way
  between a mesh's corners could come to nothing.** To see such a thing
  on the PC, push the number under nothing by hand (taking 0.00002 off
  `around` drew the same line). A test reads the sky's three shaders for
  it (`dome::tests`).

- **The see-through phase is sorted by the middle of each mesh's own box
  plus its material's `depth_bias`** (`TransparentSortingInfo3d`), furthest
  first, the smaller the sooner. The clouds and the stars stand at the middle
  of the world for all Bevy knows (their shaders put them round the camera),
  so their materials say -1,000,000 and -2,000,000 to be drawn before the
  world's own see-through things. Without that they would be drawn wherever
  the camera's facing put the middle of the world, some of the time after a
  speech bubble or the fountain's water, and so over it (read out of Bevy's
  source; with it, no cloud was seen over anything). **The sea was drawn so
  until later that day**: one sheet four kilometres across, its middle the
  middle of the world, which from a house at the town's edge looking out is
  behind the camera, so the sea was taken for the nearest thing and drawn
  last, over a bubble in front of it (Hajun saw it). Water is now taken to
  be further off than anything in the world (`sky::DrawnFirst`,
  `src/sky/first.rs`: the sea and every part of a map that is water), by a
  system in the render world that writes the phase's own number just before
  it is sorted, and nothing else. **Not by the material's `depth_bias`**: a
  `StandardMaterial`'s is the order and also a push back in the depth the
  frame keeps (`depth_stencil.bias.constant`), by so many of the depth's
  smallest steps, which over triangles 80 m long is the GPU's to say.
- **A thing that is only ever seen from one side can be told what depends
  on the eye when its mesh is made.** The camera is always in the middle of
  the sky, so each cloud's outline as the eye sees it never changes: a
  cloud is one card, flat to the eye for good (`clouds::hang`, since
  2026-12-04), cut to eight corners close round its picture once, as the
  game starts; and the order they are drawn in, the furthest first, is the
  order of the mesh's own faces, from anywhere. (Of the flat lobes of
  2026-12-03: which lobe lay behind which, corner by corner. Of the soft
  balls before them: where a ball had only sky behind it, and where it lay
  in another's shade.)
- **An edge a dot wide at any size, with no texture**: how far over the
  edge a dot is, in any measure, divided by `fwidth` of that (how much it
  changes from one dot of the screen to the next), plus a half, kept
  between 0 and 1 (`covered` in `clouds.wgsl` as `668f12e` has it: the
  flat clouds of 2026-12-03 were drawn so, and nothing is now). The
  divisor floored, as everything a shader divides by is. A flat shape
  drawn so is as sharp near as far, where a texture of it would blur or
  shimmer; and a round cut out of eight corners costs a twentieth more
  dots than the round itself, where a square's four would cost over a
  quarter more.
- **A picture of numbers that are not colours** (the clouds' cards, since
  2026-12-04: which way a surface faces, how much light reaches it, how
  solid it is) is opened with `Image::from_buffer` told it is not sRGB,
  so that it is `Rgba8Unorm` and a byte is read as the number it is.
  **Bevy makes no smaller sizes of a picture**: one drawn smaller than it
  is glitters as it moves unless they are made by hand and handed over
  with it (`mip_level_count`, every size's bytes one after another, a
  sampler whose `mipmap_filter` is linear: `clouds::Cards::picture`, as
  `noise::picture` does). Each dot of a smaller size is weighed by how
  solid the four it is made of are, or the empty dots beside an edge
  darken it; and where one picture holds many, stop before the size at
  which a dot takes in two of them, and keep every one clear of its
  slot's own edge (a test).
- **A see-through card is cut close round its picture**
  (`clouds::Cards::trim`): how far the cloud reaches each of eight ways,
  read off the picture's solidity, and the eight corners where those
  meet. A cloud fills two fifths of its slot, and every dot of a card is
  blended whether there is cloud on it or not: the eight corners hold
  three fifths of the slot, where its own four hold all of it.
- **Fog is laid in before the tonemapping, as light**, so a fog's colour is
  not what is seen. The pale haze that shows as (0.83, 0.92, 0.98) is
  (1.7, 3.9, 7.0) as light, several times as bright as anything the sun
  lights, and a few hundredths of it turns something dark blue. A haze colour
  is worked out from the screen colour wanted with the tonemapper's own table
  (Bevy's `tony_mc_mapface.ktx2`, read into a few lines of Python), and the
  fog kept thin: `sky::HAZE_DENSITY` has the numbers.
- **A fog whose `directional_light_color` has any alpha runs a power for each
  directional light at every dot of the world drawn**; with the alpha 0 Bevy
  skips it. The haze has the sun's glow only while the sun is low
  (`Look::haze_glow`).
- **In WGSL a `textureSample` has to come before any `if`** (the GPU needs
  the slopes across the screen). Inside one, `textureSampleGrad` with slopes
  taken before it (`dpdx`, `dpdy`), or `textureSampleLevel`: `dome.wgsl`
  leaves for the void under the horizon before it reads anything, and under
  Bridge Wars' islands, where the void is most of the screen, a dot of sky is
  a few sums.
- **A mesh can carry what its shader likes in an attribute Bevy has a place
  for**: the clouds' mesh has, where normals go (location 1), the way
  across its card's picture; where tangents go (location 4), the way up
  it and which side of the card the eye is on; and in its colours
  (location 5) four numbers about its cloud. The shader's own `VertexIn`
  says which is which.
- **`Assets::get_mut` on a material marks it changed, and every mesh that
  wears it is looked at again**: the sky's three are written only when what
  they are handed differs (`dome::paint`), a quarter of a second at a time at
  most, and each is one mesh.

---

## Not every GPU is drawn the same way, and a driver can compile a shader wrong (2026-12-10)

Hajun's Galaxy Tab S8 Ultra (Snapdragon 8 Gen 1, **Adreno 730**) drew every
body as a face in the air: the eyes and the mouth, which hang rigid on the head
bone, and nothing the bones bend. The full account is the top entry of
`docs/rendering-and-frame-rate.md` of that day; what to know before touching
anything here:

- **Bevy picks how to draw by the GPU** (`GpuPreprocessingSupport`): the PC
  works out every mesh's place and what is in sight on the GPU and draws from
  lists the GPU makes; the phones and iPads work out the places on the GPU and
  draw each mesh as asked for (`NoIndirectDrawing`); and **an Adreno 730 or
  older (but the 720), a Mali with a driver older than r48, or OpenGL works the
  places out on the processor** (`is_non_supported_android_device`). Three
  ways, and nothing here had ever been looked at in the third.
- **`RT_PREPROCESSING=cpu`** draws the desktop the third way and
  **`RT_PREPROCESSING=gpu`** the phones' way (`src/drivers.rs`; desktop only).
  Look at a change in both before calling it right on every phone.
- **What a driver compiles wrong, no way of drawing gets past.** The 730's
  bodies were Bevy's issue 24926: Qualcomm's Vulkan compiler (the Adreno 506,
  540, 650 and 730 at least) reads columns 1 to 3 of a matrix wrong when it
  comes out of a bare `var<storage> ...: array<mat4x4<f32>>`, which is how
  Bevy 0.19.1's `skinning.wgsl` reads every bone. **Never read a matrix out of
  a bare list of them in a storage buffer: wrap the list in a struct and read
  `.data[i]`** (a test holds the game's shaders to it). Bevy fixed its own on
  2026-12-08 (pull request 26831, for 0.20).
- **`drivers::mend_skinning` makes Bevy's change to 0.19.1's shader as it
  loads**: it changes the text of Bevy's own shader asset where it is kept, on
  its `AssetEvent::Added`, and Bevy makes every pipeline that imports it again
  as for a shader edited while a game runs. It touches only 0.19.1's text (a
  warning in the log for anything else), so 0.20's is left alone; a test fails
  while `Cargo.lock` has any `bevy_pbr` but 0.19.1, to look at it again. On an
  upgrade, turn it off (`drivers::MEND_SKINNING`) once Bevy's own is in.
- The proof on the PC that the mended text is what draws, if it is ever
  doubted: squash `skin_model`'s result in the mended text (a throwaway, as on
  2026-12-10) and every body comes out squashed, in each of the three ways. On
  a phone, the device's own sight of a body is the only test.

---

## Lava: a shader, a sheet of glow and night lights (2026-12-15)

Bridge Wars' volcano has lava, drawn by `src/lava.rs` since 2026-12-15;
the whole account is the top entry of `docs/rendering-and-frame-rate.md`
of that day. **None of it has been drawn by a phone.** What to know
before touching it, and what to look for on a device:

- **Three things, each behind its own switch**: the lava itself
  (`lava::MOLTEN`, `lava.wgsl`: solid, unlit, in the phase a phone has
  always drawn), its glow on the land by it (`lava::SPILL`: one mesh
  added over the land, `AlphaMode::Add`, in the see-through phase, drawn
  first there, `sky::DrawnFirst`), and twelve point lights over it from
  dusk to dawn (`lava::LIGHTS`, lamps as any, `lamps::by_night`).
- **A rock that is all but black takes no light.** Hajun's `basalt` gives
  back 2% of what falls on it: lights strong enough to show on it drew
  everything else by the lava white. That is why the glow on the rock
  is drawn and not lit. Read a material's base colour out of the `.glb`
  before expecting a light to show on it.
- **A shader takes the frame's time as its share of the hour.**
  `globals.time` comes round to nothing every hour (Bevy's
  `Time::wrap_period`): anything that moves by it in seconds jumps once
  an hour. In `lava.wgsl` whatever moves turns a whole number of times
  an hour (`turned`); `fountain.wgsl`'s streaks and the stars' twinkle
  still jump, too small to have been seen.
- **Dice in a shader are whole-number arithmetic** (`lava.wgsl`'s
  `scatter`): the sine of a big number is a different number on each
  GPU.
- **On a phone, look for**: the lava black, or black in patches (a
  number that is none: the rule about powers, `normalize` and roots,
  which a test keeps its shader to); the land by the lava plain black
  while the lava is right (the glow's sheet not drawn: it is in the
  phase `NoIndirectDrawing` is for); the glow shimmering on the rock as
  the camera moves (the sheet is 4 cm off the land, `SPILL_OFF`: more,
  if a phone's depth is coarser than the PC's); and the frames at night
  at the crater against those by day (`LIGHTS` off is the night's cost
  gone; then `SPILL`).

---

## Build gotchas

- Use the **`release-android`** profile, not `release`. NDK + thin LTO is slow
  and can fail the linker; `release-android` sets `lto = false`,
  `codegen-units = 8`. The comment at the end of
  `mobile/android/app/build.gradle` has the right commands (it once said
  `build --release`).
- **`cargo ndk` does not strip for a custom profile.** The library comes out at
  162 MB instead of 85 MB, nearly all `.symtab` and `.strtab`. Strip it with the
  NDK's `llvm-strip`, then confirm `GameActivity_onCreate` survives in `.dynsym`
  — that is the entry point `MainActivity` loads.
- The target-dir and jniLibs copies of the `.so` are **hardlinked**, so strip
  with `-o` to a temp file and move it over rather than editing in place.
- Only `gradlew.bat` exists. From git bash, run it through `cmd //c`.
- **The APK leaves out what the game never loads**: every name in
  `mobile/android/app/assets-left-out.txt`, handed to aapt as
  `ignoreAssetsPattern` in `build.gradle`. That is Blender's `.blend` and
  `.blend1` files, a reference photo and the models no longer used; 12.6 MB
  of a 111 MB APK on 2026-10-03, before Hajun deleted most of the unused
  models outright. The patterns match names, not paths: a name on the list
  leaves out every file called that, in any folder. A reference picture or a
  retired model added later goes on the list by hand. `cargo test` fails if a piece the
  shop sells would be left out (`build::tests::no_piece_is_left_out_of_the_apk`).
  The iOS app still bundles the whole of `assets/` (`mobile/ios/project.yml`).

---

## The process lesson

Two sessions shipped broken builds by reasoning from the Bevy and wgpu source
about what the driver "must" support, and by treating a previous developer's
on-device comment as a myth because the source disagreed with it. The source
tells you what the engine *asks for*. It cannot tell you what a specific driver
*does*. When an on-device report conflicts with source reading, the device wins —
plug the phone in and take a screenshot.
