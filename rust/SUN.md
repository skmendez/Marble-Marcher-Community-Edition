# A Sun you can enter

[Explore the Sun](https://latch.tail68850f.ts.net:8446/?sun) · [Watch a vent](https://latch.tail68850f.ts.net:8446/?sun=3) · [40-second preview](sunfold/media/solar-transit.mp4)

![Eight views from the playable Sun, from the surface to the rose windows at the center](sunfold/media/solar-routes.jpg)

The preview spends 11 seconds above **Skylight**, then follows the 29-second crossing. Drag to turn the sphere. Pinch or use the slider to inspect an opening. **Drop in** starts a slow approach above the point in the middle of the view. Hold **Fly** to continue. **Dive** takes a winding route through two shells, turns the camera as you cross the heart and brakes outside the opposite pole. Look around freely or apply thrust to take over.

Tap the name at the top or use keys **1–8** to change starting points. **R** returns to the globe. **W** moves forward, **E** lifts off and **B** brakes. Each stop starts at the same solar time. Time keeps running while you watch the globe or park near an opening. All the stops share one physical Sun with the regular flight mode.

## Routes

| Key | Start | Try this | Frame time |
| --- | --- | --- | ---: |
| 1 | Sun | Find an amber flare and drop in | 45.9 ms |
| 2 | Dawn Rim | Roll toward the glowing edge as the surface closes | 50.7 ms |
| 3 | Skylight | Wait for the crescent to part and fly toward the white spokes | 48.6 ms |
| 4 | Halo Rail | Follow the curved crown of the rail to the first arch | 51.8 ms |
| 5 | Arcades | Slip between the arches and the floating lower ring | 51.9 ms |
| 6 | Inner Sea | Watch for a pink petal to open and fly through | 50.9 ms |
| 7 | Rose Heart | Look back through the nested rings at the rose gates | 48.1 ms |
| 8 | Transit | Watch the eight rose windows pass during the turn | 48.7 ms |

My picks for Sunfold are **Skylight**, **Transit**, then **Halo Rail**. Skylight frames a complete opening cycle. Transit shows how the layers connect in one flight. Halo Rail gives the marble a narrow route with a landing surface underneath.

## Moving passages

Six crescents open in opposite pairs around a Sun of radius six. They flare in sequence, a third of an 11-second cycle apart. Each opens over a landing bowl with four bright spokes. Follow a spoke past the rail to one of 24 pink petals in the second shell. The petals open together every 6.6 seconds. The two rhythms line up again after 33 seconds. If you miss a gate, there is room to roll around the shell or hover between the arches.

In the plane perpendicular to each pole, subtract the disk centered at (0, 6) of radius 6 from the disk centered at (0, 1) of radius 1. The circles touch internally. Expanding that difference by an offset w separates their arcs. The shell's final rounding consumes 0.045 of w, so the opening disappears below that threshold. The three orientations cycle through yz, zx and xy. Cycling the coordinates and the three offsets together preserves the field. At a fixed time the different widths break that rotational symmetry.

Each inner gate intersects two cylinders of radius 0.43, parallel to (1, 0.23, 0.23) with centers shifted by ±0.43 along the normalized perpendicular (−0.46, 1, 1). Expanding the intersection produces a pointed lens. The inner shell closes when its offset drops below 0.055. Folding into the chamber x ≥ y ≥ z ≥ 0 repeats the lens with full octahedral symmetry. The outer and inner openings are staggered so the inner shell catches a straight drop.

[The clock](sunfold/src/stellar.rs) maps each cosine through smoothstep(−0.78, 0.74) to an offset between −0.09 and 0.39. Rendering and collisions use the same four offsets. Each physics step limits offset changes to 0.56 units per second. A narrowing gate waits if it would reduce hull clearance below 0.055. This pauses its entire pair or the inner set. The gate catches up at the same bounded rate once clear. If a parked marble loses support, assist takes over. Solar pins save the four offsets so a held passage stays open on reload.

[Guidance](sunfold/src/flight.rs) follows two opposite Gaussian curves. At axial coordinate z, the sideways displacement is 1.135 times the difference of two Gaussians centered at ±3.70 with width 1.325. The controller adds the acceleration needed to follow that curve and corrects sideways drift. It uses the regular thrusters and swept collision solver. **Enter sun** stops in the heart. **Transfer** from there takes the same route out. Both request an early opening on approach. **Dive** follows the natural cycle and continues through the heart and turns the camera to look back on exit. Applying thrust gives the pilot control.

## Continuous surface

The previous terrain reflected a tiled height field across a wedge and clipped the highest peaks. Even when the heights agree on both sides, a jump in slope creates a visible lighting seam. [Granules](csg/src/charts.rs) evaluates the surface in the original 3D coordinates. No tile, mirrored chart or UV boundary participates in the terrain. The real rims of the wells and intersections of solid objects still have edges.

Scale the position by 3 / 5.88, call it p, and let r = |p|. For each frequency f in (8, 20, 50, 125), take the componentwise cosine c = cos(2.5 f p / r). Each octave contributes a times `(c.x * c.y + c.y * c.z + c.z * c.x)` to h, with amplitudes (0.007, 0.0022, 0.0007, 0.00022). Cosine is even and the sum is symmetric in all three coordinates. This preserves all 48 signed permutations of the octahedral group without mirroring a patch.

The map returns max(2.84, r − h) / 1.15 on X for a sphere seed of radius 3 / 1.15. Since |h| ≤ 0.03036, it returns the constant floor directly below r = 2.8. Elsewhere the projection has norm ≤ 2.5 / r. The angular derivative of h has norm at most 2√3 Σ af ≤ 0.563 and is perpendicular to the radial derivative. Their combined norm is at most √(1 + 0.563²) < 1.15. The scale is carried in the homogeneous coordinate and divided out at the seed.

[The CSG tree](sunfold/src/stellar.rs) mirrors the interior structure. Within a frame each animated offset is a spatial constant. Reflections, sorting, rotations, min/max cuts, absolute shell folds and these offsets preserve the 1-Lipschitz bound. The highest possible peak is 5.88 × (1 + 0.03036 / 3) + 0.045 × 1.15 < 5.992, strictly below the guard at 5.995. The guard cannot clip a peak. The arches fit within √(4.16² + 2.10²) + 1.05 + 0.142 < 6. The marcher steps by the field value, with a 224-step cap and a pixel-scaled hit threshold. Grazing details below the ray resolution can disappear.

[The shader](sunfold/src/solar.wgsl) gives every wall its own emission. Convective filaments move in world coordinates during flight. The rose-colored core, amber arches, gold surface and contact shadows help distinguish depths. Beyond 20 units the view uses only a luminous spherical layer and corona. The layer thins to 6.8% opacity at the overview and disappears by 6.15 units. The gas and corona have no collision geometry.

## Checks and cost

* At 2,781 crossings of the former symmetry boundaries, the largest difference between the two one-sided slopes was 0.0057 or less using a 0.001 step. The regression test excludes physical openings and rejects differences of 0.015 or more.
* With all six crescents and all inner petals forced fully open, 624 of 32,768 equal-area directions (1.90%) crossed an opening at radius 5.6, down from 3.72% in the previous build. All 624 met solid material at radius 3.37. The staggered cycle exposes less. The tests fly into and out of all six poles, check takeover and complete a transit. All three rolling starts maintained contact for 120 of 120 ticks.
* At 624 × 624 across twelve orbital orientations, mean display luma over the inner 98% of the projected radius ranged from 212.7 to 219.6 out of 255 after tone mapping. The darkest sampled pixel measured 116.2.

The field took 436 ns per evaluation on this host in the release CPU probe. The table gives median elapsed times for seven 320 × 180 offscreen WebGPU draws after two warm-ups in Chromium with SwiftShader on three CPU cores. Skylight is sampled at 2 seconds and Transit at 12.6 seconds. These software measurements include submission and completion and do not predict phone GPU performance.

From the Rust workspace with the build environment, Playwright and Chromium configured, reproduce the checks with the following commands.

```sh
S="$HOME/scratch/mm-planetoids"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p sunfold -p marble-csg
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 624 --sun --bench
```
