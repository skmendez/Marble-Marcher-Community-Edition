# Sunfold · Four places to roll

[Open the tailnet gallery](https://latch.tail68850f.ts.net:8446/) or add
`?planetoids` to the game URL. Drag a world to turn it. Choose with ‹ ›
or **1–4**, press **Land** or **L**, then hold **Roll** or **W**. Drag to
steer, use **E** to lift off or spread two fingers to thrust. **Wide view**
returns to the original composition. The orbit icon opens the normal
flight planner for a continuous trip between worlds.

Each visit resets the solar clock and matches the body's velocity. A wide
view holds time until thrust or guidance takes over. On landing a ray
finds the hull's first contact, then a tangent and the local gradient
orient the camera. The hull, spin, gravity and collision solver come from
Sunfold. These are WebGPU captures at the actual entry points.

## Picks for the redesign

| Rank and world | Approach | Landing |
| --- | --- | --- |
| 1 · Echo Peel · **3** | ![Blue cutaway revealing an amber interior](sunfold/media/planetoids/orbit2.webp) | ![A curved ledge between exposed shells](sunfold/media/planetoids/ground2.webp) |
| 2 · Tide Lock · **1** | ![Interlocked blue and gold rings](sunfold/media/planetoids/orbit0.webp) | ![Twin rails on the blue ring](sunfold/media/planetoids/ground0.webp) |
| 3 · Rose Engine · **2** | ![Gold rims around crimson hubs](sunfold/media/planetoids/orbit1.webp) | ![A red bridge under the folded lip](sunfold/media/planetoids/ground1.webp) |
| 4 · Lava Organ · **4** | ![Perforated ring with an incandescent core](sunfold/media/planetoids/orbit3.webp) | ![Rolling along the cut edge of the lattice](sunfold/media/planetoids/ground3.webp) |

**Adopt Echo Peel first.** A crater becomes a stack of circular roads.
Three radial pleats at 2.45, 0.91 and 0.32 wrap a 0.083 ball into nested
skins. In a signed-permutation chamber, subtract axial bores and spherical
scoops along the six coordinate directions and twelve face diagonals.
This reduces full spherical symmetry to octahedral symmetry including
reflections. Roll along the inner lip, then fly across the gap to a
different layer. Its geometry is cheap and it suits the weak radial field.

**Adopt Tide Lock for traversal.** Two linked hoops of radius 1.87 sit in
perpendicular planes at x = ±0.935. Collapse each longitude, then fold the
cross section to a 22.5° wedge. Recenter and magnify fivefold twice.
Each hoop has a smooth central track, eight smaller tracks and 64 fine
rails. Each alone has continuous axial symmetry. Reflecting x and swapping
y and z exchanges the two. The blue landing gives a straight sightline
down a narrow rail. The inherited ring pull favors the horizontal hoop.
For a dedicated level, a pull toward the nearest hoop would help on the
vertical one.

**Use Rose Engine as a landmark.** The twelve windows have a hub and
spokes inside an inverted, fluted collar. The H3 chamber puts the nearest
fivefold direction on +Y. Cut a spherical wall at all three chamber
vertices. Around the fivefold vertex translate to y = 3.23, invert the
exterior at 1.32 and unwrap a ring of radius 1.24. Fold that section
twice into a wedge with a 3.5× zoom, an offset and another exterior
inversion at 0.89. Clip the result to a collar and a spherical band.
All copies share icosahedral symmetry. Start on the inner red hub and
look through its eye. This is the most expensive landing in the set.

**Keep Lava Organ experimental.** A torus clips three scales of gyroid
sheet. Take A minus (B minus C) at frequencies 3.18, 9.54 and 28.62.
This cuts windows into a sheet and puts finer bridges back across the
windows. A continuous inner torus provides a floor below the lattice.
All layers share central inversion symmetry. The host torus selects Y as
its axis. The thinnest bridges can shimmer at motion resolution and the
plane pull makes jumping between them tricky.

## Why the steps are conservative

The [trees](sunfold/src/planetoids.rs) use [CPU folds](csg/src/fold.rs)
and [generated WGSL](csg/src/codegen.rs). The following are finite
recursive constructions. The inversions and gyroid use familiar maps.
The choices of domains, repeated folds, apertures and landing paths are
specific to these worlds.

| Fold | Symmetry and stretch | Native ns per call | Used in |
| --- | --- | ---: | --- |
| Meridian | Map to `(length(x,z) − R, 0, y)`. Every rotation or reflection in XZ has the same image. The reverse triangle inequality bounds the first coordinate, and y passes through independently. Norm ≤ 1 even on the axis. | 3.76 | Tide, Rose |
| RadialPleat | For r = ‖p‖ and a = ‖span‖ use radius `h = min(r, abs(r − a))` on the same ray. Commutes with every orthogonal transform. Radial stretch is ‖h′‖ ≤ 1 and both tangential stretches are h/r ≤ 1. The inner branch handles zero without division. | 4.22 | Echo |
| KelvinCap | Keep r ≤ R fixed, otherwise map to `R²p/r²`. Commutes with O(3) about the cap center. The exterior Jacobian is a reflection in the tangent plane times R²/r² ≤ 1. The two branches agree at the seam. | 3.37 | Rose |
| H3 chamber | Repeat the three inward mirrors with normals X, Y and (−½, −cos 36°, cos 72°) five times. Their angles give the (2,3,5) spherical triangle. The five passes give the 15 reflections of a longest word in H3, sorting all 120 copies into one chamber. Each conditional mirror is continuous and piecewise orthogonal. Includes two final rotations. | 125.81 | Rose |
| GyroidPhase | Project to X with `g/√3`, where `g = sin x cos y + sin y cos z + sin z cos x`. Cyclic permutations and 2π translations preserve g. Central inversion negates g, so a centered ball preserves both sides. Each derivative component is a dot product, e.g. `gx = (cos x, −sin x) · (cos y, sin z)`. The three squared Cauchy bounds sum to 3. | 15.42 | Lava |

These maps leave the scale divisor w unchanged. For example, the two
zoom steps in a Tide rail multiply w by 25, and a gyroid octave multiplies
it by its frequency. Translation costs no stretch. Dividing the primitive
distance by w pays for every expansion. Using the global bound on an
inversion avoids a position-dependent divisor. At creases the branches
agree, so the bound extends along segments crossing them. Min, max and
negation preserve it through unions, intersections and cuts.

For a 1-Lipschitz field the magnitude at p cannot exceed the distance to
any zero. This permits conservative steps and can give a little extra hull
clearance where gradients shrink. Sunfold samples the field and its finite
differences. The workshop's separate nearest-point API uses a local
projection for the gyroid, which can stall near stationary points. Neither
inversion nor gyroid assumes a finite preimage. Explicit CSG clipping at
4.25 fits the existing 4.5 ray bounds.

## Cost and checks

| World | Native ns per full DE | Wide frame ms | Landed frame ms |
| --- | ---: | ---: | ---: |
| Echo Peel | 105 | 77.9 | 109.2 |
| Tide Lock | 176 | 76.6 | 99.6 |
| Rose Engine | 318 | 82.7 | 131.6 |
| Lava Organ | 99 | 82.4 | 97.8 |

Native release on a Ryzen 7 9700X, median of nine batches of 8 × 16,384
deterministic points in a side-eight cube, including dispatch. Frames
use Chromium SwiftShader on three logical CPUs at **320 × 180**, median
of seven warm offscreen submissions through completion and buffer mapping.
Each frame includes the full scene and shading. Fold times are isolated
CPU measurements. Ray counts and convergence vary with view, so adding
fold times does not predict a frame. Phone GPUs remain unmeasured.

The regular solar system and atlas retain their trees. Gallery flight
uses the same four orbits, with a different tree selected by slot 13
in the flight-only shader, airless lighting and separate pins. The
shader validates in both direct and reconstructed modes. Tests sample
16,383 point pairs per world, check the H3 generators and octahedral
symmetry, and exercise folds at their seams. At 120 Hz every landing
maintains contact for the first second of forward thrust, rolls over
seven hull radii and can lift off. Four directed transfers and automatic
landings cover a circuit of the system.

From `rust/`, with the normal Sunfold toolchain and a scratch directory
in `S`, run the following. The capture script uses `playwright-core` and
the browser at `CHROMIUM`. It intercepts all page loads locally.

```sh
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p marble-csg -p sunfold
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/frames" 1152 --bench
```

On latch, `python3 scripts/serve_sunfold.py "$S/site" --planetoids`
selects the private gallery listener on 100.73.6.61 port 5186.
