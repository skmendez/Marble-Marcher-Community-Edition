//! Sunfold. Freely explore one continuous space at many scales.
mod crossing;
mod flight;
#[cfg(any(test, target_arch = "wasm32"))]
mod frame;
#[cfg(target_arch = "wasm32")]
mod gpu;
mod orb;
mod planetoids;
mod practice;
#[cfg(any(test, target_arch = "wasm32"))]
mod shader;
mod sirocco;
#[cfg(target_arch = "wasm32")]
mod software;
mod space;
mod stellar;
mod system;
pub use flight::Flight;

use glam::{vec3, Vec3};
use space::{Island, BOUND, CENTRES, COUNT};
use wasm_bindgen::prelude::*;

const DT: f32 = 1. / 120.;
const RADIUS: f32 = 0.052;
// Clearance ahead of the marble, in radii, while tunnelling.
const TIP: f32 = 2.45;
const LIMIT: f32 = 21.;

#[wasm_bindgen]
pub struct Explorer {
    islands: [Island; COUNT],
    gallery: planetoids::Gallery,
    pos: Vec3,
    velocity: Vec3,
    pivot: Vec3,
    yaw: f32,
    pitch: f32,
    scale: f32,
    phase: bool,
    awake: u32,
    remainder: f32,
}

#[wasm_bindgen]
impl Explorer {
    /// Select the gallery pipeline before creating the renderer.
    pub fn use_planetoids(&mut self) {
        self.gallery = planetoids::Gallery::Planetoids;
    }
    pub fn use_drive(&mut self) {
        self.gallery = planetoids::Gallery::Drive;
    }
    pub fn use_crossing(&mut self) {
        self.gallery = planetoids::Gallery::Crossing;
    }
    pub fn use_sirocco(&mut self) {
        self.gallery = planetoids::Gallery::Sirocco;
    }
    pub fn use_sand(&mut self) {
        self.gallery = planetoids::Gallery::Sand;
    }
    pub fn use_voyage(&mut self, system: usize) {
        self.gallery = planetoids::Gallery::Voyage(system.min(2));
    }
    pub fn use_relief(&mut self) {
        self.gallery = planetoids::Gallery::Relief;
    }

    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut me = Self {
            islands: std::array::from_fn(Island::new),
            gallery: planetoids::Gallery::Off,
            pos: Vec3::ZERO,
            velocity: Vec3::ZERO,
            pivot: Vec3::ZERO,
            yaw: 0.,
            pitch: 0.,
            scale: 0.,
            phase: false,
            awake: 0,
            remainder: 0.,
        };
        me.visit(0);
        me
    }
    pub fn visit(&mut self, index: usize) {
        if index >= COUNT {
            return;
        }
        let (offset, yaw, pitch, scale) = match index {
            0 => (vec3(0., 0., 3.54), 0., 0., -1.),
            1 => (vec3(-0.87, 2.4741, 1.98), 0.33, 0.05, -1.47),
            2 => (vec3(1.5, 0.9, 3.8), -0.25, -0.13, -1.),
            _ => (vec3(0.15, 0.28, 4.2), -0.11, 0.1, -1.),
        };
        self.islands[index].reshape(0.);
        self.islands[index].carve(Vec3::ZERO, 0.);
        self.pos = CENTRES[index] + offset;
        self.yaw = yaw;
        self.look(0., 0.);
        self.pitch = pitch;
        self.scale = scale;
        self.phase = false;
        self.halt();
        self.ensure_clearance();
    }
    pub fn halt(&mut self) {
        self.velocity = Vec3::ZERO;
        self.remainder = 0.;
    }
    pub fn nearest(&self) -> usize {
        Self::nearest_to(self.pos)
    }
    fn nearest_to(point: Vec3) -> usize {
        (0..COUNT)
            .min_by(|&a, &b| {
                point
                    .distance_squared(CENTRES[a])
                    .total_cmp(&point.distance_squared(CENTRES[b]))
            })
            .unwrap()
    }
    pub fn distance(&self, i: usize) -> f32 {
        self.pos.distance(CENTRES[i])
    }
    pub fn clearance_in_radii(&self) -> f32 {
        (self.clearance(self.pos) / self.radius() - 1.).max(0.)
    }
    pub fn scale(&self) -> f32 {
        self.scale
    }
    pub fn phased(&self) -> bool {
        self.phase
    }
    pub fn voices(&self) -> u32 {
        self.awake
    }
    pub fn restore_voices(&mut self, mask: u32) {
        self.awake = mask & ((1 << COUNT) - 1)
    }
    pub fn tuning(&self) -> f32 {
        self.islands[self.nearest()].tune
    }
    pub fn tune(&mut self, value: f32) {
        if value.is_finite() {
            let i = self.nearest();
            self.islands[i].reshape(value);
            self.ensure_clearance();
        }
    }
    pub fn excavation(&self) -> f32 {
        self.islands[self.nearest()].excavation().w
    }
    /// Re-centre the island's fixed cut on the marble. When replacing or
    /// shrinking one, open Phase if the previous cavity closes over us.
    pub fn carve(&mut self, radius: f32) {
        if radius.is_finite() {
            let i = self.nearest();
            self.islands[i].carve(self.pos - CENTRES[i], radius);
            self.ensure_clearance();
        }
    }
    pub fn resize(&mut self, delta: f32) {
        if !delta.is_finite() {
            return;
        }
        let old = self.radius();
        let gap = self.clearance(self.pos);
        self.scale = (self.scale + delta).clamp(-5., 1.);
        let r = self.radius();
        self.velocity *= r / old;
        // A marble growing against a surface rolls up out of it. Do not
        // excavate a cavity unless the available space really is too small.
        if !self.phase && r > gap {
            let start = self.pos;
            for _ in 0..8 {
                let d = self.clearance(self.pos);
                if d >= r {
                    break;
                }
                let push = self.outward(self.pos, old * 0.06);
                let next = self.pos + push * (r * 1.005 - d);
                if next.length() > LIMIT || next.distance(start) > r * 1.6 {
                    break;
                }
                self.pos = next;
            }
            if self.clearance(self.pos) < r {
                self.pos = start;
            }
        }
        self.ensure_clearance();
    }
    pub fn toggle_phase(&mut self) -> bool {
        self.phase = !self.phase;
        self.ensure_clearance();
        self.phase
    }
    pub fn look(&mut self, dx: f32, dy: f32) {
        if dx.is_finite() && dy.is_finite() {
            self.yaw = (self.yaw + dx).rem_euclid(std::f32::consts::TAU);
            self.pitch = (self.pitch + dy).clamp(-1.56, 1.56);
            if self.phase {
                self.sync_phase();
            }
        }
    }
    pub fn centre(&mut self) {
        self.halt();
        self.pivot = CENTRES[self.nearest()];
    }
    /// Pick the visible surface with the render camera, in clip coordinates.
    /// No depth readback. A miss leaves the previous pivot untouched.
    pub fn pick(&mut self, x: f32, y: f32, aspect: f32) -> bool {
        if !x.is_finite() || !y.is_finite() || !(0.05..=20.).contains(&aspect) {
            return false;
        }
        let [right, up, forward] = self.axes();
        let ray = (forward * Self::focal(aspect) + right * x * aspect + up * y).normalize();
        let eye = self.camera(false);
        let mut t: f32 = 0.;
        for _ in 0..192 {
            let at = eye + t * ray;
            let gap = self.clearance(at);
            if gap < 0.00001 + t * 0.00045 {
                if at.distance(self.pos) < self.radius() * 1.05 {
                    return false;
                }
                self.halt();
                self.pivot = at;
                return true;
            }
            t += gap;
            if t > 2. * LIMIT {
                break;
            }
        }
        false
    }
    pub fn picked_island(&self) -> usize {
        Self::nearest_to(self.pivot)
    }
    pub fn range(&self) -> f32 {
        self.pivot.distance(self.pos)
    }
    /// Steer the view onto a detail along the shortest angular path.
    pub fn face(&mut self, factor: f32) -> bool {
        if !factor.is_finite() || self.range() < 1e-6 {
            return false;
        }
        let v = self.pivot - self.pos;
        let delta = v.x.atan2(-v.z) - self.yaw;
        let yaw = delta.sin().atan2(delta.cos());
        let pitch = v.y.atan2(v.x.hypot(v.z)).clamp(-1.56, 1.56) - self.pitch;
        if yaw.abs() + pitch.abs() < 0.0005 {
            return false;
        }
        self.look(yaw * factor, pitch * factor);
        true
    }
    /// Walk the arc conservatively. Restrict angular travel by the local
    /// free distance, even for long, coalesced touch events.
    pub fn orbit(&mut self, dx: f32, dy: f32, zoom: f32) {
        if !dx.is_finite() || !dy.is_finite() || !zoom.is_finite() {
            return;
        }
        self.halt();
        self.face(1.);
        let distance = self.range();
        let r = self.radius();
        let travel = distance * (zoom.clamp(-1., 1.).exp2() - 1.);
        let arc = distance * (dx.abs() + dy.abs()) * 2. + travel.abs();
        let (yaw, pitch) = (self.yaw, self.pitch);
        let mut fraction = 0.;
        for _ in 0..48 {
            let safe = if self.phase {
                arc
            } else {
                (self.clearance(self.pos) - r).max(0.3 * r)
            };
            fraction = (fraction + safe / arc.max(1e-7)).min(1.);
            let angle = yaw + fraction * dx;
            let tilt = (pitch + fraction * dy).clamp(-1.56, 1.56);
            let dir = vec3(
                angle.sin() * tilt.cos(),
                tilt.sin(),
                -angle.cos() * tilt.cos(),
            );
            let next = self.pivot - dir * (distance + fraction * travel);
            if next.length() > LIMIT || (!self.phase && self.clearance(next) < r) {
                break;
            }
            self.pos = next;
            if fraction >= 1. {
                break;
            }
        }
        if self.phase {
            self.sync_phase();
        }
        self.face(1.);
    }
    pub fn pose(&self) -> Vec<f32> {
        let mut out = vec![
            self.pos.x,
            self.pos.y,
            self.pos.z,
            self.yaw,
            self.pitch,
            self.scale,
            self.phase as u8 as f32,
        ];
        out.extend(self.islands.iter().map(|b| b.tune));
        for b in &self.islands {
            out.extend(b.excavation().to_array());
        }
        out
    }
    /// A bookmark records geometry as well as coordinates, but never
    /// rolls back discoveries. Ignore invalid or incompatible saves.
    pub fn restore(&mut self, v: &[f32]) -> bool {
        // The first atlas release stored no excavations.
        let base = 7 + COUNT;
        if (v.len() != base && v.len() != base + 4 * COUNT) || !v.iter().all(|n| n.is_finite()) {
            return false;
        }
        let cuts = &v[base..];
        if cuts
            .chunks_exact(4)
            .any(|cut| Vec3::from_slice(cut).length() > LIMIT * 2.)
        {
            return false;
        }
        let p = Vec3::from_slice(v);
        if p.length() > LIMIT + 0.001 {
            return false;
        }
        self.halt();
        self.pos = p;
        self.yaw = v[3];
        self.pitch = v[4];
        self.look(0., 0.);
        self.scale = v[5].clamp(-5., 1.);
        self.phase = v[6] > 0.;
        for (i, island) in self.islands.iter_mut().enumerate() {
            island.reshape(v[7 + i]);
            if cuts.is_empty() {
                island.carve(Vec3::ZERO, 0.);
            } else {
                island.carve(Vec3::from_slice(&cuts[i * 4..]), cuts[i * 4 + 3]);
            }
        }
        self.ensure_clearance();
        true
    }

    pub fn advance(&mut self, seconds: f32, side: f32, lift: f32, thrust: f32, fast: bool) -> bool {
        let [right, up, forward] = self.axes();
        let wish = (right * side + up * lift + forward * thrust).clamp_length_max(1.);
        if !wish.is_finite() || !seconds.is_finite() {
            return false;
        }
        let old = self.pos;
        self.remainder += seconds.clamp(0., 0.2);
        while self.remainder >= DT {
            self.remainder -= DT;
            if self.velocity == Vec3::ZERO && wish == Vec3::ZERO {
                self.remainder = 0.;
                break;
            }
            self.step(wish, fast);
        }
        let i = self.nearest();
        if self.distance(i) < 0.72 {
            self.awake |= 1 << i;
        }
        old != self.pos
    }
}

impl Default for Explorer {
    fn default() -> Self {
        Self::new()
    }
}
impl Explorer {
    fn radius(&self) -> f32 {
        RADIUS * self.scale.exp2()
    }
    fn axes(&self) -> [Vec3; 3] {
        let (s, c) = self.yaw.sin_cos();
        let (a, b) = self.pitch.sin_cos();
        let forward = vec3(s * b, a, -c * b);
        let right = vec3(c, 0., s);
        [right, right.cross(forward), forward]
    }
    fn boom(&self) -> Vec3 {
        let [_, up, fwd] = self.axes();
        // Let growth outpace the boom. A fixed number of marble radii
        // would pin the silhouette to the same size at every scale.
        let radii = (12.7 * (-0.235 * (self.scale + 2.)).exp2()).clamp(7.6, 21.);
        (up * 0.19 - fwd).normalize() * (self.radius() * radii)
    }
    fn sync_phase(&mut self) {
        // Enclose the eye and the marble. The exposed face stays close
        // enough to the marble to receive its shadow, even at small scales.
        let half = if self.phase {
            self.boom() * 0.5
        } else {
            Vec3::ZERO
        };
        let radius = if self.phase {
            half.length() + TIP * self.radius()
        } else {
            0.
        };
        for island in &mut self.islands {
            island.phase(self.pos + half, radius);
        }
    }
    fn ensure_clearance(&mut self) {
        self.sync_phase();
        if !self.phase && self.clearance(self.pos) < self.radius() {
            self.phase = true;
            self.sync_phase();
        }
    }
    fn clearance(&self, p: Vec3) -> f32 {
        let mut d = 100.;
        for island in &self.islands {
            let bound = p.distance(CENTRES[island.index]) - BOUND;
            if bound < d {
                d = if bound > 1. {
                    bound
                } else {
                    d.min(island.de(p))
                };
            }
        }
        d
    }
    fn outward(&self, point: Vec3, h: f32) -> Vec3 {
        let sample = |v: Vec3| self.clearance(point + v) - self.clearance(point - v);
        vec3(
            sample(Vec3::X * h),
            sample(Vec3::Y * h),
            sample(Vec3::Z * h),
        )
        .normalize_or_zero()
    }
    fn step(&mut self, wish: Vec3, fast: bool) {
        let radius = self.radius();
        let dist = self.clearance(self.pos);
        let speed = (radius * 18. + (dist - radius).clamp(0., 3.) * 0.94).min(radius * 70.);
        let target = wish * speed * if fast { 2.8 } else { 1. };
        self.velocity = self
            .velocity
            .lerp(target, if wish == Vec3::ZERO { 0.17 } else { 0.09 });
        if self.velocity.length_squared() < radius * radius * 0.0001 {
            self.velocity = Vec3::ZERO;
        }
        // Split a fast glide into conservative steps. At contact remove the
        // inward component and slide along the local distance gradient.
        let mut travel = self.velocity * DT;
        for _ in 0..5 {
            let len = travel.length();
            if len < 1e-8 {
                break;
            }
            let amount = if self.phase {
                len
            } else {
                len.min(radius * 0.5)
            };
            let mut next = (self.pos + travel * (amount / len)).clamp_length_max(LIMIT);
            travel *= 1. - amount / len;
            if !self.phase {
                let d = self.clearance(next);
                if d < radius {
                    let n = self.outward(next, radius * 0.06);
                    self.velocity -= n * self.velocity.dot(n).min(0.);
                    next += n * (radius * 1.005 - d);
                    if self.clearance(next) < radius || next.length() > LIMIT {
                        break;
                    }
                }
            }
            self.pos = next;
        }
        if self.phase {
            self.sync_phase();
        }
    }
    fn focal(aspect: f32) -> f32 {
        1.65 * aspect.clamp(0.65, 1.)
    }
    // Keep the eye on this side of even a thin folded wall.
    fn camera(&self, first_person: bool) -> Vec3 {
        if first_person {
            return self.pos;
        }
        let boom = self.boom();
        if self.phase {
            return self.pos + boom;
        }
        let limit = boom.length();
        let away = boom / limit;
        let r = self.radius();
        let mut t: f32 = 0.;
        for _ in 0..32 {
            let d = self.clearance(self.pos + away * t) - r * 0.24;
            if d < r * 0.01 {
                break;
            }
            t = (t + d).min(limit);
            if t >= limit {
                break;
            }
        }
        self.pos + away * t
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pick_and_follow_a_detail_across_an_orbit() {
        let mut me = Explorer::new();
        me.visit(2);
        assert!(me.pick(0., 0., 1.5));
        assert!(me.clearance(me.pivot).abs() < 0.005);
        let d = me.range();
        let start = me.pos;
        me.orbit(-0.25, 0.12, 0.);
        assert!((d - me.range()).abs() < 0.0001);
        assert!(start.distance(me.pos) > 0.01);
        assert!(me.axes()[2].dot((me.pivot - me.pos).normalize()) > 0.999);
        for _ in 0..32 {
            me.orbit(-0.48, -0.01, -0.12);
            assert!(me.clearance(me.pos) >= me.radius());
        }
        assert!(!me.pick(0., 0., f32::NAN));
    }
    #[test]
    fn each_pole_is_an_open_route_to_a_voice() {
        let mut me = Explorer::new();
        for (i, c) in CENTRES.iter().enumerate() {
            me.visit(i);
            assert!(!me.phased());
            me.pos = *c + Vec3::Z * 5.;
            me.scale = 0.;
            me.pitch = 0.;
            me.yaw = 0.;
            for _ in 0..800 {
                me.advance(DT, 0., 0., 1., false);
                if me.voices() & (1 << i) != 0 {
                    break;
                }
            }
            assert!(me.distance(i) < 0.72, "island {i}");
        }
        assert_eq!(me.voices(), 15);
    }
    #[test]
    fn scale_changes_the_silhouette_and_growth_respects_the_floor() {
        let mut me = Explorer::new();
        me.visit(1);
        let old_pos = me.pos;
        let old_angle = me.radius() / me.camera(false).distance(me.pos);
        me.resize(2.);
        assert!(!me.phased());
        assert_ne!(me.pos, old_pos);
        assert!(me.clearance(me.pos) >= me.radius());
        assert!(me.radius() / me.camera(false).distance(me.pos) > old_angle * 1.2);
    }

    #[test]
    fn phase_encloses_the_eye_through_a_turn_at_every_scale() {
        let mut me = Explorer::new();
        me.visit(1);
        me.toggle_phase();
        me.pos = vec3(-10.26, 4.84, -7.6);
        for size in -5..=1 {
            me.resize(size as f32 - me.scale());
            for _ in 0..28 {
                me.look(0.26, -0.06);
                let r = me.radius();
                assert!(me.clearance(me.pos) > 2. * r);
                assert!(me.clearance(me.camera(false)) > 2. * r);
            }
        }
    }

    #[test]
    fn phase_opens_a_real_cavity_and_will_not_close_on_the_player() {
        let mut me = Explorer::new();
        let p = (-400..=400)
            .map(|k| vec3(0.681, k as f32 * 0.01, 2.528))
            .find(|&p| me.clearance(p) < 0.)
            .unwrap();
        me.pos = p;
        assert!(me.toggle_phase());
        assert!(me.clearance(p) >= TIP * me.radius() - 1e-5);
        assert!(me.toggle_phase());
        me.resize(-4.);
        assert!(me.clearance(me.camera(false)) > 0.);
        me.pos = Vec3::ZERO;
        assert!(!me.toggle_phase());
    }
    #[test]
    fn flight_and_camera_respect_folded_walls() {
        let mut me = Explorer::new();
        for i in 0..COUNT {
            me.visit(i);
            for tick in 0..480 {
                me.look(0.002, 0.);
                me.advance(DT * 2., if tick > 120 { 0.3 } else { 0. }, 0., 1., true);
                assert!(me.clearance(me.pos) >= me.radius());
                assert!(me.clearance(me.camera(false)) > 0.);
                assert!(me.pos.is_finite());
            }
        }
    }
    #[test]
    fn excavations_stay_behind_and_restore_with_a_view() {
        let mut me = Explorer::new();
        let p = (-400..=400)
            .map(|k| vec3(0.681, k as f32 * 0.01, 2.528))
            .find(|&p| me.clearance(p) < 0.)
            .unwrap();
        me.pos = p;
        me.carve(0.75);
        assert_eq!(me.clearance(p), 0.75);
        me.visit(2);
        let view = me.pose();
        assert_eq!(me.clearance(p), 0.75);
        me.visit(0);
        assert!(me.clearance(p) < 0.);
        assert!(me.restore(&view));
        assert_eq!(me.clearance(p), 0.75);
        me.pos = p;
        me.carve(0.);
        assert!(me.phased());
        assert!(me.restore(&view[..7 + COUNT]));
        assert!(me.clearance(p) < 0.);
    }
    #[test]
    fn bookmarks_preserve_the_geometry_and_never_erase_progress() {
        let mut me = Explorer::new();
        me.tune(-0.7);
        me.resize(-3.);
        me.toggle_phase();
        let v = me.pose();
        me.visit(2);
        me.restore_voices(7);
        me.tune(0.52);
        assert!(me.restore(&v));
        assert_eq!(me.pose(), v);
        assert_eq!(me.voices(), 7);
        assert!(!me.restore(&[f32::NAN; 11]));
        assert!(!me.restore(&[]));
    }
}
