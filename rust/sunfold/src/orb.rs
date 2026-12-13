//! Orb B2's visual suspension. Work in the source model's metres inside
//! the existing collision sphere. No suspension force feeds back into flight.
#[cfg(any(test, target_arch = "wasm32"))]
use glam::Vec2;
use std::f32::consts::TAU;

pub(crate) const TRAVEL: f32 = 0.285;

#[derive(Default)]
pub(crate) struct Orb {
    pub roll: f32,
    pub stroke: f32,
    rate: f32,
    velocity: f32,
}

impl Orb {
    pub fn at(roll: f32, stroke: f32) -> Self {
        Self {
            roll,
            stroke,
            ..Self::default()
        }
    }

    pub fn tick(&mut self, dt: f32, ground_rate: Option<f32>, impulse: f32) {
        // Slip at touchdown, then catch the moving ground. Keep a little
        // angular momentum on release without spinning the cabin.
        let target = ground_rate.unwrap_or(0.);
        let slew = if ground_rate.is_some() { 36. } else { 6. };
        self.rate += (target - self.rate).clamp(-slew * dt, slew * dt);
        self.roll = (self.roll + self.rate * dt) % TAU;
        // A critically damped seat, driven by changes in vertical velocity.
        self.velocity -= impulse;
        self.velocity += (-100. * self.stroke - 20. * self.velocity) * dt;
        self.stroke += self.velocity * dt;
        if self.stroke.abs() > TRAVEL {
            self.stroke = self.stroke.signum() * TRAVEL;
            self.velocity = 0.;
        }
    }

    #[cfg(test)]
    pub fn moving(&self) -> bool {
        self.rate.abs() > 0.01 || self.stroke.abs() > 0.002 || self.velocity.abs() > 0.01
    }

    // One solution for both discs, once per frame. The fixed-length slat
    // connects a moving pin to a point on the fixed 2.37 m circular track.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub fn links(&self) -> [[f32; 4]; 3] {
        let rail = 2.37_f32;
        let bore = (2.035_f32.powi(2) - 1.515_f32.powi(2)).sqrt();
        let bolt = bore + 0.045;
        let sweep = (rail * rail + 1.65 * 1.65 - 1.31 * 1.31) / (2. * rail * 1.65);
        let span2 = rail * rail + bolt * bolt - 2. * rail * bolt * sweep;
        std::array::from_fn(|i| {
            let angle = std::f32::consts::FRAC_PI_2 - self.roll + i as f32 * TAU / 3.;
            let a = Vec2::from_angle(angle) * bolt + Vec2::Y * self.stroke;
            let r = a.length();
            let cos = (rail * rail + r * r - span2) / (2. * rail * r);
            let b = (a * cos + a.perp() * (1. - cos * cos).sqrt()) * (rail / r);
            let axis = (b - a).normalize();
            [a.x, a.y, axis.x, axis.y]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rigid_links_stay_on_track_at_both_stops() {
        for i in 0..120 {
            for stroke in [-TRAVEL, 0., TRAVEL] {
                let orb = Orb {
                    roll: i as f32 * TAU / 120.,
                    stroke,
                    ..Orb::default()
                };
                for [x, y, u, v] in orb.links() {
                    let end = Vec2::new(x, y) + Vec2::new(u, v) * 1.39738;
                    assert!((end.length() - 2.37).abs() < 0.00001);
                }
            }
        }
    }
}
