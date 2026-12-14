//! Settings are in metres, seconds and multiples of stock cornering grip.
//! Only the practice world accepts overrides.
use super::*;

#[derive(Clone, Copy)]
pub(super) struct Handling {
    pub speed: f64,
    pub friction: f64,
    pub accel: f64,
    pub carve: f64,
    pub gravity: f64,
}

impl Default for Handling {
    fn default() -> Self {
        Self {
            speed: 68.,
            friction: 4.,
            accel: 31.,
            carve: 1.,
            gravity: 10.,
        }
    }
}

#[wasm_bindgen]
impl Flight {
    pub fn tune_drive(
        &mut self,
        speed: f64,
        friction: f64,
        acceleration: f64,
        carving: f64,
        gravity: f64,
    ) {
        if self.gallery != Gallery::Drive
            || ![speed, friction, acceleration, carving, gravity]
                .iter()
                .all(|v| v.is_finite())
        {
            return;
        }
        self.handling = Handling {
            speed: speed.clamp(20., 110.),
            friction: friction.clamp(0., 20.),
            accel: acceleration.clamp(6., 55.),
            carve: carving.clamp(0.25, 2.),
            gravity: gravity.clamp(2., 30.),
        };
    }

    pub fn use_drive(&mut self, start: u8) {
        if self.gallery != Gallery::Drive {
            self.set_gallery(Gallery::Drive);
        }
        let (x, z, sign) = match start {
            1 => (0., 4.29, -1.),
            2 => (-1.72, -2.97, 1.),
            3 => {
                self.visit_sirocco(1);
                self.start_roll();
                self.align_heading();
                return;
            }
            4 => (1.36, 2.98, -1.),
            _ => (1.72, 2.98, -1.),
        };
        let p = dvec3(
            x,
            45. + crate::practice::FLOOR as f64 / 100. + HULL + 1.5 * SKIN,
            z,
        );
        self.attitude = camera_rotation(Vec3::new(0., -0.31, sign), Vec3::Y);
        self.start_at(SAND, p, true);
        self.start_roll();
        self.align_heading();
    }
}

impl Flight {
    pub(super) fn fast_roll(&self) -> bool {
        matches!(self.gallery, Gallery::Drive | Gallery::Sirocco)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn playground(start: u8) -> Flight {
        let mut f = Flight::new();
        f.use_drive(start);
        assert!(f.parked() && f.rolling());
        assert!(f.clearance() < SKIN * 3.);
        f
    }

    fn gas(f: &mut Flight, secs: f64, throttle: f32) {
        for _ in 0..(secs / STEP).round() as usize {
            f.advance(STEP, 0., 0., throttle, false);
            assert_eq!(f.power(), 0.);
        }
    }

    #[test]
    fn launch_slide_lift_brake_and_reverse() {
        let mut f = playground(0);
        gas(&mut f, 2., 1.);
        assert!((0.52..0.57).contains(&f.speed(SAND)));
        gas(&mut f, 2., 1.);
        assert!((0.66..0.69).contains(&f.speed(SAND)));
        let sideways = |ship: &Flight| ship.v.dot((ship.hull * Vec3::X).as_dvec3()).abs();
        f.advance(0.7, -1., 0., 1., false);
        assert!(sideways(&f) > 0.06);
        gas(&mut f, 0.3, 0.);
        assert!(sideways(&f) < 0.02);
        let p = f.p;
        gas(&mut f, 1.3, -1.);
        assert!(f.speed(SAND) < 0.065 && f.p.distance(p) < 0.5);
        let dir = (f.hull * Vec3::NEG_Z).as_dvec3();
        gas(&mut f, 0.85, -1.);
        assert!(f.v.dot(dir) < -0.18);
    }

    #[test]
    fn individual_sliders_change_the_run() {
        let mut f = playground(0);
        f.tune_drive(68., 4., 10., 1., 10.);
        gas(&mut f, 1., 1.);
        assert!((0.095..0.12).contains(&f.speed(SAND)));
        f.tune_drive(36., 4., 31., 1., 10.);
        gas(&mut f, 3., 1.);
        assert!((0.35..0.38).contains(&f.speed(SAND)));
        f.tune_drive(36., 15., 31., 1., 10.);
        gas(&mut f, 1., 0.);
        assert!((0.195..0.235).contains(&f.speed(SAND)));
        for carve in [0.25, 2.] {
            f.use_drive(0);
            f.tune_drive(68., 4., 31., carve, 10.);
            gas(&mut f, 4., 1.);
            f.advance(0.7, -1., 0., 1., false);
            assert_eq!(f.v.x < -0.25, carve > 1.);
        }
        f.tune_drive(68., 4., 31., 1., 3.);
        assert!((f.acceleration(f.p, &f.bodies).length() - 0.03).abs() < 0.002);
        f.tune_drive(0., 0., 0., 0., f64::NAN);
        assert_eq!(f.handling.gravity, 3.);
        f.use_sirocco();
        assert_eq!(f.handling.gravity, 10.);
    }

    #[test]
    fn ring_and_landing_with_standard_gravity() {
        let mut f = playground(1);
        gas(&mut f, 5.6, 1.);
        assert!(!f.contact);
        let mut ring = false;
        for _ in 0..900 {
            let last = f.p;
            f.advance(STEP, 0., 0., 1., false);
            assert!(last.distance(f.p) < 0.007);
            if last.z > 0.43 && f.p.z <= 0.43 {
                assert!(!f.contact && (f.p.y - 45.76).abs() < 0.23);
                ring = true;
            }
        }
        assert!(ring && f.contact && f.p.z < -2. && (f.p.y - 45.48 - HULL).abs() < 0.001);
    }

    #[test]
    fn full_lap_on_the_banking() {
        let mut f = playground(0);
        let mut north = false;
        let mut south = false;
        // Steer on the outside of the pylons using the normal game inputs.
        for _ in 0..1600 {
            let x = f.p.x;
            let z = f.p.z;
            let end = (z.abs() - 3.15).max(0.) * z.signum();
            let radius = x.hypot(end);
            let dir = (f.attitude * Vec3::NEG_Z).as_dvec3();
            let error = end.atan2(x) - ((radius - 1.96) / 0.65).atan() - dir.x.atan2(-dir.z);
            let feed = if end != 0. { -0.56 } else { 0. };
            let turn = feed + 2.8 * error.sin().atan2(error.cos());
            f.advance(0.025, turn as f32, 0., 1., false);
            assert!((1.60..2.10).contains(&radius) && f.p.y > 45.47);
            north |= z < -4.9;
            south |= z > 4.9;
        }
        assert!(north && south && f.p.x > 1.8);
    }

    #[test]
    fn repeated_dune_landings_and_extreme_settings() {
        for start in [0, 1, 2, 3, 4] {
            for (speed, drag, accel, carve, g) in [
                (68., 4., 31., 1., 10.),
                (110., 0., 55., 0.25, 2.),
                (20., 20., 6., 2., 30.),
            ] {
                let mut f = playground(start);
                f.tune_drive(speed, drag, accel, carve, g);
                let mut air = false;
                let mut land = false;
                for k in 0..1800 {
                    let p = f.p;
                    f.advance(STEP, 0., 0., 1., false);
                    let d = f.p.distance(p);
                    assert!(d < 0.015, "start {start} tick {k} moved {d}");
                    if k == 180 {
                        assert!(f.speed(SAND) > 0.02);
                    }
                    if !f.contact && f.clearance() > HULL {
                        air = true;
                    }
                    if f.contact && air {
                        land = true;
                    }
                }
                if start == 3 && speed == 68. {
                    assert!(air && land);
                }
            }
        }
    }
}
