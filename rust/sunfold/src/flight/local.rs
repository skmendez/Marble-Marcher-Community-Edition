//! One local two-body frame. The star lights this study but is not a
//! destination. Distances use the same 100 m unit as regular flight.
use super::*;
use crate::sirocco::{self, RADIUS as R};
use glam::DQuat;

pub const ORBIT: f64 = R + 4.5;
const GM: f64 = 0.10 * R * R;

#[wasm_bindgen]
impl Flight {
    pub fn use_sirocco(&mut self) {
        self.set_gallery(Gallery::Sirocco);
    }

    // The collision field gives a conservative step, not a height. Measure
    // straight down to the first surface, including the lintel above a gate.
    pub fn radar_height(&self) -> f64 {
        if !self.is_sirocco() {
            return self.clearance();
        }
        if self.contact {
            return 0.;
        }
        let up = self.p.normalize();
        let mut range = (self.p.length() - sirocco::BOUND).max(0.);
        for _ in 0..64 {
            let step = self.field(SAND, self.p - range * up);
            if step < SKIN {
                break;
            }
            range += step;
        }
        (range - HULL).max(0.)
    }

    pub fn visit_sirocco(&mut self, stop: usize) {
        if !self.is_sirocco() {
            return;
        }
        self.time = 0.;
        self.bodies = self.ephemeris(0.);
        self.wind(0.);
        let y = DVec3::Y;
        let (p, dir, park) = match stop {
            1 => {
                let ray = dvec3(-0.15, 1., 0.17).normalize();
                let mut h = R + 0.6;
                for _ in 0..28 {
                    h += (1.5 * SKIN - self.hull_gap(SAND, ray * h)) * 1.36;
                }
                (ray * h, tangent(ray, -DVec3::Z) - ray * 0.18, true)
            }
            2 => {
                let up = dvec3(0., 1., 0.30).normalize();
                (up * ORBIT, tangent(up, -DVec3::Z) - up * 0.68, false)
            }
            3 => {
                let up = dvec3(-0.42, 0.87, 0.25).normalize();
                (up * (R + 0.76), tangent(up, DVec3::X) - up * 0.2, false)
            }
            _ => (dvec3(0., R + 0.60, 2.95), -DVec3::Z - y * 0.079, false),
        };
        self.attitude = camera_rotation(dir.as_vec3(), p.as_vec3().normalize());
        self.start_at(SAND, p, park);
        if stop == 2 {
            self.v = tangent(p.normalize(), dir) * (GM / ORBIT).sqrt();
            self.manual(false);
        }
    }
}

impl Flight {
    pub(crate) fn is_sirocco(&self) -> bool {
        matches!(
            self.gallery,
            Gallery::Sirocco | Gallery::Crossing | Gallery::Drive
        )
    }
    pub(super) fn ephemeris(&self, t: f64) -> System {
        if !self.is_sirocco() {
            return system(t);
        }
        let mut b = [Body::default(); BODIES];
        b[SUN].p = dvec3(-151., 183., -430.);
        b
    }
    pub(super) fn primary(&self, p: DVec3, b: &System) -> usize {
        if self.is_sirocco() {
            SAND
        } else {
            nearest(p, b)
        }
    }
    pub(super) fn acceleration(&self, p: DVec3, b: &System) -> DVec3 {
        if self.is_sirocco() {
            -self.local_mu() * p / p.length().max(R - 1.).powi(3)
        } else {
            gravity(p, b)
        }
    }
    fn local_mu(&self) -> f64 {
        if self.gallery == Gallery::Drive {
            GM * (self.handling.gravity / 10.)
        } else {
            GM
        }
    }
    pub(super) fn mass_parameter(&self, i: usize) -> f64 {
        if self.is_sirocco() {
            self.local_mu()
        } else {
            MU[i]
        }
    }
    pub(super) fn engine_at(&self, p: DVec3, b: &System) -> f64 {
        if self.is_sirocco() {
            0.42 + 0.38 * ((p.length() - R) / 3.).clamp(0., 1.)
        } else {
            engine(p, b)
        }
    }
    pub(super) fn envelope_radius(&self, i: usize) -> f64 {
        if self.is_sirocco() {
            sirocco::BOUND
        } else {
            RADIUS[i]
        }
    }
    // Rotate the camera's local vertical by exactly the angle traversed
    // this tick. Free look and banking survive a complete revolution.
    pub(super) fn carry_horizon(&mut self, old: DVec3) {
        let q = DQuat::from_rotation_arc(old.normalize(), self.p.normalize()).as_quat();
        self.attitude = (q * self.attitude).normalize();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn flight(stop: usize) -> Flight {
        let mut f = Flight::new();
        f.use_sirocco();
        f.visit_sirocco(stop);
        f
    }
    fn advance(f: &mut Flight, seconds: f64) {
        for _ in 0..(seconds / STEP).round() as usize {
            f.tick(DVec3::ZERO, false);
        }
    }

    #[test]
    fn gate_is_solid_and_the_approach_flies_through() {
        let mut f = flight(0);
        assert!(f.field(SAND, dvec3(0., R + 0.595, 0.)) > HULL);
        assert!(f.field(SAND, dvec3(0.485, R + 0.595, 0.)) < 0.);
        let h = sirocco::dunes(f.p.as_vec3(), sand_phase(0.)) as f64 / 0.63 - HULL;
        assert!((f.radar_height() - h).abs() < 0.0001);
        for _ in 0..600 {
            f.advance(STEP, 0., 0., 1., false);
            assert!(!f.contact);
        }
        assert!(f.p.z < -0.5);
        f.p = dvec3(0., R + 1.8, 0.);
        assert!(f.radar_height() < 0.7);
    }

    #[test]
    fn manual_burn_matches_a_full_lap_of_the_chart() {
        let mut f = flight(2);
        let track = f.project(SAND, 0.03, 0., 0., 160., 5.);
        f.execute(SAND, 0.03, 0., 0., 5.);
        advance(&mut f, 160.);
        assert_eq!(f.mode, Mode::Coast);
        let error = DVec3::from_slice(&track[track.len() - 3..]).distance(f.p);
        assert!(error < 0.01, "forecast error {} m", error * 100.);
    }

    #[test]
    fn twenty_laps_and_small_phone_trims() {
        let mut f = flight(2);
        let lap = std::f64::consts::TAU * ORBIT / f.speed(SAND);
        for _ in 0..20 {
            advance(&mut f, lap);
            assert_eq!(f.mode, Mode::Coast);
            assert_eq!(f.thrust, Vec3::ZERO);
            assert!((f.distance(SAND) - ORBIT).abs() < 0.0001);
        }
        for span in [-0.115, 0.115] {
            let mut f = flight(2);
            f.gesture(0., 0., span);
            for _ in 0..320 {
                advance(&mut f, 1.);
                assert!((f.distance(SAND) - ORBIT).abs() < 1.1);
                assert_eq!(f.mode, Mode::Coast);
            }
        }
    }
    #[test]
    fn launch_transfer_and_land() {
        let mut f = flight(0);
        f.orbit();
        advance(&mut f, 35.);
        assert_eq!(f.mode, Mode::Coast, "r={} v={}", f.p.length(), f.v.length());
        assert!((f.distance(SAND) - ORBIT).abs() < 0.03);
        for m in [900., 250.] {
            let plan = f.plan_altitude(m, 3.);
            assert_eq!(plan.problem(), "");
            let arrival = plan.burns()[2];
            assert!(f.execute_altitude(m, 3.));
            let wait = arrival - f.clock() + 3.;
            advance(&mut f, wait);
            assert_eq!(f.mode, Mode::Coast);
            for _ in 0..200 {
                advance(&mut f, 1.);
                assert!(
                    (f.p.length() - R - m / 100.).abs() < 0.04,
                    "r={}",
                    f.p.length()
                );
            }
        }
        f.descend();
        advance(&mut f, 70.);
        assert!(f.parked(), "{} r={}", f.mode(), f.p.length());
    }
    #[test]
    fn start_points_clear_and_roll() {
        for stop in 0..4 {
            let mut f = flight(stop);
            assert!(f.gap(f.p, &f.bodies) >= 0., "stop {stop}");
            let saved = f.snapshot();
            assert!(f.restore(&saved));
            if stop == 1 {
                let p = f.p;
                advance(&mut f, 5.);
                assert!(f.parked() && f.clearance() < 0.001);
                f.advance(1., 0., 0., 1., false);
                assert!(!f.parked() && p.distance(f.p) > HULL);
            }
        }
    }
}
