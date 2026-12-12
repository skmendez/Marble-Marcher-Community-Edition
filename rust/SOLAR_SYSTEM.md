# Sunfold · A small solar system

## Flight build

* [ ] Slow elliptic orbits with the sun at a focus. A landed hull rolls
  under local gravity and inherits the planet's velocity.
* [ ] Assisted flight uses finite thrusters to hold altitude and arrest
  drift. Switch to coast for a gravity-only trajectory. Keep the current
  velocity when changing modes.
* [ ] Show the projected path against the moving bodies. Let the pilot
  plan a burn, execute it and coast. Test travel between two planets.
* [ ] Render sunlight, local air and the sun's folded interior. Verify
  the touch gestures and keep the original atlas available for surveying.

## The first flight

Start at rest in a shallow pocket on Bloom Sea. The sun casts the shadow of
a stone arch across the hull. Drag to look up, then spread two fingers to
lift off. Let go. The ground keeps falling away, slows, then rushes back.
The hull rolls a little on landing. A longer burn clears the ridge and
reveals the thin blue edge of the planet against black space.

The sun is always a place you can go. A distant bright disc resolves into
braided arches. Slip into a gap, cut thrust and listen to the other planets'
voices resonate in the chamber. There is a way out on the far side.

## What the pilot controls

* Thrust changes velocity. Coasting preserves it in empty space. Dragging
  the camera, picking a landmark and opening the map never cancel momentum.
  Hold a brake to match a selected body's velocity with actual counterthrust.
* Keep a fixed hull size in flight. Let the equator band rotate against the
  ground. Use a short compression sound, contact shadow, rolling friction
  and a small rebound to convey speed. A parking brake can hold a landing.
* A selected destination gets a small approach cue showing drift and when
  to brake. Leave the view clear otherwise.
* Keep the four voices and pins. Store a pin relative to its planet. Keep
  sculpting and previous atlas views in a separate survey mode. Every
  destination, including the sun's interior, is reachable by flying.

### Fly by touch

Use the whole view. Preserve the original [touch gestures](app/src/touch.rs)
and [camera rotation](app/src/camera.rs). Drop the virtual stick in flight.

| Gesture | Response |
| --- | --- |
| Drag one finger | Orbit the camera around the ship. Aim the next burn without changing course. |
| Spread two fingers | Thrust away from the camera along the viewing direction. |
| Pinch inward | Thrust toward the camera. A short pinch can trim forward speed. |
| Twist two fingers | Roll the view, even during a burn. |
| Stop moving your fingers or lift them | Cut thrust. Keep coasting under gravity. |

Try two additions for the ship. Slide two fingers in parallel to
thrust across the screen, useful for lifting off while looking at the
horizon. Press and hold the hull to brake relative to the selected body.
Give a drag priority over a hold. Keep pinch dedicated to thrust in flight.

Read gestures in the visible camera axes, including after a roll. Use
the rate of change of finger spacing for thrust. Integrate each change
once across physics ticks. Track each finger by ID and reset the baseline
when the pair changes. Reject incidental sideways motion during a pinch.

## Four different kinds of arrival

| Body | Pull near the surface | Light and air |
| --- | --- | --- |
| Bloom Sea | Radial. Roll into hollows and launch over the lip. | Cool scattering in the valleys, warm light at the horizon. |
| Blue Lace | Weak radial pull. A small burn can carry you across a whole face. | Vacuum. Clear silhouettes and long shadows between the ribs. |
| Amber Vault | Pull toward a central plane from either side. Cross it in free fall. | Thin dusty air catches the low sun between terraces. |
| The Choir | Draw toward a ring around the open axis. Coast through the gap. | Airless. Sunlight reaches deep inside through the openings. |

These are proposed flight characteristics. The planets keep their four
existing CSG formations. The sun gets its own tree at the origin.

## Flight and contact

In [Explorer](sunfold/src/lib.rs) releasing input currently removes 17% of
velocity per 120 Hz tick. It loses 90% in 0.103 s. Picking, orbiting and
[opening panels](sunfold/site/game.js) also call `halt`. Split simulation
from inspection. Advance gravity even from zero velocity. Pause the clock
for a hidden tab or a still photograph and retain the velocity on resume.

Use slow, predictable planetary orbits as a starting point. Keep system
coordinates in Rust at double precision. Send camera-relative centres and
body-local rays to WGSL. Replace the fixed centres, 21-unit position clamp
and 30-unit trace limit with moving transforms and ray intervals per body.
Use the same transforms for rendering, picking and swept sphere contact.

Add the sun's gravity and smoothly fade each local field in over the
approach. Soften the field inside the sun so the centre is traversable.
Define the plane and ring in the planet's frame. Ease their pull through
zero and blend to radial gravity outside. Keep gravity independent of the
high-frequency surface normal. Transport camera up gradually, retaining
the prior horizon through weak fields. Resolve impact against the moving
terrain in its local frame, including rotation. Let a parked ship travel
with its ground and inherit that velocity at launch.

## Light

Use one finite sun for the ship, terrain, shadows and air. Evaluate the
direction at the surface and attenuate direct light with distance. Test
potential eclipses against actual rock where a ray crosses a porous body.
The visible glow must disappear behind a ridge. Keep exposure independent
of movement and bound the brightness inside the star.

Replace the global sky haze in [sun.wgsl](sunfold/src/sun.wgsl) with
per-body atmosphere intervals clipped at the closest solid hit. Integrate
scattered sunlight along the visible path. Precompute optical depth by
height and sun angle for each air profile. Skip vacuum entirely. A planet's
bounding sphere only limits work. Light and sight lines can pass through
the openings. Test this especially on The Choir.

Build the sun from a spherical envelope intersecting luminous folded
filaments. Carve continuous offset passages with rounded CSG joins.
Keep the distant disc bright through overlapping layers. Let the actual
openings resolve as they grow in the image. Never put a solid sphere over
the entrance. Keep the same lighting precision in flight and at rest.

## Checks before building out the system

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
* [ ] Test one working landing, a second launch and an unpowered orbit
  above Bloom Sea. Verify sustained drift, braking distance, a resting
  hull on a slope and no tunnelling through the smallest ridges.
* [ ] Replay a pinch at different frame rates, twist while thrusting and
  lift either finger first. Check for equal impulse, no camera jumps and
  no extra thrust on release. Try repeated burns on a physical phone.
* [ ] Fly from Bloom Sea to Blue Lace on touch controls. Compare sunrise,
  sunset, an eclipse and a vacuum horizon during motion and at rest.
* [ ] Add the plane and ring fields. Verify continuous horizon and velocity
  across each transition, then test returning to a moving landing site.
* [ ] Film a continuous descent through the sun and out again without
  Phase. Measure frame times on a hardware WebGPU device and repeat the
  portrait brightness test before publishing.

## Reference

Sebastian Lague's [ship](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Game/Controllers/Ship.cs)
applies thrust and gravity separately. Its [simulation](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Game/NBodySimulation.cs)
updates all velocities before moving the bodies. The
[atmosphere shader](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Celestial/Shaders/PostProcessing/Atmosphere.shader)
and [optical depth calculation](https://github.com/SebLague/Solar-System/blob/0c60882be69b8e96d6660c28405b9d19caee76d5/Assets/Scripts/Celestial/Shaders/Compute/Atmosphere/AtmosphereTexture.compute)
inform the air model. Use the existing Rust and WGSL distance fields for
the depth and contact queries.
