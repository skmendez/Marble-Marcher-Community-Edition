//! The cabin steers about the local vertical. The shell can rotate, slip
//! and leave the ground without moving the chase camera around the axle.
use super::*;
use glam::DQuat;

pub(super) struct Drive {
    up: DVec3,
    heading: DVec3,
    yaw_rate: f64,
    lean: f64,
    pitch: f64,
    pub(super) arm: f64,
    zoom: f64,
    supported: f64,
    freewheel: bool,
}

impl Default for Drive {
    fn default() -> Self {
        Self {
            up: DVec3::Y,
            heading: -DVec3::Z,
            yaw_rate: 0.,
            lean: 0.,
            pitch: 0.31,
            arm: HULL * 11.6,
            zoom: HULL * 11.6,
            supported: 0.,
            freewheel: false,
        }
    }
}

#[wasm_bindgen]
impl Flight {
    pub fn rolling(&self) -> bool {
        self.mode == Mode::Roll
    }

    pub fn start_roll(&mut self) {
        if self.rolling() {
            return;
        }
        // Overview cameras have no ship on screen. Use the same entry
        // point as the gallery's landing action before taking the wheel.
        if self.sand_overview() {
            self.land_sand();
        } else if let Some(i) = self.overview {
            if i == SUN {
                self.visit_sun(1);
            } else {
                self.visit(i, true);
            }
        }
        self.manual(true);
        self.mode = Mode::Roll;
        self.thrust = Vec3::ZERO;
        self.bank = Vec3::ZERO;
        let i = self.nearest();
        let up = self.vertical(i, self.ephemeris(self.time + STEP)[i]);
        if self.contact {
            self.ground_up = self.outward(i, self.p - self.bodies[i].p).as_vec3();
        }
        let forward = (self.attitude * Vec3::NEG_Z).as_dvec3();
        let right = (self.attitude * Vec3::X).as_dvec3();
        let heading = if forward.dot(up).abs() > 0.985 {
            up.cross(right)
        } else {
            forward
        };
        self.drive.up = up;
        self.drive.heading = tangent(up, heading);
        self.drive.yaw_rate = 0.;
        self.drive.lean = 0.;
        self.drive.pitch = 0.31;
        self.drive.arm = HULL * 11.6;
    }

    /// The span ratio is independent of viewport size and event rate.
    pub fn zoom_roll(&mut self, ratio: f64) {
        if self.rolling() && ratio.is_finite() && ratio > 0. {
            self.drive.zoom = (self.drive.zoom / ratio).clamp(HULL * 5.5, HULL * 32.);
        }
    }
}

impl Flight {
    pub(super) fn reset_touchdown(&mut self, freewheel: bool) {
        self.drive.supported = 0.;
        self.drive.freewheel = freewheel;
    }

    /// Require sustained support after an unpowered touchdown. A rounded
    /// zero on the altimeter can mean a near miss, or a gap of millimetres
    /// between contacts as the sand retreats under a moving hull.
    pub(super) fn coast_touchdown(&mut self, i: usize, thrusting: bool) {
        if !self.contact {
            if (self.drive.supported > 0. || self.drive.freewheel)
                && self.gap_to(i, self.p, &self.bodies) > 0.0003
            {
                self.reset_touchdown(false);
            }
            return;
        }
        let rel = self.v - self.bodies[i].v;
        let n = self.ground_up.as_dvec3();
        if self.drive.freewheel
            || thrusting
            || rel.length() > 0.4
            || rel.dot(n).abs() > 0.02
            || n.dot(self.vertical(i, self.ephemeris(self.time + STEP)[i])) < 0.25
        {
            self.drive.supported = 0.;
            return;
        }
        self.drive.supported += STEP;
        if self.drive.supported >= 0.16 {
            self.start_roll();
        }
    }

    fn vertical(&self, i: usize, next: Body) -> DVec3 {
        let local = (next.v - self.bodies[i].v) / STEP - self.acceleration(self.p, &self.bodies);
        local
            .try_normalize()
            .unwrap_or_else(|| (self.attitude * Vec3::Y).as_dvec3())
    }

    pub(super) fn align_heading(&mut self) {
        let up = self.ground_up.as_dvec3();
        self.hull = camera_rotation(tangent(up, self.drive.heading).as_vec3(), self.ground_up);
        self.trim = self.hull;
    }

    pub(super) fn align_axle(&mut self) {
        let up = self
            .ground_up
            .as_dvec3()
            .try_normalize()
            .unwrap_or(self.drive.up);
        let mut frame = camera_rotation(tangent(up, self.drive.heading).as_vec3(), up.as_vec3());
        if self.fast_roll() {
            frame *= Quat::from_rotation_z(self.drive.lean as f32);
        }
        self.hull = self.hull.rotate_towards(frame, 3.8 * STEP as f32);
        self.trim = self.hull;
    }

    pub(super) fn drive_tick(&mut self, steer: f64, gas: f64, i: usize, next: Body) -> DVec3 {
        let base = (next.v - self.bodies[i].v) / STEP;
        let gravity = self.acceleration(self.p, &self.bodies) - base;
        let crossing = self.crossing();
        let practice = self.fast_roll();
        let tune = self.handling;
        let rel = self.v - self.bodies[i].v;
        let fast = if practice {
            (rel.length() / 0.70).clamp(0., 1.)
        } else if crossing {
            (rel.length() / 0.46).clamp(0., 1.)
        } else {
            0.
        };
        let drive = &mut self.drive;
        let up = (-gravity).try_normalize().unwrap_or(drive.up);
        // Parallel transport keeps a straight course through a pole. Yaw
        // follows the stick, including when stopped or backing up.
        let carry = DQuat::from_rotation_arc(drive.up, up);
        // A small correction stays precise at speed. At full lock the
        // minimum radius is set by the available lateral acceleration.
        let (yaw, response) = if practice {
            let limit = (0.50 * tune.carve / rel.length().max(0.1)).min(2.35);
            let stick = steer * (1. - 0.42 * fast * (1. - steer.abs()));
            (stick * limit, 18.)
        } else {
            (steer * (2.1 - 1.17 * fast), 14.)
        };
        drive.yaw_rate += (yaw - drive.yaw_rate) * (1. - (-response * STEP).exp());
        let turn = DQuat::from_axis_angle(up, -drive.yaw_rate * STEP);
        drive.heading = tangent(up, turn * carry * drive.heading);
        drive.up = up;
        drive.arm += (drive.zoom * (1. + fast * 0.36) - drive.arm) * (1. - (-14. * STEP).exp());

        // Follow the grade gently. Local gravity sets the horizon so a
        // passing ridge or a wall cannot roll the view onto its side.
        let n = self.ground_up.as_dvec3().try_normalize().unwrap_or(up);
        let slope = if self.contact {
            n.dot(drive.heading)
        } else {
            0.
        };
        let pitch = if practice {
            // The cabin loads the outside wheel. Let the camera follow
            // the broad grade without chasing every suspension impulse.
            let load = if self.contact {
                drive.yaw_rate * rel.dot(drive.heading)
            } else {
                0.
            };
            drive.lean += (load.clamp(-0.64, 0.64) * 0.20 - drive.lean) * (1. - (-9. * STEP).exp());
            let slope = slope.clamp(-0.62, 0.62);
            let target =
                0.31 + 0.53 * slope + fast * 0.046 + (-rel.dot(up) * 0.58).clamp(-0.05, 0.26);
            drive.pitch += (target - drive.pitch) * (1. - (-8. * STEP).exp());
            drive.pitch
        } else if crossing {
            let fall = (-rel.dot(up) * 0.7).clamp(-0.08, 0.28);
            0.315
                + 0.43 * slope.clamp(-0.68, 0.68)
                + 0.23 * slope.max(0.) * (1. - fast)
                + fall
                + fast * 0.055
        } else {
            0.285 + slope.clamp(-0.65, 0.65) * 0.72
        };
        let mut aim = drive.heading;
        if practice && rel.dot(drive.heading) > 0.1 {
            // Keep a little of the actual line of travel in frame in a slide.
            aim = aim.lerp(tangent(up, rel), 0.22 * fast).normalize_or_zero();
        }
        let look = aim * pitch.cos() - up * pitch.sin();
        let view = camera_rotation(look.as_vec3(), up.as_vec3());
        self.attitude = self
            .attitude
            .slerp(view, 1. - (-10. * STEP as f32).exp())
            .normalize();

        if !self.contact {
            return DVec3::ZERO;
        }
        if gas != 0. {
            self.park = false;
        }
        if self.park {
            return DVec3::ZERO;
        }

        // Motor and lateral grip act only along the ground. Keep the
        // velocity through a crest and let gravity bring the hull back.
        let forward = tangent(n, drive.heading);
        let side = forward.cross(n);
        let speed = rel.dot(forward);
        if practice {
            let flat = rel - n * rel.dot(n);
            let grade = gravity - n * gravity.dot(n);
            if gas == 0. && flat.length() < 0.008 && grade.length() < tune.friction * 0.01 {
                self.park = true;
                return DVec3::ZERO;
            }
            let top = tune.speed * if gas < 0. { 0.005 } else { 0.01 };
            let brake = gas * speed < 0. && speed.abs() > 0.01;
            // Brake to walking pace before engaging reverse. The motor falls off
            // near cruise speed and cannot pump a sideways slide.
            let effort = if brake {
                (0.46 * gas.abs()).min(speed.abs() / STEP)
            } else {
                let v = flat.length() / top;
                gas.abs() * tune.accel * 0.01 * (1. - v.powi(3)).max(0.)
            };
            // Let the tail step out under power. Lifting tucks the
            // nose back in, even before the Orb has shed much speed.
            let load = gas.max(0.) * fast;
            let grip = (0.72 - 0.18 * load) * tune.carve;
            let turn = (rel.dot(side) * (14. - 8.8 * load)).clamp(-grip, grip);
            // At full power the motor compensates rolling drag. This
            // leaves all combinations of acceleration and friction usable.
            let drag = tune.friction * 0.01 * (1. - gas.abs())
                + (flat.length() - top).clamp(0., 0.30) * gas.abs();
            return forward * (gas.signum() * effort)
                - side * turn
                - flat.normalize_or_zero() * drag.min(flat.length() / STEP);
        }
        if crossing {
            // Neutral lets gravity work. Pull against motion to brake.
            let braking = gas * speed < 0.;
            let sand = self.p.z > 5.1;
            let ceiling = if gas < 0. {
                0.20
            } else if sand {
                0.415
            } else {
                0.34
            };
            let effort = (1. - (speed.abs() / ceiling).powi(2)).max(0.);
            let motor = gas * if braking { 0.26 } else { 0.124 * effort };
            let court = (2.30..4.6).contains(&self.p.z);
            let drag = if sand {
                0.048
            } else if court {
                0.23
            } else {
                0.064
            };
            let grip = if sand { 0.145 } else { 0.21 };
            let lateral = rel.dot(side);
            let flat = rel - n * rel.dot(n);
            let grade = gravity - n * gravity.dot(n);
            let resistance = if court { 0.025 } else { 0.012 };
            if gas == 0. && flat.length() < 0.009 && grade.length() < 0.024 {
                self.park = true;
                return DVec3::ZERO;
            }
            return forward * motor
                - side * (lateral * 5.).clamp(-grip, grip)
                - flat * drag
                - flat.normalize_or_zero() * resistance;
        }
        let target = gas * if gas >= 0. { 0.225 } else { 0.14 };
        let motor = ((target - speed) * 2.6).clamp(-0.145, 0.145);
        let grip = (rel.dot(side) * 8.).clamp(-0.22, 0.22);
        let grade = gravity - n * gravity.dot(n);
        if gas == 0. && rel.length() < 0.004 && grade.length() < 0.17 {
            self.park = true;
            return DVec3::ZERO;
        }
        forward * motor - side * grip - grade.clamp_length_max(0.17)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn parked() -> Flight {
        let mut f = Flight::new();
        f.use_sirocco();
        f.visit_sirocco(1);
        f.start_roll();
        f.advance(0.7, 0., 0., 0., false);
        assert!(f.parked() && f.rolling());
        f
    }
    #[test]
    fn signed_drive_brakes_without_changing_heading() {
        for direction in [-1., 1.] {
            let mut f = parked();
            let start = f.p;
            let heading = f.drive.heading;
            // Stay on this face. At full throttle the crest is airborne
            // by the time the original motor reached cruising speed.
            f.advance(0.6, 0., 0., direction, false);
            let d = (f.p - start).dot(heading);
            assert!(d * direction as f64 > 0.05, "travel {d}");
            assert!(f.orb.roll.abs() > 0.001);
            assert!(f.drive.heading.dot(heading) > 0.99);
            assert_eq!(f.power(), 0.);
            let speed = f.speed(SAND);
            f.advance(0.08, 0., 0., 0., false);
            assert!(f.speed(SAND) > 0.9 * speed && f.speed(SAND) < speed);
            for _ in 0..100 {
                if f.speed(SAND) < 0.01 {
                    break;
                }
                f.advance(STEP, 0., 0., -direction, false);
            }
            f.advance(0.5, 0., 0., 0., false);
            assert!(f.parked(), "speed {} in {}", f.speed(SAND), f.mode());
            assert_eq!(f.mode(), "Roll");
        }
    }

    #[test]
    fn turn_in_place_zoom_and_launch() {
        for turn in [-1., 1.] {
            let mut f = parked();
            let dir = f.drive.heading;
            let right = dir.cross(f.drive.up);
            let p = f.p;
            let arm = f.p.distance(f.eye(false));
            f.zoom_roll(2.);
            f.advance(0.75, turn, 0., 0., false);
            assert!(
                f.parked() && f.p.normalize().distance(p.normalize()) < 1e-8,
                "p {:?} q {:?} park {}",
                p,
                f.p,
                f.park
            );
            assert!(f.drive.heading.dot(right) * turn as f64 > 0.9);
            assert!((f.attitude * Vec3::NEG_Z).as_dvec3().dot(right) * turn as f64 > 0.74);
            assert!(f.p.distance(f.eye(false)) < arm * 0.52);
            f.zoom_roll(0.25);
            f.advance(0.5, 0., 0., 0., false);
            assert!(f.p.distance(f.eye(false)) > arm * 1.9);
            f.orbit();
            assert!(!f.rolling());
            f.advance(1., 0., 0., 0., false);
            assert_eq!(f.mode(), "Orbit burn");
        }
    }

    #[test]
    fn no_air_thrust_or_camera_impulse() {
        let mut f = Flight::new();
        f.use_sirocco();
        f.visit_sirocco(2);
        f.start_roll();
        f.look(0.7, 0.2, 0.3);
        f.gesture(1., 1., 1.);
        for _ in 0..10 {
            f.advance(1., 1., 1., 1., true);
        }
        assert!((f.distance(SAND) - local::ORBIT).abs() < 0.0001);
        assert_eq!(f.power(), 0.);
        f.manual(true);
        assert_eq!(f.mode(), "Assist");
    }

    #[test]
    fn slip_face_coast_touchdown_and_deliberate_freewheel() {
        let mut f = Flight::new();
        f.use_sirocco();
        f.visit_sirocco(1);
        f.manual(false);
        let n = f.outward(SAND, f.p);
        f.v = tangent(n, (f.attitude * Vec3::NEG_Z).as_dvec3()) * 0.092;
        f.advance(0.10, 0., 0., 0., false);
        assert!(!f.rolling());
        f.advance(0.25, 0., 0., 0., false);
        assert!(f.rolling() && f.speed(SAND) > 0.01);
        f.manual(false);
        f.advance(1., 0., 0., 0., false);
        assert_eq!(f.mode, Mode::Coast);
        // A genuine gap arms the next touchdown. Even if the display
        // rounds the height to zero, do not capture before contact.
        f.p += f.p.normalize() * 0.003;
        f.v = DVec3::ZERO;
        f.contact = false;
        f.advance(0.2, 0., 0., 0., false);
        assert_eq!(f.mode, Mode::Coast);
        f.advance(1., 0., 0., 0., false);
        assert!(f.rolling());
    }

    #[test]
    fn falls_onto_moving_dunes_and_stays_in_roll() {
        let mut f = Flight::new();
        f.use_sirocco();
        f.start_roll();
        for _ in 0..8 {
            f.advance(1., 0., 0., 0., false);
            assert_eq!(f.mode(), "Roll");
        }
        assert!(f.parked() && f.clearance() < 0.001);
        let p = f.p;
        for _ in 0..120 {
            f.advance(1. / 30., 0.35, 0., 0.92, false);
            assert!(f.gap(f.p, &f.bodies) >= -SKIN);
        }
        assert!(f.p.distance(p) > 0.20);
    }
}
