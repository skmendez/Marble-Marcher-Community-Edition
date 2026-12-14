//! The Crossing is a single continuous run in Sirocco's body frame.
use super::*;
use crate::crossing::{DECK, PAD, SEAL, WELL};

#[derive(Default)]
pub(super) struct Run {
    checkpoint: u8,
    seals: u8,
    pad: u8,
    charge: f64,
    returns: u32,
    finished: bool,
}

#[wasm_bindgen]
impl Flight {
    pub fn use_crossing(&mut self, saved: u8) {
        self.set_gallery(Gallery::Crossing);
        self.course = Run::default();
        if matches!(saved, 4..=7 | 11) {
            self.course.seals = saved & 3;
            self.course.checkpoint = saved / 4;
        }
        self.return_to_stone();
    }

    pub fn return_to_stone(&mut self) {
        if !self.crossing() {
            return;
        }
        if self.course.finished {
            self.course = Run::default();
        }
        self.course.pad = 0;
        self.course.charge = 0.;
        self.course.returns += 1;
        let (z, pitch) = match self.course.checkpoint {
            0 => (8.02, 0.65),
            1 => (4.11, 0.31),
            _ => (2.47, 0.34),
        };
        // Descend onto the actual inflated CSG, including the curved bed.
        let mut p = dvec3(0., 46.4, z);
        for _ in 0..28 {
            let slack = self.temple(p) - HULL - 1.5 * SKIN;
            p.y -= slack;
            if slack.abs() < 0.000002 {
                break;
            }
        }
        self.attitude = camera_rotation(Vec3::new(0., -pitch, -1.), Vec3::Y);
        self.start_at(SAND, p, true);
        self.start_roll();
        self.align_heading();
    }

    pub fn crossing_progress(&self) -> u8 {
        if self.course.finished {
            12
        } else {
            self.course.checkpoint * 4 + self.course.seals
        }
    }
    pub fn on_seal(&self) -> u8 {
        self.course.pad
    }
    pub fn returns(&self) -> u32 {
        self.course.returns
    }
    /// Position in metres and the chase heading, for the court compass.
    pub fn crossing_pose(&self) -> Vec<f32> {
        let v = self.attitude * Vec3::NEG_Z;
        vec![
            self.p.x as f32 * 100.,
            self.p.z as f32 * 100.,
            v.x.atan2(-v.z),
        ]
    }
}

impl Flight {
    pub(crate) fn seal_mask(&self) -> u8 {
        self.course.seals
    }
    pub(crate) fn crossing(&self) -> bool {
        self.gallery == Gallery::Crossing
    }

    pub(crate) fn seal_charge(&self) -> f64 {
        self.course.charge
    }

    // Only advance from physical contact with the landing or the seals.
    // Flying over the sun dial or falling below the bridge never counts.
    pub(super) fn visit_stones(&mut self, last_z: f64) {
        let p = (self.p.as_vec3() - sirocco::CENTRE) * 100.;
        let on_sand = self.contact && p.y < 39. && self.temple(self.p) > HULL + 3. * SKIN;
        let slow = self.speed(SAND) < 0.10;
        let run = &mut self.course;
        let deck = self.contact && (p.y - DECK - HULL as f32 * 100.).abs() < 0.12;
        if deck && (242. ..442.).contains(&p.z) && p.x.abs() < 94. {
            run.checkpoint = run.checkpoint.max(1);
        }
        let on_pad = deck && (p.x.abs() - SEAL).hypot(p.z - WELL) < PAD;
        run.pad = if !on_pad {
            0
        } else if p.x < 0. {
            1
        } else {
            2
        };
        // The bronze responds to a slow pass. No button or power-up.
        if on_pad && slow && run.seals & run.pad == 0 {
            run.charge = (run.charge + STEP / 0.45).min(1.);
            if run.charge >= 1. {
                run.seals |= run.pad;
            }
        } else {
            run.charge = 0.;
        }
        if run.seals == 3 && p.z < 259. && p.x.abs() < 36. && self.contact && p.y > 37. {
            run.checkpoint = 2;
        }
        if run.seals == 3 && last_z > 0. && self.p.z <= 0. && p.x.hypot(p.y - 59.5) < 42.9 {
            run.finished = true;
            return;
        }
        let missed = on_sand
            || p.y < 21.
            || p.x.abs() > 109.
            || p.z > 835.
            || p.z < 0.
            || (p.z < 484. && p.y < 49. && p.z > 265.)
            || (p.z < 204. && run.seals != 3)
            || (p.z < 220. && p.x.abs() > 48.);
        if missed {
            self.return_to_stone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(stage: u8) -> Flight {
        let mut f = Flight::new();
        f.use_crossing(stage);
        assert!(f.rolling() && f.parked());
        f
    }

    fn drive(f: &mut Flight, seconds: f64, gas: f32) {
        for _ in 0..(seconds / STEP).round() as usize {
            f.advance(STEP, 0., 0., gas, false);
            assert_eq!(f.power(), 0.);
        }
    }

    #[test]
    fn carry_speed_up_the_ramp() {
        for (gas, clear) in [(0.25, false), (0.5, true), (0.7, true), (1., true)] {
            let mut f = run(0);
            for _ in 0..2100 {
                f.advance(STEP, 0., 0., gas, false);
                if f.returns() != 1 || f.crossing_progress() > 0 {
                    break;
                }
            }
            assert_eq!(
                f.crossing_progress(),
                if clear { 4 } else { 0 },
                "throttle {gas}"
            );
            assert_eq!(f.returns(), if clear { 1 } else { 2 });
            assert_eq!(f.parked(), !clear);
        }
    }

    #[test]
    fn carry_brake_and_airborne_controls() {
        let mut coast = run(4);
        let mut brake = run(4);
        for f in [&mut coast, &mut brake] {
            drive(f, 1.4, 1.);
        }
        let before = coast.speed(SAND);
        drive(&mut coast, 0.4, 0.);
        drive(&mut brake, 0.4, -1.);
        assert!(coast.speed(SAND) > 0.8 * before);
        assert!(brake.speed(SAND) < 0.3 * before);
        let mut a = run(0);
        let mut b = run(0);
        for f in [&mut a, &mut b] {
            drive(f, 10., 1.);
            assert!(!f.contact);
        }
        a.advance(0.7, 1., 1., 1., true);
        b.advance(0.7, 0., 0., 0., false);
        assert_eq!(a.p, b.p);
        assert_eq!(a.v, b.v);
    }

    // Aim and brake through the ordinary joystick inputs. No teleports,
    // pose writes or checkpoint loads between the hill and the gate.
    fn steer_to(f: &mut Flight, x: f32, z: f32) {
        for _ in 0..640 {
            let p = f.crossing_pose();
            let d = (x - p[0]).hypot(z - p[1]);
            let speed = f.speed(SAND) as f32 * 100.;
            if d < 5. && speed < 0.9 {
                drive(f, 0.3, 0.);
                return;
            }
            let angle = (x - p[0]).atan2(p[1] - z) - p[2];
            let stick = (angle.sin().atan2(angle.cos()) * 1.65).clamp(-1., 1.);
            let gas = if d < 2. + speed * speed / 48. {
                if speed > 0.9 {
                    -1.
                } else {
                    0.
                }
            } else if angle.cos() > 0.9 {
                1.
            } else {
                0.
            };
            f.advance(0.025, stick, 0., gas, false);
            assert_eq!(f.returns(), 1);
        }
        panic!("missed ({x},{z}) at {:?}", f.crossing_pose());
    }

    #[test]
    fn cross_sirocco_both_directions() {
        for side in [-1., 1.] {
            let mut f = run(0);
            drive(&mut f, 10., 1.);
            for _ in 0..500 {
                if f.speed(SAND) < 0.009 {
                    break;
                }
                f.advance(STEP, 0., 0., -1., false);
            }
            drive(&mut f, 0.4, 0.);
            assert_eq!(f.crossing_progress(), 4);
            steer_to(&mut f, 49. * side, 386.);
            steer_to(&mut f, 62. * side, 333.);
            let first = if side > 0. { 2 } else { 1 };
            assert_eq!(f.on_seal(), first);
            drive(&mut f, 0.55, 0.);
            assert_eq!(f.seal_mask(), first);
            for (x, z) in [(53., 282.), (0., 272.), (-53., 282.), (-62., 333.)] {
                steer_to(&mut f, x * side, z);
            }
            drive(&mut f, 0.55, 0.);
            assert_eq!(f.seal_mask(), 3);
            for (x, z) in [(-56., 282.), (0., 269.), (0., 248.)] {
                steer_to(&mut f, x * side, z);
            }
            assert_eq!(f.crossing_progress(), 11);
            drive(&mut f, 12., 1.);
            assert_eq!(f.crossing_progress(), 12);
            assert_eq!(f.returns(), 1);
            f.return_to_stone();
            assert_eq!(f.crossing_progress(), 0);
        }
    }

    #[test]
    fn brake_on_the_bronze() {
        let mut f = run(4);
        f.p.x = 0.62;
        f.p.z = 3.45;
        f.v = -DVec3::Z * 0.215;
        f.park = false;
        drive(&mut f, 0.8, 1.);
        assert_eq!(f.on_seal(), 2);
        assert_eq!(f.seal_charge(), 0.);
        assert_eq!(f.seal_mask(), 0);
        drive(&mut f, 0.68, -1.);
        drive(&mut f, 0.6, 0.);
        assert_eq!(f.seal_mask(), 2);
        f.return_to_stone();
        assert_eq!(f.crossing_progress(), 6);
    }

    #[test]
    fn unchanged_gravity_and_clean_launch() {
        let mut f = run(11);
        let mut local = Flight::new();
        local.use_sirocco();
        for gas in [0.65, 0.74, 0.8, 0.88, 0.97, 1.] {
            f.use_crossing(11);
            for _ in 0..2000 {
                let p = f.p;
                assert_eq!(
                    f.acceleration(p, &f.bodies),
                    local.acceleration(p, &local.bodies)
                );
                f.advance(STEP, 0., 0., gas, true);
                assert!(f.p.distance(p) < 0.004, "jumped from {p:?} to {:?}", f.p);
                if f.crossing_progress() == 12 {
                    break;
                }
            }
            assert_eq!(f.crossing_progress(), 12);
        }
    }

    #[test]
    fn recall_keeps_seals_and_only_accepts_checkpoints() {
        for stage in [0, 4, 5, 6, 7, 11, 12, 255] {
            let mut f = run(stage);
            let accepted = if stage >= 12 { 0 } else { stage };
            assert_eq!(f.crossing_progress(), accepted);
            if (4..=7).contains(&stage) {
                for _ in 0..1200 {
                    f.advance(STEP, 0., 0., 1., false);
                    if f.returns() > 1 {
                        break;
                    }
                }
                assert_eq!(f.returns(), 2);
            } else {
                f.return_to_stone();
            }
            assert!(f.parked() && f.rolling());
            assert_eq!(f.crossing_progress(), accepted);
            assert_eq!(f.seal_charge(), 0.);
        }
    }
}
