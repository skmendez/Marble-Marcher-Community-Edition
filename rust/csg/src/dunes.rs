//! Wind-driven, asymmetric ridge fields. See SAND.md for the step bound.
use glam::Vec3;
pub const BASE: f32 = 3.78;
pub const LIP: f32 = 1.65;
pub const SEED: f32 = BASE / LIP;

fn ramp(x: f32, k: f32) -> f32 {
    x.max(0.) + (k - x.abs()).max(0.).powi(2) * (0.25 / k)
}

// The wrap lies halfway down a straight slip face. Both the value and
// derivative match there. Round the trough more than the knife edge.
fn crest(x: f32) -> f32 {
    let v = (x + 0.17).rem_euclid(1.) - 0.17;
    v / 0.66 + (ramp(-v, 0.12) - ramp(v - 0.66, 0.022)) / (0.66 * 0.34)
}

pub fn height(q: Vec3, phase: f32) -> f32 {
    let (u, v, w) = (0.8 * q.x + 0.6 * q.z, q.y, 0.6 * q.x - 0.8 * q.z);
    let t = phase * std::f32::consts::TAU;
    let a =
        u + 0.30 * (2.07 * v + 0.61 * w + t).sin() + 0.13 * (4.28 * v - 0.96 * w - 2. * t).sin();
    let b = 0.75 * u
        + 0.65 * v
        + 0.23 * (2.15 * w + 0.82 * v - t).sin()
        + 0.07 * (3.7 * u + v + t).sin();
    let c = 0.94 * u - 0.34 * v + 0.13 * (3.1 * w + 1.6 * v + 2. * t).sin();
    let high = 0.31 * crest(a / 1.68 - 4. * phase);
    let low = 0.22 * crest(b / 1.33 - 7. * phase);
    low + ramp(high - low, 0.055)
        + 0.03 * crest(c / 0.74 - 11. * phase)
        + 0.06 * (0.9 * v + 0.61 * w + 0.31 * u).sin()
}

pub fn radius(p: Vec3, phase: f32) -> f32 {
    let r = p.length();
    if r < 3.56 {
        return 3.63 / LIP;
    }
    (r - height(p * (4. / r), phase)).max(3.63) / LIP
}

/// The crossing ridge profile shared by spherical dune fields. Expects
/// a local vec3f named q. Exposes the displacement in height, the wrapped
/// phases in x and individual heights in ridges for Sirocco's sand shader.
pub fn height_wgsl(phase: &str) -> String {
    r#"        let u=.8*q.x+.6*q.z;
        let v=q.y;
        let w=.6*q.x-.8*q.z;
        let phase=PHASE;
        let t=phase*6.28318530718;
        let a=u+.30*sin(2.07*v+.61*w+t)+.13*sin(4.28*v-.96*w-2.*t);
        let b=.75*u+.65*v+.23*sin(2.15*w+.82*v-t)+.07*sin(3.7*u+v+t);
        let c=.94*u-.34*v+.13*sin(3.1*w+1.6*v+2.*t);
        let x=fract(vec3f(a/1.68,b/1.33,c/.74)-phase*vec3f(4.,7.,11.)+.17)-.17;
        let toe=max(.12-abs(x),vec3f(0.));
        let lip=max(.022-abs(x-.66),vec3f(0.));
        let wave=x/.66+(max(-x,vec3f(0.))+toe*toe*(.25/.12)
                       -max(x-.66,vec3f(0.))-lip*lip*(.25/.022))/(.66*.34);
        let ridges=wave*vec3f(.31,.22,.03);
        let mixWidth=max(0.,.055-abs(ridges.x-ridges.y));
        let height=max(ridges.x,ridges.y)+mixWidth*mixWidth*(.25/.055)
                   +ridges.z+.06*sin(.9*v+.61*w+.31*u);"#.replace("PHASE", phase)
}

pub(crate) fn wgsl(phase: String) -> String {
    r#"{
    let r=length(p.xyz);
    var radial=3.63;
    if r>=3.56 {
        let q=p.xyz*(4./r);
WAVES
        radial=max(radial,r-height);
    }
    p=vec4f(radial/1.65,0.,0.,p.w);
}"#
    .replace("WAVES", &height_wgsl(&phase))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn seamless_and_nonexpanding() {
        for j in -8..=8 {
            let x = j as f32 - 0.17;
            assert!((crest(x + 0.001) + crest(x - 0.001) - 2. * crest(x)).abs() < 0.00001);
        }
        for i in 0..8192 {
            let z = 1. - (2 * i + 1) as f32 / 8192.;
            let (s, c) = (i as f32 * 2.399963).sin_cos();
            let a = (1. - z * z).sqrt();
            let d = Vec3::new(s * a, z, c * a);
            let p = d * (3.4 + ((i * 37) % 77) as f32 * 0.012);
            let phase = (i % 63) as f32 / 63.;
            let h = height(d * 4., phase);
            assert!((-0.06..0.42).contains(&h));
            assert!((h - height(d * 4., phase + 1.)).abs() < 0.00001);
            let f =
                |v: Vec3| (radius(p + v * 0.0005, phase) - radius(p - v * 0.0005, phase)) * 1000.;
            assert!(Vec3::new(f(Vec3::X), f(Vec3::Y), f(Vec3::Z)).length() <= 1.001);
        }
    }
}
