# Sirocco driving study

[Drive](https://latch.tail68850f.ts.net:8445/?drive) · [Jump](https://latch.tail68850f.ts.net:8445/?drive=jumps) · [Slalom](https://latch.tail68850f.ts.net:8445/?drive=slalom) · [Dunes](https://latch.tail68850f.ts.net:8445/?drive=dunes) · [Rollers](https://latch.tail68850f.ts.net:8445/?drive=rollers)

Drag to accelerate and turn. Lift to coast and regain grip. Pull back to brake, then hold to reverse. Pinch to zoom. Pick a start at top left or use keys 1–5. The circular arrow or R resets you there. Tap the sliders or press Esc to pause and tune.

<img src="sunfold/media/rollers.png" width="270" alt="The inside line of low jumps on the practice oval"> <img src="sunfold/media/handling.png" width="270" alt="The five handling controls">

| Control | Default | Effect |
| --- | --- | --- |
| Speed | 68 m/s | Motor speed on level ground. Downhill runs can go faster. |
| Friction | 4 m/s² | How quickly coasting slows the Orb |
| Acceleration | 31 m/s² | Initial pull at full throttle |
| Carving | 1× | Steering rate and lateral grip |
| Gravity | 10 m/s² | Radial acceleration at the reference surface |

Settings stay in this browser and apply across the five practice starts. Tap Defaults to restore all five. Free flight on Sirocco uses the faster stock Roll model. The Crossing keeps its original speeds.

## Plan

Keep the story parked at the Sun Gate. Spend this pass on the distance a thumb movement buys, how much speed survives a turn and how far the Orb carries off a crest. Remove the court map.

* Make a continuous practice area on Sirocco, with quick starts on the circuit, jumps, slalom, dunes and rollers. Give the Orb room to leave the track. No gates to unlock, no failure resets or timers. Use simple flat colours and sunlight to separate the surfaces.
* Target roughly 60 m/s on level ground. Keep precise slow turns and an immediate brake, then progressively open the turning circle at speed. Let the player coast with a lifted thumb. Use the same radial gravity in the air as on the ground.
* Share the course CSG between Rust and WGSL. Test launches, laps, stopping distance, throttle and dune contacts, then check the real touch and pinch handlers on the live preview.

## Checks

The release WASM reached 54 m/s at two seconds and 67 m/s at four seconds on the main straight. A 30-second straight run from Dunes covered 1.62 km with four landings. During a lap, the end banks and straightaways share one swept CSG cross section. The middle ring, ramps and slalom posts are physical.

`cargo test -p sunfold flight::handling` covers the lap, jump, drifting and braking, slider limits and landings. `scripts/smoke_practice.cjs` checks the five starts, real touch steering and zoom, settings in portrait and landscape, persistence, sound activation and reset.

## Dune surface

The ripples follow the same two moving ridge profiles that shape the dunes. They fork on the windward slope and soften past each crest. The shader fades out glints, grains and then ripples as they become too small to resolve. Handling and collision geometry are unchanged.

![Ripples bending along the dune below the Orb](sunfold/media/sirocco-ripples.png)

Checked direct and reconstructed views in Chromium WebGPU, including a touch drive up to 58 m/s and a view from 450 m orbit. The circuit start matched its previous direct render pixel for pixel.
