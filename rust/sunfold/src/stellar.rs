//! The sun is one fixed, emissive CSG body. All distances below live in
//! the chamber x >= y >= z >= 0. Folding once shares all 48 copies.
use glam::{vec3, Vec3};
use marble_csg::{
    relief::{Relief, RADIUS},
    scenes::rotation_mat2,
    Axis, Fold, IntValue, Mat2Value, Object,
    ScalarValue::Const,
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

pub fn star() -> Object {
    let edge = vec3(1., 1., 0.).normalize();
    let corner = Vec3::ONE.normalize();
    // The top deck has six flared polar mouths, twelve round windows,
    // eight corner wells and progressively smaller satellite perforations.
    let wells = union([
        bore(Vec3::X, 1.12),
        at(Vec3::X * 6.14, ball(1.47)),
        bore(edge, 0.87),
        bore(corner, 1.07),
        bore(vec3(1., 0.45, 0.), 0.52),
        bore(vec3(1., 0.36, 0.36), 0.38),
        bore(vec3(1., 1., 0.43), 0.32),
        bore(vec3(1., 0.55, 0.25), 0.22),
    ]);
    // The convection cells are solid. Blend down the relief to keep
    // the outer deck rollable, then clip to the flight broad phase.
    let scale = RADIUS / 5.89;
    let cells = transform(
        Fold::Series(vec![
            Fold::Rotate {
                axis: Axis::Y,
                mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
            },
            Fold::ScaleTranslate {
                scale: Const(scale),
                shift: Vec3Value::Const(Vec3::ZERO),
            },
            Fold::Relief {
                profile: Relief::Blister,
                levels: IntValue::Const(5),
            },
        ]),
        ball(RADIUS),
    );
    let crust = Object::Morph {
        a: Box::new(ball(5.89)),
        b: Box::new(cells),
        t: Const(0.30),
    };
    let deck = Object::Intersect(Box::new(shell(5.43, 5.95)), Box::new(crust));
    let surface = round(cut(deck, wells), 0.05);
    // Rolls around the lip and then down into the gap between shells.
    let lip = along(Vec3::X, at(Vec3::Y * 5.42, hoop(1.41, 0.118)));
    let rails = along(
        Vec3::X,
        union([
            at(Vec3::Y * 4.68, hoop(1.30, 0.113)),
            at(Vec3::Y * 4.12, hoop(1.89, 0.155)),
        ]),
    );
    // Four arches cross the upper rail. The lower ring floats free.
    let arch = at(
        vec3(4.32, 2.1, 0.),
        transform(
            Fold::Rotate {
                axis: Axis::X,
                mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
            },
            hoop(1.05, 0.142),
        ),
    );
    let inside = round(
        cut(
            shell(3.21, 3.54),
            union([
                bore(Vec3::X, 0.96),
                bore(edge, 0.52),
                bore(corner, 0.87),
                bore(vec3(1., 0.54, 0.25), 0.245),
            ]),
        ),
        0.055,
    );
    // Eight nested rose windows surround the central crossing. Keep
    // the three complete diameters clear for manual and guided transit.
    let heart = along(
        corner,
        union([
            at(Vec3::Y * 1.35, hoop(0.94, 0.155)),
            at(Vec3::Y * 1.80, hoop(0.65, 0.095)),
            at(Vec3::Y * 2.35, hoop(0.88, 0.09)),
        ]),
    );
    transform(
        Fold::Series(vec![Fold::Abs, Fold::Menger]),
        union([surface, lip, rails, arch, inside, heart]),
    )
}
