//! Untiled continuous crust, branching eruptions and a
//! second, faster cycle of petal gates inside the Sun.
use glam::{vec2, vec3, vec4, Vec2, Vec3, Vec4, Vec4Swizzles};
use marble_csg::{
    charts::Chart,
    scenes::rotation_mat2,
    Axis, Fold, Mat2Value, Object, Params, ScalarParam,
    ScalarValue::{Const, Param},
    Vec3Value,
};

fn union(parts: impl IntoIterator<Item = Object>) -> Object {
    parts
        .into_iter()
        .reduce(|a, b| Object::Union(Box::new(a), Box::new(b)))
        .unwrap()
}
fn cut(a: Object, b: Object) -> Object {
    Object::Difference(Box::new(a), Box::new(b))
}
fn ball(r: f32) -> Object {
    Object::Sphere { radius: Const(r) }
}
fn hoop(major: f32, minor: f32) -> Object {
    Object::Torus {
        major: Const(major),
        minor: Const(minor),
    }
}
fn transform(fold: Fold, obj: Object) -> Object {
    Object::Fractal {
        fold,
        base: Box::new(obj),
    }
}
fn at(centre: Vec3, obj: Object) -> Object {
    transform(
        Fold::ScaleTranslate {
            scale: Const(1.),
            shift: Vec3Value::Const(-centre),
        },
        obj,
    )
}
// All directions here have dot(p, axis) >= dot(p, Y) in this chamber.
// One plane reflection aligns the axis with the local Y of a pipe or ring.
fn along(axis: Vec3, obj: Object) -> Object {
    transform(
        Fold::Plane {
            normal: Vec3Value::Const((Vec3::Y - axis.normalize()).normalize()),
            offset: Const(0.),
        },
        obj,
    )
}
fn bore(axis: Vec3, r: f32) -> Object {
    along(axis, Object::Cylinder { radius: Const(r) })
}
fn shell(lo: f32, hi: f32) -> Object {
    Object::Onion {
        base: Box::new(ball((lo + hi) * 0.5)),
        thickness: Const((hi - lo) * 0.5),
    }
}
fn round(obj: Object, r: f32) -> Object {
    Object::Offset {
        base: Box::new(obj),
        offset: Const(r),
    }
}

fn repeat(obj: Object) -> Object {
    transform(Fold::Series(vec![Fold::Abs, Fold::Menger]), obj)
}

// Global C-infinity surface near the crust. The largest possible radius
// including the offset is 5.88 * (1 + 0.03036 / 3) + .045 * 1.15,
// below the radial guard at 5.995.
fn crust() -> Object {
    transform(
        Fold::Series(vec![
            Fold::ScaleTranslate {
                scale: Const(3. / 5.88),
                shift: Vec3Value::Const(Vec3::ZERO),
            },
            Fold::Chart(Chart::Granules),
        ]),
        ball(3. / 1.15),
    )
}

// The first four vents are independent eruptions. Guidance can request
// a fifth passage without relocating one that a pilot is still using.
pub const VENTS: usize = 5;
pub const SEGMENTS: usize = 10;
const GUIDE: usize = VENTS - 1;
const MIN: f32 = -0.09;
const MAX: f32 = 0.39;
const CLOSED: f32 = 0.045;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Weather {
    pub seed: u32,
    tour: usize,
    pub keys: [u32; VENTS],
    pub widths: [f32; VENTS],
    pub petals: f32,
}
impl Weather {
    pub fn save(self, s: &mut Vec<f64>) {
        s.extend([self.seed as f64, self.tour as f64]);
        s.extend(self.keys.map(f64::from));
        s.extend(self.widths.map(f64::from));
        s.push(self.petals as f64);
    }
    pub fn load(s: &[f64]) -> Option<Self> {
        if s.len() != 2 * VENTS + 3
            || s[0] != s[0] as u32 as f64
            || s[1] != s[1] as usize as f64
            || s[1] >= 8.
        {
            return None;
        }
        let seed = s[0] as u32;
        let tour = s[1] as usize;
        let s = &s[2..];
        if !s[..VENTS].iter().all(|&x| x == x as u32 as f64)
            || !s[VENTS..]
                .iter()
                .all(|&x| (MIN..=MAX).contains(&(x as f32)))
        {
            return None;
        }
        Some(Self {
            seed,
            tour,
            keys: std::array::from_fn(|i| s[i] as u32),
            widths: std::array::from_fn(|i| s[i + VENTS] as f32),
            petals: s[2 * VENTS] as f32,
        })
    }
}

// Reproducible at a given solar time, including seeks in the orbit planner.
fn hash(mut x: u32) -> u32 {
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846ca68b);
    x ^ (x >> 16)
}
fn unit(x: u32) -> f32 {
    (hash(x) >> 8) as f32 / 16777216.
}

pub fn cycle(time: f64) -> Weather {
    weather(time, 0, 0)
}

// Time in seconds relative to the beginning of the fully open interval.
// Switch sites only in the dark gap, even with +/- 0.65 s of jitter.
const ERUPTIONS: [(f64, f64); GUIDE] = [(5.8, 24.5), (-3., 26.), (11., 27.), (-10., 25.5)];
fn eruption(time: f64, seed: u32, tour: usize, i: usize) -> (u32, f64) {
    let (mut start, period) = ERUPTIONS[i];
    if tour == 7 && i == 0 {
        start = 0.65; // opposite poles on entry and exit, 24.5 seconds apart
    }
    let event = ((time - start + 8.) / period).floor() as i32;
    let key = match (tour, i, event) {
        (1 | 2 | 7, 0, 0) => 3,
        (7, 0, 1) => 6,
        (1 | 2 | 7, 1, 0) => 1,
        _ => {
            8 + (seed.wrapping_add(((event + 1) as u32).wrapping_mul(4) + i as u32)
                % (u32::MAX - 7))
        }
    };
    let jitter = if key <= 6 {
        0.
    } else {
        1.3 * (unit(key) as f64 - 0.5)
    };
    (key, time - start - event as f64 * period - jitter)
}

fn ease(t: f64) -> f32 {
    let x = t.clamp(0., 1.) as f32;
    x * x * (3. - 2. * x)
}

fn aperture(age: f64, rise: f64, hold: f64, fall: f64) -> f32 {
    let amount = ease(1. + age / rise).min(ease(1. - (age - hold) / fall));
    MIN + (MAX - MIN) * amount
}

fn weather(time: f64, seed: u32, tour: usize) -> Weather {
    let mut w = Weather {
        seed,
        tour,
        keys: [0; VENTS],
        widths: [MIN; VENTS],
        // Both crossings of the inner shell lie on the open plateau.
        petals: aperture((time - 6.3 + 3.).rem_euclid(13.2) - 3., 2.4, 3.2, 6.),
    };
    for i in 0..GUIDE {
        let (key, age) = eruption(time, seed, tour, i);
        w.keys[i] = key;
        w.widths[i] = aperture(age, 3., 6.5, 9.);
    }
    w
}

// A segment is the union of disks whose radius varies linearly along
// the spine. Store the coefficients once and share them with WGSL.
#[derive(Clone, Copy, Default)]
struct Segment {
    start: Vec4,
    line: Vec4,
}
impl Segment {
    fn new((a, r): (Vec2, f32), (b, s): (Vec2, f32)) -> Self {
        let l = a.distance(b);
        let d = (b - a) / l;
        let slope = (s - r) / l;
        debug_assert!(slope.abs() < 1.);
        Self {
            start: vec4(a.x, a.y, r, slope / (1. - slope * slope).sqrt()),
            line: vec4(d.x, d.y, l, slope),
        }
    }
    fn de(self, p: Vec2) -> f32 {
        let v = p - self.start.xy();
        let d = self.line.xy();
        let t = (v.dot(d) + v.perp_dot(d).abs() * self.start.w).clamp(0., self.line.z);
        (v - d * t).length() - self.start.z - self.line.w * t
    }
}
#[derive(Clone, Copy)]
struct Fissure {
    n: Vec3,
    x: Vec3,
    cuts: [Segment; SEGMENTS],
}
impl Fissure {
    fn new(key: u32) -> Self {
        let mut seed = hash(key);
        let mut rand = || {
            seed = seed.wrapping_add(0x9e3779b9);
            unit(seed)
        };
        let n = if (1..=6).contains(&key) {
            [
                Vec3::X,
                Vec3::Y,
                Vec3::Z,
                Vec3::NEG_X,
                Vec3::NEG_Y,
                Vec3::NEG_Z,
            ][key as usize - 1]
        } else {
            // Sample uniform area, avoiding the protected zone over a petal.
            loop {
                let z = rand() * 2. - 1.;
                let (s, c) = (rand() * std::f32::consts::TAU).sin_cos();
                let r = (1. - z * z).sqrt();
                let n = vec3(r * c, r * s, z);
                if floor_guard(n * 5.6) < -0.36 {
                    break n;
                }
            }
        };
        let axis = if (1..=6).contains(&key) {
            (Vec3::ONE - n.abs()).normalize()
        } else {
            n.any_orthonormal_vector()
        };
        let angle = if key == 3 {
            -0.68
        } else if key <= 6 {
            0.71
        } else {
            rand() * std::f32::consts::TAU
        };
        let (s, c) = angle.sin_cos();
        let x = axis * c + n.cross(axis) * s;
        let mut cuts = [Segment::default(); SEGMENTS];
        for (side, group) in cuts.chunks_exact_mut(5).enumerate() {
            let v = if side == 0 { -1. } else { 1. };
            let flip = if rand() < 0.5 { -1. } else { 1. };
            let bend = rand() * 0.5 - 0.25;
            let root = (Vec2::ZERO, MAX);
            let a = (vec2(v * (0.39 + 0.19 * rand()), bend), 0.17 + 0.14 * rand());
            let b = (
                vec2(
                    v * (0.87 + 0.22 * rand()),
                    bend + flip * (0.12 + 0.34 * rand()),
                ),
                0.105 + 0.09 * rand(),
            );
            let tip = (
                vec2(v * (1.39 + 0.43 * rand()), bend + 0.76 * rand() - 0.38),
                0.025,
            );
            let fork = (
                a.0 + vec2(v * (0.08 + 0.29 * rand()), -flip * (0.32 + 0.21 * rand())),
                0.08 + 0.065 * rand(),
            );
            let end = (
                fork.0 + vec2(v * (0.32 + 0.26 * rand()), -flip * (0.55 * rand() - 0.1)),
                0.022,
            );
            for (dst, (u, w)) in group.iter_mut().zip([
                (root, a),
                (a, b),
                (b, tip),
                ((a.0, 0.17), fork),
                (fork, end),
            ]) {
                *dst = Segment::new(u, w);
            }
        }
        Self { n, x, cuts }
    }
    fn de(&self, p: Vec3, width: f32, best: f32) -> f32 {
        let bound = (p - 5.7 * self.n).length() - 2.35;
        if bound >= best {
            return best;
        }
        let q = vec2(p.dot(self.x), p.dot(self.n.cross(self.x)));
        let spine = self
            .cuts
            .iter()
            .map(|seg| seg.de(q))
            .fold(f32::INFINITY, f32::min);
        best.min(bound.max(spine + MAX - width))
    }
}

// Reserve a solid roof above each inner petal in every possible layout.
// In the folded chamber the nearest gate points along (1,.23,.23).
fn floor_guard(p: Vec3) -> f32 {
    let v = p.abs();
    let along = (0.77 * v.max_element() + 0.23 * v.element_sum()) / 1.1058_f32.sqrt();
    1.15 - (p.length_squared() - along * along).max(0.).sqrt()
}

pub(crate) struct Star {
    pub deck: Object,
    pub inside: Object,
    state: Weather,
    vents: [Fissure; VENTS],
    handle: ScalarParam,
    params: Params,
}
impl Star {
    pub fn reset(&mut self, seed: u32, tour: usize) {
        self.set(weather(0., seed, tour));
    }
    pub fn at(&self, time: f64) -> Weather {
        weather(time, self.state.seed, self.state.tour)
    }
    pub fn orbit_direction(&self, hull: f32) -> Vec3 {
        // An arch can rise through the middle of a fully open fissure.
        // In that case aim just to one side, within the same mouth.
        let vent = &self.vents[0];
        let mut widths = [MIN; VENTS];
        widths[0] = MAX;
        if self.clear_path(vent.n, widths, hull) {
            return vent.n;
        }
        let y = vent.n.cross(vent.x);
        for j in 0..12 {
            let (s, c) = (j as f32 * std::f32::consts::FRAC_PI_6).sin_cos();
            let ray = (vent.n + 0.044 * (vent.x * c + y * s)).normalize();
            if self.clear_path(ray, widths, hull) {
                return ray;
            }
        }
        vent.n
    }
    pub fn weather(&self) -> Weather {
        self.state
    }
    pub fn set(&mut self, w: Weather) {
        for i in 0..VENTS {
            if self.state.keys[i] != w.keys[i] {
                self.vents[i] = Fissure::new(w.keys[i]);
            }
        }
        self.state = w;
        self.params.set_scalar(self.handle, w.petals);
    }
    // Paint only the upcoming eruption. A held passage or an old saved
    // location cannot borrow the warning from its replacement.
    #[cfg(any(target_arch = "wasm32", test))]
    fn warning(&self, time: f64, i: usize) -> f32 {
        if i == GUIDE {
            return 0.;
        }
        let (key, age) = eruption(time, self.state.seed, self.state.tour, i);
        if key != self.state.keys[i] {
            return 0.;
        }
        ease((age + 7.) / 1.2) * ease(-age / 2.)
    }
    #[cfg(target_arch = "wasm32")]
    pub fn uniforms(&self, time: f64, out: &mut [[f32; 4]]) {
        for (i, buf) in out.chunks_exact_mut(2 + 2 * SEGMENTS).enumerate() {
            let vent = &self.vents[i];
            buf[0] = vent.n.extend(self.state.widths[i]).to_array();
            buf[1] = vent.x.extend(self.warning(time, i)).to_array();
            for (pair, cut) in buf[2..].chunks_exact_mut(2).zip(vent.cuts) {
                pair[0] = cut.start.to_array();
                pair[1] = cut.line.to_array();
            }
        }
    }
    pub fn de(&self, p: Vec3) -> f32 {
        self.de_with_widths(p, &self.state.widths)
    }

    fn de_with_widths(&self, p: Vec3, widths: &[f32; VENTS]) -> f32 {
        let v = p.extend(1.);
        let deck = self.deck.de(v, &self.params);
        // Only a cut with distance below -deck can change max(deck,-cut).
        // Each tapered union is bounded below by the negative width.
        let mut slot = -deck;
        if deck < MAX {
            for (vent, &w) in self.vents.iter().zip(widths) {
                if -w < slot {
                    slot = vent.de(p, w, slot);
                }
            }
            slot = slot.max(floor_guard(p));
        }
        (deck.max(-slot) - CLOSED).min(self.inside.de(v, &self.params))
    }

    fn clear_path(&self, ray: Vec3, widths: [f32; VENTS], hull: f32) -> bool {
        // March the same field as collision, including any elevated arches.
        // Petals are well below this interval. Leave margin for steering.
        let mut r = 6.04;
        for _ in 0..24 {
            let step = self.de_with_widths(ray * r, &widths) - hull - 0.02;
            if step <= 0. {
                return false;
            }
            r -= step;
            if r < 5.3 {
                return true;
            }
        }
        false
    }

    // Only used in overview, where the weather follows the clock exactly.
    // A single eruption has one maximum. The smaller of its two endpoint
    // widths therefore fits the whole approach. Discard relocating vents.
    pub fn clear_entry(&self, ray: Vec3, time: f64, hull: f32) -> bool {
        let next = self.at(time + 3.);
        let widths = std::array::from_fn(|i| {
            if self.state.keys[i] == next.keys[i] {
                self.state.widths[i].min(next.widths[i])
            } else {
                MIN
            }
        });
        self.clear_path(ray, widths, hull)
    }

    pub fn advance(&mut self, time: f64, dt: f64, p: Vec3, hull: f32, guide: Option<Vec3>) {
        let r = p.length();
        let mut next = self.at(time);
        let old = self.state;
        if let Some(axis) = guide {
            if r > 4.23 {
                next.keys[GUIDE] = 1
                    + axis.abs().to_array().iter().position(|v| *v > 0.5).unwrap() as u32
                    + if axis.min_element() < 0. { 3 } else { 0 };
                next.widths[GUIDE] = MAX;
            }
            if r < 5.12 {
                next.petals = MAX;
            }
        }
        // Even a released passage closes gently if its clock has run ahead.
        // Opening can still respond quickly to a guidance request.
        let limit = (dt * 0.56) as f32;
        let closing = (dt * 0.12) as f32;
        let step = |a: f32, b: f32| b.clamp(a - closing, a + limit);
        next.petals = step(old.petals, next.petals);
        for i in 0..VENTS {
            // A held eruption can outlive its scheduled replacement.
            // Close it completely before allowing the new location to light up.
            if old.keys[i] != next.keys[i] && old.widths[i] > MIN {
                next.keys[i] = old.keys[i];
                next.widths[i] = MIN;
            }
            next.widths[i] = step(old.widths[i], next.widths[i]);
        }
        self.set(next);
        if (3.0..6.1).contains(&r) {
            let mut clearance = self.de(p);
            if clearance >= hull + 0.055 {
                return;
            }
            // Undo only the closures which would take away clearance.
            // Overlapping branches may support each other.
            for i in 0..=VENTS {
                let (before, after) = if i == VENTS {
                    (old.petals, next.petals)
                } else {
                    (old.widths[i], next.widths[i])
                };
                if before <= after {
                    continue;
                }
                let mut held = self.state;
                if i == VENTS {
                    held.petals = before;
                } else {
                    held.widths[i] = before;
                }
                let current = self.state;
                self.set(held);
                let gap = self.de(p);
                if gap > clearance {
                    clearance = gap;
                } else {
                    self.set(current);
                }
            }
        }
    }
}
pub fn star() -> Star {
    let mut params = Params::new();
    let state = cycle(0.);
    let handle = params.alloc_scalar(state.petals);
    let corner = Vec3::ONE.normalize();
    // This guard only improves the distance far outside the Sun. Keep
    // it strictly inactive at the visible surface, even on the peaks.
    let deck = Object::Intersect(Box::new(shell(5.43, 5.95)), Box::new(crust()));
    // A solid landing bowl catches a straight drop. Aim between the
    // arches to fly around its rolled edge to the next set of wells.
    let bowl = Object::Intersect(Box::new(shell(4.27, 4.39)), Box::new(bore(Vec3::X, 0.59)));
    let rim = along(Vec3::X, at(Vec3::Y * 4.29, hoop(0.59, 0.077)));
    let rails = along(
        Vec3::X,
        union([
            at(Vec3::Y * 4.68, hoop(1.30, 0.113)),
            at(Vec3::Y * 4.12, hoop(1.89, 0.155)),
        ]),
    );
    // Four arches cross the upper rail. The lower ring floats free.
    let arch = at(
        vec3(4.16, 2.1, 0.),
        transform(
            Fold::Rotate {
                axis: Axis::X,
                mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
            },
            hoop(1.05, 0.142),
        ),
    );
    // Two tangent cylinders make a pointed petal between adjacent
    // arches. Its long axis runs across the direction of descent.
    let gate = vec3(1., 0.23, 0.23);
    let shift = vec3(-0.46, 1., 1.).normalize() * 0.43;
    let petal = Object::Intersect(
        Box::new(at(shift, bore(gate, 0.43))),
        Box::new(at(-shift, bore(gate, 0.43))),
    );
    let inside = round(
        cut(
            shell(3.21, 3.54),
            Object::Offset {
                base: Box::new(petal),
                offset: Param(handle),
            },
        ),
        0.055,
    );
    // The innermost windows stay open to the central crossing.
    let heart = along(
        corner,
        union([
            at(Vec3::Y * 1.35, hoop(0.94, 0.155)),
            at(Vec3::Y * 1.80, hoop(0.65, 0.095)),
            at(Vec3::Y * 2.35, hoop(0.88, 0.09)),
        ]),
    );
    Star {
        deck,
        inside: repeat(union([bowl, rim, rails, arch, inside, heart])),
        params,
        handle,
        state,
        vents: state.keys.map(Fissure::new),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marble_csg::Params;

    #[test]
    fn eruptions_move_only_when_closed_and_replay_from_their_seed() {
        let mut sun = star();
        for seed in [0, 4897, u32::MAX] {
            sun.reset(seed, 0);
            let mut initial = Vec::new();
            sun.weather().save(&mut initial);
            let mut replay = star();
            replay.set(Weather::load(&initial).unwrap());
            let mut octants = 0u32;
            let mut changes = 0;
            for step in 1..=5400 {
                let t = step as f64 * 0.05;
                let old = sun.weather();
                sun.advance(t, 0.05, Vec3::Z * 7., 0.019, None);
                let current = sun.weather();
                assert_eq!(current, replay.at(t));
                for j in 0..GUIDE {
                    if old.keys[j] != current.keys[j] {
                        changes += 1;
                        assert!(old.widths[j] < CLOSED && current.widths[j] < CLOSED);
                        let axis = sun.vents[j].n;
                        octants |= 1 << axis.cmpgt(Vec3::ZERO).bitmask();
                    }
                }
            }
            assert!(changes >= 38 && octants.count_ones() >= 7);
        }
    }

    #[test]
    fn warning_precedes_the_same_passage_and_fades_before_closure() {
        let mut sun = star();
        sun.reset(8712, 0);
        for (i, (first, period)) in ERUPTIONS.into_iter().enumerate() {
            let start = first + period;
            let (_, age) = eruption(start, 8712, 0, i);
            let full = start - age;
            sun.set(sun.at(full - 5.8));
            let key = sun.state.keys[i];
            let p = sun.vents[i].n * 5.7;
            for dt in [-5.8, -4., -2.1] {
                sun.set(sun.at(full + dt));
                assert_eq!(sun.state.keys[i], key);
                assert!(sun.warning(full + dt, i) > 0.99);
                assert!(sun.de(p) < 0.);
            }
            for dt in [0., 6.5, 10., 12.] {
                sun.set(sun.at(full + dt));
                assert_eq!(sun.state.keys[i], key);
                assert!(sun.warning(full + dt, i) < 1e-6);
                assert!(sun.de(p) > if dt <= 6.5 { 0.33 } else { 0.02 });
            }
            assert_eq!(sun.warning(full + period - 4., i), 0.);
        }
    }

    #[test]
    fn tapered_segments_bound_steps_even_at_forks_and_tips() {
        for key in 1..=256 {
            let vent = Fissure::new(key);
            assert!(vent.n.is_normalized() && vent.x.is_normalized());
            assert!(vent.x.dot(vent.n).abs() < 0.000001);
            for seg in vent.cuts {
                for t in [-0.01, 0., 0.51, 1., 1.01] {
                    let p = seg.start.xy() + t * seg.line.z * seg.line.xy();
                    let q = p + vec2(0.005, -0.002);
                    assert!((seg.de(p) - seg.de(q)).abs() <= p.distance(q) + 0.000002);
                }
            }
        }
    }

    #[test]
    fn continuous_slope_across_former_tile_boundaries() {
        let params = Params::new();
        let body = star();
        let skin = crust();
        let d = |q: Vec3| body.de(q);
        let mut worst = 0_f32;
        let mut count = 0;
        for i in 1..1000 {
            let k = i as f32 * 0.001;
            for (p, across) in [
                (vec3(1., k, 0.), Vec3::Z),
                (vec3(1., k, k), vec3(0., 1., -1.)),
                (vec3(1., 1., k), vec3(1., -1., 0.)),
            ] {
                let ray = p.normalize();
                // The angular wave does not vary along this radius.
                let a = skin.de((ray * 5.88).extend(1.), &params);
                let r = 5.88 + (0.045 - a) * 1.15;
                assert!(r < 5.995);
                let q = ray * r;
                // Exclude actual openings, including their physical rims.
                if d(q - ray * 0.01) > -0.006 {
                    continue;
                }
                assert!(d(q).abs() < 0.000003);
                let step = 0.001;
                let v = across.normalize() * step;
                let jump = (d(q + v) + d(q - v) - 2. * d(q)).abs() / step;
                worst = worst.max(jump);
                count += 1;
            }
        }
        println!("{count} surface crossings, worst slope difference {worst}");
        assert!(count > 1800 && worst < 0.015);
    }
}
