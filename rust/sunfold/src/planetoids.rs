//! Galleries of flight bodies. Distances, shadows and rolling
//! all come from these trees. No texture or mesh proxies.
mod voyage;
use glam::{dvec3, vec3, DVec3, Vec3};
use marble_csg::{
    scenes::rotation_mat2, Axis, Fold, IntValue, Mat2Value, Object, ScalarValue::Const, Vec3Value,
};
use std::f32::consts::FRAC_PI_2;

// Slot 13 is the disabled atlas excavation radius in flight. The
// surface trees leave this slot free, so it can select the tree.
#[cfg(any(test, target_arch = "wasm32"))]
pub const TREE_SLOT: usize = 13;
pub const SAND: usize = 1;
pub const NAMES: [&str; 4] = ["Tide Lock", "Rose Engine", "Echo Peel", "Lava Organ"];

#[derive(Clone, Copy, PartialEq, Default)]
pub enum Gallery {
    #[default]
    Off,
    Planetoids,
    Relief,
    Voyage(usize),
    Sand,
    Sirocco,
    Crossing,
    Drive,
}

impl Gallery {
    pub fn flight_body(self, i: usize, handles: &marble_csg::scenes::ClassicHandles) -> Object {
        if self == Self::Drive && i == SAND {
            return crate::practice::track();
        }
        if matches!(self, Self::Crossing | Self::Sirocco) && i == SAND {
            return crate::sirocco::temple();
        }
        if self == Self::Sand && i == SAND {
            // The dunes use the classic scale slot for wind phase.
            return fold(
                vec![Fold::Dunes {
                    phase: marble_csg::ScalarValue::Param(handles.scale),
                }],
                ball(marble_csg::dunes::SEED),
            );
        }
        self.body(i, IntValue::Param(handles.iters))
    }
    pub fn name(self, i: usize) -> &'static str {
        if matches!(self, Self::Drive | Self::Crossing | Self::Sirocco) && i == SAND {
            return "Sirocco";
        }
        if self == Self::Sand && i == SAND {
            return "Sirocco";
        }
        if let Self::Voyage(system) = self {
            return voyage::NAMES[4 * system + i];
        }
        if self == Self::Relief {
            ["Cloud Pearls", "Salt Steps", "Crown Coral", "Silk Tide"][i]
        } else {
            NAMES[i]
        }
    }

    pub fn body(self, i: usize, levels: IntValue) -> Object {
        if let Self::Voyage(system) = self {
            return voyage::body(4 * system + i);
        }
        if self != Self::Relief {
            return body(i);
        }
        use marble_csg::relief::{Relief::*, RADIUS};
        let profile = [Blister, Stair, Stamp, Curl][i];
        let mut folds = match i {
            0 | 2 => vec![icosahedral()],
            _ => vec![Fold::Abs, Fold::Menger, rotate(Axis::Y, FRAC_PI_2)],
        };
        folds.push(Fold::Relief { profile, levels });
        fold(folds, ball(RADIUS))
    }

    pub fn pose(self, i: usize) -> (DVec3, f64, DVec3, DVec3) {
        if self == Self::Sand && i == SAND {
            let ray = dvec3(-0.423201, 0.494906, 0.758926).normalize();
            return (ray, 9.25, ray, DVec3::Y);
        }
        if let Self::Voyage(system) = self {
            return voyage::pose(4 * system + i);
        }
        if self != Self::Relief {
            return pose(i);
        }
        let ray = [
            dvec3(-0.1634403, 0.0403823, 0.9857264),
            dvec3(-0.715287, 0.47178912, 0.51553809),
            dvec3(0.907899, 0.3688889, -0.199099),
            dvec3(-0.8764412, 0.3164281, -0.3629382),
        ][i];
        (ray, 7.95, ray, DVec3::Y)
    }
}

fn ball(r: f32) -> Object {
    Object::Sphere { radius: Const(r) }
}
fn pipe(r: f32) -> Object {
    Object::Cylinder { radius: Const(r) }
}
fn fold(folds: Vec<Fold>, base: Object) -> Object {
    Object::Fractal {
        fold: Fold::Series(folds),
        base: Box::new(base),
    }
}
fn union(a: Object, b: Object) -> Object {
    Object::Union(Box::new(a), Box::new(b))
}
fn cut(a: Object, b: Object) -> Object {
    Object::Difference(Box::new(a), Box::new(b))
}
fn clip(a: Object, b: Object) -> Object {
    Object::Intersect(Box::new(a), Box::new(b))
}
fn scale(s: f32, delta: Vec3) -> Fold {
    Fold::ScaleTranslate {
        scale: Const(s),
        shift: Vec3Value::Const(delta),
    }
}
fn rotate(axis: Axis, angle: f32) -> Fold {
    Fold::Rotate {
        axis,
        mat: Mat2Value::Const(rotation_mat2(angle)),
    }
}
fn mirror(n: Vec3) -> Fold {
    Fold::Plane {
        normal: Vec3Value::Const(n.normalize()),
        offset: Const(0.),
    }
}
fn repeat(n: i32, folds: Vec<Fold>) -> Fold {
    Fold::Repeat {
        count: IntValue::Const(n),
        inner: Box::new(Fold::Series(folds)),
    }
}
fn pigment(rgb: Vec3) -> Fold {
    Fold::OrbitMax(Vec3Value::Const(rgb))
}

// A Hopf link. Each meridian has a broad central race and a necklace
// of eight smaller races, each carrying another eight at 1/5 scale.
fn tide_lock() -> Object {
    let sector = Fold::Series(vec![
        Fold::Abs,
        mirror(vec3(1., 0., -1.)),
        mirror(vec3(0.38268343, 0., -0.9238795)),
        pigment(vec3(1.05, 0., 1.4)),
        scale(5., -2.85 * Vec3::X),
    ]);
    let strands = fold(
        vec![sector.clone()],
        union(ball(0.425), fold(vec![sector], ball(0.51))),
    );
    let cable = fold(
        vec![
            Fold::Meridian { major: Const(1.87) },
            pigment(vec3(0.55, 0., 0.82)),
        ],
        union(ball(0.42), strands),
    );
    let hoop = |s| scale(1., Vec3::X * s);
    union(
        fold(vec![hoop(0.935)], cable.clone()),
        fold(vec![hoop(-0.935), rotate(Axis::X, FRAC_PI_2)], cable),
    )
}

// H3 chamber. Five Coxeter passes sort all 120 spherical triangles.
// Put the fivefold vertex on +Y so the rosette can use meridians.
fn icosahedral() -> Fold {
    repeat(
        5,
        vec![
            mirror(Vec3::X),
            mirror(Vec3::Y),
            mirror(vec3(-0.5, -0.809017, 0.309017)),
        ],
    )
}

fn chamber() -> Vec<Fold> {
    vec![
        icosahedral(),
        rotate(Axis::Y, 0.5535744),
        rotate(Axis::X, FRAC_PI_2),
    ]
}

fn rose_engine() -> Object {
    let mut polar = chamber();
    polar.push(pigment(vec3(0.7, 0.17, -0.68)));
    // Two smaller orders of openings face the other chamber vertices.
    let apertures = union(
        pipe(1.16),
        union(
            fold(vec![rotate(Axis::Z, 0.5535744)], pipe(0.38)),
            fold(
                vec![rotate(Axis::Z, 0.5535744), rotate(Axis::X, -0.3648638)],
                pipe(0.68),
            ),
        ),
    );
    let wall = cut(cut(ball(3.43), ball(3.06)), apertures);
    let rose = fold(
        vec![
            scale(1., Vec3::NEG_Y * 3.23),
            Fold::KelvinCap {
                radius: Const(1.32),
            },
            Fold::Meridian { major: Const(1.24) },
            pigment(vec3(1.6, 0., 1.3)),
        ],
        union(
            ball(0.165),
            clip(
                ball(0.45),
                fold(
                    vec![repeat(
                        2,
                        vec![
                            Fold::Abs,
                            mirror(vec3(1., 0., -1.)),
                            scale(3.5, -1.02 * Vec3::X),
                            Fold::KelvinCap {
                                radius: Const(0.89),
                            },
                        ],
                    )],
                    ball(0.55),
                ),
            ),
        ),
    );
    let spokes = clip(
        clip(
            Object::Slab {
                axis: Axis::Z,
                half_depth: Const(0.068),
            },
            cut(ball(3.31), ball(3.16)),
        ),
        cut(pipe(1.37), pipe(0.38)),
    );
    let boss = fold(
        vec![scale(1., -3.23 * Vec3::Y)],
        Object::Torus {
            major: Const(0.4),
            minor: Const(0.12),
        },
    );
    clip(
        fold(polar, union(union(wall, rose), union(spokes, boss))),
        cut(ball(3.98), ball(2.52)),
    )
}

fn echo_peel() -> Object {
    let skins = fold(
        vec![
            Fold::RadialPleat { span: Const(2.45) },
            pigment(Vec3::splat(1.6)),
            Fold::RadialPleat { span: Const(0.91) },
            Fold::RadialPleat { span: Const(0.32) },
        ],
        ball(0.083),
    );
    // Broad scalloped cutaways on six axes reveal the nested pairs.
    let drill = fold(
        vec![Fold::Abs, Fold::Menger, rotate(Axis::Z, -FRAC_PI_2)],
        union(
            pipe(0.48),
            fold(vec![scale(1., -4.52 * Vec3::Y)], ball(2.55)),
        ),
    );
    let pores = fold(
        vec![Fold::Abs, Fold::Menger, rotate(Axis::Z, -FRAC_PI_2 * 0.5)],
        union(
            pipe(0.52),
            fold(vec![scale(1., -4.1 * Vec3::Y)], ball(0.96)),
        ),
    );
    cut(skins, union(drill, pores))
}

fn lava_organ() -> Object {
    let lace = |freq, thick| {
        fold(
            vec![scale(freq, Vec3::ZERO), Fold::GyroidPhase],
            ball(thick),
        )
    };
    let sponge = cut(lace(3.18, 0.225), cut(lace(9.54, 0.265), lace(28.62, 0.18)));
    let disk = Object::Torus {
        major: Const(2.47),
        minor: Const(1.35),
    };
    let floor = Object::Torus {
        major: Const(2.47),
        minor: Const(0.48),
    };
    fold(
        vec![pigment(vec3(0.64, 1.4, 0.39))],
        union(floor, clip(disk, sponge)),
    )
}

pub fn body(i: usize) -> Object {
    let shape = match i {
        0 => tide_lock(),
        1 => rose_engine(),
        2 => echo_peel(),
        3 => lava_organ(),
        _ => unreachable!(),
    };
    clip(shape, ball(4.25))
}

// Wide view, range, radial landing probe and forward landmark.
pub fn pose(i: usize) -> (DVec3, f64, DVec3, DVec3) {
    match i {
        0 => (
            dvec3(-0.49, 0.66, 1.),
            7.1,
            dvec3(-0.935, 0., 2.55),
            DVec3::X,
        ),
        1 => (
            dvec3(-1., 0.38, 0.29),
            8.9,
            dvec3(-0.850651, 0.525731, 0.12),
            dvec3(0.525731, 0.850651, 0.),
        ),
        2 => (
            dvec3(1., 0.45, -0.46),
            8.9,
            dvec3(1., 0.485, -0.41),
            dvec3(0., 0.41, 0.485),
        ),
        _ => (
            dvec3(-0.7, 1.05, -1.),
            7.85,
            dvec3(-0.4, 0.38, -1.),
            DVec3::X,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use marble_csg::Params;
    use std::{hint::black_box, time::Instant};

    fn samples() -> Vec<Vec3> {
        let mut seed = 0x7ab5_174au32;
        let mut f = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed as f32 / u32::MAX as f32 - 0.5) * 8.
        };
        (0..16384).map(|_| vec3(f(), f(), f())).collect()
    }

    #[test]
    fn distances_are_nonexpanding_and_bounded() {
        let points = samples();
        let params = Params::new();
        for i in 0..4 {
            let moon = body(i);
            let d = |p: Vec3| moon.de(p.extend(1.), &params);
            for (j, pair) in points.windows(2).enumerate() {
                let p = pair[0];
                let q = p + pair[1] * [0.0003, 0.01, 0.1, 1.][j % 4];
                assert!(d(p) >= p.length() - 4.25001);
                assert!(
                    (d(p) - d(q)).abs() <= p.distance(q) + 0.00001,
                    "{i} {p} {q}"
                );
            }
        }
    }

    #[test]
    fn solar_field_respects_radius_and_step_bound() {
        let mut star = crate::stellar::star();
        let points = samples();
        for widths in [
            crate::stellar::cycle(71.3),
            crate::stellar::cycle(0.),
            crate::stellar::cycle(1.7),
            crate::stellar::cycle(5.3),
        ] {
            star.set(widths);
            let d = |p: Vec3| star.de(p);
            for (i, pair) in points.windows(2).enumerate() {
                let p = pair[0] * 1.65;
                let q = p + pair[1] * [0.0003, 0.01, 0.1, 1.][i % 4];
                let a = d(p);
                assert!(a >= p.length() - 6.00001);
                assert!((a - d(q)).abs() <= p.distance(q) + 0.00001, "{p} {q}");
            }
        }
    }

    #[test]
    fn reflections_leave_the_rose_and_peel_unchanged() {
        let params = Params::new();
        let rose = body(1);
        let peel = body(2);
        let m = vec3(-0.5, -0.809017, 0.309017).normalize();
        for p in samples() {
            let d = |o: &Object, x: Vec3| o.de(x.extend(1.), &params);
            for axis in [Vec3::X, Vec3::Y, m] {
                assert!(
                    (d(&rose, p) - d(&rose, p - 2. * p.dot(axis) * axis)).abs() < 0.00001,
                    "{p} {axis}"
                );
            }
            assert!((d(&peel, p) - d(&peel, vec3(-p.z, p.x, p.y))).abs() < 0.00001);
        }
    }

    #[test]
    fn relief_shell_symmetry_and_step_bound() {
        let params = Params::new();
        let points = samples();
        for i in 0..4 {
            let moon = Gallery::Relief.body(i, IntValue::Const(9));
            let d = |p: Vec3| moon.de(p.extend(1.), &params);
            let axes = if i % 2 == 0 {
                [Vec3::X, Vec3::Y, vec3(-0.5, -0.809017, 0.309017)]
            } else {
                [
                    Vec3::X,
                    (Vec3::X - Vec3::Y).normalize(),
                    (Vec3::Y - Vec3::Z).normalize(),
                ]
            };
            for (j, pair) in points.windows(2).enumerate() {
                let p = pair[0];
                let q = p + pair[1] * [0.0003, 0.01, 0.1, 1.][j % 4];
                let v = d(p);
                assert!((v - (p.length().max(2.92) - 3.45)).abs() < 0.51);
                assert!((v - d(q)).abs() <= p.distance(q) + 0.00001, "{i} {p} {q}");
                for axis in axes {
                    assert!(
                        (v - d(p - 2. * p.dot(axis) * axis)).abs() < 0.00001,
                        "{i} {p} {axis}"
                    );
                }
            }
        }
    }

    #[test]
    fn relief_changes_geometry_at_every_depth() {
        let params = Params::new();
        let rays: Vec<_> = samples()
            .into_iter()
            .take(256)
            .map(Vec3::normalize)
            .collect();
        for i in 0..4 {
            let mut last = vec![3.45_f32; rays.len()];
            for depth in 1..=9 {
                let moon = Gallery::Relief.body(i, IntValue::Const(depth));
                let mut changed = 0;
                for (prev, &ray) in last.iter_mut().zip(&rays) {
                    // Find a sign change on the ray. This need not be the
                    // outermost crossing when a fold creates an overhang.
                    let (mut a, mut b) = (2.92, 3.98);
                    for _ in 0..22 {
                        let mid = (a + b) * 0.5;
                        if moon.de((ray * mid).extend(1.), &params) > 0. {
                            b = mid;
                        } else {
                            a = mid;
                        }
                    }
                    if (a - *prev).abs() > 0.000002 {
                        changed += 1;
                    }
                    *prev = a;
                }
                println!("{i} depth {depth}: {changed}");
                assert!(changed >= 80, "{i} depth {depth}");
            }
        }
    }

    // Repeatable CPU probe. Use --release --ignored --nocapture.
    #[test]
    #[ignore]
    fn time_planetoids() {
        let points = samples();
        let params = Params::new();
        let probe = |name: &str, eval: &dyn Fn(Vec3) -> f32| {
            let mut times = [0.; 9];
            for time in &mut times {
                let start = Instant::now();
                for _ in 0..8 {
                    for &p in &points {
                        black_box(eval(black_box(p)));
                    }
                }
                *time = start.elapsed().as_secs_f64() * 1e9 / (8 * points.len()) as f64;
            }
            times.sort_by(f64::total_cmp);
            println!("{name}: {:.2} ns", times[4]);
        };
        let star = crate::stellar::star();
        probe("Sun", &|p| star.de(p));
        let sand = fold(
            vec![Fold::Dunes { phase: Const(0.17) }],
            ball(marble_csg::dunes::SEED),
        );
        probe("Sirocco", &|p| {
            sand.de((p.normalize_or_zero() * 4.).extend(1.), &params)
        });
        for (i, name) in NAMES.iter().enumerate() {
            let moon = body(i);
            probe(name, &|p| moon.de(p.extend(1.), &params));
        }
        for i in 0..4 {
            let moon = Gallery::Relief.body(i, IntValue::Const(9));
            probe(Gallery::Relief.name(i), &|p| moon.de(p.extend(1.), &params));
        }
        for (id, name) in voyage::NAMES.iter().enumerate() {
            let moon = voyage::body(id);
            probe(name, &|p| moon.de(p.extend(1.), &params));
        }
        for f in [
            Fold::Meridian { major: Const(1.87) },
            Fold::RadialPleat { span: Const(2.45) },
            Fold::KelvinCap {
                radius: Const(1.32),
            },
            Fold::GyroidPhase,
            Fold::Series(chamber()),
        ] {
            probe(&format!("{f:?}"), &|p| {
                let mut v = p.extend(1.);
                f.fold(&mut v, &params);
                black_box(v).x
            });
        }
    }
}
