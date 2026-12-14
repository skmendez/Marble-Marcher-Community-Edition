# A larger Sirocco

![Orb B2 on the dunes, flying through the Sun Gate and coasting above the temple](sunfold/media/sirocco-study.webp)

[Sun Gate](https://latch.tail68850f.ts.net:8445/?sirocco) · [Slip Face](https://latch.tail68850f.ts.net:8445/?sirocco=2) · [Low orbit](https://latch.tail68850f.ts.net:8445/?sirocco=3) · [High Drift](https://latch.tail68850f.ts.net:8445/?sirocco=4) · [Original dune gallery](https://latch.tail68850f.ts.net:8445/?sand)

Hold **Fly** for about four seconds. As the pillars pass, look through the ring at the next ridge. Release to slow down in **Assist**. Drag to turn, spread two fingers to thrust and pinch to reverse. Press **Orbit** to climb. Once the engines cut out, touch **1×** twice for a lap in about 13 seconds. **Land** brings you back down. The top menu resets the flight at any of the four starting points.

On **Slip Face**, tap **Roll** or choose it from the speed readout. Drag up or down to drive and left or right to steer. The camera follows your heading. Pinch or spread to change the distance. Choose **Assist** to fly again.

In **Coast**, try a small spread and watch the altitude change over the next half lap. To fly higher, use the lower-left map, then **Plan burn → Orbit altitude**. The first burn raises the far side of the orbit. The second matches the speed of a circular orbit there. Choose a target between 200 and 1,800 m.

## Flight study

Keep the Orb at 3.75 m across. Give it a 9 km world, long enough for an arch to disappear below the horizon. Start within sight of a sandstone temple. Its nested gates should be readable from the air and large enough to skim through. Keep wind ripples and the smallest stonework on the scale of the ship.

Make a reliable sunset-to-sunrise coast possible. On a phone a small spread should trim the orbit, a sustained burn should still be able to leave it. Preserve landing, rolling, free look, and planning a change of altitude. Keep the existing system and the smaller dune gallery as comparisons.

## Milestones

1. Isolate a single planet behind `?sirocco`. Use a planet-centred frame and the same inverse-square acceleration in flight, preview and burns. Try a 450 m orbit and a roughly 2½ minute period. Check 20 unpowered laps.
2. Keep the existing dune profile at local wavelengths. Add broader swells, thin air and one navigable temple of folded CSG. Share the distance field between the renderer and collisions. Keep the camera and craft in metres.
3. Tune the first approach, phone gestures, horizon tracking, ascent and landing. Check that the local chart, time acceleration, pins and altitude transfers work.
4. Capture approach, ground and orbit on the release build. Test existing routes, deploy and record the results here.

This example isolates the effect of scale on a single body. Interplanetary spacing and transitions between gravity sources are a separate experiment.

## What shipped

- The planet is the origin. A fixed sun lights the scene. The Orb, chart and burn solver share inverse-square gravity, with 10 m/s² at the 4,500 m reference radius. The air is visual only. There is no drag or station keeping in Coast. At 450 m, a circular orbit takes 153.77 seconds at 202.26 m/s. A change of finger span equal to 5% of the short screen dimension gives about 0.86 m/s of trim.
- The camera carries the local vertical around the orbit while preserving the player's view. In low flight the down arrow measures the distance from the bottom of the Orb to the surface directly below, including temple stonework. Above 190 m the instrument shows orbital altitude relative to the reference sphere.
- Broad swells underlie the moving ridges. The temple repeats one gate at three scales, with 32 folded openings around each ring. The flight collider and GPU use the same CSG components. Empty gaps in the temple let the shader evaluate one gate scale per sample. A short ray step at the boundary prevents skipping the neighbouring gate.
- The study uses separate local pins. It keeps the existing flight pin format and GPU layouts. The regular system and the original `?sand` route retain their scale.

## Checks

The release WASM flew 20 unpowered laps from each starting point, then landed. From the circular start, sampled altitude stayed within 1 mm of 450 m. After guided launches the slightly elliptical paths ranged from 447.79 to 450.03 m. The 160-second manual burn forecast ended within one metre of the simulated ship. Tests also cover a direct flight through the gate, contact, rolling, small trims in either direction and transfers to 900 m and 250 m.

`scripts/smoke_sirocco.cjs` takes the release site directory as its argument. With `LIVE=1 DETAIL=1` it exercises the deployed WebGPU reconstruction path at 360 × 720, including touch flight, pins, a pinch gesture and a 450 to 950 m transfer. Set `CAPTURE` to an existing directory to save each view.

For a rendering cost check, Chromium SwiftShader ran on three CPU cores at 320 × 180. Median completion times over seven warm draws fell from 387 to 185 ms on approach, 366 to 161 ms in orbit and 428 to 204 ms on the dunes compared with the first shader that evaluated every gate scale. Phone frame times remain unmeasured.
