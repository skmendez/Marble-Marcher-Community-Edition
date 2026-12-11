# Sunfold • A living atlas

## Direction

The timed road at 0607409 made the geometry incidental. The new game is
about finding a view you didn't know could exist, then finding a way inside
it. Replace the run with one continuous, freely navigable space. No forced
motion, death, course gates, timers or prescribed order. The Bevy workshop
and multiplayer experiment remain available separately.

## What you can do

* Fly a luminous marble among four floating fractals. Hover indefinitely,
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
   layered atmospheric scattering to show the relief. Tune with actual frames.
3. [x] Build the atlas, controls, sound, persistence and a quiet view. Adapt
   resolution while moving, refine the image at rest, and stop spending GPU
   time after the view settles.
4. [ ] Exercise the web build on keyboard and touch, check the Rust workspace,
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
