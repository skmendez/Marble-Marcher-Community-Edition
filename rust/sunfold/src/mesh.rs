//! One static triangle buffer per course, ordered by bay so the visible
//! section is a single draw. Position is in metres, material is a WGSL tag.
//! Only the marble, shards and ambient particles change between frames.
use crate::course::{sponge, Track};
use crate::race::{Race, RADIUS};
use glam::{vec3, Quat, Vec3};
use std::f32::consts::{PI, TAU};

const DECK: f32 = 0.;
const WALL: f32 = 1.;
const GOLD: f32 = 2.;
const LAMP: f32 = 3.;
const STONE: f32 = 4.;
const IVORY: f32 = 5.;
const EMBER: f32 = 6.;
const MARBLE: f32 = 7.;
const GEM: f32 = 8.;
const FLAG: f32 = 9.;
const LEAF: f32 = 10.;
const SPARK: f32 = 11.;
const GHOST: f32 = 12.;

#[derive(Default)]
pub struct Mesh {
    // xyz, normal, material, varying
    pub data: Vec<[f32; 8]>,
    pub starts: Vec<u32>,
}

fn noise(seed: i32) -> f32 {
    let n = (seed as u32).wrapping_mul(0x9E3779B9);
    (n ^ (n >> 16)).wrapping_mul(0x85ebca6b) as f32 / u32::MAX as f32
}

fn vertex(p: Vec3, n: Vec3, m: f32, t: f32) -> [f32; 8] {
    [p.x, p.y, p.z, n.x, n.y, n.z, m, t]
}

impl Mesh {
    fn quad(&mut self, p: [Vec3; 4], n: Vec3, m: f32, t: f32) {
        let [a, b, c, d] = p.map(|v| vertex(v, n, m, t));
        self.data.extend([a, b, c, a, c, d]);
    }
    fn face(&mut self, p: Vec3, u: Vec3, v: Vec3, n: Vec3, m: f32, t: f32) {
        self.quad([p - u - v, p + u - v, p + u + v, p - u + v], n, m, t);
    }
    fn block(&mut self, p: Vec3, w: f32, h: f32, d: f32, m: f32) {
        let s = vec3(w, h, d) * 0.5;
        for (u, v, n) in [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::Z, Vec3::X, Vec3::Y),
        ] {
            for sign in [-1., 1.] {
                self.face(p + s * n * sign, s * u, s * v, n * sign, m, 0.);
            }
        }
    }
    fn ring(&mut self, p: Vec3, r: f32, w: f32, m: f32, turn: f32) {
        let q = Quat::from_rotation_y(turn);
        let count = if r < 1. { 32 } else { 80 };
        let point = |i| q * vec3(f32::cos(i), f32::sin(i), 0.);
        for i in 0..count {
            let a = point(i as f32 * TAU / count as f32);
            let b = point((i + 1) as f32 * TAU / count as f32);
            self.quad(
                [p + a * (r - w), p + b * (r - w), p + b * r, p + a * r],
                q * Vec3::NEG_Z,
                m,
                i as f32,
            );
            let d = q * Vec3::Z * w;
            self.quad(
                [
                    p + a * (r - w),
                    p + b * (r - w),
                    p + b * (r - w) + d,
                    p + a * (r - w) + d,
                ],
                -(a + b) * 0.5,
                m,
                0.,
            );
        }
    }

    fn deck(&mut self, track: &Track, start: i32) {
        for z in start..start + 9 {
            let mut first = -4;
            for x in -4..=4 {
                if !track.solid(x, z) {
                    first = x + 1;
                    continue;
                }
                let p = vec3(x as f32, 0., z as f32 + 0.5);
                if !track.solid(x + 1, z) {
                    let center = vec3((first + x) as f32 * 0.5, 0., p.z);
                    self.face(
                        center,
                        Vec3::X * ((x - first + 1) as f32 * 0.5),
                        Vec3::Z * 0.5,
                        Vec3::Y,
                        DECK,
                        0.,
                    );
                }
                for (dx, dz) in [(-1, 0), (1, 0), (0, 1), (0, -1)] {
                    if track.solid(x + dx, z + dz) {
                        continue;
                    }
                    let n = vec3(dx as f32, 0., dz as f32);
                    let along = n.cross(Vec3::Y) * 0.5;
                    let edge = p + n * 0.5;
                    let color = if dz == 1 { EMBER } else { LAMP };
                    self.face(edge - Vec3::Y * 0.65, along, Vec3::Y * 0.65, n, WALL, 0.);
                    self.face(
                        edge - n * 0.09 + Vec3::Y * 0.006,
                        along,
                        n * 0.09,
                        Vec3::Y,
                        GOLD,
                        0.,
                    );
                    self.face(
                        edge - n * 0.21 + Vec3::Y * 0.01,
                        along,
                        n * 0.035,
                        Vec3::Y,
                        color,
                        0.,
                    );
                    self.face(
                        edge + n * 0.008 - Vec3::Y * 0.21,
                        along,
                        Vec3::Y * 0.055,
                        n,
                        color,
                        0.,
                    );
                }
            }
            if track.jump_lip(z) {
                for x in [-3., 0., 3.] {
                    for i in 0..2 {
                        for s in [-1., 1.] {
                            let p = vec3(x + s * 0.43, 0.015, z as f32 - i as f32 * 0.7);
                            self.face(
                                p,
                                vec3(s * 0.43, 0., -0.42),
                                Vec3::Z * 0.14,
                                Vec3::Y,
                                EMBER,
                                0.,
                            );
                        }
                    }
                }
            }
        }
    }

    fn tower() -> Self {
        let mut mesh = Self::default();
        let solid = sponge();
        for (face, u, v) in [
            (Vec3::X, Vec3::Y, Vec3::Z),
            (Vec3::NEG_X, Vec3::Y, Vec3::Z),
            (Vec3::Y, Vec3::Z, Vec3::X),
            (Vec3::NEG_Y, Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::X, Vec3::Y),
        ] {
            for layer in -4..=4 {
                let at = |x: usize, y: usize| {
                    face * layer as f32 + u * (x as f32 - 4.) + v * (y as f32 - 4.)
                };
                let occupied = |p: Vec3| solid(p.x as i32, p.y as i32, p.z as i32);
                let mut rows = [0u16; 9];
                for (y, row) in rows.iter_mut().enumerate() {
                    for x in 0..9 {
                        let p = at(x, y);
                        if occupied(p) && !occupied(p + face) {
                            *row |= 1 << x;
                        }
                    }
                }
                // Greedily merge adjacent coplanar faces. Each bit is
                // consumed exactly once, including the inner walls.
                for y in 0..9 {
                    while rows[y] != 0 {
                        let x = rows[y].trailing_zeros();
                        let w = (rows[y] >> x).trailing_ones();
                        let mask = ((1 << w) - 1) << x;
                        let mut h = 0;
                        while y + h < 9 && rows[y + h] & mask == mask {
                            rows[y + h] &= !mask;
                            h += 1;
                        }
                        let a = u * w as f32 * 0.5;
                        let b = v * h as f32 * 0.5;
                        let center = at(x as usize, y) + (face - u - v) * 0.5 + a + b;
                        mesh.face(
                            center,
                            a,
                            b,
                            face,
                            STONE,
                            if layer == 4 { 1. } else { 0.25 },
                        );
                    }
                }
            }
        }
        mesh
    }

    fn scenery(&mut self, i: i32, side: f32, tower: &Mesh, theme: i32) {
        let seed = i * 99 + side as i32 * 41 + theme * 121;
        let z = i as f32 * 9. + 5. + side * 2.;
        // Distant terraced skyline.
        for j in 0..2 {
            let x = (29. + noise(seed + j) * 58.) * side;
            let h = noise(seed + j + 3) * 21. - 6.;
            let w = 4. + noise(seed - j - 4) * 9.;
            self.block(vec3(x, h - 25., z), w, 50., w, STONE);
            self.block(vec3(x, h + 1., z), w * 0.68, 2., w * 0.68, IVORY);
        }
        if i % 3 == 1 {
            let h = if i == 1 {
                if side < 0. {
                    7.
                } else {
                    9.
                }
            } else {
                noise(seed + 7) * 12. + 2.
            };
            let scale = 0.78 + noise(seed + 6) * 0.45;
            let p = vec3(
                side * (9.0 + 4.5 * scale + noise(seed - 1) * 3.),
                h - 4.5 * scale,
                z,
            );
            for v in &tower.data {
                // Both the title and chase cameras stay inside the course.
                if v[3] * side > 0. {
                    continue;
                }
                let mut v = *v;
                for k in 0..3 {
                    v[k] = p[k] + v[k] * scale;
                }
                self.data.push(v);
            }
            let w = scale * 9.;
            self.block(vec3(p.x, h - w - 12., z), w - 0.3, 24., w - 0.3, STONE);
            for base in [h, h - w] {
                self.block(vec3(p.x, base, z), w + 0.32, 0.22, w + 0.32, GOLD);
                self.block(vec3(p.x, base + 0.25, z), w + 0.5, 0.28, w + 0.5, IVORY);
            }
            self.block(vec3(p.x, h + 1., z), w * 0.67, 1.3, w * 0.67, STONE);
            self.block(vec3(p.x, h + 1.7, z), w * 0.7, 0.15, w * 0.7, GOLD);
            self.block(vec3(p.x, h + 2.6, z), w * 0.35, 1.8, w * 0.35, IVORY);
            self.block(vec3(p.x, h + 5., z), 0.14, 6., 0.14, GOLD);
            self.octa(vec3(p.x, h + 8., z), vec3(0.45, 1.4, 0.45), 0., LAMP);
            // Long silk banners hanging from the cornice.
            for off in [-0.32, 0.32] {
                let top = vec3(p.x + w * off, h + 0.2, z - w * 0.5 - 0.36);
                for k in 0..12 {
                    let a = k as f32 / 12.;
                    let b = (k + 1) as f32 / 12.;
                    let point = |s: f32, l: f32| {
                        vertex(
                            top + vec3(s * 0.65, -w * l * 0.68, 0.),
                            Vec3::NEG_Z,
                            FLAG,
                            l,
                        )
                    };
                    self.data.extend([
                        point(-1., a),
                        point(1., a),
                        point(1., b),
                        point(1., b),
                        point(-1., b),
                        point(-1., a),
                    ]);
                }
            }
        } else {
            let x = side * (8. + noise(seed + 2) * 12.);
            let h = noise(seed + 1) * 6. - 3.;
            self.block(vec3(x, h - 10., z), 3., 20., 3., STONE);
            self.block(vec3(x, h, z), 3.3, 0.4, 3.3, IVORY);
            self.block(vec3(x, h - 0.35, z), 3.1, 0.22, 3.1, GOLD);
            // Coral cypresses.
            for k in 0..3 {
                let p = vec3(x + k as f32 - 1., h, z + noise(seed + k) - 0.5);
                let height = 1.2 + noise(seed + k + 8) * 2.;
                self.block(p + Vec3::Y * 0.6, 0.14, 1.2, 0.14, WALL);
                self.octa(
                    p + Vec3::Y * (0.6 + height),
                    vec3(0.65, height, 0.65),
                    k as f32,
                    LEAF,
                );
            }
        }
        if i % 2 == 0 {
            let p = vec3(5.18 * side, 0., z);
            self.block(p - Vec3::Y * 3., 0.65, 9., 0.65, STONE);
            self.block(p + Vec3::Y * 1.5, 0.77, 0.13, 0.77, GOLD);
            self.octa(p + Vec3::Y * 2.05, vec3(0.21, 0.48, 0.21), 0., LAMP);
        }
    }
    fn octa(&mut self, p: Vec3, r: Vec3, angle: f32, m: f32) {
        let point = |a: f32| vec3(a.cos(), 0., a.sin()) * r;
        for i in 0..4 {
            let a = point(angle + i as f32 * PI * 0.5);
            let b = point(angle + (i + 1) as f32 * PI * 0.5);
            for sign in [-1., 1.] {
                let c = Vec3::Y * r.y * sign;
                let n = (c - a).cross(b - a).normalize() * sign;
                self.data.extend([a, b, c].map(|v| vertex(p + v, n, m, 0.)));
            }
        }
    }
    pub fn world(race: &Race) -> Self {
        let mut mesh = Self::default();
        let template = Self::tower();
        let track = &race.track;
        for i in 0..track.design.route.len() as i32 + 8 {
            mesh.starts.push(mesh.data.len() as u32);
            mesh.deck(track, i * 9);
            for side in [-1., 1.] {
                mesh.scenery(i, side, &template, race.index as i32);
            }
            let z = i as f32 * 9. + 4.5;
            if track.gates.contains(&z) || z == track.finish {
                let p = vec3(0., 0., z);
                mesh.ring(p, 5.72, 0.49, IVORY, 0.);
                mesh.ring(p - Vec3::Z * 0.02, 5.53, 0.1, GOLD, 0.);
                let end = z == track.finish;
                mesh.ring(p, 5.18, 0.16, if end { EMBER } else { LAMP }, 0.);
                if end {
                    mesh.ring(p, 6.12, 0.15, GOLD, 0.);
                    for j in 0..19 {
                        let a = j as f32 * PI / 18.;
                        let d = vec3(a.cos(), a.sin(), 0.);
                        mesh.octa(p + d * 6.8, vec3(0.3, 0.48, 0.3), 0., EMBER);
                    }
                }
                mesh.face(
                    p + Vec3::Y * 0.02,
                    Vec3::X * 4.5,
                    Vec3::Z * 0.17,
                    Vec3::Y,
                    if end { EMBER } else { LAMP },
                    0.,
                );
            }
        }
        mesh.starts.push(mesh.data.len() as u32);
        mesh
    }
    pub fn visible(&self, z: f32) -> std::ops::Range<u32> {
        let bay = (z / 9.) as usize;
        self.starts[bay.saturating_sub(1)]..self.starts[(bay + 12).min(self.starts.len() - 1)]
    }
    pub fn dynamic(&mut self, race: &Race, time: f32) {
        self.data.clear();
        // Sphere normals and stripe coordinates are in different spaces.
        let mut last = [[0.; 8]; 33];
        let inv = race.spin.inverse();
        for j in 0..=18 {
            let lat = (j as f32 / 18. - 0.5) * PI;
            let mut left = [0.; 8];
            let mut prev = [0.; 8];
            for i in 0..=32 {
                let a = i as f32 * TAU / 32.;
                let n = vec3(a.cos() * lat.cos(), lat.sin(), a.sin() * lat.cos());
                let v = vertex(race.pos + n * RADIUS, n, MARBLE, (inv * n).y);
                if j != 0 && i != 0 {
                    self.data.extend([prev, last[i], v, prev, v, left]);
                }
                prev = last[i];
                last[i] = v;
                left = v;
            }
        }
        if let Some(p) = race.ghost() {
            if p.distance_squared(race.pos) > 1.1
                && p.z > race.pos.z - 0.8
                && p.z < race.pos.z + 50.
            {
                self.ring(p, RADIUS, 0.07, GHOST, 0.);
                self.ring(p, RADIUS, 0.045, GHOST, time * 3.);
                self.octa(p, Vec3::splat(0.15), time * 2., GHOST);
            }
        }
        for (i, p) in race.track.shards.iter().enumerate() {
            if race.shards & (1 << i) != 0 || p.z < race.pos.z || p.z > race.pos.z + 67. {
                continue;
            }
            let pos = *p + Vec3::Y * (time * 3. + i as f32).sin() * 0.13;
            self.octa(pos, vec3(0.49, 0.79, 0.49), time * 2., GEM);
            self.ring(pos, 0.94, 0.042, EMBER, (time * 1.6).sin() * 0.45);
        }
        for i in 0..100 {
            let s = i as f32;
            let p = vec3(
                noise(i + 1) * 34. - 17. + (time + s).sin() * 0.8,
                (noise(i + 55) * 15. + time * 0.4) % 15. - 2.,
                (noise(i + 221) * 42. - race.pos.z).rem_euclid(42.) + race.pos.z - 4.,
            );
            let size = 0.012 + noise(i - 88) * 0.038;
            self.face(
                p,
                Vec3::X * size,
                Vec3::Y * size * 1.6,
                Vec3::NEG_Z,
                SPARK,
                0.,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn finite_geometry_and_bounded_draws() {
        let race = Race::new(5);
        let scene = Mesh::world(&race);
        assert!(scene.data.iter().flatten().all(|v| v.is_finite()));
        assert!(scene.visible(0.).len() < 200_000);
        assert!(scene.visible(race.track.finish).end <= scene.data.len() as u32);
        let mut frame = Mesh::default();
        frame.dynamic(&race, 0.);
        assert!(frame.data.len() < 12_000);
    }
}
