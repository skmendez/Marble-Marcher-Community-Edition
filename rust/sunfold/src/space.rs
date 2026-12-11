//! An island has a local origin, but no scene boundary. Flight, the camera,
//! and orbit colouring all use the same metre-scale CSG expression.
use glam::{vec3, Vec3};
use marble_csg::{
    scenes::{self, ClassicHandles},
    Axis, Fold, Mat2Value, Object, Params, ScalarParam, ScalarValue, Vec3Param, Vec3Value,
};
use std::f32::consts::FRAC_PI_2;

pub const COUNT: usize = 4;
pub const BOUND: f32 = 4.5;
pub const INNER: f32 = 0.96;
pub const CENTRES: [Vec3; COUNT] = [
    Vec3::ZERO,
    vec3(-10., 2.8, -8.),
    vec3(9., -2., -9.),
    vec3(0., 4., 11.),
];

pub struct Island {
    pub tree: Object,
    pub params: Params,
    fold: ClassicHandles,
    translate: Vec3Param,
    lens: ScalarParam,
    pub index: usize,
    pub tune: f32,
}

impl Island {
    pub fn new(index: usize) -> Self {
        let mut params = Params::new();
        let (rock, fold) = scenes::classic(&mut params);
        let sphere = |radius| Object::Sphere {
            radius: ScalarValue::Const(radius),
        };
        let clipped = Object::Intersect(Box::new(rock), Box::new(sphere(BOUND)));
        // A through passage along Z gives even a dense fold a navigable
        // route to its heart without using phase.
        let tunnel = Object::Fractal {
            fold: Fold::Rotate {
                axis: Axis::X,
                mat: Mat2Value::Const(scenes::rotation_mat2(FRAC_PI_2)),
            },
            base: Box::new(Object::Cylinder {
                radius: ScalarValue::Const(0.31),
            }),
        };
        let chamber = Object::Union(Box::new(sphere(INNER)), Box::new(tunnel));
        let translate = params.alloc_vec3(Vec3::ZERO);
        let lens = params.alloc_scalar(-1.);
        let window = Object::Fractal {
            fold: Fold::ScaleTranslate {
                scale: ScalarValue::Const(1.),
                shift: Vec3Value::Param(translate),
            },
            base: Box::new(Object::Sphere {
                radius: ScalarValue::Param(lens),
            }),
        };
        let voids = Object::Union(Box::new(chamber), Box::new(window));
        let tree = Object::Difference(Box::new(clipped), Box::new(voids));
        let mut island = Self {
            tree,
            params,
            fold,
            translate,
            lens,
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
            0 => (1.66, 1.52, 0.19, vec3(-3.83, -1.94, -1.09), 14),
            1 => (1.91, -9.83, -1.16, vec3(-3.648, -3.353, 3.335), 12),
            2 => (1.473, 0., 0., vec3(-1.85, 0.59, -0.342), 16),
            _ => (1.88, 1.52, 4.91, vec3(-4.54, -1.26, 0.1), 12),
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
        self.params
            .set_vec3(self.translate, CENTRES[self.index] - position);
        // A disabled cutter must not leave a zero-distance point.
        self.params
            .set_scalar(self.lens, if radius > 0. { radius } else { -1. });
    }
    pub fn de(&self, p: Vec3) -> f32 {
        self.tree
            .de((p - CENTRES[self.index]).extend(1.), &self.params)
    }
}
