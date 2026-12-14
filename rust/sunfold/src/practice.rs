//! An oval and a jump line in Sirocco's tangent frame. Metres here,
//! world units in the CSG tree shared by collision and WebGPU.
use glam::{vec3, Vec3};
use marble_csg::{
    scenes::rotation_mat2, Axis, Fold, Mat2Value, Object, ScalarValue::Const, Vec3Value,
};

pub const FLOOR: f32 = 48.;
fn shift(p: Vec3) -> Fold {
    Fold::ScaleTranslate {
        scale: Const(1.),
        shift: Vec3Value::Const(-p * 0.01),
    }
}
fn extend(p: Vec3) -> Fold {
    Fold::Extrude {
        extent: Vec3Value::Const(p * 0.01),
    }
}
fn turn(axis: Axis) -> Fold {
    Fold::Rotate {
        axis,
        mat: Mat2Value::Const(rotation_mat2(std::f32::consts::FRAC_PI_2)),
    }
}
fn frame(ops: Vec<Fold>, base: Object) -> Object {
    Object::Fractal {
        fold: Fold::Series(ops),
        base: Box::new(base),
    }
}
fn edge(r: f32, obj: Object) -> Object {
    Object::Offset {
        base: Box::new(obj),
        offset: Const(r * 0.01),
    }
}
fn block(p: Vec3, half: Vec3) -> Object {
    frame(
        vec![shift(p)],
        Object::Cuboid {
            half_extent: Vec3Value::Const(half * 0.01),
        },
    )
}
fn cut(body: Object, empty: Object) -> Object {
    Object::Difference(Box::new(body), Box::new(empty))
}
fn join(a: Object, b: Object) -> Object {
    Object::Union(Box::new(a), Box::new(b))
}
fn cylinder(r: f32) -> Object {
    Object::Cylinder {
        radius: Const(r * 0.01),
    }
}

pub fn track() -> Object {
    // Stretch a revolved cross section to get both straights and both
    // turns. The radius of the outer bank is 113 m. The floor is tangent.
    let channel = frame(
        vec![
            shift(vec3(137., 0., FLOOR + 113.)),
            extend(vec3(48., 0., 0.)),
        ],
        cylinder(115.),
    );
    let lane = edge(
        2.,
        cut(block(vec3(186., 0., 53.), vec3(89., 5., 38.)), channel),
    );
    let oval = frame(
        vec![
            extend(vec3(0., 0., 315.)),
            Fold::Meridian { major: Const(0.) },
        ],
        lane,
    );

    // A row of low rollers along the inside of the launch straight.
    // The clipping box keeps the repeated cylinders on one lane only.
    let rollers = frame(
        vec![
            Fold::Modulo {
                axis: Axis::Z,
                modulus: Const(1.07),
            },
            shift(vec3(0., FLOOR - 100.5, 0.)),
            turn(Axis::Z),
        ],
        cylinder(101.45),
    );
    let lane = block(vec3(136., FLOOR - 2., 0.), vec3(13., 6., 250.));
    let oval = join(
        oval,
        edge(0.55, Object::Intersect(Box::new(lane), Box::new(rollers))),
    );

    // Low paired timing posts mark the straights. Alternate coral pylons
    // on only the return leg so the launch straight is clear at full speed.
    let posts = frame(
        vec![
            Fold::Plane {
                normal: Vec3Value::Const(Vec3::X),
                offset: Const(0.),
            },
            shift(vec3(163., 0., 0.)),
            Fold::Modulo {
                axis: Axis::Z,
                modulus: Const(0.65),
            },
            Fold::Plane {
                normal: Vec3Value::Const(Vec3::X),
                offset: Const(0.),
            },
        ],
        edge(0.9, block(vec3(51., FLOOR + 3., 0.), vec3(0.7, 5., 0.7))),
    );
    let straights = block(vec3(0., 50., 0.), vec3(250., 50., 280.));
    let posts = Object::Intersect(Box::new(straights), Box::new(posts));
    let pylon = |x, z| {
        frame(
            vec![shift(vec3(x, FLOOR + 7., z)), extend(vec3(0., 7., 0.))],
            Object::Sphere {
                radius: Const(0.046),
            },
        )
    };
    let weave = join(
        frame(
            vec![Fold::Plane {
                normal: Vec3Value::Const(Vec3::Z),
                offset: Const(0.),
            }],
            pylon(-162., 210.),
        ),
        pylon(-181., 0.),
    );

    // A concave lip, an open air ring and a long landing shelf. Both
    // shelves overlap the inside of the oval. Missing it leads to sand.
    let lift = frame(
        vec![shift(vec3(0., FLOOR + 238., 244.)), turn(Axis::Z)],
        cylinder(239.),
    );
    let run = block(vec3(0., FLOOR - 4., 344.), vec3(41., 3., 105.));
    let kicker = edge(
        1.,
        cut(block(vec3(0., FLOOR + 1., 205.), vec3(41., 15., 39.)), lift),
    );
    let takeoff = join(edge(1., run), kicker);
    let loop_gate = frame(
        vec![shift(vec3(0., 76., 43.)), turn(Axis::X)],
        Object::Torus {
            major: Const(0.28),
            minor: Const(0.016),
        },
    );
    let landing = edge(2., block(vec3(0., FLOOR - 6., -236.), vec3(57., 4., 212.)));
    join(
        join(oval, join(posts, weave)),
        join(join(takeoff, landing), loop_gate),
    )
}
