# A Sun you can enter

[Explore the Sun](https://latch.tail68850f.ts.net:8446/?sun) · [Watch a vent](https://latch.tail68850f.ts.net:8446/?sun=3) · [50-second preview](sunfold/media/solar-transit.mp4)

![Eight views from the playable Sun, from the surface to the rose windows at the center](sunfold/media/solar-routes.jpg)

**First entry.** Stay on the opening view. A white filament traces the edge of a red patch in the middle of the Sun. Wait until **↓ Drop in** turns gold, tap it, then hold **Fly** to pass through the broad center. The button still works early, but you can slide off the unopened crust. The thin tips close first. For a closer look choose **Skylight** and hold **Fly** straight ahead.

The preview spends 21 seconds above **Skylight** from the warning to the last embers, then follows the 29-second crossing. Drag to turn the sphere. Pinch or use the slider to inspect an opening. **Drop in** starts a slow approach above the point in the middle of the view. Hold **Fly** to continue. **Dive** takes a winding route through two shells, turns the camera as you cross the heart and brakes outside the opposite pole. Look around freely or apply thrust to take over.

Tap the name at the top or use keys **1–8** to change starting points. **R** returns to the globe. **W** moves forward, **E** lifts off and **B** brakes. Each stop starts at the same solar time. Time keeps running while you watch the globe or park near an opening. All the stops share one physical Sun with the regular flight mode.

## Routes

| Key | Start | Try this | Frame time |
| --- | --- | --- | ---: |
| 1 | Sun | Drop into the first red seam when it parts | 73.0 ms |
| 2 | Dawn Rim | Roll toward the glowing edge as the surface closes | 151.9 ms |
| 3 | Skylight | Follow the white outline as it opens above the landing bowl | 99.3 ms |
| 4 | Halo Rail | Follow the curved crown of the rail to the first arch | 118.3 ms |
| 5 | Arcades | Slip between the arches and the floating lower ring | 102.4 ms |
| 6 | Inner Sea | Watch for a pink petal to open and fly through | 82.5 ms |
| 7 | Rose Heart | Look back through the nested rings at the rose gates | 67.7 ms |
| 8 | Transit | Watch the eight rose windows pass during the turn | 71.9 ms |

My picks for Sunfold are **Skylight**, **Transit**, then **Halo Rail**. Skylight frames an eruption from start to finish. Transit shows how the layers connect in one flight. Halo Rail gives the marble a narrow route with a landing surface underneath.

## Moving passages

Four independent sequences open around the Sun every 24.5, 26, 27 and 25.5 seconds, with up to 0.65 seconds of jitter per eruption. The clock uses a fresh random seed when the page loads. The initial camera looks down the first fissure. If an arch obstructs the center, it tries 12 nearby directions about 2.5° from the axis. Each eruption gets a new direction, rotation and branch geometry. It closes completely before its successor can appear elsewhere.

The warning starts about five seconds before the center breaks through. It uses the same tapered branches, spherical clip, protected floor and shell rounding as the eventual cut. The red patch shows the future footprint. A white filament follows its boundary, pulsing with the convection. It fades as the real rim takes over. The forecast runs in the material pass, so it leaves the collision field and march steps unchanged. The warning strength travels in the unused fourth component of each vent’s right vector. A held opening cannot show its replacement’s warning.

The gold arrow on **Drop in** checks the center ray through the outer shell and any arch along the way. It uses up to 24 collision-field samples between radii 6.04 and 5.3 with an extra 0.02 of clearance around the hull. For each fissure it takes the smaller of the widths now and three seconds ahead, ignoring vents that change sites in that interval. Each eruption has a single maximum, so the smaller width fits throughout the interval. This check is for straight entry through the first shell. It leaves steering and thrust to the pilot.

**Dawn Rim** and **Skylight** reserve the first two eruption sites so the camera and landing line have a reliable target. **Transit** reserves the far-side exit for the crossing. From a polar fissure, follow a white spoke past the rail to one of 24 pink petals in the second shell. A rose outline marks each closed gate. The petals open together every 13.2 seconds. Other fissures can drop you near an arch or directly onto the inner shell. If you miss a gate, there is room to roll around the shell or hover between the arches.

### Geometry and step bounds

[Each eruption](sunfold/src/stellar.rs) projects onto a local tangent plane. Two crooked arms grow from a broad center. Each has three tapered segments and a two-segment fork. The asymmetric cuts break the symmetry of the crust. A sphere of radius 2.35 around the site at radius 5.7 clips the cut to one side of the Sun. The renderer rejects a branch group when that sphere or the maximum opening width proves it cannot affect this sample.

For a segment of length L, unit direction d and radius varying as r₀ + mt, minimize `|v − td| − r₀ − mt` over 0 ≤ t ≤ L. Here v is the point relative to the start. With |m| < 1, the minimizing t is `clamp(dot(v,d) + |cross(v,d)| m / sqrt(1 − m²), 0, L)`. Every fixed t gives a translated disk distance, so their minimum stays 1-Lipschitz. Orthographic projection is nonexpanding. The time offset 0.39 − w shrinks the entire cut, so the narrow tips appear last and disappear first. Rounding the shell consumes the remaining 0.045 of w.

Each inner gate intersects two cylinders of radius 0.43, parallel to (1, 0.23, 0.23) with centers shifted by ±0.43 along the normalized perpendicular (−0.46, 1, 1). Expanding the intersection produces a pointed lens. The inner shell closes when its offset drops below 0.055. Folding into the chamber x ≥ y ≥ z ≥ 0 repeats the lens with full octahedral symmetry.

To keep a landing surface under each fissure, exclude cylinders around the inner gate axes from the outer cuts. After rounding, an opening at radius 5.6 must lie at least 1.195 from the nearest axis. A radial descent to 3.37 then stays at least 0.719 from that axis, beyond the maximum petal reach of √(0.765² − 0.43²) ≈ 0.633. Distance to the nearest axis stays 1-Lipschitz. The center sampler rejects sites too close to these protected strips.

[The clock](sunfold/src/stellar.rs) uses cubic smoothstep ramps between −0.09 and 0.39. Outer vents widen over 3 seconds, stay fully open for 6.5 seconds and shrink over 9 seconds. At the center the hull needs an offset above 0.045 + 0.01877, so the passage fits the marble for about 14 seconds, including 5.6 seconds of narrowing. The inner petals use 2.4, 3.2 and 6 seconds respectively.

Rendering and collisions share the segment coefficients and widths. The maximum outer closing speed is 1.5 × 0.48 / 9 = 0.08 units per second. A narrowing fissure or inner gate waits if it would reduce hull clearance below 0.055. After release the width can contract by at most 0.12 units per second, even for an overdue eruption. Guided opening can reach 0.56 units per second. If a parked marble loses support, assist takes over. Solar pins save the seed, route, active eruption keys and widths, including any held passage. Older pins load only if there is still room at their location.

[Guidance](sunfold/src/flight.rs) follows two opposite Gaussian curves. At axial coordinate z, the sideways displacement is 1.135 times the difference of two Gaussians centered at ±3.70 with width 1.23. The controller adds the acceleration needed to follow that curve and corrects sideways drift. It uses the regular thrusters and swept collision solver. **Enter sun** stops in the heart. **Transfer** from there takes the same route out. Both can open a fifth passage without interrupting an eruption. **Dive** follows the timed openings through the heart and turns the camera to look back on exit. Applying thrust gives the pilot control.

## Continuous surface

The previous terrain reflected a tiled height field across a wedge and clipped the highest peaks. Even when the heights agree on both sides, a jump in slope creates a visible lighting seam. [Granules](csg/src/charts.rs) evaluates the surface in the original 3D coordinates. No tile, mirrored chart or UV boundary participates in the terrain. The real rims of the wells and intersections of solid objects still have edges.

Scale the position by 3 / 5.88, call it p, and let r = |p|. For each frequency f in (8, 20, 50, 125), take the componentwise cosine c = cos(2.5 f p / r). Each octave contributes a times `(c.x * c.y + c.y * c.z + c.z * c.x)` to h, with amplitudes (0.007, 0.0022, 0.0007, 0.00022). Cosine is even and the sum is symmetric in all three coordinates. This preserves all 48 signed permutations of the octahedral group without mirroring a patch.

The map returns max(2.84, r − h) / 1.15 on X for a sphere seed of radius 3 / 1.15. Since |h| ≤ 0.03036, it returns the constant floor directly below r = 2.8. Elsewhere the projection has norm ≤ 2.5 / r. The angular derivative of h has norm at most 2√3 Σ af ≤ 0.563 and is perpendicular to the radial derivative. Their combined norm is at most √(1 + 0.563²) < 1.15. The scale is carried in the homogeneous coordinate and divided out at the seed.

[The CSG tree](sunfold/src/stellar.rs) mirrors the interior structure. Within a frame each animated offset is a spatial constant. Reflections, sorting, rotations, min/max cuts, absolute shell folds and these offsets preserve the 1-Lipschitz bound. The highest possible peak is 5.88 × (1 + 0.03036 / 3) + 0.045 × 1.15 < 5.992, strictly below the guard at 5.995. The guard cannot clip a peak. The arches fit within √(4.16² + 2.10²) + 1.05 + 0.142 < 6. The marcher steps by the field value, with a 224-step cap and a pixel-scaled hit threshold. Grazing details below the ray resolution can disappear.

[The shader](sunfold/src/solar.wgsl) gives every wall its own emission. Convective filaments move in world coordinates during flight. The rose-colored core, amber arches and gold surface help distinguish depths. The ship casts no shadow on these emissive surfaces. On other worlds it only blocks direct sunlight. Beyond 20 units the view uses only a luminous spherical layer and corona. On approach the warning fades into that layer between 32 and 24 units from the center, projected onto the mean crust at radius 5.93. The layer thins to 6.8% opacity at the overview and disappears by 6.15 units. The gas and corona have no collision geometry.

## Checks and cost

* At 2,997 crossings of the former symmetry boundaries, the largest difference between the two one-sided slopes was 0.0057 or less using a 0.001 step. The regression test excludes physical openings and rejects differences of 0.015 or more.
* Across four layouts with all five fissures and all inner petals forced fully open, 402 to 460 of 32,768 equal-area directions (1.23% to 1.40%) crossed an opening at radius 5.6. All met solid material at radius 3.37. The tests fly into and out of all six poles, check takeover and complete a transit. All three rolling starts maintained contact for 120 of 120 ticks.
* Across 16 seeds, entering from the initial globe with **Drop in** and straight forward thrust reached radius 5.3 inside the outer shell for all 64 departures at 4, 6, 12 and 15 seconds. Skylight also passed at 0, 4, 6 and 12 seconds.
* At 624 × 624 across twelve orbital orientations, mean display luma over the inner 98% of the projected radius ranged from 214.0 to 218.7 out of 255 after tone mapping. The darkest sampled pixel measured 87.1.
* The WebGPU lighting check uses a fixed camera, toggles the hull in the frame uniform and excludes its silhouette plus a 4% margin. Across three solar and four night-side landings at 288 × 288, all 81,426 tested pixels per frame were unchanged. All four daytime fixtures retained a directional shadow.

The field took 269 ns per evaluation on this host in the release CPU probe. The table gives median elapsed times for seven 320 × 180 offscreen WebGPU draws after two warm-ups in Chromium with SwiftShader on three CPU cores. Skylight is sampled at 3 seconds and Transit at 12.6 seconds. These software measurements include submission and completion and do not predict phone GPU performance.

From the Rust workspace with the build environment, Playwright and Chromium configured, reproduce the checks with the following commands.

```sh
S="$HOME/scratch/mm-planetoids"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p sunfold -p marble-csg
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 624 --sun --bench
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 288 --sun --check-light
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 288 --check-light
```
