# Sunfold • A living atlas

The [solar system](SOLAR_SYSTEM.md) is the default game. This page documents
the original survey atlas, still available at `?atlas`, and its measurements.

## Direction

The timed road at 0607409 made the geometry incidental. The new game is
about finding a view you didn't know could exist, then finding a way inside
it. Replace the run with one continuous, freely navigable space. No forced
motion, death, course gates, timers or prescribed order. The Bevy workshop
and multiplayer experiment remain available separately.

## What you can do

* Fly a glazed marble among four floating fractals. Hover indefinitely,
  skim relief, climb into orbit or travel across the sky without a loading
  screen. Change the size of the marble, the camera rig and movement together.
* Play with the geometry. Tune a fold angle in place. Phase opens a moving
  spherical CSG subtraction around the marble so the player can swim into
  matter and examine a cross section. Preserve an exit when changing shape.
* Find a voice in each hollow core, in any order. Waking a voice adds a layer
  to the score. This is an invitation to explore, never a lock on travel.
* Use the atlas to approach any of the four worlds. Save a composition,
  return to it later and hide every instrument to take in the light and form.
  Prioritize direct touch controls and the view over menus.

## Engineering and milestones

1. [x] Build a continuous Rust simulation with scale-relative collision and
   camera clearance against the existing marble-csg trees. Verify traversal,
   reshaping, changing size and reaching every core.
2. [x] Run the fork's generated WGSL distance and orbit-trap functions and
   over-relaxed sphere tracer on WebGPU. Bound each island analytically.
   Use contact occlusion, directional shadows, a light from the marble and
   aerial perspective to show the relief. Tune with actual frames.
3. [x] Build the atlas, controls, sound, persistence and a quiet view. Adapt
   resolution while moving, refine the image at rest, and stop spending GPU
   time after the view settles.
4. [x] Exercise the web build on keyboard and touch, check the Rust workspace,
   replace preview media and publish to the requested branch and tailnet
   origin. Document actual measurements and any hardware limitations.

Use the existing branch and preview port. The earlier runner remains in
Git history. There is no need to build it to explore the atlas.

## Playing the instrument

An atlas entry restores that island’s original form. A pin keeps all the
current shapes together with the light and camera position. Try letting a
fold angle breathe, stopping it on an unexpected silhouette, then moving
through the surface in Phase. The four clean approaches in the atlas come
from the actual shader.

Follow-up from the first browser playtest

* [x] Leave a spherical excavation in each island. Make its size adjustable
  from the marble's position, keep it in shared views, and make it reversible.
  This lets the player fly back and inspect a cross section from outside.

## Art revision after the first atlas preview

The first sky competed for attention with the islands. Give the player time
to look. Set the folds against a quiet field of air and let the direction of
light, the scale of the grain and the shadows in a cut explain the shape.
Use a smaller, tangible marble for scale. Keep a single discovery audible
and let the player choose when to approach it. Simplify the instruments,
especially prompts over the image. Compare the same landings and excavations
in the revised light before publishing new photographs.

## Release notes

* [x] Replaced the planet and star field with shared skylight and mist.
  Reduced the marble's size in the frame and added a soft contact shadow.
  The new atlas photographs and [short film](sunfold/media/studies.mp4)
  use this light.
* [x] Tap any point on the visible solid to follow it around an arc. The
  picker casts the camera ray against the same Rust distance field used for
  flight. Both the pick and the orbit work down at the scale of a single fold.
* [x] Verified the tailnet [HTTPS page](https://latch.tail68850f.ts.net:8445/),
  the WASM content, the clip and video byte ranges. The underlying server
  listens only on 100.73.6.61 port 5185. A host outside the list receives 403.

### Cost of a view

The release WASM is 224,601 bytes. Each frame draws one triangle. A ray
entering an island's bounding sphere can spend up to 156 distance steps.
Shadows get 18 steps and reflections get 26. Flight is integrated
at 120 Hz independently of rendering. On hardware the motion budget adapts
between 85,000 and 810,000 pixels. A slow batch of three intervals averaging
over 50 ms can halve the budget. After 220 ms of stillness the renderer
refines once, up to 2.15 MP, and stops submitting work. The optional
animated fold keeps the scene in motion.

These are medians of seven warm draws of the Bloom Sea arrival, measured
through WebGPU queue completion on Chromium SwiftShader limited to three
CPU cores. The measurements exclude image readback and presentation.

| Frame | Pixels | Median |
| --- | --- | --- |
| Still | 390 × 844 | 471 ms |
| Motion | 390 × 844 | 490 ms |
| Motion at the low end of the hardware budget | 198 × 428 | 130 ms |
| Refined portrait | 507 × 1097 | 814 ms |

Keeping the same lighting during movement costs about 24% more per
motion frame at fixed resolution on this software adapter. In the same
session, the previous build took 394 ms at 390 × 844 in motion and
105 ms at 198 × 428. Its refined portrait took 849 ms.

The host's software adapter renders WebGPU textures but Chromium fails
to allocate its shared display image. Software adapters therefore use a
100,000-pixel motion budget, a 560,000-pixel still limit and a single
asynchronous texture readback. The last image stays visible until the next
one arrives. The direct hardware presentation path remains unmeasured.

### Verification

The 325 Rust tests include generated WGSL validation, clearance, surface
picking, excavation, all four approaches and restoring earlier pins.
The browser test passed against the HTTPS deployment with emulated touch
and keyboard in Chromium. It checked the presented pixels, zero extra
submissions over a second at rest, movement, orbit, carving, returning to a
view, a shared link, finding a voice and persistence after reload. Physical
phone performance and the audio mix on phone speakers remain untested.

The silent 12-second study contains 288 scripted frames from the WebGPU
renderer rendered offline at 768 × 432. Playback at 24 fps is independent
of the host's real-time rendering speed.

## Stillness

* [x] Leave the view free of text. Keep tools behind one small mark, with
  their names available to assistive technology. Let the atlas be a set of
  photographs.
* [x] Let a touch travel through the mineral veins of the surface. Let a
  discovered voice leave a trace in both the landscape and the marble.
* [x] Revisit the live phone viewport, idle rendering and saved compositions.
* [x] Replace the flat banded cut faces with a material that belongs to
  the fold. Check phase, chamber, through-cut and excavation together.
* [x] Let size change the marble's apparent diameter. Use occlusion,
  reflections and cast shadows to reveal its clearance from the surface.
* [x] Round the reflection planes in the fold itself and replace the sharp
  terminal block. Test surface continuity, scale and the matching CPU and
  GPU paths. Retain the original hard folds for the workshop.
* [x] Tune the mirror width and seed independently for each formation.
  Preserve small ribs, undercuts and pores. Keep the wide silhouette
  readable and resolve fine surface grain only where the camera can see it.

### Looking closely

The [surface](sunfold/media/phone.png), [open cut](sunfold/media/section.png)
and [interior](sunfold/media/interior.png) use the same folding rule.
Each reflection uses `sqrt(d² + width²)` along
the mirror normal. A local width follows the shrinking cells. A second
width in world units keeps the smallest creases curved. Both widths are
constant within each iteration, so the slope stays at most one. Rust
collision queries and generated WGSL use the same parameters.

Bloom Sea folds nine times around a nearly spherical seed. Blue Lace keeps
a narrow radius on its thirteen layers of fluting. The lower terraces of
Bloom collect blue-green pigment. Thin bands follow the contour and small
inclusions fade when they would fall below a pixel.

At a cut, the buried distance field leaves a negative impression in the
wall. The chamber, tunnel and both movable and fixed openings use that
same relief. The marble reflects nearby ridges and casts a shadow across
them. Its apparent diameter grows with size, even as the camera backs away.

### Lighting in motion

* [x] Keep the projection, hit precision and lighting probes stable when the
  render budget changes. Keep the fine grain filtered at the sample spacing.
* [x] Compare the same camera rays in flight and at rest across the four
  islands and inside Phase. Check the transition in the live browser.

The renderer now uses the display aspect and the settled pixel size for
ray hits, normals, occlusion and shadows. Thin mineral bands keep their
average brightness when a motion pixel covers several stripes.

The browser test divides a portrait into 12 × 24 patches and measures the
mean absolute change in patch brightness on a 0–255 scale. At the same
pose, Bloom Sea fell from 6.25 to 0.33 and Phase from 16.25 to 0.33.
After a camera drag inside Phase the change was 0.34.
