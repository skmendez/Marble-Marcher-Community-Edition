//! Untiled continuous crust, three pairs of crescent vents and a
//! second, faster cycle of petal gates inside the Sun.
use glam::{vec3, Vec3};
use marble_csg::{
    charts::Chart,
    scenes::rotation_mat2,
    Axis, Fold, Mat2Value, Object, Params, ScalarParam,
    ScalarValue::{Const, Param},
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

// Two disks internally tangent at the origin. Offsetting their
// difference separates the two arcs, then brings the tips together.
fn crescent(width: ScalarParam, axis: Axis, angle: f32) -> Object {
    let circle = |r| at(Vec3::Z * r, Object::Cylinder { radius: Const(r) });
    transform(
        Fold::Rotate {
            axis,
            mat: Mat2Value::Const(rotation_mat2(angle)),
        },
        Object::Offset {
            base: Box::new(cut(circle(1.0), circle(6.0))),
            offset: Param(width),
        },
    )
}

// The uniform, collision solver and saved poses share these four scalars.
pub(crate) struct Star {
    pub shape: Object,
    handles: [ScalarParam; 4],
    params: Params,
}
pub const MAX: [f32; 4] = [0.39, 0.39, 0.39, 0.39];
const MIN: f32 = -0.09;

pub fn cycle(time: f64) -> [f32; 4] {
    let pulse = |peak: f64, period: f64, max: f32| {
        let wave = (std::f64::consts::TAU * ((time - peak) / period)).cos() as f32;
        let t = ((wave + 0.78) / 1.52).clamp(0., 1.);
        (MIN + (max - MIN) * t * t * (3. - 2. * t)).min(max)
    };
    [
        pulse(2.8 - 11. / 3., 11., MAX[0]),
        pulse(2.8 + 11. / 3., 11., MAX[1]),
        pulse(2.8, 11., MAX[2]),
        pulse(1.1, 6.6, MAX[3]),
    ]
}
impl Star {
    pub fn widths(&self) -> [f32; 4] {
        self.handles.map(|h| self.params.scalar(h))
    }
    pub fn set(&mut self, values: [f32; 4]) {
        for (h, v) in self.handles.into_iter().zip(values) {
            self.params.set_scalar(h, v);
        }
    }
    pub fn de(&self, p: Vec3) -> f32 {
        self.shape.de(p.extend(1.), &self.params)
    }
    pub fn valid(values: [f32; 4]) -> bool {
        values
            .into_iter()
            .zip(MAX)
            .all(|(v, max)| (MIN..=max).contains(&v))
    }

    // Only narrowing a vent can add rock. Test that part of the step
    // against the old hull position before sweeping the ship. Hold the
    // occupied gate if it would pinch, then catch up at a bounded speed.
    pub fn advance(&mut self, time: f64, dt: f64, p: Vec3, hull: f32, guide: Option<Vec3>) {
        let mut target = cycle(time);
        let r = p.length();
        if let Some(axis) = guide {
            for j in 0..3 {
                if axis[j].abs() > 0.5 && r > 4.23 {
                    target[j] = MAX[j];
                }
            }
            if r < 5.12 {
                target[3] = MAX[3];
            }
        }
        let old = self.widths();
        let limit = (dt * 0.56) as f32;
        let next = std::array::from_fn(|j| target[j].clamp(old[j] - limit, old[j] + limit));
        self.set(next);
        if (3.0..6.1).contains(&r) {
            let slot = if r < 4.0 {
                3
            } else {
                (0..3)
                    .max_by(|&a, &b| p[a].abs().total_cmp(&p[b].abs()))
                    .unwrap()
            };
            if next[slot] < old[slot] {
                let clearance = self.de(p);
                if clearance < hull + 0.055 {
                    // Ignore nearby static ground. Only wait if undoing
                    // this one closure would give the pilot more room.
                    self.params.set_scalar(self.handles[slot], old[slot]);
                    if self.de(p) <= clearance {
                        self.params.set_scalar(self.handles[slot], next[slot]);
                    }
                }
            }
        }
    }
}

pub fn star() -> Star {
    use std::f32::consts::FRAC_PI_2;
    let mut params = Params::new();
    let handles = cycle(0.).map(|w| params.alloc_scalar(w));
    let corner = Vec3::ONE.normalize();
    let wells = union([
        crescent(handles[0], Axis::Z, FRAC_PI_2),
        crescent(handles[1], Axis::Y, FRAC_PI_2),
        crescent(handles[2], Axis::X, -FRAC_PI_2),
    ]);
    // This guard only improves the distance far outside the Sun. Keep
    // it strictly inactive at the visible surface, even on the peaks.
    let deck = Object::Intersect(Box::new(shell(5.43, 5.95)), Box::new(crust()));
    let surface = round(cut(deck, wells), 0.045);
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
    // Two tangent cylinders make a pointed petal between adjacent
    // arches. Its long axis runs across the direction of descent.
    let gate = vec3(1., 0.23, 0.23);
    let shift = vec3(-0.46, 1., 1.).normalize() * 0.43;
    let petal = Object::Intersect(
        Box::new(at(shift, bore(gate, 0.43))),
        Box::new(at(-shift, bore(gate, 0.43))),
    );
    let inside = round(
        cut(
            shell(3.21, 3.54),
            Object::Offset {
                base: Box::new(petal),
                offset: Param(handles[3]),
            },
        ),
        0.055,
    );
    // The innermost windows stay open to the central crossing.
    let heart = along(
        corner,
        union([
            at(Vec3::Y * 1.35, hoop(0.94, 0.155)),
            at(Vec3::Y * 1.80, hoop(0.65, 0.095)),
            at(Vec3::Y * 2.35, hoop(0.88, 0.09)),
        ]),
    );
    let shape = union([
        surface,
        repeat(union([bowl, rim, rails, arch, inside, heart])),
    ]);
    Star {
        shape,
        params,
        handles,
    }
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
        let d = |q: Vec3| body.de(q);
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
