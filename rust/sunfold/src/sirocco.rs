//! Large Sirocco. Dunes keep their local wavelength as the horizon recedes.
use glam::{vec3, Vec3};
use marble_csg::{
    scenes::rotation_mat2, Axis, Fold, Mat2Value, Object, ScalarValue::Const, Vec3Value,
};

pub const RADIUS: f64 = 45.;
pub const BOUND: f64 = 46.8;
pub const CENTRE: Vec3 = Vec3::new(0., 45., 0.);

pub fn dunes(p: Vec3, phase: f32) -> f32 {
    let r = p.length();
    // At low altitude use the same surface coordinates as wind ripples.
    let q = p * (RADIUS as f32 / r.max(44.));
    let swell = 0.20 * (q.z * 0.51 + q.x * 0.22).sin() + 0.12 * (q.x * 0.64 - q.y * 0.28).sin();
    let height = 0.83 * (marble_csg::dunes::height(q, phase) - 0.17) + swell;
    (r - RADIUS as f32 - height) * 0.63
}

fn union(a: Object, b: Object) -> Object {
    Object::Union(Box::new(a), Box::new(b))
}
fn fold(ops: Vec<Fold>, base: Object) -> Object {
    Object::Fractal {
        fold: Fold::Series(ops),
        base: Box::new(base),
    }
}
fn shift(p: Vec3) -> Fold {
    Fold::ScaleTranslate {
        scale: Const(1.),
        shift: Vec3Value::Const(-p),
    }
}
fn mirror(axis: Vec3) -> Fold {
    Fold::Plane {
        normal: Vec3Value::Const(axis),
        offset: Const(0.),
    }
}

// The temple is folded about the processional axis. One rounded stone
// profile repeats at successively smaller scales in the two wings.
pub fn pieces() -> (Object, Object) {
    let stone = |p, half: Vec3, bevel: f32| {
        fold(
            vec![shift(p)],
            Object::Offset {
                base: Box::new(Object::Cuboid {
                    half_extent: Vec3Value::Const(half - Vec3::splat(bevel)),
                }),
                offset: Const(bevel),
            },
        )
    };
    let wheel = |r, w| {
        fold(
            vec![Fold::Rotate {
                axis: Axis::X,
                mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
            }],
            Object::Torus {
                major: Const(r),
                minor: Const(w),
            },
        )
    };
    // A round sun door cut through a massive limestone slab. Raised
    // beads catch the light along the lip.
    let ring =
        |r: f32, w: f32, z: f32| fold(vec![mirror(Vec3::Z), shift(Vec3::Z * z)], wheel(r, w));
    let face = stone(Vec3::ZERO, vec3(0.635, 0.635, 0.082), 0.032);
    let bore = fold(
        vec![Fold::Rotate {
            axis: Axis::X,
            mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
        }],
        Object::Cylinder {
            radius: Const(0.451),
        },
    );
    let face = Object::Difference(Box::new(face), Box::new(bore));
    // Fold a single slot around the oculus. Each bisector halves
    // the previous wedge, leaving 32 open clerestory windows.
    let mut rose = vec![mirror(Vec3::Y)];
    for n in 1..=5 {
        let (sn, cs) = (std::f32::consts::PI / (1 << n) as f32).sin_cos();
        rose.push(mirror(vec3(sn, -cs, 0.)));
    }
    let slot = fold(
        rose,
        stone(vec3(0.557, 0., 0.), vec3(0.038, 0.027, 0.12), 0.015),
    );
    let face = Object::Difference(Box::new(face), Box::new(slot));
    let portal = union(
        face,
        union(ring(0.466, 0.022, 0.087), ring(0.499, 0.008, 0.084)),
    );
    let portal = union(portal, ring(0.608, 0.009, 0.084));
    let fluting = fold(
        vec![mirror(Vec3::X), shift(Vec3::X * 0.686), mirror(Vec3::Z)],
        union(
            stone(vec3(0., -0.18, 0.06), vec3(0.067, 0.94, 0.077), 0.012),
            stone(vec3(0., -0.21, 0.135), vec3(0.026, 0.85, 0.017), 0.009),
        ),
    );
    let crown = fold(
        vec![mirror(Vec3::X)],
        union(
            stone(vec3(0.685, 0.792, 0.), vec3(0.048, 0.045, 0.10), 0.009),
            stone(vec3(0.685, 0.865, 0.), vec3(0.022, 0.050, 0.057), 0.006),
        ),
    );
    let gate = union(portal, union(fluting, crown));
    // Four pairs of tapering guide stones create a foreground rhythm.
    let posts = fold(
        vec![
            mirror(Vec3::X),
            shift(vec3(0.42, 0., 1.22)),
            mirror(Vec3::Z),
            shift(Vec3::Z * 0.52),
            mirror(Vec3::Z),
            shift(Vec3::Z * 0.26),
        ],
        union(
            stone(vec3(0., -0.04, 0.), vec3(0.048, 0.51, 0.048), 0.009),
            stone(vec3(0., 0.49, 0.), vec3(0.035, 0.039, 0.035), 0.006),
        ),
    );
    (gate, posts)
}

pub fn temple() -> Object {
    let (gate, posts) = pieces();
    let wing = || {
        vec![
            mirror(Vec3::X),
            shift(vec3(1.235, -0.305, 0.18)),
            Fold::ScaleTranslate {
                scale: Const(1.92),
                shift: Vec3Value::Const(Vec3::ZERO),
            },
        ]
    };
    let wings = fold(wing(), union(gate.clone(), fold(wing(), gate.clone())));
    let main = fold(vec![shift(Vec3::Y * 0.595)], union(gate, wings));
    union(main, posts)
}
