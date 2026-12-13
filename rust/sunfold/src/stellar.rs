//! The continuous skin uses the original 3D position. Hardware and
//! openings share the chamber x >= y >= z >= 0 across all 48 copies.
use glam::{vec3, Vec3};
use marble_csg::{
    charts::Chart, scenes::rotation_mat2, Axis, Fold, Mat2Value, Object, ScalarValue::Const,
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

pub fn star() -> Object {
    let edge = vec3(1., 1., 0.).normalize();
    let corner = Vec3::ONE.normalize();
    // The top deck has six flared polar mouths, twelve round windows,
    // eight corner wells and progressively smaller satellite perforations.
    let wells = union([
        bore(Vec3::X, 0.51),
        at(Vec3::X * 6.14, ball(0.66)),
        bore(edge, 0.355),
        bore(corner, 0.42),
        bore(vec3(1., 0.45, 0.), 0.205),
        bore(vec3(1., 0.36, 0.36), 0.18),
        bore(vec3(1., 1., 0.43), 0.15),
        bore(vec3(1., 0.55, 0.25), 0.12),
    ]);
    // This guard only improves the distance far outside the Sun. Keep
    // it strictly inactive at the visible surface, even on the peaks.
    let deck = Object::Intersect(Box::new(shell(5.43, 5.95)), Box::new(crust()));
    let surface = round(cut(deck, repeat(wells)), 0.045);
    let lip = along(Vec3::X, at(Vec3::Y * 5.40, hoop(0.59, 0.092)));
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
    // Stagger the doors. Neither of these two directions is visible
    // along a radius through any of the seven families of surface wells.
    let gate = vec3(1., 0.23, 0.23);
    let inside = round(
        cut(
            shell(3.21, 3.54),
            union([bore(gate, 0.375), bore(vec3(1., 0.72, 0.24), 0.255)]),
        ),
        0.055,
    );
    let collar = along(gate, at(Vec3::Y * 3.59, hoop(0.394, 0.059)));
    // The innermost windows stay open to the central crossing.
    let heart = along(
        corner,
        union([
            at(Vec3::Y * 1.35, hoop(0.94, 0.155)),
            at(Vec3::Y * 1.80, hoop(0.65, 0.095)),
            at(Vec3::Y * 2.35, hoop(0.88, 0.09)),
        ]),
    );
    union([
        surface,
        repeat(union([lip, bowl, rim, rails, arch, inside, collar, heart])),
    ])
}

#[cfg(test)]
mod tests {
    use super::*;
    use marble_csg::Params;

    #[test]
    fn continuous_slope_across_former_tile_boundaries() {
        let params = Params::new();
        let body = star();
        let skin = crust();
        let d = |q: Vec3| body.de(q.extend(1.), &params);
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
