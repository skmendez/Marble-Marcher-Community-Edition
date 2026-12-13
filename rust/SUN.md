# A Sun you can enter

[Explore the Sun](https://latch.tail68850f.ts.net:8446/?sun) · [Watch the 29-second crossing](sunfold/media/solar-transit.mp4)

![Eight views from the playable Sun, from the surface to the rose windows at the center](sunfold/media/solar-routes.jpg)

Drag to turn the sphere. Pinch or use the slider to inspect a well. **Drop in** starts a slow approach above the point in the middle of the view. Hold **Fly** to continue. **Dive** takes a winding route through two shells, turns the camera as you cross the heart and brakes outside the opposite pole. Look around freely or apply thrust to take over.

Tap the name at the top or use keys **1–8** to change starting points. **R** returns to the globe. **W** moves forward, **E** lifts off and **B** brakes. Each stop starts at the same solar time. The overview holds that clock still. All the stops share one physical Sun with the regular flight mode.

## Routes

| Key | Start | Try this | Frame time |
| --- | --- | --- | ---: |
| 1 | Sun | Zoom in on a small well and drop in | 48.0 ms |
| 2 | Dawn Rim | Roll over the flared lip of a polar well | 54.2 ms |
| 3 | Skylight | Follow a white spoke on the bowl toward a pink gate | 52.0 ms |
| 4 | Halo Rail | Follow the curved crown of the rail to the first arch | 56.5 ms |
| 5 | Arcades | Slip between the arches and the floating lower ring | 55.5 ms |
| 6 | Inner Sea | Jump the pink lip to reach the central chamber | 57.1 ms |
| 7 | Rose Heart | Look back through the nested rings at the rose gates | 51.0 ms |
| 8 | Transit | Watch the eight rose windows pass during the turn | 53.1 ms |

My picks for Sunfold are **Transit**, **Halo Rail**, then **Dawn Rim**. Transit shows how the layers connect in one flight. Halo Rail gives the marble a narrow route with a landing surface underneath. Dawn Rim makes a good first landing for learning to roll and lift off.

## What changed

The Sun still has radius six. The polar bores shrank from 1.12 to 0.51 in radius before rounding, and the corner wells from 1.07 to 0.42. Each polar opening leads to a landing bowl with four bright spokes. Follow any spoke over the rim to a rose-colored gate. The outer wells and inner gates are offset so a straight radial flight hits solid ground. Between the shells there is room to circle the rails, cross to another entrance or land.

[Guidance](sunfold/src/flight.rs) follows two opposite Gaussian curves. At axial coordinate z, the sideways displacement is 1.135 times the difference of two Gaussians centered at ±3.70 with width 1.41. The controller adds the acceleration needed to follow that curve and corrects sideways drift. It uses the regular thrusters and swept collision solver. **Enter sun** stops in the heart. **Transfer** from there takes the same route out. **Dive** continues through the heart and turns the camera to look back on exit. Applying thrust gives the pilot control.

## Continuous surface

The previous terrain reflected a tiled height field across a wedge and clipped the highest peaks. Even when the heights agree on both sides, a jump in slope creates a visible lighting seam. [Granules](csg/src/charts.rs) evaluates the surface in the original 3D coordinates. No tile, mirrored chart or UV boundary participates in the terrain. The real rims of the wells and intersections of solid objects still have edges.

Scale the position by 3 / 5.88, call it p, and let r = |p|. For each frequency f in (8, 20, 50, 125), take the componentwise cosine c = cos(2.5 f p / r). Each octave contributes a times `(c.x * c.y + c.y * c.z + c.z * c.x)` to h, with amplitudes (0.007, 0.0022, 0.0007, 0.00022). Cosine is even and the sum is symmetric in all three coordinates. This preserves all 48 signed permutations of the octahedral group without mirroring a patch.

The map returns max(2.84, r − h) / 1.15 on X for a sphere seed of radius 3 / 1.15. Since |h| ≤ 0.03036, it returns the constant floor directly below r = 2.8. Elsewhere the projection has norm ≤ 2.5 / r. The angular derivative of h has norm at most 2√3 Σ af ≤ 0.563 and is perpendicular to the radial derivative. Their combined norm is at most √(1 + 0.563²) < 1.15. The scale is carried in the homogeneous coordinate and divided out at the seed.

[The CSG tree](sunfold/src/stellar.rs) mirrors the openings and interior structure. Reflections, sorting, rotations, min/max cuts, absolute shell folds and constant offsets preserve the 1-Lipschitz bound. The highest possible peak is 5.88 × (1 + 0.03036 / 3) + 0.045 × 1.15 < 5.992, strictly below the guard at 5.995. The guard cannot clip a peak. The arches fit within √(4.16² + 2.10²) + 1.05 + 0.142 < 6. The marcher steps by the field value, with a 224-step cap and a pixel-scaled hit threshold. Grazing details below the ray resolution can disappear.

[The shader](sunfold/src/solar.wgsl) gives every wall its own emission. Convective filaments move in world coordinates during flight. The rose-colored core, amber arches, gold surface and contact shadows help distinguish depths. Beyond 20 units the view uses only a luminous spherical layer and corona. The layer thins to 6.8% opacity at the overview and disappears by 6.15 units. The gas and corona have no collision geometry.

## Checks and cost

* At 2,234 crossings of the former symmetry boundaries, the largest difference between the two one-sided slopes was 0.0057 or less using a 0.001 step. The regression test excludes physical openings and rejects differences of 0.015 or more.
* Of 32,768 equal-area directions, 1,218 (3.72%) crossed an opening at radius 5.6. All 1,218 met solid material at radius 3.37. The tests fly into and out of all six poles, check takeover and complete a transit. All three rolling starts maintained contact for 120 of 120 ticks.
* At 624 × 624 across twelve orbital orientations, mean display luma over the inner 98% of the projected radius ranged from 212.5 to 219.3 out of 255 after tone mapping. The darkest sampled pixel measured 106.8.

The field took 416 ns per evaluation on this host in the release CPU probe. The table gives median elapsed times for seven 320 × 180 offscreen WebGPU draws after two warm-ups in Chromium with SwiftShader on three CPU cores. Transit is sampled at 12.6 seconds. These software measurements include submission and completion and do not predict phone GPU performance.

From the Rust workspace with the build environment, Playwright and Chromium configured, reproduce the checks with the following commands.

```sh
S="$HOME/scratch/mm-planetoids"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p sunfold -p marble-csg
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 624 --sun --bench
```
