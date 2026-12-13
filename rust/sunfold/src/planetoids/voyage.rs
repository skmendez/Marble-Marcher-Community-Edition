//! Three systems of four bodies, compiled independently. Only the small
//! spatial transforms live in marble-csg. These are ordinary Object trees.
use super::*;
use glam::{vec2, DMat3, DVec4};
use marble_csg::charts::Chart;
use std::f32::consts::{PI, TAU};

pub(super) const NAMES: [&str; 12] = [
    "Arborium",
    "Honeycomb Moon",
    "Inversion Bloom",
    "Nautilus",
    "Rose Mail",
    "Cathedral Engine",
    "Snow Court",
    "Twin Star",
    "Helix Run",
    "The Orrery",
    "Jasper Tide",
    "P Vault",
];

fn place(at: Vec3, o: Object) -> Object {
    fold(vec![scale(1., -at)], o)
}
fn hoop(r: f32, t: f32) -> Object {
    Object::Torus {
        major: Const(r),
        minor: Const(t),
    }
}
fn skin(o: Object, t: f32) -> Object {
    Object::Onion {
        base: Box::new(o),
        thickness: Const(t),
    }
}
fn extrude(e: Vec3) -> Fold {
    Fold::Extrude {
        extent: Vec3Value::Const(e),
    }
}
fn combine(objects: impl IntoIterator<Item = Object>) -> Object {
    objects.into_iter().reduce(union).unwrap()
}
fn slab(axis: Axis, h: f32) -> Object {
    Object::Slab {
        axis,
        half_depth: Const(h),
    }
}

pub(super) fn body(id: usize) -> Object {
    let shape = match id {
        0 => arborium(),
        1 => honeycomb(),
        2 => bloom(),
        3 => nautilus(),
        4 => mail(),
        5 => cathedral(),
        6 => snow(),
        7 => twin(),
        8 => helix(),
        9 => orrery(),
        10 => fold(
            vec![Fold::Chart(Chart::Tides), scale(1., Vec3::X * 2.)],
            ball(2.),
        ),
        11 => vault(),
        _ => unreachable!(),
    };
    clip(shape, ball(4.22))
}

fn arborium() -> Object {
    // Preserve the trunk at every fork. Recenter the next transverse
    // loop on a diagonal point of the previous track.
    let step = Fold::Series(vec![
        Fold::Abs,
        scale(1.91, vec3(-2.81, 0., -2.81)),
        rotate(Axis::Y, PI / 4.),
        rotate(Axis::X, PI / 2.),
    ]);
    hoop(2.08, 0.24).accumulate(std::iter::repeat(step).take(4))
}

// An oriented circle on the unit sphere is the plane n dot p = h.
// Normalize its Minkowski norm to 1 so Descartes reflection is linear.
fn circle(axis: DVec3, angle: f64) -> DVec4 {
    axis.extend(angle.cos()) / angle.sin()
}
fn honeycomb() -> Object {
    let [a, b, c] = vertices();
    let (a, b, c) = (a.as_dvec3(), b.as_dvec3(), c.as_dvec3());
    let sides = dvec3(b.dot(c).acos(), c.dot(a).acos(), a.dot(b).acos());
    let radii = DVec3::splat(sides.element_sum() * 0.5) - sides;
    let roots = [circle(a, radii.x), circle(b, radii.y), circle(c, radii.z)];
    let basis = DMat3::from_cols(a, b, c).transpose().inverse();
    let mut lo = 0.;
    let mut hi = radii.min_element();
    let mut axis = DVec3::ZERO;
    for _ in 0..40 {
        let r = (lo + hi) * 0.5;
        axis = basis
            * dvec3(
                (r + radii.x).cos(),
                (r + radii.y).cos(),
                (r + radii.z).cos(),
            );
        if axis.length_squared() > 1. {
            lo = r;
        } else {
            hi = r;
        }
    }
    let middle = circle(axis.normalize(), lo);
    let mut holes = roots.to_vec();
    holes.push(middle);
    for j in 0..3 {
        let u = roots[(j + 1) % 3];
        let v = roots[(j + 2) % 3];
        let next = 2. * (u + v + middle) - roots[j];
        holes.push(next);
        holes.push(2. * (u + v + next) - middle);
    }
    let shell = skin(ball(3.43), 0.070);
    let cutters = combine(holes.into_iter().map(|h| {
        let axis = h.truncate().normalize().as_vec3();
        let angle = (1. / h.w).atan() as f32 * 0.86;
        place(axis * (3.43 / angle.cos()), ball(3.43 * angle.tan()))
    }));
    fold(vec![icosahedral()], cut(shell, cutters))
}

fn vertices() -> [Vec3; 3] {
    [
        Vec3::Z,
        vec3(0.309017, 0., 0.5).normalize(),
        vec3(0., 0.309017, 0.809017).normalize(),
    ]
}

fn bloom() -> Object {
    // A cap at each octahedral site. Inversion exchanges the outside
    // and inside of each bud before the next row of buds is planted.
    let mut buds = ball(0.51);
    for power in [1.94, 1.66, 1.85, 1.55, 1.92] {
        let next = fold(
            vec![
                Fold::Abs,
                Fold::Menger,
                scale(3.18, vec3(-2.77, -0.94, -0.31)),
                rotate(Axis::Y, 0.68),
            ],
            buds,
        );
        let petals = fold(
            vec![Fold::PowerInversion {
                radius: Const(0.82),
                exponent: Const(power),
            }],
            next,
        );
        buds = clip(union(ball(0.55), petals), ball(1.24));
    }
    let patch = fold(
        vec![
            Fold::Abs,
            Fold::Menger,
            scale(1., vec3(-2.73, -1.05, -0.51)),
        ],
        buds,
    );
    union(ball(2.87), patch)
}

fn nautilus() -> Object {
    // Conjugate a contracting rotation by z -> z/(1+kz). The image of
    // each ball is another ball. Evaluate those images once at build time.
    let k = 0.075;
    let mut centre = vec2(2.74, 0.);
    let mut size = 1.;
    let turn = glam::Mat2::from_angle(0.50);
    let cells = combine((0..32).map(|i| {
        let delta = centre.length_squared() - size * size;
        let den = 1. + 2. * k * centre.x + k * k * delta;
        let w = (centre + vec2(k * delta, 0.)) / den;
        let r = size / den;
        centre = turn * centre * 0.926;
        size *= 0.926;
        let anchor = vec3(w.x + 0.12, 0., w.y - 0.18);
        let cell = if i == 0 {
            skin(ball(r), 0.092)
        } else {
            ball(r)
        };
        // A second contracting rotation sprouts a smaller spiral in
        // a transverse plane on each of the large chambers.
        if !(1..=8).contains(&i) {
            return place(anchor, cell);
        }
        let radial = vec3(w.x, 0., w.y).normalize();
        let out = vec3(-radial.z, 0., radial.x);
        let crest = anchor + r * (radial * 1.14 + Vec3::Y * 0.57);
        let mut v = vec2(-0.04, -0.45);
        let twist = glam::Mat2::from_angle(0.79);
        let curls = combine((0..7).map(|_| {
            let bud = place(
                crest + r * (out * v.x + radial * v.y),
                ball(v.length() * r * 0.64),
            );
            v = twist * v * 0.84;
            bud
        }));
        union(place(anchor, cell), curls)
    }));
    cut(cells, place(vec3(2.41, 0.69, -0.18), ball(0.53)))
}

fn mail() -> Object {
    // A wheel of six overlapping, tilted links, repeated on a large
    // circular loom. Fold down to one sector with alternating handedness.
    let links = combine((0..6).map(|j| {
        let theta = j as f32 * TAU / 6.;
        fold(
            vec![
                rotate(Axis::Y, theta),
                scale(1., -Vec3::X * 0.48),
                rotate(Axis::X, 0.75),
            ],
            hoop(0.65, 0.086),
        )
    }));
    fold(
        vec![
            mirror(Vec3::X),
            mirror(Vec3::Z),
            mirror(Vec3::X - Vec3::Z),
            rotate(Axis::Y, -PI / 8.),
            scale(1., -Vec3::X * 2.7),
        ],
        links,
    )
}

fn cathedral() -> Object {
    let rib = fold(vec![extrude(vec3(0.9, 0.08, 0.0))], ball(0.16));
    let step = Fold::Series(vec![
        Fold::Abs,
        scale(1.82, vec3(-1.17, -0.52, -0.63)),
        rotate(Axis::X, 0.42),
        rotate(Axis::Z, PI / 2.),
        extrude(vec3(0.23, 0., 0.)),
    ]);
    let nave = rib.accumulate(std::iter::repeat(step).take(5));
    let towers = fold(
        vec![Fold::Abs, Fold::Menger, scale(1., vec3(-2.58, -0.73, 0.))],
        nave,
    );
    union(skin(ball(2.36), 0.11), towers)
}

fn snow() -> Object {
    let branch = Fold::Series(vec![Fold::Abs, Fold::Menger, scale(2.72, -Vec3::X * 3.94)]);
    fold(
        vec![scale(0.75, Vec3::ZERO)],
        ball(1.).accumulate(std::iter::repeat(branch).take(5)),
    )
}

fn twin() -> Object {
    let [_, five, three] = vertices();
    // In the H3 chamber each support maximum is one plane. Slabs
    // suffice because the chamber is confined to the positive octant.
    fn face(n: Vec3, h: f32) -> Object {
        let rot = if n.x > 0. {
            rotate(Axis::Y, n.x.asin())
        } else {
            rotate(Axis::X, -n.y.asin())
        };
        fold(vec![rot], slab(Axis::Z, h))
    }
    let star = union(face(five, 2.77), face(three, 2.88));
    let crown = cut(
        skin(star, 0.075),
        union(
            fold(vec![mirror(Vec3::Y - five)], pipe(0.81)),
            fold(vec![mirror(Vec3::Y - three)], pipe(0.61)),
        ),
    );
    fold(
        vec![icosahedral()],
        union(crown, union(face(five, 1.94), face(three, 2.01))),
    )
}

fn helix() -> Object {
    let strands = combine((0..3).map(|j| {
        let a = j as f32 * TAU / 3.;
        place(
            vec3(a.cos(), a.sin(), 0.) * (0.515 / 1.34),
            ball(0.275 / 1.34),
        )
    }));
    clip(
        hoop(2.65, 0.805),
        fold(vec![Fold::Chart(Chart::Braid)], strands),
    )
}

fn orrery() -> Object {
    let layers = fold(
        vec![Fold::Modulo {
            axis: Axis::Z,
            modulus: Const(0.38),
        }],
        slab(Axis::Z, 0.034),
    );
    let columns = fold(
        vec![
            scale(1., vec3(-0.59, -0.21, 0.)),
            rotate(Axis::X, FRAC_PI_2),
        ],
        pipe(0.062),
    );
    let arch = fold(vec![rotate(Axis::X, FRAC_PI_2)], pipe(0.528));
    let door = fold(
        vec![scale(1., vec3(-1.03, 0., 0.)), rotate(Axis::X, FRAC_PI_2)],
        pipe(0.39),
    );
    let portals = union(arch, door);
    let ribs = slab(Axis::X, 0.045);
    let districts = union(columns, cut(union(layers, ribs), portals));
    let city = fold(vec![icosahedral(), Fold::Chart(Chart::LogShell)], districts);
    union(ball(1.64), clip(cut(ball(3.66), ball(1.86)), city))
}

fn vault() -> Object {
    let network = fold(
        vec![scale(3.76, Vec3::ZERO), Fold::Chart(Chart::Schwarz)],
        ball(0.25),
    );
    let disk = fold(vec![extrude(vec3(1.78, 0., 1.78))], ball(1.12));
    clip(disk, network)
}

pub(super) fn pose(id: usize) -> (DVec3, f64, DVec3, DVec3) {
    let rays = [
        (0.32, 1., 0.70),
        (-0.78, 0.42, 1.),
        (1., 0.61, -0.48),
        (0.14, 1., 0.28),
        (-0.25, 1., 0.55),
        (-0.7, 0.65, 1.),
        (1., 0.54, -0.33),
        (-0.24, 0.82, 1.),
        (-0.39, 1., 0.63),
        (-0.73, 0.58, 1.),
        (1., 0.4, -0.52),
        (-0.56, 0.93, 1.),
    ];
    let (x, y, z) = rays[id];
    let view = dvec3(x, y, z);
    let distance = [
        6.65, 7.6, 8.35, 6.7, 7.97, 8.97, 6.3, 7.3, 7.46, 8.05, 7.3, 7.15,
    ][id];
    let (approach, way) = [
        (dvec3(-0.83853782, 0.05576923, -0.54198166), DVec3::Z),
        (dvec3(-0.98910928, -0.04423077, -0.14037976), DVec3::Z),
        (dvec3(0.86015572, -0.34038462, -0.37982949), DVec3::Y),
        (dvec3(-0.94896303, -0.25576923, -0.18452983), DVec3::Y),
        (dvec3(-0.46494401, -0.21346154, 0.85922130), DVec3::Z),
        (dvec3(-0.98516067, 0.11730769, 0.12528908), DVec3::Z),
        (dvec3(0.98461949, 0.05192308, -0.16681862), DVec3::Y),
        (dvec3(0.46638237, 0.06346154, -0.88230387), DVec3::Z),
        (dvec3(-0.66631946, 0.17884615, 0.72390084), DVec3::Z),
        (dvec3(-0.98910928, -0.04423077, -0.14037976), DVec3::Z),
        (dvec3(0.93794484, -0.29038462, -0.18956861), DVec3::Z),
        (dvec3(-0.04489720, 0.38653846, -0.92117982), DVec3::Z),
    ][id];
    (view, distance, approach, way)
}

#[cfg(test)]
mod tests {
    use super::*;
    use marble_csg::Params;

    #[test]
    fn voyage_fields_are_bounded_and_round_trip() {
        let mut seed = 7104u32;
        let mut sample = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32 * 8. - 4.
        };
        let params = Params::new();
        for id in 0..NAMES.len() {
            let world = body(id);
            let restored = Object::from_bytes(&world.to_bytes()).unwrap();
            let d = |p: Vec3| world.de(p.extend(1.), &params);
            for j in 0..16384 {
                let p = vec3(sample(), sample(), sample());
                let q = p + vec3(sample(), sample(), sample()) * [0.0002, 0.01, 0.12, 1.][j % 4];
                let a = d(p);
                assert!(a >= p.length() - 4.22001);
                assert!((a - d(q)).abs() <= p.distance(q) + 0.00001, "{id} {p} {q}");
                if j % 128 == 0 {
                    assert_eq!(a, restored.de(p.extend(1.), &params));
                    assert!(world.nearest_point(p.extend(1.), &params).is_finite());
                    if [1, 7, 9].contains(&id) {
                        let n = vec3(-0.5, -0.809017, 0.309017).normalize();
                        assert!((a - d(p - 2. * n * p.dot(n))).abs() < 1e-5);
                    }
                    if [2, 5, 6].contains(&id) {
                        assert!((a - d(vec3(-p.z, p.x, -p.y))).abs() < 1e-5);
                    }
                }
            }
        }
    }
}
