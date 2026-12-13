# A Sun you can enter

[Explore the Sun](https://latch.tail68850f.ts.net:8446/?sun) · [Watch the 17-second crossing](sunfold/media/solar-transit.mp4)

![Eight views from the playable Sun, from the surface to the rose windows at the center](sunfold/media/solar-routes.jpg)

Drag to turn the sphere. Pinch or use the slider to inspect a well. **Drop in** starts a slow approach above the point in the middle of the view. Hold **Fly** to continue. **Dive** takes a guided flight across the diameter, turns the camera as you cross the heart and brakes outside the opposite pole. Look around freely or apply thrust to take over.

Tap the name at the top or use keys **1–8** to change starting points. **R** returns to the globe. **W** moves forward, **E** lifts off and **B** brakes. Each stop starts at the same solar time. The overview holds that clock still. All the stops share one physical Sun with the regular flight mode.

## Routes

| Key | Start | Try this | Frame time |
| --- | --- | --- | ---: |
| 1 | Sun | Line up two windows and drop in | 49.8 ms |
| 2 | Dawn Rim | Roll over the flared lip of a polar well | 54.6 ms |
| 3 | Skylight | Fly at a slant between the upper rings | 56.6 ms |
| 4 | Halo Rail | Follow the curved crown of the rail to the first arch | 66.8 ms |
| 5 | Arcades | Slip between the arches and the floating lower ring | 63.4 ms |
| 6 | Inner Sea | Roll beneath the bridges and jump into the next well | 65.8 ms |
| 7 | Rose Heart | Aim through three concentric rings toward space | 59.1 ms |
| 8 | Transit | Watch the eight rose windows pass during the turn | 60.0 ms |

My picks for Sunfold are **Transit**, **Halo Rail**, then **Dawn Rim**. Transit shows how the layers connect in one flight. Halo Rail gives the marble a narrow route with a landing surface underneath. Dawn Rim makes a good first landing for learning to roll and lift off.

## Geometry and light

[The CSG tree](sunfold/src/stellar.rs) folds the point into the chamber x ≥ y ≥ z ≥ 0. Sign changes and permutations give the full 48 symmetries of the octahedron. The outer deck has six flared polar mouths, twelve edge windows and eight diagonal wells, plus smaller side ports. Five levels of [Blister relief](RELIEF.md) form the rolling surface. The inner shell uses a different pattern of openings. Three axes stay open through the heart. The rails, arches, windows and both sides of both shells use the same Rust field for collision and generated WGSL for rendering.

The deck mixes 70% sphere and 30% relief. The chart scale 3.45 / 5.89 is carried in the homogeneous coordinate and divided out at the seed. A convex blend of 1-Lipschitz fields remains 1-Lipschitz. Reflections, sorting and rotations never enlarge distances. The sphere, pipe and torus fields, min/max cuts, absolute shell fold and constant offsets preserve the same bound. The deck is clipped at 5.95 before its 0.05 offset. The outer reach of the arches is at most √(4.32² + 2.10²) + 1.05 + 0.142 < 6. This keeps the original radius-six flight and ray bounds valid. The marcher steps by the field value, with a 125-step cap and a pixel-scaled hit threshold. Grazing details below the ray resolution can disappear.

[The shader](sunfold/src/solar.wgsl) gives every wall its own emission. Convective filaments move in world coordinates during flight. The rose-colored core, amber arches, gold surface and contact shadows help distinguish depths. Beyond 20 units the view uses only a luminous spherical layer and corona. The layer thins to 6.8% opacity at the overview and disappears by 6.15 units. Close to the surface you can see real sky through an unobstructed shaft. The gas and corona have no collision geometry.

## Checks and cost

At 624 × 624 across twelve orbital orientations, mean display luma over the inner 98% of the projected radius ranged from 207.6 to 215.1 out of 255. This measures the rendered image after tone mapping. Individual wells are darker, and an isolated pixel reached 55.2. The three rolling starts maintained contact for 120 of 120 ticks in a one-second forward run. Tests also cover drop-in direction, clearance, takeover, the far-side stop, symmetry, radial bounds and sampled distance differences.

The field took 493 ns per evaluation on this host in the release CPU probe. The table gives median elapsed times for seven 320 × 180 offscreen WebGPU draws after two warm-ups in Chromium with SwiftShader on three CPU cores. Transit is sampled at 6.75 seconds. These software measurements include submission and completion and do not predict phone GPU performance.

From the Rust workspace with the build environment, Playwright and Chromium configured, reproduce the checks with the following commands.

```sh
S="$HOME/scratch/mm-planetoids"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p sunfold -p marble-csg
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/sun" 624 --sun --bench
```
