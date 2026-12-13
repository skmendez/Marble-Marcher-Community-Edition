//! An island has a local origin, but no scene boundary. Flight, the camera,
//! and orbit colouring all use the same metre-scale CSG expression.
use glam::{vec3, Vec3, Vec4};
use marble_csg::{
    scenes::{self, ClassicHandles},
    Axis, Fold, Mat2Value, Object, Params, ScalarParam, ScalarValue, Vec3Param, Vec3Value,
};
use std::f32::consts::FRAC_PI_2;

pub const COUNT: usize = 4;
pub const BOUND: f32 = 4.5;
// Form the negative imprint of the same fold inside the opening.
// Taking the maximum with a convex combination of two signed distances
// preserves the unit Lipschitz bound and never blocks the original bore.
pub const RELIEF: f32 = 0.46;
pub const LIP: f32 = 0.0032;

/// Differentiable maximum. In the blend region the derivative is a convex
/// combination of the two gradients, retaining the sphere-tracing bound.
fn rounded_max(a: f32, b: f32) -> f32 {
    let h = (LIP - (a - b).abs()).max(0.);
    a.max(b) + h * h * (0.25 / LIP)
}
pub const INNER: f32 = 0.96;
pub const CENTRES: [Vec3; COUNT] = [
    Vec3::ZERO,
    vec3(-10., 2.8, -8.),
    vec3(9., -2., -9.),
    vec3(0., 4., 11.),
];

/// Permanent cuts shared by the flight shader and the editable atlas.
/// The Z tunnel connects even a dense fold to its central chamber.
pub(crate) fn passage() -> Object {
    let chamber = Object::Sphere {
        radius: ScalarValue::Const(INNER),
    };
    let tunnel = Object::Fractal {
        fold: Fold::Rotate {
            axis: Axis::X,
            mat: Mat2Value::Const(scenes::rotation_mat2(FRAC_PI_2)),
        },
        base: Box::new(Object::Cylinder {
            radius: ScalarValue::Const(0.31),
        }),
    };
    Object::Union(Box::new(chamber), Box::new(tunnel))
}

/// A spherical difference in island coordinates. The two handles are
/// shared by CPU distance queries and the generated shader.
struct Cutter {
    shift: Vec3Param,
    size: ScalarParam,
}

impl Cutter {
    fn new(params: &mut Params) -> (Self, Object) {
        let shift = params.alloc_vec3(Vec3::ZERO);
        let size = params.alloc_scalar(-1.);
        let window = Object::Fractal {
            fold: Fold::ScaleTranslate {
                scale: ScalarValue::Const(1.),
                shift: Vec3Value::Param(shift),
            },
            base: Box::new(Object::Sphere {
                radius: ScalarValue::Param(size),
            }),
        };
        (Self { shift, size }, window)
    }

    fn set(&self, params: &mut Params, local: Vec3, radius: f32) {
        params.set_vec3(self.shift, -local);
        // A disabled cutter must not leave a zero-distance point.
        params.set_scalar(self.size, if radius > 0. { radius } else { -1. });
    }
}

pub struct Island {
    pub stone: Object,
    pub cuts: Object,
    pub params: Params,
    pub(crate) fold: ClassicHandles,
    moving: Cutter,
    fixed: Cutter,
    pub index: usize,
    pub tune: f32,
}

impl Island {
    pub fn new(index: usize) -> Self {
        let mut params = Params::new();
        // The large mirrors determine the silhouette. The last cell
        // controls the radius of the ridges and pore walls within it.
        let (local, world, half, bevel) = match index {
            0 => (0.021, 0.00072, 3.8, 2.3),
            1 => (0.023, 0.00057, 0.02, 6.43),
            2 => (0.006, 0.00021, 5.50, 0.5),
            _ => (0.024, 0.00083, 3.45, 2.67),
        };
        let local = ScalarValue::Param(params.alloc_scalar(local));
        let world = ScalarValue::Param(params.alloc_scalar(world));
        let seed = Object::Offset {
            base: Box::new(Object::Cuboid {
                half_extent: Vec3Value::Param(params.alloc_vec3(Vec3::splat(half))),
            }),
            offset: ScalarValue::Param(params.alloc_scalar(bevel)),
        };
        let (rock, fold) = scenes::smooth_classic(&mut params, local, world, seed);
        let bound = Object::Sphere {
            radius: ScalarValue::Const(BOUND),
        };
        let clipped = Object::Intersect(Box::new(rock), Box::new(bound));
        let (moving, lens) = Cutter::new(&mut params);
        let (fixed, cut) = Cutter::new(&mut params);
        let cutters = Object::Union(Box::new(lens), Box::new(cut));
        let voids = Object::Union(Box::new(passage()), Box::new(cutters));
        let mut island = Self {
            stone: clipped,
            cuts: voids,
            params,
            fold,
            moving,
            fixed,
            index,
            tune: 0.,
        };
        island.reshape(0.);
        island
    }

    pub fn reshape(&mut self, value: f32) {
        self.tune = value.clamp(-1., 1.);
        // Related to the fold families in the original .lvl files. Keeping
        // the scale fixed makes the dial change topology without zooming.
        let (s, a, b, shift, depth) = match self.index {
            0 => (1.66, 1.52, 0.19, vec3(-3.83, -1.94, -1.09), 11),
            1 => (1.91, -9.83, -1.16, vec3(-2.39, -2.20, 2.19), 9),
            2 => (1.473, 0., 0., vec3(-1.85, 0.59, -0.342), 13),
            _ => (1.88, 1.52, 4.91, vec3(-3.84, -1.06, 0.1), 9),
        };
        scenes::set_fractal_params(
            &mut self.params,
            &self.fold,
            s,
            a + self.tune * 0.28,
            b + self.tune * 0.46,
            shift,
            vec3(0.28, 0.37, 0.45),
            depth,
        );
    }

    pub fn phase(&mut self, position: Vec3, radius: f32) {
        self.moving
            .set(&mut self.params, position - CENTRES[self.index], radius);
    }
    pub fn carve(&mut self, local: Vec3, radius: f32) {
        self.fixed
            .set(&mut self.params, local, radius.clamp(0., BOUND));
    }
    pub fn excavation(&self) -> Vec4 {
        let local = -self.params.vec3(self.fixed.shift);
        local.extend(self.params.scalar(self.fixed.size).max(0.))
    }
    pub fn de(&self, p: Vec3) -> f32 {
        self.local_de(p - CENTRES[self.index])
    }
    pub fn local_de(&self, p: Vec3) -> f32 {
        let local = p.extend(1.);
        let stone = self.stone.de(local, &self.params);
        let cut = self.cuts.de(local, &self.params);
        rounded_max(
            stone,
            rounded_max(-cut, -(cut * (1. - RELIEF) + stone * RELIEF)),
        )
    }
}
