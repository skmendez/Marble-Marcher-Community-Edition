//! Nonexpanding domain maps. Their native and shader implementations use
//! the same fixed constants. See rust/VOYAGE.md for the derivative bounds.
use glam::{vec2, vec3, Vec3};

#[repr(u8)]
#[derive(Clone, Copy, Debug)]
pub enum Chart {
    /// Normalized Schwarz P phase along X.
    Schwarz,
    /// Tangent coordinates on the radius-two sphere, log altitude on Z.
    LogShell,
    /// Twice-twisted normal section of a torus, scaled by the shear bound.
    Braid,
    /// Radial height with four octaves of cyclic gyroid feedback on X.
    Tides,
    /// Four smooth octaves over the sphere. See rust/SUN.md.
    Granules,
}

impl Chart {
    pub(crate) const ALL: [Self; 5] = [
        Self::Schwarz,
        Self::LogShell,
        Self::Braid,
        Self::Tides,
        Self::Granules,
    ];

    pub fn map(self, p: Vec3) -> Vec3 {
        match self {
            Self::Schwarz => Vec3::X * ((p.x.cos() + p.y.cos() + p.z.cos()) * 0.57735026),
            Self::LogShell => {
                let r = p.length().max(2.);
                (p.truncate() * (2. / r)).extend(2. * (r * 0.5).ln())
            }
            Self::Braid => {
                let a = vec2(p.x, p.z);
                let r = a.length();
                let u = a / r.max(1.84);
                let q = vec2(r.max(1.84) - 2.65, p.y).clamp_length_max(0.81);
                let c = u.x * u.x - u.y * u.y;
                let s = 2. * u.x * u.y;
                vec3(c * q.x - s * q.y, s * q.x + c * q.y, 0.) / 1.34
            }
            Self::Granules => {
                // |h| <= 0.03036, so max(r-h,2.84) is constant below
                // 2.8. Skip all four octaves in the interior.
                let r = p.length();
                if r < 2.8 {
                    return Vec3::X * (2.84 / 1.15);
                }
                let u = p * (2.5 / r);
                let mut h = 0.;
                for (freq, amp) in [(8., 0.007), (20., 0.0022), (50., 0.0007), (125., 0.00022)] {
                    let a = (freq * u.x).cos();
                    let b = (freq * u.y).cos();
                    let c = (freq * u.z).cos();
                    h += amp * (a * b + b * c + c * a);
                }
                Vec3::X * ((r - h).max(2.84) / 1.15)
            }
            Self::Tides => {
                let r = p.length().max(3.);
                let p = p * (3. / r);
                let mut g = 0.;
                let mut height = 0.;
                for (freq, amp) in [(2.9, 0.18), (6.6, 0.042), (14.4, 0.011), (32.2, 0.002)] {
                    let q = p * freq + Vec3::splat(0.34641 * g);
                    let (x, y, z) = (q.x.sin_cos(), q.y.sin_cos(), q.z.sin_cos());
                    g = (x.0 * y.1 + y.0 * z.1 + z.0 * x.1) * 0.57735026;
                    height += amp * g.abs();
                }
                Vec3::X * ((r - 3.08 - height) / 1.56)
            }
        }
    }

    // Best-effort inverse for the workshop. Follow the local gradient of
    // squared residual. Sunfold's swept collision uses map() directly.
    pub(crate) fn project(self, mut x: Vec3, target: Vec3) -> Vec3 {
        for _ in 0..16 {
            let error = self.map(x) - target;
            if error.length_squared() < 1e-10 {
                break;
            }
            let col =
                |axis: Vec3| (self.map(x + axis * 0.0005) - self.map(x - axis * 0.0005)) * 1000.;
            let g = vec3(
                col(Vec3::X).dot(error),
                col(Vec3::Y).dot(error),
                col(Vec3::Z).dot(error),
            );
            x -= (g * (error.length_squared() / g.length_squared().max(1e-12)))
                .clamp_length_max(0.5);
        }
        x
    }

    pub(crate) fn wgsl(self) -> &'static str {
        match self {
            Self::Schwarz => "p=vec4f(dot(cos(p.xyz),vec3f(0.57735026)),0.,0.,p.w);",
            Self::LogShell => {
                "{
                let r=max(length(p.xyz),2.);
                p=vec4f(p.xy*(2./r),2.*log(r*.5),p.w);
            }"
            }
            Self::Braid => {
                "{
                let r=length(p.xz);
                let u=p.xz/max(r,1.84);
                let a=vec2f(max(r,1.84)-2.65,p.y);
                let q=a*(.81/max(.81,length(a)));
                let c=u.x*u.x-u.y*u.y;
                let s=2.*u.x*u.y;
                p=vec4f(vec2f(c*q.x-s*q.y,s*q.x+c*q.y)/1.34,0.,p.w);
            }"
            }
            Self::Granules => {
                "{
                let r=length(p.xyz);
                var h=0.;
                if r>=2.8 {
                    let u=p.xyz*(2.5/r);
                    let freq=vec4f(8.,20.,50.,125.);
                    let amp=vec4f(.007,.0022,.0007,.00022);
                    for(var j=0;j<4;j++){
                        let c=cos(u*freq[j]);
                        h+=amp[j]*dot(c,c.yzx);
                    }
                }
                p=vec4f(max(2.84,r-h)/1.15,0.,0.,p.w);
            }"
            }
            Self::Tides => {
                "{
                let r=max(3.,length(p.xyz));
                let projected=p.xyz*(3./r);
                var g=0.;
                var height=0.;
                let freq=vec4f(2.9,6.6,14.4,32.2);
                let amp=vec4f(.18,.042,.011,.002);
                for(var j=0;j<4;j++){
                    let q=projected*freq[j]+.34641*g;
                    g=dot(sin(q),cos(q.yzx))*.57735026;
                    height+=amp[j]*abs(g);
                }
                p=vec4f((r-3.08-height)/1.56,0.,0.,p.w);
            }"
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Fold, Object, Params, ScalarValue::Const, Vec3Value};

    #[test]
    fn bounded_steps_and_codec() {
        let params = Params::new();
        let mut steps = Chart::ALL.map(Fold::Chart).to_vec();
        steps.push(Fold::Extrude {
            extent: Vec3Value::Const(vec3(-0.2, 0.3, 1.)),
        });
        for exponent in [-1., 0.4, 1., 1.41, 2., 5.] {
            steps.push(Fold::PowerInversion {
                radius: Const(1.37),
                exponent: Const(exponent),
            });
        }
        let mut seed = 3415042u32;
        let mut f = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32 * 2. - 1.
        };
        for fold in steps {
            let mut bytes = Vec::new();
            fold.encode(&mut bytes);
            for end in 0..bytes.len() {
                assert!(Fold::decode_at(&bytes[..end], 0).is_none());
            }
            let (decoded, n) = Fold::decode_at(&bytes, 0).unwrap();
            assert_eq!(n, bytes.len());
            let eval = |p: Vec3, fold: &Fold| {
                let mut v = p.extend(3.);
                fold.fold(&mut v, &params);
                assert_eq!(v.w, 3.);
                v.truncate()
            };
            for i in 0..4096 {
                let radius = [0., 0.81, 1.37, 1.84, 2., 2.65, 3., 4.][i % 8];
                let p = vec3(f(), f(), f()).normalize() * radius;
                let q = p + vec3(f(), f(), f()) * [0.0004, 0.01, 0.3, 2.][i / 8 % 4];
                let a = eval(p, &fold);
                assert_eq!(a, eval(p, &decoded));
                assert!(
                    a.distance(eval(q, &fold)) <= p.distance(q) + 0.000004,
                    "{fold:?} {p} {q}"
                );
            }
        }
        assert!(Fold::decode_at(&[23, Chart::ALL.len() as u8], 0).is_none());
    }

    #[test]
    fn accumulated_generations_keep_their_own_scale() {
        let step = |shift| Fold::ScaleTranslate {
            scale: Const(2.),
            shift: Vec3Value::Const(shift),
        };
        let tree = Object::Sphere { radius: Const(1.) }
            .accumulate([step(-Vec3::X * 6.), step(-Vec3::Y * 8.)]);
        let params = Params::new();
        for (c, r) in [
            (Vec3::ZERO, 1.),
            (Vec3::X * 3., 0.5),
            (vec3(3., 2., 0.), 0.25),
        ] {
            assert_eq!(tree.de(c.extend(1.), &params), -r);
            assert_eq!(tree.de((c + Vec3::Z * r).extend(1.), &params), 0.);
        }
    }
}
