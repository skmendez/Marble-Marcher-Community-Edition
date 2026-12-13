# Sirocco

[Explore the planet](https://latch.tail68850f.ts.net:8446/?sand) · [Watch the 22-second flight](https://latch.tail68850f.ts.net:8446/sirocco.mp4)

![Sirocco in orbit, over the sand and at three playable landings](sunfold/media/sirocco.jpg)

Drag to turn the globe and pinch to zoom. **Land** sets the marble down at the center of the view. Hold **Roll** or **W** to move. **Orbit** returns above your current location without resetting the wind. **Wind** cycles through 1×, 4× and 12× while viewing the globe. Landing restores normal speed. Choose a named stop or press **1–5** to restart the clock.

| Route | What to try | Median frame |
| --- | --- | ---: |
| [Sirocco](https://latch.tail68850f.ts.net:8446/?sand) | Watch the crests join and split at 12× | 115.1 ms |
| [High Drift](https://latch.tail68850f.ts.net:8446/?sand=2) | Fly across a ridge at low altitude | 130.5 ms |
| [Slip Face](https://latch.tail68850f.ts.net:8446/?sand=3) | Follow the ripples along the steep flank | 159.5 ms |
| [Red Basin](https://latch.tail68850f.ts.net:8446/?sand=4) | Cross the saddle between two dunes | 155.3 ms |
| [Last Light](https://latch.tail68850f.ts.net:8446/?sand=5) | Roll toward the setting Sun | 132.1 ms |

I recommend **Slip Face** as the first landing. From there you can see both sides of the ridge and watch the ship's shadow change shape. The video shows orbit at 6×, High Drift at 4×, both rolling shots at 1× and Last Light at 3×.

## Geometry

The sand gallery puts Sirocco in the second orbit. The other galleries retain their worlds. [The dune fold](csg/src/dunes.rs) uses a unitless wind phase from 0 to 1 over 320 seconds. Two sets of ridges cross the sphere with nominal spacings of 168 m and 133 m, moving four and seven wavelengths per cycle. A third, lower set travels eleven wavelengths. The fields change shape as the wind bends them. This is a procedural loop with no granular fluid simulation.

The asymmetric profile spends 66% of its period climbing and 34% descending. A quadratic blend rounds the foot more than the crest. The wrap falls on the straight part of the lee face, so both height and slope match. Evaluating the wind in 3D avoids longitude seams and polar singularities. The preferred wind direction breaks rotational symmetry. Every radial direction still has one surface crossing between radii 3.72 and 4.20. [The material](sunfold/src/sand.wgsl) adds finer wind ripples, scattered bright grains and a thin layer of copper dust.

For a point p at radius r, evaluate height h on q = 4p/r. Each unit ridge profile has absolute slope at most 1/0.34. In the orthonormal wind frame, the three warped coordinates have gradient bounds of 1.576, 1.791 and 1.454. The rounded maximum of the two larger ridges combines their gradients with nonnegative weights summing to one. Including the third ridge and base swell gives

```
|∇h| ≤ max(0.31 × 1.576 / 1.68, 0.22 × 1.791 / 1.33) / 0.34
       + 0.03 × 1.454 / (0.74 × 0.34) + 0.06 × √(0.9² + 0.61² + 0.31²)
     < 1.113
```

The radial derivative is perpendicular to the projected height gradient. For r ≥ 3.56 the combined norm is below √(1 + (4 × 1.113 / 3.56)²) < 1.61. Below 3.56, r − h is always below the 3.63 floor. The field returns `(max(3.63, r − h) − 3.78) / 1.65`. The bound applies at every fixed wind phase. CPU and WGSL use the same phase parameter.

## Contact and cost

[Flight physics](sunfold/src/flight.rs) updates the terrain at 120 Hz. Far from the surface it subtracts the hull radius from the conservative field. At close range it estimates hull clearance with 98 fixed directions on a slightly enlarged sphere. This finite sampling approximates contact. Two radial corrections carry a resting or rolling marble with the changing height before the normal swept movement step. Pins and the orbit planner evaluate the wind at the corresponding time.

Over ten seconds the parked marble followed height changes of 6.2, 7.4 and 9.9 m at the three ground stops. During one second of forward input the marble had contact for 120, 120 and 87 of 120 ticks respectively. Last Light can launch the marble briefly off a crest. Tests also cover 32 orbit-to-ground visits, saved positions, wind periodicity and the derivative bound.

A near-surface CSG evaluation took 105 ns in the release CPU probe. The table reports seven 320 × 180 offscreen WebGPU draws per stop after two warm-ups, in Chromium with SwiftShader on three CPU cores. These timings include submission and completion. Phone GPU timings remain unmeasured.

```sh
S="$HOME/scratch/mm-planetoids"
export TMPDIR="$S" CARGO_TARGET_DIR="$S/target" CARGO_BUILD_JOBS=3
cargo test --locked -p marble-csg -p sunfold
cargo test --release --locked -p sunfold time_planetoids -- --ignored --nocapture
bash scripts/build_sunfold.sh "$S/site"
taskset -c 4-6 node scripts/capture_planetoids.cjs "$S/site" "$S/wind" 696 --sand --bench
```
