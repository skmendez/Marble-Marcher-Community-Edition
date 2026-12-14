# Sunfold · A small solar system

[Drive on Sirocco](https://latch.tail68850f.ts.net:8445/?drive) · [Dunes](https://latch.tail68850f.ts.net:8445/?drive=dunes) · [Handling settings](DRIVE.md). Choose a start at top left. The sliders at top right change how the Orb drives.

[Roll through The Crossing](https://latch.tail68850f.ts.net:8445/?crossing) · [Sirocco opening and controls](CROSSING.md). Drag to steer, pull back to brake and pinch to zoom. Take the broken span and light both bronze seals to open the Sun Gate.

[Fly the Sun Gate](https://latch.tail68850f.ts.net:8445/?sirocco) · [Roll on Slip Face](https://latch.tail68850f.ts.net:8445/?sirocco=2) · [Low orbit](https://latch.tail68850f.ts.net:8445/?sirocco=3) · [Sirocco scale study](SIROCCO.md). Hold **Fly** to thread the gate. Tap **Orbit** for an unpowered lap around a 9 km dune world.

[Play on the tailnet](https://latch.tail68850f.ts.net:8445/) · [Flight benchmark](https://latch.tail68850f.ts.net:8445/perf) · [12-second flight](sunfold/media/studies.mp4) · [Phone](sunfold/media/landing.png) · [System](sunfold/media/system.png) · [Burn](sunfold/media/burn.png) · [Design](SOLAR_SYSTEM.md)

[Sirocco · shifting dunes](https://latch.tail68850f.ts.net:8446/?sand) · [22-second flight](sunfold/media/sirocco.mp4) · [Routes, geometry and timings](SAND.md). Tap **Wind** to speed up the dune motion in orbit, then **Land** to roll.

[Explore the Sun](https://latch.tail68850f.ts.net:8446/?sun) · [50-second preview](sunfold/media/solar-transit.mp4) · [Routes, geometry and timings](SUN.md). Drag the globe and choose **Drop in** or use **Dive** for a guided flight.

[Voyage · twelve playable worlds](https://latch.tail68850f.ts.net:8446/?voyage=2) · [Screenshots, math and performance](VOYAGE.md). Tap the name to choose a world, then land and hold Roll.

[Explore four new planetoids](https://latch.tail68850f.ts.net:8446/) · [Screenshots, folds and timings](PLANETOIDS.md). Add `?planetoids` to any build of this branch.

[Zoom into four fractal surfaces](https://latch.tail68850f.ts.net:8446/?relief) · [Screenshots, distance bounds and timings](RELIEF.md). Add `?relief` to any build of this branch.

![Orb B2 on the Bloom Sea ridge](sunfold/media/flight.png)

Start parked on Bloom Sea. Drag to look up, then spread two fingers to
lift off. Tap the speed and choose **Coast** to cut the engines and fall back. Keep some
sideways speed on the way down. Watch the three swept seams on each disc
roll past the visor while the cabin stays steady. Lift off again and the
shell coasts to a stop. A brief turn banks the hull. Sustained forward
thrust brings the axle across your heading.

For a ground drive, tap **Parked** or the speed and choose **Roll**.
Touch anywhere on the landscape to place the [stick](sunfold/media/roll.png).
Push up to accelerate, pull down to reverse and steer left or right.
Release to slow to a stop. Pinch to back the camera away, spread to
bring it closer. Lift both fingers before placing the stick again.

A settled landing in Coast engages Roll automatically. Choosing **Coast**
from Roll on the ground lets the Orb freewheel until its next landing.
Choose **Assist** to return to flight gestures.

For a first orbit, open the lower-left orbit icon and choose **Orbit**.
Wait for **Coast**. The map now shows your unpowered path around the
planet. Open **Plan burn → [Orbit altitude](sunfold/media/altitude.png)**
to raise or lower the orbit. Set the target in metres above the world's
outer sphere. The gold arc leads to the second burn. The blue-green
curve shows the next orbit, including the altitude variation from tides.
Start the transfer to fly both burns automatically. Reopen the map to
cancel, or take over with thrust.

**Manual** gives you the three thrust sliders. Both tabs let you set
**Ignition** to coast before firing. The dashed curve shows what happens
if you skip the burn.

For a longer flight select a world on the **System** map and choose
**Transfer**. After arrival, reopen the map to **Land** or **Enter sun**.
Drag to look around during guidance. Thrust to take over.

| Action | Keyboard and mouse | Touch |
| --- | --- | --- |
| Look | Drag or arrows | Drag |
| Thrust forward or reverse | W / S or wheel | Spread / pinch |
| Lift or strafe | E Q / A D | Slide two fingers |
| Roll view | Z / X | Twist |
| Brake or park | B | Hold the ship |
| Assist or Coast | Space | Tap speed and choose a mode |
| Enter or leave Roll | G | Tap speed and choose a mode |
| Drive in Roll | WASD or arrows | Drag one finger |
| Chase distance in Roll | Wheel | Pinch or spread |
| Accelerate time | T | Tap 1×, 4× or 12× |
| Flight plan | M | Orbit icon |
| Pin, sound, first person | P, F, H | Compass rose |
| Controls or home | ? or R | Compass rose → ? |

Assist holds the ship near a planet and fades in deep space. Coast leaves
gravity in charge. The arrow beside the speed shows estimated clearance in
metres close to rock. Flight plans pause the simulation. The flight log at
the bottom of the map holds local pins and their share links.

![Eight ways to explore the Sun](sunfold/media/solar-routes.jpg)

## Install Sunfold on Android

Open [Install Sunfold](https://latch.tail68850f.ts.net:8445/perf#install)
in a regular Chrome tab while connected to the tailnet. Tap **Install
Sunfold** or choose **Install** from Chrome’s menu. A browser shortcut
alone may reopen the tab. Launch Sunfold from the app drawer.

Long-press the Sunfold icon and select **Repeat Amber at 1080p**. You
can also open **Compass rose → ? → Flight benchmark** in the game.
Look for **Installed app** under the benchmark title. For a matched
comparison, run **Repeat Amber at 1080p** once with Samsung game mode
off and again with it on, starting from similar conditions. The page
can detect its launch mode. Only the phone can confirm Samsung's game
classification and settings.

After the initial download, flight and the benchmark can start offline.
Reconnect to the tailnet before testing to receive updates and share
measurements. The service worker keeps a local copy of the app shell
and always tries the network first. Performance reports are never cached
or queued for later upload.

## Flight benchmark

Every test requests fullscreen on the starting tap and returns to the
dashboard on completion. Exiting early cancels the current test.
**Compare tab** exits halfway through for the second measurement.

### 1080p motion test

Open [1080p motion test](https://latch.tail68850f.ts.net:8445/perf#hd)
and tap the green button. Allow around 34 seconds plus shader setup.
The canvas is exactly 1080 × 1920 in portrait or 1920 × 1080 in
landscape. It fits the screen without stretching. The test replays
three paths with identical controls on the 120 Hz physics clock. A
ridge launch includes lateral thrust, an orbit banks past the limb,
and a guided descent turns across Amber Vault.

* **Native** traces all 2,073,600 pixels each frame.
* **Rebuilt** traces 518,400 new rays, covering a different pixel
  of each 2 × 2 block each frame. It reprojects detail from the last
  image using the camera pose, planet motion and spaceship rotation.
  Disoccluded pixels fall back to nearby current samples.

FPS counts submissions. GPU time spans the first through last render
pass where WebGPU timestamps are available. Each path gets a warm-up
and 4.5 measured seconds per mode. Order alternates by path. With
sharing on, a completed run sends six summaries. **Save JSON** includes
the results. The fixed comparison ignores the selected budget.

To check sustained speed, [repeat Amber at 1080p](https://latch.tail68850f.ts.net:8445/perf#amber)
first in a new session. It runs the same rebuilt descent six times in
about 34 seconds, with a second of warm-up before each pass. This skips
the native workloads that preceded Amber in the comparison. Look for
changes in GPU time even when the frame rate stays at 60. The two
tests keep separate results and use the same sharing settings.

In [normal flight](https://latch.tail68850f.ts.net:8445/) hardware WebGPU
uses the display size up to 1080 pixels on the short edge and 2.6 million
pixels overall. The controller adapts how many rays it traces per frame.
It can use one ray per 1, 2, 4, 6 or 9 display pixels. The flight view
renders continuously, including during assisted hover and while parked.
[Force native rendering](https://latch.tail68850f.ts.net:8445/?native=1)
for a visual reference. The [GPU meter](https://latch.tail68850f.ts.net:8445/?gpu=1)
shows both output dimensions and fresh ray count during reconstruction.

### Flight suite

Open [the benchmark](https://latch.tail68850f.ts.net:8445/perf) or tap
**Compass rose → ? → Flight benchmark**. Leave **Adaptive** selected and
tap **Run all scenarios**. Keep the page visible for about 42 seconds after
startup. Each route holds its opening view for one second, then measures
six seconds of flight. The six [routes](sunfold/site/routes.js) cover the
Bloom Sea ridge, low orbit, a transfer in open space, The Choir's rings,
the descent to Amber Vault and the interior of the sun.

Tap a result to inspect frame times or the play button to fly that route
again. Adaptive runs the game's motion controller. Fixed **330k px** and
**810k px** runs help separate changes in rendering cost from changes in
resolution. The browser compares the latest result for each route with
the previous one at the same budget, viewport size, pixel ratio and
rendering backend. **Save JSON** exports the current set.

Stopping, hiding the page or changing orientation discards the flight in
progress. Completed routes stay in the browser. The benchmark uses its
own ship and leaves the player's saves alone. Each run gets a fresh ID.
When phone performance sharing is on, the preview receives one timing
summary per completed route. The detailed frame graphs stay on the device.

[Phone layout](sunfold/media/benchmark.png) · [In flight](sunfold/media/benchmark-flight.png) · [GPU check](sunfold/media/gpu-check.png)

**GPU check** measures the browser's idle animation cadence for a second,
then draws three fixed poses offscreen with the flight pipeline. It tests
330k and 810k pixels. Above 900k display pixels, it adds a third column at
the current viewport's native pixel count, capped at 2.15 million. The
flight controller and your saved scenario results are unaffected.

The top number in each cell is completed offscreen frames per second.
Mint indicates a rate at least as fast as the measured browser cadence.
The smaller number is the mean WebGPU render pass time. An asterisk marks
a fallback to elapsed batch time per frame, including submission and
waiting for readback. The first draw at each size warms up the renderer.
Short batches keep the queue bounded and remove the wait for each repaint.
These measurements describe throughput for a fixed view. They cannot
measure hardware utilization or predict the display rate of a moving scene.

The latest GPU check stays in this browser for the current build and screen
size. With phone sharing on, one summary goes to the same private collector
when the entire check finishes. In the report reader, its benchmark `ready`
event shows the idle cadence and a separate offscreen table. The `pass ms`
column uses timestamp probes and shows a dash if unavailable. Only
benchmark `sample` events contribute to the flight FPS table.

### Shader profile

Tap **[Shader profile](https://latch.tail68850f.ts.net:8445/perf#shader)**
to measure the cost of the flight shader on Bloom Sea and Amber Vault.
The benchmark freezes each view and draws offscreen at 330k pixels
(32k on the software adapter). Only this test builds the extra pipelines.
See the [example report from software WebGPU](sunfold/media/shader-profile.png).

| Test | What changes in the WGSL |
|---|---|
| Bounds | Clip rays to the planet spheres and ship silhouette. |
| + Fractal rays | Run the actual primary `march_scene` and write depth and iteration count. |
| + Normals | Also sample the field four times for each hit normal. |
| Soft shadows | Skip the local `visibility` march. |
| Ambient occlusion | Skip three distance samples near the hit. |
| Grain & noise | Use the mean values of `noise` and `dust`. |
| Air scattering | Skip integration along the view ray in `atmosphere`. |
| Hull shading | Keep ship depth and omit the hull material and its lighting. |

Full shader shows the median reference time. The first three geometry
measurements are cumulative times. The next five show
the savings when removing one effect from the full shader. Each pair
warms up, then draws in both orders (ABBA, BAAB), with three passes
per batch on hardware. The repeat difference compares the unmodified
shader against itself. Clock changes, shader compilation decisions and
interactions between effects mean the savings can overlap. Small results
need a repeat run. The profile estimates sensitivity to each change
without counting individual instructions or measuring GPU utilization.

[WebGPU timestamps](https://www.w3.org/TR/webgpu/#timestamp-writes)
measure the whole render pass. If either shader returns fewer than half
its expected samples, both sides use elapsed time through readback.
**Save JSON** includes the paired timings and sample counts. With sharing
enabled, the two complete tables go to the preview as separate benchmark
`ready` summaries. The report reader displays the timing source per pair.

### Compare tab

In flight, tap the compass and then the four corners to enter or exit
fullscreen. The browser's Back gesture can also exit it.

On [the benchmark](https://latch.tail68850f.ts.net:8445/perf#fullscreen),
tap **Compare tab** once. Keep the phone still for about 26 seconds.
The test enters fullscreen first and exits automatically for the tab
measurement. Each half measures idle animation callbacks, then renders
Open space and Bloom Sea continuously for four seconds each following
a 1.5 s warm-up per view. The camera, shader and 330k-pixel buffer
stay fixed across the switch. The displayed crop can change.

Compare FPS and P95 submission gaps with sampled GPU pass times. A
change in callbacks alone can be a browser scheduling effect. Clock and
temperature changes can affect a single run, especially given the fixed
order. Use the same capture setup for both halves. With sharing on, one
completed comparison sends both halves. The report reader identifies
each mode and `--timeline` shows the four windows per view.

### Steady view

Tap **Steady view** on [the benchmark](https://latch.tail68850f.ts.net:8445/perf)
to isolate the effect of sleeping between draws. Keep GPUWatch visible
for about 20 seconds. The camera, simulation time and resolution stay
fixed at the same 330k-pixel Bloom Sea view used in GPU check. After a
warm-up, Active draws on animation callbacks. Idle inserts a 460 ms wait
between draws. Resume returns to continuous drawing. These intervals
each last about six seconds. The selected flight budget has no effect.

Each bar represents a window of about a second. FPS counts submissions.
GPU pass averages sampled timestamps from the frames in that window,
including delayed results. Blank slots have no sample. P95 gap is the
95th percentile of intervals between submissions. **Over 30 ms** counts
the share of longer gaps, including the deliberate waits in Idle. CPU draw
measures the time spent submitting a frame. Compare the two continuous periods first.
If pass times hold steady while frame gaps grow, check the browser and
presentation timeline. If pass times rise on the same image, check GPU
frequency and other GPU activity in a device trace. A screen recording
can add GPU work, so use the same capture setup for comparisons.

With sharing on, one completed test sends 18 timing summaries in a
benchmark `ready` event. Use `--benchmark --timeline` to see the individual
windows. **Save JSON** includes the results. GPUWatch data stays on the phone.

### Live GPU timing

[Fly with GPU timing](https://latch.tail68850f.ts.net:8445/?gpu=1) and
drag to look around or launch into orbit. The readout shows the last
sampled pass in milliseconds, successful submissions per second and the
size of the render target. It clears stale readings on resume or resize.
The controller samples roughly one in six frames throughout flight.
At 60 Hz each refresh is 16.7 ms. Compositing and presenting the result
also take time. A pass duration alone cannot give a GPU load percentage.

Open **Device & method** at the bottom of the benchmark for the local
browser, phone model code and WebGPU adapter information where available.
The page only requests the model on opening that panel. These details
stay out of uploads and saved results.

On Galaxy devices with [GPUWatch](https://developer.samsung.com/galaxy-gamedev/gpuwatch-userguide/gpuwatch_v2.html),
enable **Settings → Developer options → GPUWatch** and use **Load** and
**FPS (Surface)** alongside the flight meter. For Chrome on Android, use
[remote inspection](https://developer.chrome.com/docs/devtools/remote-debugging/)
to record a benchmark with the DevTools [Performance panel](https://developer.chrome.com/docs/devtools/performance/reference).
Each route and each offscreen size appears under **Timings** with a
`Sunfold` label. Compare these intervals with the GPU and Frames tracks.
[Perfetto](https://perfetto.dev/docs/data-sources/gpu) can also collect
GPU frequency and counters where the Android driver exposes them.

For an Android system trace recorded with one Chrome tab running the
benchmark, use the [Perfetto CLI](https://perfetto.dev/docs/analysis/trace-processor)
on the extracted file locally. Keep system traces outside the preview and
version control.

```sh
trace_processor query --format csv -f scripts/trace_flight.sql /path/to/flight.perfetto-trace
```

The query pairs Chrome frames with Android display frames and groups
them by second. Look for long gaps at a steady refresh rate. Compare
the median time from app frame start to display with the portion after
the frame was ready. The latter includes composition. The 25 ms threshold
assumes a 60 Hz display. Edge seconds can be partial. `mean_mhz` is the
device-wide time average. On Samsung traces, `requested_max_mhz` gives
the last new GPU frequency limit requested in that second. A blank
means no request was observed in that bin. Compare with the measured
clock to see whether it took effect. Measuring actual utilization
requires separate driver counters.

To check a shader optimization, keep the two builds in separate directories
and run `node scripts/compare_flight.cjs old-site new-site` with the Chromium
setup below. It alternates builds at the same ten poses, compares every RGB
pixel at 390 × 844 and reports the time to render and read back a frame.
This isolates image changes from the adaptive controller. Use the phone
benchmark to measure play on the device.

## Phone performance

The private HTTPS preview shares performance summaries automatically on
mobile browsers. Tap **Compass rose → ? → Share performance data** to
turn sharing off. This setting stays in the browser. The same switch is in
the survey controls. The recorder is disabled on other origins.

Each page load gets a fresh random ID. The preview records the build digest,
server receipt time, startup status, standalone or tab launch, approximate display pixel count, WebGPU
or software rendering, and summaries by scene and activity. It sends a batch
about every six seconds during play and flushes on hide. The reports exclude
touch coordinates, poses, pins, URLs, network addresses and device IDs.
The preview stores them outside the site in
`~/scratch/marble-marcher/telemetry/` for seven UTC days, capped at 4 MiB
per day for phones and separately for tests. Stored reports are only
accessible on the host.

From `rust/` on latch, inspect recent sessions or break down the latest run.

```sh
python3 -B scripts/sunfold_metrics.py
python3 -B scripts/sunfold_metrics.py --limit 1 --timeline
python3 -B scripts/sunfold_metrics.py --benchmark
```

For reconstructed frames the kpx columns count freshly traced rays in
thousands. Budget shifts can occur without resizing the output.
FPS measures successful frame submissions. It can differ from the display
rate. The p50 and p95 columns give upper bounds from timing bins in milliseconds.
`>50` counts the share of intervals over 50 ms. Pauses and the atlas's final
detail frames are excluded from cadence. Update and draw show mean CPU time
before and during frame submission. Where available, queue measures the
delay until outstanding GPU work finishes and the browser runs the callback.
This includes queued work and scheduling. A dash means no sample. The final
columns show mean and range in thousands of rendered pixels and resize count.

To check the collector and controller, run the following commands. The browser
check uses the Chromium setup described under [Build the game](#build-the-game).

```sh
python3 -B scripts/test_sunfold_metrics.py
node scripts/test_motion.mjs
node scripts/smoke_install.cjs
node scripts/smoke_timer.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
LIVE=1 node scripts/smoke_performance.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
GPU_CHECK=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
FULLSCREEN=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
HD=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
AMBER=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
STANDALONE=1 AMBER=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
node scripts/compare_detail.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
SHADER=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
SHADER=1 NO_TIMING=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
STEADY=1 LIVE=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
STEADY=1 NO_TIMING=1 node scripts/smoke_benchmark.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
python3 -B scripts/sunfold_metrics.py --test
```

## Survey atlas

The [earlier atlas](SUNFOLD.md) remains available from the controls panel
or at [`?atlas`](https://latch.tail68850f.ts.net:8445/?atlas). Old
`#view` links still open in survey mode. Survey has its own controls.

Open in a WebGPU browser over HTTPS. Tap the compass rose at the bottom
right for tools. To hear the first voice, turn on sound, choose **The Choir**
in the atlas and fly straight toward its heart.

| Action | Keyboard and mouse | Touch |
| --- | --- | --- |
| Look | Drag or arrows | Drag the sky |
| Fly | WASD, Q down, E up, Shift for speed | Pad, aim up or down to climb or descend |
| Shrink or grow | Wheel or − / + | Pinch or use Tune |
| Cut through matter | Space | Phase |
| Reshape an island or move the sun | T | Tune |
| Orbit a detail | Click a surface, then drag | Tap a surface, then drag |
| Orbit the nearest centre | C | Orbit |
| Add a view to the atlas | P | Pin |
| Visit an island, recall or share views | M | Atlas |
| Listen | F | Speaker |
| See through the marble | H | Viewfinder, then tap to return |
| Controls | ? | ? |

In orbit, the wheel or pinch moves you closer or farther away. Click or tap
the scene again to release. To reach a centre through solid rock, choose
**Orbit**, then **Phase**, and fly forward.

Phase subtracts a sphere around the moving marble. It opens automatically
if changing a fold or growing would bury you. Fly into clear space to turn it off.
**Tune → Carve** leaves a stationary hollow centred on the marble. Each
island keeps one such cut. Set it to zero to fill the hollow.
Atlas destinations restore the pictured approach. Pin before
leaving to preserve the geometry, sun and camera. Pins and awakened voices
are saved per browser and origin. A shared link only contains the view.

## Build the game

From `rust/`, with a recent stable Rust and the CLI matching `Cargo.lock`

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.126 --locked
scripts/build_sunfold.sh
cargo test --locked -p sunfold
```

The static output is `${CARGO_TARGET_DIR:-target}/sunfold-site`. Pass a
destination directory to the script to override it. Use a secure browser
context with WebGPU. On latch, the tailnet HTTP origin can be started with
`python3 scripts/serve_sunfold.py "${CARGO_TARGET_DIR:-target}/sunfold-site"`.
It binds only to `100.73.6.61:5185` and accepts the address, `latch` and
`latch.tail68850f.ts.net`. The tailnet HTTPS proxy serves
[the playable preview](https://latch.tail68850f.ts.net:8445/). An insecure page
or unsupported browser shows a gallery of in-game captures.

For an optional portrait browser test, use Node with `playwright-core`
available and `CHROMIUM` set to the executable. It routes the bundle in
memory and exercises flight, sculpting, discovery and saved views.

```sh
node scripts/smoke_flight.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
node scripts/smoke_galleries.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
node scripts/smoke_install.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site"
node scripts/smoke_sunfold.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site" phone.png
```

Use `LIVE=1` to exercise the tailnet deployment instead. The test checks
for idle frame submissions and verifies the presented pixels on a software
WebGPU adapter. The game uses a single staging buffer on software adapters
where Chromium may have no shared swapchain. Hardware adapters render directly
to the WebGPU canvas.

The preview reel uses the same WASM module and shader at fixed simulation
times. The four shots show launch, orbit, a transfer to The Choir and an
unpowered passage through the sun. Playback speed is independent of GPU
throughput.

```sh
frames="$HOME/scratch/marble-marcher/solar-reel"
node scripts/film_flight.cjs "${CARGO_TARGET_DIR:-target}/sunfold-site" "$frames"
ffmpeg -threads 2 -framerate 20 -i "$frames/r%03d.png" -frames:v 240 -c:v libx264 -threads 2 -crf 18 -pix_fmt yuv420p -movflags +faststart -an "$frames/flight.mp4"
```

# Marble Marcher CSG renderer (Rust/Bevy port)

A port of this repo's C++ CSG fractal framework (`src/fractals/`) to Rust,
rendering via runtime-generated WGSL on Bevy. See `DESIGN.md` for the full
design and `MILESTONES.md` for the build-out plan and status.

Workspace layout:

- `csg/` — `marble-csg`: pure logic (glam only). The `Fold`/`Object` tree,
  CPU distance/nearest-point evaluation, WGSL codegen, and marble physics —
  no Bevy dependency, so `cargo test -p marble-csg` is fast.
- `app/` — `marble-marcher-bevy`: the Bevy 0.16 app (rendering, camera,
  input, fixed-timestep physics wiring).

## Native

```
cargo run -p marble-marcher-bevy
```

WASD moves the marble; `R` forces a manual respawn; `G` toggles between the
two physics models `marble_csg::physics` supports (see its module doc for
exactly what each one is a faithful port of):

- **Rolling** (default) — original MMCE physics: gravity, kill plane,
  horizontal camera-yaw-relative rolling.
- **Flying** — this branch's in-progress zero-gravity experiment ("new
  camera/movement mechanics"): no gravity, no kill plane, full 3D
  camera-relative thrust (WASD flies wherever the camera is actually
  pointed, including up/down).

Left-drag orbits the camera, scroll wheel zooms. Zoom is a *multiplier* on
an automatically framed distance: the camera sizes the marble to a fixed
fraction of the screen's shorter dimension (about 1/6 for mouse input, more
for touch), so it frames correctly for any marble radius, window aspect or
device without per-scene tuning.

`?smartcam=1`/`MM_SMARTCAM=1` additionally enables the geometry-aware
camera (`app/src/smart_camera.rs`, designed in `CAMERA.md`): it keeps a
clear line of sight to the marble, refuses to put the eye inside the
fractal, damps its own corrections while leaving your input untouched, and
widens the field of view when geometry forces it closer than it wanted.
Default off pending a play-test — see `CAMERA.md` §11 for what it has been
measured to do and where it still falls short.

`MM_WINDOW_SIZE=WxH` overrides the starting window resolution — useful on a
software (CPU) Vulkan/GL fallback (e.g. llvmpipe, when no hardware GPU ICD
is available), where this per-pixel ray marcher is far more expensive than
on real GPU hardware; a small window renders far fewer pixels.

## Headless verification (`MM_SCREENSHOT`)

Set `MM_SCREENSHOT=path.png` to capture the primary window and exit —
useful for CI or confirming a change actually renders without a human at
the keyboard:

```
MM_SCREENSHOT=/tmp/shot.png MM_SCREENSHOT_DELAY_SECS=10 cargo run -p marble-marcher-bevy
```

`MM_SCREENSHOT_DELAY_SECS` (default 5) is the wait before capturing. This
matters more than it sounds: an entity whose material's render pipeline
hasn't finished compiling yet is simply skipped for that frame (not an
error — just absent), and on a software Vulkan fallback, compiling this
shader can itself take minutes, so a screenshot taken too early just shows
the window's plain clear color with no indication anything is wrong. Raise
the delay if you're on a software renderer.

## Web (WebGPU)

Build for `wasm32-unknown-unknown` with the `web` feature (enables
`bevy/webgpu`):

```
rustup target add wasm32-unknown-unknown          # one-time
cargo install wasm-bindgen-cli --version <X>       # match the locked
                                                    # `wasm-bindgen` version
                                                    # in rust/Cargo.lock
cargo build -p marble-marcher-bevy --target wasm32-unknown-unknown --features web
wasm-bindgen --no-typescript --target web \
  --out-dir rust/web --out-name marble-marcher \
  rust/target/wasm32-unknown-unknown/debug/marble-marcher-bevy.wasm
cp -r rust/app/assets rust/web/assets   # image assets (e.g. the marble's
                                         # cubemap texture) -- Bevy's
                                         # AssetPlugin fetches these via HTTP
                                         # relative to the served page on
                                         # wasm, they are not bundled into
                                         # the wasm binary by cargo; native
                                         # builds find `rust/app/assets`
                                         # directly and don't need this copy
```

Then serve `rust/web/` (it has a hand-written `index.html` loader) and open
it in a WebGPU-capable browser:

```
cd rust/web && python3 -m http.server 8080
```

**The page must be served from a secure context** — `https://`,
`http://localhost`, or `http://127.0.0.1` — or `navigator.gpu`/
`canvas.getContext("webgpu")` will not behave as a real WebGPU context and
the app panics on startup (`wgpu`'s `backend::webgpu::create_surface_from_context`,
"canvas context is not a GPUCanvasContext"). A plain LAN/VM IP address
(e.g. testing from WSL2, where the browser runs on the Windows host but the
server runs in the Linux guest) does **not** count as secure, even though
the port is otherwise reachable and the page loads — this looks like a
networking problem but isn't; forward the port to the *browser host's own*
loopback address instead of navigating to the server's LAN IP.
