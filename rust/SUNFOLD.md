# SUNFOLD • Marble Marcher

## Direction

Race a vermilion marble along the ruins of a solar observatory suspended above
the clouds. The horizon is a giant sun inside a moving brass orrery. Ivory
causeways, luminous inlays and recursive blue stone towers give the whole
landscape a common scale. The marble, holes and next landing must read at
phone width. Keep the sky visible and orient the camera for the next decision.

The starting point at 717af53 is a flexible CSG scene explorer with free
flight, live controls and a multiplayer experiment. Keep that intact. Give
the Rust workspace a game entry point that makes rolling, risk and mastery
the main event. The requested preview is the browser game.

## Play

* Roll forward automatically. Steer with a horizontal drag or A/D and arrows.
  Jump with a thumb button or Space. Press again in flight to dive. Use a
  buffered jump and a little grace off the edge to reward intent.
* Trace a line through sun shards for bursts of speed. Read negative space,
  take a fork, skip gaps, dive to land in time for the next takeoff. Teach
  these one at a time through the courses and short contextual prompts.
* Start with a forgiving promenade. Build toward broken causeways, recursive
  cutouts and linked jumps across several distinct skies. A fall returns you
  to a safe gate, with time still running. A full restart is always one action.
* Finish to unlock the next course. Earn independent marks for finishing,
  collecting every shard and beating par. Show a personal best, route back
  to course select, and a reason to run again. Remember progress locally.
  Score the ride with synthesized notes, impacts and wind, with a mute option.

## Engineering

Use Rust for the fixed-step simulation, geometry and WebGPU renderer. Put the
campaign in its own workspace member using the fork's marble-csg directly.
Evaluate CSG and recursive folds at build-of-course time. Extract exposed
faces on a grid aligned to the features, and drive contact from the same
field. Batch the static world, stream only dynamic state, use depth testing,
and limit rendered pixels independently of DOM type and controls. This pays
for recursion once per course instead of at every ray step. Keep JS focused
on browser input, audio, storage and presentation. No runtime asset service.

## Milestones

- [x] Read, build and run the original. Native Xvfb / Mesa 26.0.8 llvmpipe
  crashes on the default recursive scene here. The hollow donut ran at
  640×360. Use browser WebGPU for the comparison.
- [x] Build courses, CSG collision grids, simulation, scoring and reproducible play tests.
  Fixed-step runs finish all six with every shard in 16.32–27.18 seconds.
  The tests caught an unreachable steering line after the last long jump in
  Totality and a par that was too tight in High Tide.
- [x] Mesh the grids and render the observatory, marble and motion cues.
  Inspected title, portrait and chase views via WebGPU texture readback.
  Switched to a dark enamel deck to separate it from the bright sky. Adjacent
  faces inside the folded towers are merged into rectangles before upload.
- [x] Ship touch and keyboard play, course selection, audio, saves and results.
  Verified the preview host allowlist and WASM content type. Awaiting HTTPS
  termination for secure-context testing on an actual phone.
- [ ] Play through, tune, measure the browser build, capture desktop and
  phone views, and publish the branch and tailnet preview.

Test real runs through the same simulation the player uses, including failure
and recovery. Compare transfer size and frame cadence with the original on
the same browser backend. Report software-renderer limitations separately
from observations. Only bind the preview to 100.73.6.61 on port 5185.
