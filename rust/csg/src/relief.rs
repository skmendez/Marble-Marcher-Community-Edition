//! Recursive relief in a tangent chart. Each step inherits both the height
//! and the sideways displacement left by the parent. See rust/RELIEF.md.
use glam::{vec2, vec3, Mat2, Vec2, Vec3};

#[derive(Clone, Copy, Debug)]
#[repr(u8)]
pub enum Relief {
    Blister,
    Stair,
    Stamp,
    Curl,
}

pub const RADIUS: f32 = 3.45;
const CHART: f32 = 2.92;

struct Pattern {
    cell: f32,
    budget: f32,
    zoom: f32,
    turn: Mat2,
    shift: Vec2,
}

impl Relief {
    fn pattern(self) -> Pattern {
        let (cell, budget, zoom, angle, shift) = match self {
            Self::Blister => (0.74, 0.48, 3.90, 0.73, vec2(0.84, 0.45)),
            Self::Stair => (
                0.48,
                1.06,
                3.40,
                std::f32::consts::FRAC_PI_2,
                vec2(0.27, 0.56),
            ),
            Self::Stamp => (0.62, 0.72, 3.75, 0.55, vec2(0.58, 0.72)),
            Self::Curl => (0.74, 0.59, 3.17, 0.66, vec2(0.61, 0.08)),
        };
        Pattern {
            cell,
            budget,
            zoom,
            turn: Mat2::from_angle(angle),
            shift,
        }
    }

    fn bend(self, uv: Vec2, h: f32) -> Vec3 {
        // Continuous reflected tiles. A wrap by itself would leak at seams.
        let tri = |x: f32| ((x + 1.).rem_euclid(4.) - 2.).abs() - 1.;
        let x = tri(uv.x);
        let y = tri(uv.y);
        match self {
            Self::Blister => {
                let v = vec3(x, y, 1.83).normalize() * (1.51 - h).clamp(0., 1.83);
                vec3(v.x, v.y, 1.27 - v.z)
            }
            Self::Stair => {
                let diag = x * 0.9367497 + h * 0.35;
                let rise = h * 0.9367497 - x * 0.35;
                let tread = tri(diag * 4. + 0.31) * 0.25;
                vec3(
                    tread * 0.9367497 - rise * 0.35,
                    y,
                    tread * 0.35 + rise * 0.9367497,
                )
            }
            Self::Stamp => {
                let v = vec3(x, y, h - 0.48);
                let m = 0.936 / v.length().max(0.72) - 0.30;
                v * m + Vec3::Z * 0.36
            }
            Self::Curl => {
                let (s, c) = (x / 1.7).sin_cos();
                let z = h.clamp(-0.59, 0.59);
                let a = 1.11 + x.signum() * z;
                vec3(a * s, y, z * c + x.signum() * 1.11 * (c - 1.))
            }
        }
    }

    /// The output is a radius for a sphere seed. The normal coordinate of
    /// the chart starts at radial altitude. Tangential stretch is <=1.
    pub fn radius(self, p: Vec3, levels: i32) -> f32 {
        let style = self.pattern();
        let r = p.length().max(CHART);
        let mut q = (p.truncate() * (CHART / r)).extend(r - RADIUS);
        let mut width = style.cell;
        let (mut lo, mut hi) = (q.z - width * style.budget, q.z + width * style.budget);
        for _ in 0..levels.min(12) {
            // Clamp the new interval THROUGH the old one. Disjoint windows
            // collapse to the nearer endpoint, not an empty intersection.
            let band = width * style.budget;
            lo = (q.z - band).clamp(lo, hi);
            hi = (q.z + band).clamp(lo, hi);
            if lo == hi {
                break;
            }
            let uv = style.turn * (q.truncate() / width) + style.shift;
            q = self.bend(uv, q.z / width) * width;
            width /= style.zoom;
        }
        RADIUS + q.z.clamp(lo, hi)
    }

    pub(crate) fn wgsl(self, levels: String, color: bool) -> String {
        let Pattern {
            cell,
            budget,
            zoom,
            turn,
            shift,
        } = self.pattern();
        let [a, b, c, d] = turn.to_cols_array();
        let [dx, dy] = shift.to_array();

        let bend = match self {
            Self::Blister => {
                "let cap=normalize(vec3f(t,1.83))*clamp(1.51-h,0.,1.83);
                q=vec3f(cap.xy,1.27-cap.z)*width;"
            }
            Self::Stair => {
                "let diag=t.x*0.9367497+h*0.35;
                let rise=h*0.9367497-t.x*0.35;
                let tread=(abs(fract(diag+0.3275)*4.-2.)-1.)*0.25;
                q=vec3f(tread*0.9367497-rise*0.35,t.y,tread*0.35+rise*0.9367497)*width;"
            }
            Self::Stamp => {
                "let v=vec3f(t,h-0.48);
                let m=0.936/max(0.72,length(v))-0.30;
                q=(v*m+vec3f(0.,0.,0.36))*width;"
            }
            Self::Curl => {
                "let theta=t.x/1.7;
                let z=clamp(h,-0.59,0.59);
                let arc=1.11+sign(t.x)*z;
                let c=cos(theta);
                q=vec3f(arc*sin(theta),t.y,z*c+sign(t.x)*1.11*(c-1.))*width;"
            }
        };
        let trap = if color {
            "if j<3 {orbit+=vec3f(length(t),abs(h),t.y)*1.3;}"
        } else {
            ""
        };
        format!(
            "
        {{
            let r=max(length(p.xyz),{CHART:?});
            var q=vec3f(p.xy*({CHART:?}/r),r-{RADIUS:?});
            var width={cell:?};
            var limits=q.zz+vec2f(-width,width)*{budget:?};
            for(var j=0;j<min(12,{levels});j++){{
                limits=clamp(q.zz+vec2f(-{budget:?},{budget:?})*width,limits.xx,limits.yy);
                if limits.x==limits.y {{break;}}
                let uv=mat2x2f({a:?},{b:?},{c:?},{d:?})*(q.xy/width)+vec2f({dx:?},{dy:?});
                let t=abs(fract((uv+1.)*0.25)*4.-2.)-1.;
                let h=q.z/width;
                {trap}
                {bend}
                width/={zoom:?};
            }}
            p=vec4f(0.,0.,{RADIUS:?}+clamp(q.z,limits.x,limits.y),p.w);
        }}"
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relief_codec() {
        use crate::{Fold, IntValue};
        for profile in [Relief::Blister, Relief::Stair, Relief::Stamp, Relief::Curl] {
            let mut bytes = vec![];
            Fold::Relief {
                profile,
                levels: IntValue::Const(9),
            }
            .encode(&mut bytes);
            let (decoded, n) = Fold::decode_at(&bytes, 0).unwrap();
            let mut encoded = vec![];
            decoded.encode(&mut encoded);
            assert_eq!(n, bytes.len());
            assert_eq!(bytes, encoded);
            bytes[1] = 4;
            assert!(Fold::decode_at(&bytes, 0).is_none());
        }
    }

    #[test]
    fn bends_do_not_stretch_across_seams() {
        let mut seed = 76667_u32;
        let mut sample = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            seed as f32 / u32::MAX as f32 * 2. - 1.
        };
        for profile in [Relief::Blister, Relief::Stair, Relief::Stamp, Relief::Curl] {
            let style = profile.pattern();
            assert!(style.cell * style.budget < RADIUS - CHART);
            let f = |p: Vec3| profile.bend(p.truncate(), p.z);
            for j in 0..8192 {
                let mut a = vec3(sample(), sample(), sample()) * 3.;
                if j % 2 == 0 {
                    a.x = ((j / 2) % 5) as f32 - 2.;
                }
                let delta = vec3(sample(), sample(), sample()) * [0.0001, 0.01, 0.1, 1.][j / 2 % 4];
                assert!(
                    f(a - delta).distance(f(a + delta)) <= 2. * delta.length() + 0.000003,
                    "{profile:?} {a} {delta}"
                );
            }
        }
    }
}
