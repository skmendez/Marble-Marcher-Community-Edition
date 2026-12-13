# Sunfold · Voyage

[Play on the tailnet](https://latch.tail68850f.ts.net:8446/?voyage=2). Tap the name at the top to pick any of twelve worlds. Drag to turn a world. **Land** or **L** uses a selected track or rim, even when the centre of the view is a hole. Hold **Roll** or **W** to drive, steer by dragging and lift off with **E**. **Wide view** resets the camera and local clock.

Voyage has three four-world systems, grouped as 1–4, 5–8 and 9–12. Each group uses Sunfold's existing orbits and flight planner. Fly between its four bodies or use the arrows to tour all twelve. Crossing to another system reloads the scene and compiles its shader. Flight pins are separate for each system. The first gallery and the [fractal surfaces](RELIEF.md) are still available.

![Twelve worlds seen from orbit](sunfold/media/voyage/orbit.jpg)

## What I would bring into the redesign

**Start with The Orrery, Arborium and Honeycomb Moon.** The Orrery has a destination visible from orbit and a very different view from the inside. Arborium is a readable track with branches that reward steering. Honeycomb Moon is easy to recognize from any approach and gives a clear view of other landing sites through its windows.

The ranking below weighs landmarks, route variety, frame cost and how much the surface changes on approach. The links credit the visual starting points in [Jon Baker's Distance Estimator Compendium](https://jbaker.graphics/writings/DEC.html). The implementation uses new [Rust CSG trees](sunfold/src/planetoids/voyage.rs) and [domain maps](csg/src/charts.rs). The two sheets are game captures. No DEC shaders or images ship with the gallery.

1. **The Orrery (10)** draws four concentric districts with one periodic evaluation in log altitude. Portals and radial columns are repeated in all 120 icosahedral reflection chambers. Start on the blue core and look up through the galleries. Inspired by [yonatan's castleRing](https://jbaker.graphics/writings/images/DEC/castleRing.png).
2. **Arborium (01)** grows transverse hoops on four diagonal forks. Reflection across coordinate planes and a quarter turn of the trunk preserve the branching pattern. Four folds keep five generations of rings, including the broad, uninterrupted trunk. Inspired by [illus0r's torii](https://jbaker.graphics/writings/images/DEC/torii.png).
3. **Honeycomb Moon (02)** uses a spherical Apollonian packing. Three circles centred at the vertices of an H3 chamber touch along its edges. A fourth fits their gap. Represent a circle of angular radius a about unit n by (n,cos a)/sin a. Descartes reflection replaces one circle with twice the sum of the others minus itself. Shrink the ten resulting circles to 86% of their angular radii and use orthogonal sphere cutters in a hollow shell. Precomputing them avoids running an inversion loop at contact. Full icosahedral symmetry. Inspired by [krakel's hexx](https://jbaker.graphics/writings/images/DEC/hexx.png).
4. **Helix Run (09)** braids three coloured lanes on a torus, twisting twice per revolution. A one-sixth turn permutes the strands. The handedness survives because the cross section rotates continuously. Start on the yellow lane. Inspired by [illus0r's chiral](https://jbaker.graphics/writings/images/DEC/chiral.png).
5. **Inversion Bloom (03)** uses five exponent values and local spherical clips. Each cap turns a patch back toward its own centre before the next buds grow. Signed coordinate sorting repeats these crystalline clusters with full octahedral symmetry. The crevices make this the slowest close-up. Inspired by [mrange's Apollo](https://jbaker.graphics/writings/images/DEC/mrange_apollo1.png).
6. **Rose Mail (05)** repeats six tilted torus links in eight mirrored sectors with alternating handedness. Fourfold rotations and vertical mirrors preserve the wheel. The narrow tracks and joined crossings are intended for precise steering. Inspired by [athibaul's Moorish Rose](https://jbaker.graphics/writings/images/DEC/MoorishRose.png).
7. **Twin Star (08)** combines the support planes nearest the fivefold and threefold axes in each H3 chamber. A hollow union of the dual polyhedra surrounds a second solid union. Two sizes of bores let the player see the gold core. Full icosahedral symmetry. Inspired by [tholzer's IcoDodecaStar](https://jbaker.graphics/writings/images/DEC/primitives/icododecastar.png).
8. **Nautilus (04)** takes a finite orbit of a loxodromic Möbius map. Conjugate a rotation and contraction by z ↦ z/(1+0.075z). Transform 32 balls analytically at scene construction, open the largest and add eight smaller seven-bead curls. The offset pole and one-sided curls break global reflection symmetry. This is a cyclic group study, with a simpler orbit than a general Kleinian limit set. Inspired by [Jos Leys, Knighty and tdhooper](https://jbaker.graphics/writings/images/DEC/curly3.png).
9. **Jasper Tide (11)** feeds each gyroid phase back into the next sample location. Four octaves raise a rolling surface around radius 3.08. Cyclic permutations preserve the phase and equal-axis feedback vector. Inspired by [leon's ripplecube](https://jbaker.graphics/writings/images/DEC/ripplecube.png).
10. **Snow Court (07)** keeps a central moon and five shrinking orders of satellites. Each level chooses the dominant axis by sorting absolute coordinates, giving octahedral symmetry and six possible branches for one sphere evaluation. Gaps call for short flights. Inspired by [Lewpen's Snowflake](https://jbaker.graphics/writings/images/DEC/Lewpen_snowflake.png).
11. **P Vault (12)** clips a thickened cosine approximation to the Schwarz P surface to a rounded square slab. The cosine sum has signed-permutation symmetry. The slab leaves square symmetry in XZ and reflection about Y = 0. The tunnels offer a less expensive labyrinth. Inspired by [Schwarz P](https://jbaker.graphics/writings/images/DEC/schwarz.png).
12. **Cathedral Engine (06)** extrudes rounded ribs in five successive rotated frames around a hollow moon. Signed coordinate sorting makes six octahedrally related towers. The close view rewards exploration, though the smaller ribs are hard to read from orbit. Inspired by [leon's kaleidomecha](https://jbaker.graphics/writings/images/DEC/kaleidomecha.png).

![The twelve selected landing sites](sunfold/media/voyage/ground.jpg)

## Distance bounds

The Rust and WGSL paths use the same maps. Their outputs are 1-Lipschitz in exact arithmetic. Each step retains the existing scale divisor unless it explicitly scales space. All worlds are intersected with a radius-4.22 sphere inside the 4.5 flight bound. A conservative field can place the hull slightly above the visible surface, especially in compressed folds. The workshop's inverse projection for the charts is approximate. Sunfold's swept collision uses the forward field.

* **PowerInversion** leaves r ≤ R unchanged and multiplies the exterior by f = (R/r)ᵅ. Clamp α to [0,2] and floor the radius parameter at 0.000001. The tangential singular values are f, and the radial one is |1−α|f. All are at most one. The map commutes with every orthogonal transformation. Each exterior evaluation costs a length, division and power.
* **Extrude** subtracts the componentwise projection onto a centred box. Each coordinate has slope zero or one. Sign flips and permutations of axes with equal extents commute with the map. One vector clamp and subtraction.
* **Object::accumulate** builds a nested union with the seed at every depth. A five-step sequence evaluates six seeds and five steps, sharing all prefixes. Each seed divides by the cumulative scale through the existing fourth coordinate. A minimum preserves the common Lipschitz bound and any symmetry shared by every generation.
* **LogShell** sets r = max(2, |p|) and maps to (2p.xy/r, 2 log(r/2)). Outside radius two, orthogonal radial and tangential components each stretch by at most 2/r. Inside it is the XY projection. One length, division and logarithm.
* **Braid** rotates the torus section by twice the azimuth using complex squaring. Cap the section length at 0.81. Outside cylindrical radius 1.84 the section derivative is at most one and the orthogonal azimuthal derivative is at most 2 × 0.81/1.84. Inside, freeze the section's radius argument and square (x+iz)/1.84. The XZ derivative then has that same bound and the Y derivative is at most one. Divide by 1.34, greater than the root sum of squares. This avoids an angular seam and any division by zero. Two lengths and a complex product serve all three strands.
* **Tides** projects onto radius three outside the core and uses the identity inside. The normalized gyroid g has gradient norm at most one by Cauchy–Schwarz on each sine/cosine pair. With feedback vector length ≤ 0.6, the successive phase bounds obey Lᵢ ≤ frequencyᵢ + 0.6 Lᵢ₋₁. The weighted sum is under 1.18. Outside, relief is tangential and altitude is radial. Inside, altitude is constant. Dividing by 1.56 covers both cases. Four vector sine/cosine pairs per evaluation.
* **Schwarz** sums the three axis cosines and divides by √3. The gradient norm is at most one. One vector cosine. The scaled sphere seed takes the absolute value and subtracts thickness.
* **Precomputed orbits** keep the cost of the Möbius transforms and circle inversions out of the ray loop. Honeycomb Moon tests ten sphere cuts after 15 plane reflections. Nautilus tests 88 balls plus its opening. Each local primitive has a known bound. Min, max, sign reversal, reflection and shell thickness preserve the bound through the CSG tree.

## Measurements

| World | Native ns per evaluation | Orbit ms | Landed ms |
| --- | ---: | ---: | ---: |
| [Arborium](https://latch.tail68850f.ts.net:8446/?voyage=1) | 110 | 180.8 | 226.2 |
| [Honeycomb Moon](https://latch.tail68850f.ts.net:8446/?voyage=2) | 295 | 179.9 | 210.8 |
| [Inversion Bloom](https://latch.tail68850f.ts.net:8446/?voyage=3) | 282 | 187.1 | 371.0 |
| [Nautilus](https://latch.tail68850f.ts.net:8446/?voyage=4) | 1448 | 170.0 | 206.6 |
| [Rose Mail](https://latch.tail68850f.ts.net:8446/?voyage=5) | 204 | 144.1 | 192.2 |
| [Cathedral Engine](https://latch.tail68850f.ts.net:8446/?voyage=6) | 230 | 155.6 | 222.8 |
| [Snow Court](https://latch.tail68850f.ts.net:8446/?voyage=7) | 127 | 151.5 | 194.0 |
| [Twin Star](https://latch.tail68850f.ts.net:8446/?voyage=8) | 203 | 152.5 | 206.4 |
| [Helix Run](https://latch.tail68850f.ts.net:8446/?voyage=9) | 70 | 54.2 | 72.1 |
| [The Orrery](https://latch.tail68850f.ts.net:8446/?voyage=10) | 221 | 62.5 | 85.1 |
| [Jasper Tide](https://latch.tail68850f.ts.net:8446/?voyage=11) | 126 | 59.3 | 77.0 |
| [P Vault](https://latch.tail68850f.ts.net:8446/?voyage=12) | 62 | 54.9 | 75.7 |

Native release on a Ryzen 7 9700X, median of nine batches of 8 × 16,384 points in a side-eight cube. Frames are **software WebGPU** at 320 × 180 in Chromium SwiftShader on three logical CPUs. These are medians of seven warmed submissions through readback. Each system compiles all four bodies together. Frame cost depends on the system as well as the visible geometry. Physical phone GPU timing remains unmeasured.

Tests check 16,384 point pairs per world, serialization, representative reflection generators, chart seams and direct and reconstructed shaders. Each landing clears the camera, rolls more than seven hull radii in one second of forward thrust in this run and lifts off again. The flight tests cover one four-transfer circuit in every system.

Use the [Sunfold capture environment](PLANETOIDS.md) from the Rust workspace with S pointing to scratch storage.

```sh
cargo test --locked -p marble-csg -p sunfold
cargo test --locked --release -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/frames" 640 --voyage --bench
```
