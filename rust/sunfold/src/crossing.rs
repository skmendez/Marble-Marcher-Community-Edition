//! Stonework in the Sun Gate's tangent frame, authored in metres.
//! Both collision and the generated shader evaluate this tree.
use glam::{vec3, Vec3};
use marble_csg::{
    scenes::rotation_mat2, Axis, Fold, Mat2Value, Object, ScalarValue::Const, Vec3Value,
};
use std::sync::OnceLock;

pub const WELL: f32 = 333.;
pub const SEAL: f32 = 62.;
pub const PAD: f32 = 18.;
pub const DECK: f32 = 59.;

fn place(p: Vec3, obj: Object) -> Object {
    fold(
        Fold::ScaleTranslate {
            scale: Const(1.),
            shift: Vec3Value::Const(-p * 0.01),
        },
        obj,
    )
}
fn fold(fold: Fold, obj: Object) -> Object {
    Object::Fractal {
        fold,
        base: Box::new(obj),
    }
}
fn turn(axis: Axis, obj: Object) -> Object {
    fold(
        Fold::Rotate {
            axis,
            mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
        },
        obj,
    )
}
fn join(a: Object, b: Object) -> Object {
    Object::Union(Box::new(a), Box::new(b))
}
fn cut(a: Object, b: Object) -> Object {
    Object::Difference(Box::new(a), Box::new(b))
}
fn bevel(r: f32, obj: Object) -> Object {
    Object::Offset {
        base: Box::new(obj),
        offset: Const(r * 0.01),
    }
}
fn cylinder(r: f32) -> Object {
    Object::Cylinder {
        radius: Const(r * 0.01),
    }
}
fn block(width: f32, top: f32, near: f32, far: f32, edge: f32) -> Object {
    let half = vec3(width, (top + 80.) * 0.5, (far - near) * 0.5) - Vec3::splat(edge);
    place(
        vec3(0., top - half.y - edge, (near + far) * 0.5),
        Object::Cuboid {
            half_extent: Vec3Value::Const(half * 0.01),
        },
    )
}
fn basin(width: f32, cap: f32, ends: [f32; 2], low: f32, z: f32, radius: f32) -> Object {
    // Cutting the cylinder before the offset gives a tangent takeoff
    // all the way to the rounded lip.
    let vault = place(
        vec3(0., low + radius, z),
        turn(Axis::Z, cylinder(radius + 1.)),
    );
    bevel(1., cut(block(width, cap, ends[0], ends[1], 1.), vault))
}

// Withdraw the sill when the second bronze seal is set.
pub fn sill() -> &'static Object {
    static SILL: OnceLock<Object> = OnceLock::new();
    SILL.get_or_init(|| bevel(0.7, block(36., DECK + 7., 239., 244., 0.7)))
}

pub fn stone() -> &'static Object {
    static COURSE: OnceLock<Object> = OnceLock::new();
    COURSE.get_or_init(|| {
        let start = basin(53., 125., [514., 838.], 38., 625., 315.);
        // A second reflection inside each half of the bridge makes
        // four vaults from a single bore, with one continuous roof.
        let mirror = |obj| {
            fold(
                Fold::Plane {
                    normal: Vec3Value::Const(Vec3::X),
                    offset: Const(0.),
                },
                obj,
            )
        };
        let vault = place(vec3(23., 31., 0.), turn(Axis::X, cylinder(21.)));
        let vaults = mirror(place(vec3(46., 0., 0.), mirror(vault)));
        let well = place(vec3(0., 0., WELL), cylinder(39.));
        let landing = bevel(
            2.,
            cut(block(94., DECK, 242., 442., 2.), join(well, vaults)),
        );
        let ramp = basin(36., DECK, [55., 256.], 38., 133., 230.);
        // A suspended armillary at the centre leaves the well open
        // below it. Each ring sits in a different meridian.
        let circle = |r| Object::Torus {
            major: Const(r),
            minor: Const(0.012),
        };
        let cage = join(turn(Axis::X, circle(0.29)), turn(Axis::Z, circle(0.232)));
        let cage = fold(
            Fold::Rotate {
                axis: Axis::Y,
                mat: Mat2Value::Const(rotation_mat2(0.61)),
            },
            cage,
        );
        let sun = place(
            vec3(0., DECK + 18., WELL),
            join(
                cage,
                Object::Sphere {
                    radius: Const(0.083),
                },
            ),
        );
        join(start, join(landing, join(ramp, sun)))
    })
}
