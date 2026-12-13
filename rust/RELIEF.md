# Sunfold · Fractal surfaces

[Open Crown Coral](https://latch.tail68850f.ts.net:8446/?relief) and tap **9 folds** to cycle through 1, 2, 3, 5 and 9 levels. Drag the planet to choose a patch. Pinch, scroll or use **Zoom** to approach it. **Land** follows the centre ray to hull contact. Hold **Roll** or **W** to move. **Wide view** restores the starting angle. The arrows switch worlds.

The same patch of Crown Coral at **1, 2, 3 and 9 folds**, in order. All images here are captures from the WebGPU game. The camera follows the changing ground height.

![The large round lobe splits into five petals, then into chains of buds and a reef](sunfold/media/relief/stages.jpg)

## Picks for Sunfold

**1 · [Crown Coral](https://latch.tail68850f.ts.net:8446/?relief=3)** is my pick for the first reveal. The player can pick out a single flower from orbit and descend between its petals. The deep clefts cost the most to draw.

**2 · [Salt Steps](https://latch.tail68850f.ts.net:8446/?relief=2)** is my pick for a rolling challenge. Each cliff breaks into smaller terraces with a new grain direction. A straight descent across the grain turns into a series of short jumps.

From left to right, each row shows orbit and the same direction at 23% and 53% on the logarithmic zoom slider.

![Top row shows Crown Coral, bottom row shows Salt Steps](sunfold/media/relief/coral-steps.jpg)

**3 · [Silk Tide](https://latch.tail68850f.ts.net:8446/?relief=4)** has long gliding runs across blue swells. Ridges split into overlapping fans of icy blades close up.

**4 · [Cloud Pearls](https://latch.tail68850f.ts.net:8446/?relief=1)** is the gentlest introduction. Pale domes enclose turquoise bowls. Look along the seams to see smaller cusps. The domes lose fine contrast at a distance.

![Top row shows Cloud Pearls, bottom row shows Silk Tide](sunfold/media/relief/pearls-tide.jpg)

The same four landing sites with the marble in frame, in reading order from Crown Coral to Salt Steps, Cloud Pearls and Silk Tide.

![Marble among coral, on a terraced cliff, over a turquoise basin and on a blue ridge](sunfold/media/relief/landing.jpg)

## A fold that leaves room for a planet

The experiment is to carry a bent three-dimensional patch into the next level. Its sideways coordinates **and** its altitude control where the next features grow. Each parent also constrains how far its descendants can move the zero set. The operations live in [the Rust and WGSL folds](csg/src/relief.rs) with [chamber selection in Sunfold](sunfold/src/planetoids.rs). These are new designs for this gallery using familiar mathematical operations. I haven't established historical priority.

First reflect the input into one spherical triangle. Cloud Pearls and Crown Coral use the 120 chambers of the full icosahedral reflection group H3. Salt Steps and Silk Tide use the 48 signed permutations of the full octahedral group, by sorting absolute coordinates and turning the major axis onto Z. Equivalent points reach the same patch before any asymmetric operation. Plane folds are continuous and nonexpanding. The geometry keeps these finite symmetries. Lighting can break them. Full rotational invariance would force a scalar field to depend only on radius, ruling out localized mountains.

Use radius R = 3.45 and chart radius C = 2.92. For chamber point p, let r = max(C, |p|) and start q = (C p.xy/r, r − R). Outside C the radial derivative has length one and points along the altitude axis. Tangent derivatives lie in the other two axes and have norm at most C/r. Inside C this is the XY projection with constant altitude. Both definitions agree at C, so the chart is 1-Lipschitz.

At level i, divide q by cell width wᵢ. Turn the horizontal pair, offset it and fold both coordinates with a continuous period-four triangle wave T of slopes ±1. Call the resulting point (x,y,h). Apply one of the four bends below and multiply the whole result by wᵢ to obtain qᵢ₊₁. The scale factors cancel. Shrink the cell for the next turn.

For N steps define Hₙ = qₙ.z at the last step. Work backward with

    Hᵢ = clamp(Hᵢ₊₁, qᵢ.z − B wᵢ, qᵢ.z + B wᵢ)

Min and max preserve the common Lipschitz bound, including at creases. The implementation pushes each interval through the previous clamps as it descends. Coincident endpoints mean all descendants give the same answer and allow an exact early exit. The output radius R + H₀ is positive, so a sphere seed of radius R gives H₀ directly. The fold leaves the engine's derivative divisor unchanged. The field is a conservative signed distance estimate, so the marble can ride slightly high in compressed regions. The workshop's inverse projection is approximate. Sunfold uses the field directly.

All zeroes stay between R ± B w₀. Even the widest band stays outside C and inside the 4.5 flight bound. Every radial direction therefore has a crossing. Overhangs may introduce more. Two continuations sharing the first i bends differ in field value by at most 2 B wᵢ, which tends to zero geometrically. The field has a uniform limit. The gallery evaluates **nine finite levels** at most, and clamped regions can stop changing sooner.

## The four bends

* **Stamp · Crown Coral** uses a contracting rebound around a displaced sphere. Set v = (x,y,h − 0.48). Return v (0.936/max(0.72,|v|) − 0.30) + 0.36 Z. Inside, the multiplier is one. Outside, signed radius 0.936 − 0.30|v| reverses with slope −0.30. The absolute tangential multiplier is at most one. Repeated off-axis stamping pulls buds toward the rims. One length and division per level. Cell 0.62, shrink factor 3.75, B = 0.72.
* **Stair · Salt Steps** rotates (x,h) with sine 0.35, folds the first coordinate u to T(4u + 0.31)/4, then rotates back. The next level turns a quarter turn sideways. Two isometries sandwich a unit-slope pleat. Only arithmetic and a triangle wave beyond the shared work. Cell 0.48, factor 3.40, B = 1.06.
* **Curl · Silk Tide** bends each half of a tile around an opposite centre. With z = clamp(h, ±0.59), s = sign(x), a = 1.11 + sz and θ = x/1.70, return (a sin θ, y, z cos θ + 1.11 s (cos θ − 1)). The columns are orthogonal, with lengths a/1.70 ≤ 1, 1 and at most 1. Both halves agree at x = 0. One sine and cosine per level. Cell 0.74, factor 3.17, B = 0.59.
* **Blister · Cloud Pearls** projects a tile onto a cap. Let v = normalize(x,y,1.83) clamp(1.51 − h, 0, 1.83). Return (v.x,v.y,1.27 − v.z). The direction derivative has norm at most 1/1.83 and the radius is at most 1.83. Radial change is orthogonal and has slope at most one. One normalization per level. Cell 0.74, factor 3.90, B = 0.48.

## Measurements and checks

| World | Native ns per full evaluation | Orbit ms | Maximum zoom ms | Landed ms | Changed rays at level 9 |
| --- | ---: | ---: | ---: | ---: | ---: |
| Crown Coral | 180 | 135.0 | 352.2 | 261.4 | 103/256 |
| Salt Steps | 117 | 121.3 | 199.4 | 193.3 | 241/256 |
| Silk Tide | 76 | 123.5 | 209.0 | 206.7 | 184/256 |
| Cloud Pearls | 174 | 119.6 | 188.8 | 200.4 | 190/256 |

Native release on a Ryzen 7 9700X, median of nine batches of 8 × 16,384 points in a side-eight cube, including chamber reduction and early exits. Frames are **software WebGPU** with Chromium SwiftShader on three logical CPUs at 320 × 180, median of seven warm offscreen submissions through readback. A physical phone GPU remains unmeasured. At the 156-step primary ray limit, a ray with a negative sample at closest approach gets up to 20 bisections. This closes holes over the solid core, but a grazing ray can pick a deeper crossing in a crevice.

The last column counts directions where a bisected zero shifted by over 0.000002 world units from level eight to nine. The test checks each consecutive depth on 256 deterministic directions per world. Other tests cover reflection generators, bend seams, 16,383 point pairs per world, shader validation, zoom, rolling for one second from each landing and four automatic transfers. Flight pins store pose and velocity. The overview slider and fold count are session controls.

From the Rust workspace with the [gallery capture environment](PLANETOIDS.md) and scratch directory S, run

```sh
cargo test --locked -p marble-csg -p sunfold
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/frames" 720 --relief --bench
```
