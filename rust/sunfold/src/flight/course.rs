//! The Crossing is a single continuous run in Sirocco's body frame.
use super::*;
use crate::crossing::{DECK, PAD, SEAL, WELL};

#[derive(Default)]
pub(super) struct Run {
    checkpoint: u8,
    seals: u8,
    pad: u8,
    weight: f64,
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
        self.course.weight = 0.;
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
    pub fn weight(&self) -> f64 {
        if self.crossing() {
            self.course.weight
        } else {
            0.
        }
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

    pub(super) fn press_weight(&mut self, pressed: bool) {
        let target = if pressed { 1. } else { 0. };
        self.course.weight += (target - self.course.weight) * (1. - (-18. * STEP).exp());
    }

    // Only advance from physical contact with the landing or the seals.
    // Flying over the sun dial or falling below the bridge never counts.
    pub(super) fn visit_stones(&mut self, last_z: f64) {
        let p = (self.p.as_vec3() - sirocco::CENTRE) * 100.;
        let on_sand = self.contact && p.y < 39. && self.temple(self.p) > HULL + 3. * SKIN;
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
        if run.weight > 0.65 {
            run.seals |= run.pad;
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

    fn drive(f: &mut Flight, seconds: f64, gas: f32, heavy: bool) {
        for _ in 0..(seconds / STEP).round() as usize {
            f.advance(STEP, 0., 0., gas, heavy);
            assert_eq!(f.power(), 0.);
        }
    }

    #[test]
    fn pump_the_ramp() {
        for (start, release, clear) in [
            (0., 0., false),
            (0., 12., false),
            (0., 4., true),
            (0., 6., true),
            (1.6, 5.4, true),
        ] {
            let mut f = run(0);
            for k in 0..1800 {
                let t = k as f64 * STEP;
                f.advance(STEP, 0., 0., 1., t >= start && t < release);
                if f.returns() != 1 || f.crossing_progress() > 0 {
                    break;
                }
            }
            assert_eq!(
                f.crossing_progress(),
                if clear { 4 } else { 0 },
                "start {start} release {release}"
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
            drive(f, 1.4, 1., false);
        }
        let before = coast.speed(SAND);
        drive(&mut coast, 0.4, 0., false);
        drive(&mut brake, 0.4, -1., false);
        assert!(coast.speed(SAND) > 0.8 * before);
        assert!(brake.speed(SAND) < 0.3 * before);
        let mut a = run(0);
        let mut b = run(0);
        for f in [&mut a, &mut b] {
            drive(f, 5., 1., true);
            drive(f, 3., 1., false);
            assert!(!f.contact);
        }
        a.advance(0.7, 1., 1., 1., false);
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
                drive(f, 0.3, 0., false);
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
            drive(&mut f, 5., 1., true);
            drive(&mut f, 4., 1., false);
            for _ in 0..500 {
                if f.speed(SAND) < 0.009 {
                    break;
                }
                f.advance(STEP, 0., 0., -1., false);
            }
            drive(&mut f, 0.4, 0., false);
            assert_eq!(f.crossing_progress(), 4);
            steer_to(&mut f, 49. * side, 386.);
            steer_to(&mut f, 62. * side, 333.);
            let first = if side > 0. { 2 } else { 1 };
            assert_eq!(f.on_seal(), first);
            assert_eq!(f.seal_mask(), 0);
            drive(&mut f, 0.3, 0., true);
            assert_eq!(f.seal_mask(), first);
            for (x, z) in [(53., 282.), (0., 272.), (-53., 282.), (-62., 333.)] {
                steer_to(&mut f, x * side, z);
            }
            drive(&mut f, 0.3, 0., true);
            assert_eq!(f.seal_mask(), 3);
            for (x, z) in [(-56., 282.), (0., 269.), (0., 248.)] {
                steer_to(&mut f, x * side, z);
            }
            assert_eq!(f.crossing_progress(), 11);
            drive(&mut f, 12., 1., false);
            assert_eq!(f.crossing_progress(), 12);
            assert_eq!(f.returns(), 1);
            f.return_to_stone();
            assert_eq!(f.crossing_progress(), 0);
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
            assert_eq!(f.weight(), 0.);
        }
    }
}
