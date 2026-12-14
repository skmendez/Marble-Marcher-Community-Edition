# Sunfold · A small solar system

## Flight build

* [x] Slow elliptic orbits with the sun at a focus. A landed hull rolls
  under local gravity and inherits the planet's velocity.
* [x] Assisted flight uses finite thrusters to hold altitude and arrest
  drift. Switch to coast for a gravity-only trajectory. Keep the current
  velocity when changing modes.
* [x] Show the projected path against the moving bodies. Let the pilot
  plan a burn, execute it and coast. Test travel between two planets.
* [x] Render sunlight, local air and the sun's folded interior. Verify
  the touch gestures and keep the original atlas available for surveying.

## Roll controls

Make the speed readout open a small choice of Assist, Coast and Roll.
In Roll the Orb has a heading of its own. The camera follows that
heading over the terrain, keeping the horizon steady when the shell
spins or reverses. A pinch changes the chase distance.

* [x] Drive at the physics tick rate, with steering, traction on contact,
  momentum over jumps and a gradual stop. Keep the existing collision
  sphere, shell animation, orbital guidance and flight pins.
* [x] Spawn a thumbstick at the first touch. Give a second finger the
  camera without leaving a stray steering or thrust command behind.
* [x] Check driving, reversing, steering, zoom, mode changes and lost
  touches in a mobile viewport. Fly the existing routes after landing.

The [touch smoke test](scripts/smoke_roll.cjs) reads the camera offset
submitted to WebGPU and checks motion through ordinary flight pins.
The [drive tests](sunfold/src/flight/roll.rs) cover the 9.2 m/s Slip Face
landing, a near miss, deliberate freewheeling and an unpowered orbit.
Coast needs 0.16 seconds of support to switch to Roll. Millimetre gaps
between contacts on moving sand preserve that timer. The rounded
altimeter readout alone cannot trigger the switch.

## Spacecraft revision

* [x] Keep ground roll. Arrest inherited spin at liftoff and bank gently
  into turns and acceleration. Keep attitude control separate from thrust.
* [x] Give the sphere a silver metal shell and one curved glass windshield.
  Check it against terrain, open space and the interior of the sun.
* [x] Check the same manoeuvre at different frame rates, then record
  the launch and a turn on the live renderer.

## Phone performance

* [x] Separate active play, full-resolution stills and intentional pauses.
  Check submission cadence, stalls, CPU time, queue delay and pixel budget.
* [x] Keep bounded summaries on latch, with a browser switch to stop
  sharing. Group by build and broad scene for repeatable comparisons.
* [x] Exercise the production path with isolated browser test data.
* [x] Compare real phone performance across scenes before tuning the renderer.
* [x] Check the revised motion controller against another phone flight.

The first phone flight showed steadier pacing in open space than near
the folds. In some intervals the render size repeatedly climbed and fell.
The [motion controller](sunfold/site/performance.js) now changes the pixel
budget in steps. It waits for sustained headroom before raising resolution.
After a drop, it waits longer before another increase. Three consecutive
frames over 50 ms can still trigger a quick reduction. A steady 30 Hz
cadence alone no longer pushes the budget all the way to its minimum.
Still frames use the original resolution and lighting.

Use the [local timing report](README.md#phone-performance) to compare
the same scenes on the next build. Check the slowest intervals and resize
counts alongside the average frame rate and rendered pixel count.

## Repeatable flight benchmark

* [x] Build a separate mobile page with six routes through the actual
  flight renderer. Use the same controller for adaptive tests and offer
  fixed pixel counts for comparisons across builds.
* [x] Warm up each route, exclude interruptions, and report cadence,
  frame-time spikes, queue delay, CPU time and resolution together.
* [x] Compare with previous local results. Keep optional shared summaries
  distinct from ordinary flights and respect the browser sharing setting.
* [x] Run the suite in Chromium, verify single-route repeats and check
  that an interrupted run leaves the flight and previous results intact.

The [flight benchmark](README.md#flight-benchmark) advances its own ship
and camera at 120 Hz. The live Chromium test confirmed that all six final
poses and world illumination states matched at 7 and 90 updates per second.
Software WebGPU on latch verifies the replay and reporting. Use phone runs
to judge frame pacing. Compare the same route at both fixed sizes to see
how much more time each frame takes when it shades more pixels.

### Bloom Sea pacing

The first six-route phone run on build `bc78c527c26c` averaged 44.5 fps
across the ridge. 91 of 267 intervals took over 25 ms. The two fastest
routes held 60.1 fps. Updates and draw submission together averaged 0.64 ms
on the ridge. Focus on the cost of each ray and how many rays to cast.

* [x] Profile matching views on the ridge at a fixed size. Check changes
  against the same views with the original shader, including ship shadows,
  the skyline and the fine structure of the stone.
* [x] Exercise the resolution controller with a mix of one- and two-refresh
  frames. Keep the 30 Hz safeguard and full-resolution settled view.
* [x] Verify flight, the survey atlas, telemetry and the benchmark on
  the private HTTPS preview.

Build `710c84d13ee6` compiles just the active mode's lighting path. The
surface shader reuses the uncut stone distance from the ray hit, saving
another trip through the folds. The vertices of the fullscreen triangle
compute the single sun visibility value shared by the hull. Rust rules out
impossible eclipses before shading. Possible eclipses still use a ray
through the actual CSG, including its holes.

Above the starting resolution, the controller can now step down after
twelve frames if four take 30–36 ms and the mean exceeds 20.5 ms.
Previously it took 24 frames to react to that pattern.

The [fixed-size comparison](scripts/compare_flight.cjs) matched every RGB
pixel in ten views at 390 × 844 on latch. Average render and readback time
across five ridge angles fell from 701 to 541 ms on software WebGPU. The
phone comparison uses the [adaptive benchmark](README.md#flight-benchmark)
and considers average pixel count as well as cadence.

### GPU headroom

The second complete phone run averaged 54.9 fps at 439k pixels on the
ridge, up from 44.5 at 406k. Cruise and the solar core both held 60.1 fps
in both runs. Queue completion can include several frames and the browser
callback. It cannot tell us how much time a single render pass took.

* [x] Measure idle browser animation cadence, then render the same views
  offscreen at 330k and 810k pixels without waiting for repaints.
* [x] Use WebGPU timestamps when available and measure completed batches
  even on devices without the optional feature. Keep the game unchanged.
* [x] Validate the new check, sharing preference and ordinary benchmark
  on the private preview. Keep its results separate from flight FPS.

The [GPU check](README.md#flight-benchmark) uses the ridge at 3.8 seconds
and both open space and Amber Vault at 2.7 seconds. On larger displays it
adds the viewport's pixel count up to 2.15 million. The offscreen target
uses the game pipeline and camera settings. Each batch contains up to
eight passes, with a single readback at the end. On a given device,
compare the idle frame interval with measured pass time and completed
throughput. Leave room for compositing and variation within a flight.

### Spend the available GPU time

The phone's browser delivered one idle callback every 16.64 ms. Render
pass times for fixed views on build `7d4b81327572` explain why a single
resolution limit leaves detail on the table during a transfer.

| View | 330k pixels | 809k pixels | 2,108k pixels |
|---|---:|---:|---:|
| Bloom Sea | 17.41 ms | 37.50 ms | 85.11 ms |
| Open space | 0.90 ms | 2.44 ms | 4.48 ms |
| Amber Vault | 15.77 ms | 33.77 ms | 76.11 ms |

* [x] Sample the actual flight render pass asynchronously and keep at most
  one outstanding readback. Keep the existing cadence fallback.
* [x] Raise the ceiling toward the display resolution when sustained
  measurements show headroom in open space. React before arrival, protect
  frame pacing near terrain and leave settled and fixed views unchanged.
* [x] Replay the measured loads, check the timing path with WebGPU,
  compare fixed-size images and verify the live preview.

The controller reads a timestamp pair roughly every six moving frames.
Timing is local and works with performance sharing off. In a replay of
the phone's fixed-view costs it reached the 2.15 million pixel ceiling
in open space. All ten fixed-size captures matched the previous build.
In two subsequent phone flights on build `0933a9ad08c8`, the browser
submitted 81.4 frames/s in open space at an average of 1,152k pixels and
73.5 frames/s near Bloom Sea at 302k pixels. These were different flights.
The earlier 60 Hz idle calibration is specific to that benchmark run.

### Live GPU diagnostics

* [x] Offer an optional flight view showing the sampled cost of one pass,
  submission rate and actual dimensions. Clear obsolete timings at rest
  and after a size change. Keep the normal flight screen quiet.
* [x] Show the browser's available device information on the benchmark
  page without adding it to the private timing reports.
* [x] Check the flight overlay and benchmark in a mobile-sized browser.

The [timing view](README.md#live-gpu-timing) worked with sharing off in
Chromium on the private preview. The benchmark labels the measured part
of each route and each offscreen size in User Timing. A DevTools trace
captured the beginning and end of the Open space interval. For device
load, compare those intervals with the phone's own GPU counters.

### Isolate changes in GPU load

The phone capture shows an assisted ship at rest. In that build, after the
last input the game switched to a full-size still and waited 460 ms between
redraws. Only the Steady view benchmark retains that delay. The recorded
flight had 19 detail frames across two consecutive reporting
windows near this transition. Short bursts of expensive work can be hard
to interpret in a hardware graph that averages over its own intervals.

* [x] Show the actual idle pass cost and redraw cadence in the optional
  meter. Leave room at the top for the phone's GPUWatch overlay.
* [x] Hold Bloom Sea and the pixel count fixed for three six-second
  intervals. Render continuously, use the idle delay, then resume.
  Keep the GPU timestamps tied to the frames that generated them.
* [x] Compare pass cost, submission intervals and CPU cost over time.
  Keep the test separate from ordinary flight and offscreen throughput.
* [x] Verify delayed readbacks, missing timestamps, reporting, interruption
  and mobile layout on the private preview.

[Steady view](README.md#steady-view) uses the real on-screen pipeline.
The browser labels the three intervals for tracing and reports six timing
windows for each one. The preview accepted the full 18-window report from
software WebGPU. A separate local test with timestamp queries disabled
kept cadence data and showed gaps for missing GPU times. The flight meter
and test keep the top of the screen free for the phone's hardware graphs.

### Fixed-view phone result

On build `ebdab3ca1eef` the same 330k-pixel view averaged 39.7 submissions/s
at first, 2.1 while sleeping, then 55.6 after resuming. Sampled pass
durations averaged 18.99, 87.88 and 17.41 ms respectively. The long
sleep is outside the timestamps. GPU frequency was unavailable.

| Interval | Submissions/s | GPU pass | CPU draw | Gaps over 30 ms |
|---|---:|---:|---:|---:|
| First two seconds | 49.9 | 17.41 ms | 0.50 ms | 15 of 101 |
| Seconds three through five | 31.0 | 19.98 ms | 0.61 ms | 86 of 93 |
| Last five seconds after resume | 57.1 | 17.41 ms | 0.54 ms | 0 of 285 |

Two effects deserve separate checks. The cost of the same pass changes
with the draw schedule. Submission gaps also cluster around 33 ms even
when the sampled GPU time is closer to 20 ms. The timestamps alone cannot
identify the cause or measure how much of the GPU the browser occupies.

* [x] Report the share of gaps over 30 ms in each phase and window.
* [x] Reduce the cost of each distance evaluation without lowering
  resolution or changing the surface. Check which survey operations are
  dormant in flight, then compare identical frames and validate both modes.

Build `b09b6c112525` drops two inactive survey spheres from the flight
shader. Their radii are negative and their centres coincide with the
chamber, so neither sphere can change the union. The existing collision
queries and the survey tools are unchanged. Comparing the two builds
at 390 × 844 yielded identical pixels at ten poses. On software WebGPU
the mean render and readback time across five Bloom Sea poses fell
from 527.1 to 508.7 ms. The speed change on mobile remains unmeasured.

### Android presentation timing

* [x] Match Chrome frames to the display by token and compare their
  spacing with GPU frequency. Keep the system trace off the server and
  out of version control. Show only aggregate timing in the preview.
* [x] Check the two long gaps at scene boundaries. Move synchronous
  approach simulations out of the transitions and verify that the six
  trajectories, lighting and measurement windows stay the same.

On the adaptive suite (`b09b6c112525`), the display changed from 120 to
60 Hz during Bloom Sea. In the following 40 s Android presented 2,401
Chrome frames. The median gap was 16.65 ms. Two of 2,400 intervals
exceeded 25 ms, both 33.3 ms near scene changes. The first second of
the route had several longer gaps around the refresh change.

The [local query](scripts/trace_flight.sql) matched Chrome buffers to
SurfaceFlinger presentations. Android flagged 2,399 of the 2,401 frames
for [buffer stuffing](https://perfetto.dev/docs/data-sources/frametimeline).
The median time between the end of the app frame and presentation was
31.1 ms, including composition and display. Input timing was unavailable.
The GPU held 160 MHz in the middle four seconds of Open space and
1,200 MHz over Amber Vault. Scene times are estimates aligned to the
last Chrome submission using the benchmark's elapsed times. This trace
contains neither a GPU busy counter nor the fixed-view idle test.

The second long gap coincided with a 31.7 ms Chrome renderer task. The
trace has no JavaScript stack to identify it. Build `0f647b1ae1fa`
prepares all six flight states before the first warm-up, moving the
3,840-step Amber approach out of that transition. The browser test
matches poses and lighting every second against the original sequential
replay. Any change in phone frame gaps remains unmeasured.

### Fullscreen experiment

* [x] Add a reversible fullscreen control under the flight compass.
* [x] Compare fullscreen and normal browser presentation in one run.
  Keep the WebGPU buffer, camera, shader and warm-up identical. Measure
  idle animation callbacks, then compare a light and a demanding scene
  using submission gaps and sampled GPU pass times.
* [x] Check Android-style viewport changes, interrupted runs, sharing
  preferences and missing timestamps in Chromium with software WebGPU.
* [ ] Validate the phone effect separately. Fullscreen always runs first
  so that the test only needs one tap. Treat small differences cautiously.

### Shader profile

* [x] Compile diagnostic pipelines only on request. Time planet bounds,
  primary fractal rays and normals, then disable individual effects in the
  full shader. Keep cuts, camera intrinsics and pixel count consistent.
* [x] Use paired draws in both orders on Bloom Sea and Amber Vault.
  Include a full-versus-full control, warm pipelines before measurement,
  and show elapsed batch time separately when timestamps are unavailable.
* [x] Compare the normal flight with the previous build. Validate every
  WGSL program, the mobile report, opt-out and cancellation.

Build `27ce044a5af6` matched all RGB pixels at ten flight poses
against the fullscreen build. The [software example](sunfold/media/shader-profile.png)
shows why the scene matters. The primary ray pass took longer over Bloom
Sea, while removing soft shadows saved more over Amber Vault. Collect
the phone measurements before prioritizing any change to the shader.

### Stable high resolution in motion

The two phone profiles on `27ce044a5af6` agree. At 330k pixels Bloom Sea
took 16.09 ms for the full image and 3.87 ms through primary hits.
Skipping soft shadows saved 2.53 ms on Bloom and 3.07 ms on Amber.
Fullscreen raised open space to 106.7 submissions/s but Bloom took
15.43 ms in both modes. The second system trace shows a sustained
1,200 MHz over Bloom in both halves. At 1080 × 1952, a full refresh
would need over six times as many rays as that test.

* [x] Separate primary hits from lighting. Keep the same field, visibility,
  materials, air and hull. Time the entire GPU path.
* [x] Use a stable display-sized canvas. Alternate full-resolution sample
  positions and carry validated detail from the previous image using
  camera, planet and ship motion. Reject history on cuts and occlusions.
* [x] Let measured load change fresh sample count independently of output
  resolution. Keep native rendering for settled views and offer a direct
  native reference. Report actual ray counts separately from output size.
* [x] Check detail against native frames and ordinary scaling at matching
  ray counts. Verify moving views, touch controls and the phone benchmark.
* [x] Start every benchmark in fullscreen and return to the dashboard
  on completion. Add a matched motion test at exactly 1080 × 1920
  (or landscape), with a native reference and reconstructed flight.

The [motion comparison](README.md#1080p-motion-test) on the phone
(`44d506d574ee`) kept a 1080 × 1920 canvas. These rates count submissions
during 4.5 seconds of motion. GPU times include all render passes.

| Flight | Native fps | Rebuilt fps | Native GPU ms | Rebuilt GPU ms |
|---|---:|---:|---:|---:|
| Ridge run | 23.3 | 60.0 | 41.96 | 12.33 |
| Orbital bank | 20.3 | 60.0 | 48.32 | 14.16 |
| Amber descent | 8.5 | 51.0 | 122.28 | 19.23 |

Amber had 18 of 230 submission gaps longer than 30 ms in rebuilt mode.
The other two had none. Build `f64135794321` lowers fresh work from
four phases to six under sustained pressure above 17.2 ms. The fixed
motion comparison always uses four. Check the effect in live flight.

The matching Android trace kept the display at 60 Hz. Matching Chrome
submissions to the six flights gives approximate boundaries. Excluding
250 ms at each end, SurfaceFlinger presented 60.1, 59.8 and 51.4 fps
in rebuilt mode and 22.3, 20.4 and 8.1 fps in native mode respectively.
The GPU held 1,200 MHz throughout native Ridge and Orbit. At 26.055 s
and 36.095 s Samsung requested GPU ceilings of 734 and 607 MHz within
22 ms of thermal callbacks. The clock immediately settled at each value.
The trace gives neither a temperature reading nor a GPU busy fraction.
All rebuilt Amber frames ran under the first ceiling. The second arrived
during native Amber. Test order confounds comparisons between scenes.

* [x] Extract explicit GPU limit requests alongside the measured clocks
  in the local trace report.
* [x] Add [six identical Amber descents](https://latch.tail68850f.ts.net:8445/perf#amber)
  at reconstructed 1080p, without native passes. Verify the fixed ray
  count, fullscreen transitions, six timing records and saved results in Chromium.
* [x] Compare time per GPU frame and pacing across repeats on the phone.

### Installed game experiment

The second set of identical Amber flights started at 12.10 GPU ms per
frame and ended at 27.28 ms. Samsung requested a GPU ceiling of 525 MHz
during the fifth flight. To test whether game mode changes sustained
performance, preserve the flight code and compare runs in the same
installed Sunfold app with Samsung game mode off and on.

* [x] Add a standalone web app with a launcher shortcut to Repeat Amber.
  Keep the benchmark inside Sunfold. Leave the game in control of flight
  and the browser in control of installation.
* [x] Keep the existing private preview, allow only the named new assets
  and distinguish standalone and tab launches before entering fullscreen.
* [x] Verify manifest, icons, launch paths and offline startup in Chromium.
  The desktop test emulates the standalone window state.
* [ ] Check Samsung game recognition and repeat the matched test on device.

[Scaled, reconstructed and native orbit images, left to right](sunfold/media/detail.png)
come from the same pose at 360 × 640. Across four moving captures,
[compare_detail.cjs](scripts/compare_detail.cjs) measured 19–61% less
mean absolute RGB error against native than ordinary scaling. Some thin
edges still break up on fast turns. With the camera and clock frozen,
eight frames converged to a mean absolute error of 0.0014 on a 0–255
scale. These image checks use software WebGPU.

## The first flight

The ship sits on a ridge on Bloom Sea. The swept collars on Orb B2
show the roll. The terrain darkens where the hull meets the stone. Moving the
camera leaves the trajectory alone. Lift off until the atmosphere thins
and the bright patch between the rocks turns out to be a whole star.

Each world has a note near its heart. Listen for the chord to change
when you slip into the hollow core. The last note is inside the sun.
A pin can bring you back to the same light, even after the planets move.

### Fly by touch

The [original gestures](app/src/touch.rs) and [camera](app/src/camera.rs)
inspired the new controls. A single drag orbits the ship. Spread to thrust
forward, pinch to reverse and twist to roll the view. Slide both fingers
together for lateral thrust. Hold the hull to brake against the nearest
body's motion. A drag cancels the hold.

[The pilot controls](sunfold/pilot.js) track pointer IDs and reset the
baseline when a finger joins or leaves. A change in spacing requests a
change in velocity once. A large pinch takes several simulation ticks to
deliver. Looking around never fires an engine. The [flight guide](README.md)
covers the keyboard and flight plan.

## Four different kinds of arrival

| Body | Pull near the surface | Light and air |
| --- | --- | --- |
| Bloom Sea | Radial. Roll into hollows and launch over the lip. | Cool scattering in the valleys, warm light at the horizon. |
| Blue Lace | Weak radial pull. A small burn can carry you across a whole face. | Vacuum. Clear silhouettes and long shadows between the ribs. |
| Amber Vault | Pull toward a central plane from either side. Cross it in free fall. | Thin dusty air catches the low sun between terraces. |
| The Choir | Draw toward a ring around the open axis. Coast through the gap. | Airless. Sunlight reaches deep inside through the openings. |

## Flight and contact

[The solar system](sunfold/src/system.rs) uses prescribed Kepler ellipses
with a shared solar focus. Periods range from about four to twenty-five
minutes. The planets translate without axial spin or mutual perturbations.
The ship feels solar gravity everywhere. Local pulls taper to zero between
600 and 1,000 metres from each planet's centre. The plane and ring pulls
blend into radial fields on the way out so every world supports an orbit.

[Flight](sunfold/src/flight.rs) integrates acceleration in double precision
at 120 Hz. One world unit is 100 metres. The spherical hull is 3.75 metres
across. The swept collision test works in the moving planet's frame.
A gentle impact transfers tangential travel into hull rotation. A harder
one rebounds. A parked ship inherits the planet's velocity. The camera
keeps its own attitude, even when gravity changes direction.

[Orb B2](sunfold/src/orb.rs) uses a uniform scale of 0.626 to fit the
six-metre design inside that same collision sphere. The rolling layer
slips briefly on contact. Its axle turns perpendicular to the direction of travel.
The cabin follows the steering frame and counters 91% of a small bank.
A damped seat responds to contact impulses, with travel limited to
285 mm in design units. The three slats on each disc keep their length
as the pins move along the circular guide. None of these motions applies
forces to the ship. On takeoff the shell keeps turning until it spins down.

A spring banks the frame briefly into a drag or sideways burn.
Sustained forward thrust brings the axle across the heading.
Coasting lets the pilot look back at the ship. The same 120 Hz controller
runs in both flight modes. Tests replay
a turn with input at 30 and 120 Hz, compare its trajectory with a hands-off
coast and check that a short pinch cannot flip the ship.

Assist counters gravity and damps drift relative to a nearby body, with
finite thrust and a gradual fade into free flight. Coast cuts power.
The orbit controller establishes tangential velocity before cutting its
engines. Transfers use feedback to skirt other planets and match the
destination's motion. Land probes the actual folded field for an approach.
Enter sun lines up with a polar mouth and steers around the landing bowl through a [staggered inner gate](SUN.md). A transfer from the central chamber follows the curved route back up.
These controllers can get stuck under overhangs. Manual input takes over.

### Planning a burn

#### Orbit altitude transfers

* [x] Add an altitude tab alongside manual thrust. Measure metres from
  the body's reference sphere so the target stays fixed over folded terrain.
  Keep the current orbital plane and allow a delayed start.
* [x] Seed a two-burn transfer with the half-ellipse solution. Correct it
  for finite thrust and all moving sources of gravity. Show departure,
  arrival, both velocity changes and the new orbit on the local chart.
* [x] Coast between burns, circularize automatically, then release the
  controls. Preserve time acceleration, pilot override and manual burns.
* [x] Check raising and lowering, moving reference frames, collision
  margins, cancellation, phone controls and the installed preview.

[The altitude solver](sunfold/src/flight/altitude.rs) works in the
nearest body's frame. It coasts to ignition, adjusts departure speed to
reach the selected radius and fits the second burn to minimize altitude
error over the next lap. It tries shorter arcs if tides spoil the
half-ellipse. The predictor integrates at 30 Hz and the live flight at
120 Hz. Both use the same thrust limits and moving gravity sources.

Targets are 15–175 m at Bloom Sea and Blue Lace, 40–175 m at The Choir
and Amber Vault, and 10–250 m at the Sun. These ranges avoid the inner
non-radial fields and the steep part of the gravity taper. The planner
rejects predicted hull clearance below 2.5 m from the reference sphere,
a change of nearest world, or deviations above 55 m on the next lap.
After the second burn gravity alone shapes the orbit. Tides can still
change its shape on later laps.

#### Manual burns

[The chart](sunfold/chart.js) pauses time. The local view projects onto
the current orbital plane. The system view projects onto the solar plane.
The white mark is the ship. A dotted baseline and solid prediction compare
coast with a proposed burn. The gold mark shows where ignition will occur.
Prograde follows relative velocity, radial points outward and normal
follows angular momentum. The chosen components resolve at ignition.

The preview samples the same gravity, engine limits and moving bodies over
80 or 150 seconds in 1,200 integration steps. It terminates near rock.
The line between a future target and the ship marks the closest sampled
approach in three dimensions. Forecasts are approximate. Small errors grow
near terrain. The chart previews one new manoeuvre from the current state.

In overview, the speed, clearance and saved flight pins use the world
framed by the camera. Rotating past another body or selecting a destination
on the chart leaves this reference in place. Flight planning and collision
checks still use physical proximity. Leaving overview restores the usual
flight readouts.

Flight pins preserve the epoch, pose and relative velocity. New pins
store collar angle and seat travel as the last two values. An ordinary
pin has 21 values. A solar pin has 34, including the 13 values for the
Sun's moving openings after the original 19. The reader also accepts
19-, 23- and 32-value pins with a centred seat and zero collar angle.
Guidance, outstanding burns and hull spin do not resume from a pin.

## Light

[The renderer](sunfold/src/gpu.rs) subtracts the camera position before
converting to single precision. [The shader](sunfold/src/solar.wgsl)
computes the light direction per hit, bounds inverse-square irradiance
near the star and checks for eclipses against the folded rock. The ship
casts a soft shadow only on the visible direct solar beam. The
penumbra grows with distance from the receiver and the Sun's apparent
angular size. Ambient light, light from the core and self-emission
remain independent of the ship. There is no global fog in flight.

The [frame layout](sunfold/src/frame.rs) puts the vents and petals after
the four world records. The next six vectors describe the horizon and
ignition, airflow, three suspension links and the Orb. The star, hull
orientation and engine remain at the end. Naga checks the byte offsets
against the generated shaders. Only moving terrain changes the history
flag in the display buffer. The axle and rolling caps have their own
two vectors at its end.

![Ship on the lit and night sides of the same landing, then on a glowing rail inside the Sun](sunfold/media/ship-light.jpg)

The [Orb shader](sunfold/src/orb.wgsl) intersects the glass band, chrome
caps, B2 mounts and visor A analytically. It follows the original flight
renderer, including the swept collar B and the thin satin visor trim.
Rays that pass through both sides of the glass continue into the scene.
A bit in the existing hit buffer marks these rays for the lighting pass.
Metal gets one coarse terrain reflection. The clear coat uses a shared
horizon. Contact shading fades with clearance. The display pass moves
cap highlights and seams with the rolling layer and uses the steering
frame for the cabin. The atlas retains its own marble.

Blue plasma streams opposite the applied thrust. Ignition spreads from
the powered pole over a thin curved layer, then feeds one narrowing wake.
The bright core stays on axis while faint ripples travel down the outer layer.
The shader samples the skin and wake separately so the thin layer stays
visible when looking straight down the plume. Fast motion through air on
Bloom or Amber produces a separate warm bow shock. Both effects stop at
the nearest surface. The heat proxy uses local flight speeds.

Bloom and Amber have separate extinction and radii. Ten samples integrate
single scattering along the visible path, clipped at the closest solid
hit. A 128 × 64 lookup table gives optical depth toward the sun. Both
airless bodies bypass scattering. A luminous outer layer keeps the star
round at long range. As the ship approaches, the layer thins to reveal
the actual folded passages used by both WGSL and the collision solver.

## Initial measurements

* [x] Probe the current fields. At the starting hull radius of 0.01877,
  sweep inward along 4,096 Fibonacci directions per body from radius 4.6.
  Bloom Sea returned 4,073 contacts. The current approach meets a 33.5°
  slope under radial gravity. A nearby candidate at local ship centre
  `(-0.94376, 2.46987, 2.09484)` measures 4.1°. Check its footprint and
  sight lines in play. The Choir returned only 1,747 contacts, so treating
  its whole bounding sphere as opaque would hide many open paths.
* [x] Estimate a first hop. On an ideal sphere of radius 3.3, try surface
  gravity of 10 hull radii/s² and thrust of 16.5. At 120 Hz, one second of
  vertical thrust gives a peak of 5.6 hull radii and touchdown 2.8 seconds
  after launch. This calculation uses inverse-square gravity without air
  resistance. Use it as a tuning target for the first playable build.
## Verification

* [x] Confirm all four analytic orbits close and their velocities agree
  with finite differences. Test a launch, landing and roll. Compare a
  minute of predicted motion with an unpowered orbit. Compare a scheduled
  burn with its prediction after twelve seconds.
* [x] Transfer from Bloom to each other world. Land and relaunch on all
  four bodies. Cross the star in free fall and test for both solid walls
  and open passages in the photosphere.
* [x] Exercise touch, scheduled ignition, the assisted journey into the
  sun, pins, keyboard input and shared links in Chromium. Compare the
  brightness of large image patches at motion and still resolution.
* [x] Capture [twelve seconds](sunfold/media/studies.mp4) from WebGPU.
  The last shot follows the simulation through the star in one take.
* [ ] Test sustained frame pacing, hand feel, fine pinch adjustments
  and simultaneous twist on physical mobile hardware. Current browser
  checks use software WebGPU and emulated touch.

## Reference

Sebastian Lague's [ship](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Game/Controllers/Ship.cs)
applies thrust and gravity separately. Its [simulation](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Game/NBodySimulation.cs)
updates all velocities before moving the bodies. The
[atmosphere shader](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Celestial/Shaders/PostProcessing/Atmosphere.shader)
and [optical depth calculation](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Celestial/Shaders/Compute/Atmosphere/AtmosphereTexture.compute)
inform the air model. Use the existing Rust and WGSL distance fields for
the depth and contact queries.
