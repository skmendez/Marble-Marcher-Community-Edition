# Sirocco · The Crossing

## Intent

Two trails on the first slope suggest a choice of landing before the Orb leaves the ground. The far side should be close enough to tempt a second try. A round opening in the temple is visible over the dunes from the first descent. Reaching it ends this chapter.

## Play

* Start in Roll, without engines, selectable destinations or flight instruments. Drag to drive and carve. Back pressure brakes. Let go to carry speed. Pinch changes the chase distance. Sirocco supplies the same radial gravity throughout. Speed comes from the descent and the drive wheels.
* Learn the rhythm on a bank of windblown sand and jump the break in the stone. On the other side, slow down, choose a way around a circular well and light two bronze seals by rolling slowly across them. Take the last curved ramp through the lit Sun Gate.
* Keep the path open to different lines. A miss costs the approach, never a seal. Provide a quick return, local checkpoints, and a way to replay. No timers. Let changes in material, sound and reflected light teach the path.

## Build and checks

1. Keep the existing sandbox as a comparison. Add a dedicated route for this chapter. Generate the stone geometry for collision and WebGPU from the same CSG tree, union it with Sirocco's moving sand and folded temple.
2. Tune traction, braking and camera response at 120 Hz. Compare lines across the basin. Check that release carries farther than braking, that the first jump is attainable and that an airborne stick cannot fire the engines.
3. Build the touch controls and the feedback for the crossings, seals, returns and finish. Check the route from start to finish with ordinary controls.
4. Inspect the views on a phone-sized display. Run the existing flight and gallery checks and deploy the tested build to the private preview.

This iteration ends on Sirocco.

## Playable build

[Open The Crossing](https://latch.tail68850f.ts.net:8445/?crossing) or use the link in Flight → Controls. [Free flight](https://latch.tail68850f.ts.net:8445/?sirocco=2) remains separate.

<img src="sunfold/media/crossing.png" width="270" alt="The Orb at the crest of the dune with two paths to the temple"> <img src="sunfold/media/approach.png" width="270" alt="Airborne over the arched landing with the two bronze seals to either side">

| Action | Touch | Keyboard and mouse |
| --- | --- | --- |
| Roll and turn | Drag anywhere | WASD or arrows |
| Brake while moving forward | Pull back | S or ↓ |
| Coast | Lift your thumb | Release the keys |
| Zoom | Pinch | Wheel |
| Return to the last landing | Circular arrow | R |
| Pause, sound, fullscreen or start over | Pause | Esc |

The two inlaid lines diverge. Following one takes the Orb wide of the well. Going straight leaves a short braking zone after touchdown. The court diagram shows the well, the two seals and your heading. Spend just under half a second on either seal below 10 m/s to light it. Each lit seal stays lit after a fall. The last slope opens when both are lit.

The court and the last run-up are checkpoints. A reload restores the last checkpoint and any lit seals in this browser. Finishing the run or starting over clears this chapter's save. There is no timer, flight unlock or destination beyond the Sun Gate in this build.

## Implementation and verification

* The takeoff, mirrored vaults beneath the court, well, armillary, retractable sill and last ramp share a CSG description in `sunfold/src/crossing.rs`. Both sides of the collision and rendering pipeline use the same metre-to-world conversion. The local shader reads seal progress and the two lit bits from `light.yz`. Frame offsets and flight pins are unchanged.
* Airborne steering changes heading only. The Orb uses Sirocco's existing radial field throughout. The moving dunes remain visible below the stone. Sand transport is disabled for this course so a contact at a ramp lip cannot snap an airborne Orb down to the sand.
* `cargo test -p sunfold flight::course` checks speed, braking, sealed checkpoints, gravity, both routes through the court and the final jump. The two complete runs use only steering and throttle. The browser test in `scripts/smoke_crossing.cjs` checks the touch stick, pinch, pause, flight shortcuts, the first jump, a checkpoint reload, the final jump and replay. It loads the final checkpoint directly to isolate the last jump.
