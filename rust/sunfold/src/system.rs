//! Prescribed Kepler orbits. All navigation, gravity and rendering sample
//! the same clock, including predictions made while the map is open.
use crate::space::COUNT;
use glam::{dvec3, DVec3, Vec3};
use marble_csg::{
    scenes::rotation_mat2, Axis, Fold, Mat2Value, Object, ScalarValue::Const, Vec3Value,
};

pub const SUN: usize = COUNT;
pub const BODIES: usize = COUNT + 1;
pub const MU: [f64; BODIES] = [1.32, 2.044, 0.62, 1.65, 6.50];
pub const RADIUS: [f64; BODIES] = [4.5, 4.5, 4.5, 4.5, 6.0];
pub const NAMES: [&str; BODIES] = ["The Choir", "Bloom Sea", "Blue Lace", "Amber Vault", "Sun"];

// Semi-major axis, eccentricity, inclination and mean anomaly at launch.
// The focus is the actual light source, not the centre of the ellipse.
const ELEMENTS: [[f64; 4]; COUNT] = [
    [21., 0.12, -0.22, -0.51],
    [36., 0.075, 0.07, 0.],
    [52., 0.10, 0.13, 2.61],
    [72., 0.072, -0.11, 1.1],
];
#[derive(Clone, Copy, Debug, Default)]
pub struct Body {
    pub p: DVec3,
    pub v: DVec3,
}
pub type System = [Body; BODIES];

pub fn body(i: usize, time: f64) -> Body {
    if i == SUN {
        return Body::default();
    }
    let [a, e, tilt, phase] = ELEMENTS[i];
    let rate = (MU[SUN] / a.powi(3)).sqrt();
    let mean = phase + time * rate;
    let mut u = mean;
    for _ in 0..4 {
        let (s, c) = u.sin_cos();
        u -= (u - e * s - mean) / (1. - e * c);
    }
    let (s, c) = u.sin_cos();
    let minor = dvec3(0., tilt.sin(), tilt.cos()) * (1. - e * e).sqrt();
    Body {
        p: a * ((c - e) * DVec3::X + s * minor),
        v: a * rate / (1. - e * c) * (-s * DVec3::X + c * minor),
    }
}
pub fn system(time: f64) -> System {
    std::array::from_fn(|i| body(i, time))
}
pub fn nearest(p: DVec3, b: &System) -> usize {
    (0..BODIES)
        .min_by(|&i, &j| {
            (p.distance(b[i].p) - RADIUS[i]).total_cmp(&(p.distance(b[j].p) - RADIUS[j]))
        })
        .unwrap()
}
fn ease(t: f64) -> f64 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
pub fn gravity(p: DVec3, b: &System) -> DVec3 {
    // Linear inside the stellar envelope. In particular crossing the
    // centre is safe, with a continuous acceleration on both sides.
    let mut g = -MU[SUN] * p / p.length().max(RADIUS[SUN]).powi(3);
    for i in 0..COUNT {
        let q = p - b[i].p;
        if q.length_squared() >= 100. {
            continue;
        }
        let r = q.length();
        let radial = -q * MU[i] / r.max(2.45).powi(3);
        // Multiply by an envelope only past the orbit insertion radius.
        let local = match i {
            0 => {
                let xz = dvec3(q.x, 0., q.z);
                let ring = xz * (2.15 / (xz.length_squared() + 0.16).sqrt()) - q;
                ring * 0.15 / (0.6 + ring.length_squared()).sqrt()
            }
            3 => -DVec3::Y * (0.175 * q.y / (q.y * q.y + 0.12).sqrt()),
            _ => radial,
        };
        g += local.lerp(radial, ease((r - 3.1) / 1.8)) * (1. - ease((r - 6.0) / 4.0));
    }
    g
}

// Carve a central chamber, six open axial routes, and successively
// smaller branching passages through a ball. A single CSG tree drives
// collision and the generated GPU distance function.
pub fn star() -> Object {
    let cylinder = |r| Object::Cylinder { radius: Const(r) };
    let sphere = |r| Object::Sphere { radius: Const(r) };
    let mut cuts = Object::Union(Box::new(sphere(2.65)), Box::new(cylinder(0.82)));
    let mut folds = Vec::new();
    for level in 0..4 {
        let half = if level == 0 { 2.35 } else { 1.25 };
        folds.extend([
            Fold::SmoothAbs {
                local: Const(0.11),
                world: Const(0.012),
            },
            Fold::Rotate {
                axis: Axis::Y,
                mat: Mat2Value::Const(rotation_mat2(if level == 0 { 0.0 } else { 0.42 })),
            },
            Fold::ScaleTranslate {
                scale: Const(if level == 0 { 1. } else { 2. }),
                shift: Vec3Value::Const(Vec3::new(-half, 0., -half)),
            },
        ]);
        let veins = Object::Fractal {
            fold: Fold::Series(folds.clone()),
            base: Box::new(cylinder(1.04)),
        };
        cuts = Object::Union(Box::new(cuts), Box::new(veins));
    }
    // Sort into the sector nearest the Y axis. Pull the largest
    // coordinate into Y, leaving the other two for the passage field.
    let holes = Object::Fractal {
        fold: Fold::Series(vec![
            Fold::Abs,
            Fold::Menger,
            Fold::Rotate {
                axis: Axis::Z,
                mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
            },
        ]),
        base: Box::new(cuts),
    };
    Object::Offset {
        base: Box::new(Object::Difference(Box::new(sphere(5.945)), Box::new(holes))),
        offset: Const(0.055),
    }
}
