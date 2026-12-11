use crate::course::Track;
use glam::{vec3, Vec3};
use wasm_bindgen::prelude::*;

pub const RADIUS: f32 = 0.52;
const START: f32 = 4.5;
const DT: f32 = 1. / 120.;
const GRAVITY: f32 = 25.;
const GRACE: f32 = 0.095;
const JUMP: u32 = 1;
const DIVE: u32 = 2;
const LAND: u32 = 4;
const SHARD: u32 = 8;
const GATE: u32 = 16;
const FALL: u32 = 32;
const RETURN: u32 = 64;
const FINISH: u32 = 128;

// A ghost is a sampled trajectory, never part of collision or scoring.
// 20 Hz, centimetres, capped at 2 min so repeated falls can't grow a save
// indefinitely. Even the last course is short enough for signed 16-bit z.
const EVERY: u32 = 6;
const MAX_TRACE: usize = 3 * 20 * 120;
const CM: f32 = 100.;

#[wasm_bindgen]
pub struct Race {
    pub(crate) track: Track,
    pub(crate) index: usize,
    pub(crate) pos: Vec3,
    velocity: Vec3,
    pub(crate) spin: glam::Quat,
    checkpoint: f32,
    ticks: u32,
    leftover: f32,
    grace: f32,
    buffer: f32,
    pub(crate) diving: bool,
    pub(crate) turbo: f32,
    pub(crate) pulse: f32,
    pub(crate) shards: u32,
    pub(crate) respawn: f32,
    falls: u32,
    finished: bool,
    trace: Vec<i16>,
    rival: Vec<i16>,
}

#[wasm_bindgen]
impl Race {
    #[wasm_bindgen(constructor)]
    pub fn new(index: usize) -> Self {
        let track = Track::new(index);
        let speed = track.design.speed;
        Self {
            track,
            index,
            pos: vec3(0., RADIUS, START),
            velocity: Vec3::Z * speed,
            spin: glam::Quat::IDENTITY,
            checkpoint: START,
            ticks: 0,
            leftover: 0.,
            grace: GRACE,
            buffer: 0.,
            diving: false,
            turbo: 0.,
            pulse: 0.,
            shards: 0,
            respawn: 0.,
            falls: 0,
            finished: false,
            trace: vec![0, (RADIUS * CM) as i16, (START * CM) as i16],
            rival: Vec::new(),
        }
    }

    pub fn trace(&self) -> Vec<i16> {
        if self.trace.len() == MAX_TRACE {
            Vec::new()
        } else {
            self.trace.clone()
        }
    }

    pub fn race_against(&mut self, data: &[i16]) {
        if data.len() <= MAX_TRACE && data.len() % 3 == 0 {
            self.rival = data.to_vec();
        }
    }

    pub fn seconds(&self) -> f32 {
        self.ticks as f32 * DT
    }
    pub fn progress(&self) -> f32 {
        ((self.pos.z - START) / (self.track.finish - START)).clamp(0., 1.)
    }
    pub fn collected(&self) -> u32 {
        self.shards.count_ones()
    }
    pub fn total(&self) -> usize {
        self.track.shards.len()
    }
    pub fn falls(&self) -> u32 {
        self.falls
    }
    pub fn speed(&self) -> f32 {
        self.velocity.z
    }
    pub fn x(&self) -> f32 {
        self.pos.x
    }
    pub fn airborne(&self) -> bool {
        self.grace <= 0. && self.pos.y > RADIUS
    }
    /// Show the takeoff cue only on the approach, never over a landing.
    pub fn takeoff(&self) -> bool {
        if self.grace == 0. || self.respawn > 0. {
            return false;
        }
        let z = self.pos.z.floor() as i32;
        (z..=z + 3).any(|row| self.track.jump_lip(row))
    }
    pub fn course_index(&self) -> usize {
        self.index
    }
    pub fn boost(&self) -> f32 {
        self.turbo
    }
    pub fn marks(&self) -> u32 {
        if !self.finished {
            return 0;
        }
        1 | (u32::from(self.collected() as usize == self.total()) << 1)
            | (u32::from(self.seconds() <= self.track.design.par) << 2)
    }

    // Events are latched across substeps so a slow frame can't eat a cue.
    pub fn advance(&mut self, elapsed: f32, steer: f32, pressed: bool) -> u32 {
        if self.finished {
            return 0;
        }
        if pressed && self.respawn == 0. {
            self.buffer = 0.13;
        }
        self.leftover += elapsed.clamp(0., 0.25);
        let mut events = 0;
        while self.leftover >= DT && !self.finished {
            self.leftover -= DT;
            events |= self.step(steer.clamp(-1., 1.));
            if self.ticks % EVERY == 0 && self.trace.len() < MAX_TRACE {
                self.trace.extend(
                    (self.pos * CM)
                        .round()
                        .as_ivec3()
                        .to_array()
                        .map(|n| n as i16),
                );
            }
        }
        events
    }
}

impl Race {
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn ghost(&self) -> Option<Vec3> {
        let start = 3 * (self.ticks / EVERY) as usize;
        let points = self.rival.get(start..start + 6)?;
        let point = |p: &[i16]| vec3(p[0] as f32, p[1] as f32, p[2] as f32) / CM;
        let a = point(points);
        let b = point(&points[3..]);
        // Never draw a streak back to the checkpoint on respawn.
        if a.distance_squared(b) > 4. {
            return None;
        }
        Some(a.lerp(b, (self.ticks % EVERY) as f32 / EVERY as f32))
    }

    fn step(&mut self, steer: f32) -> u32 {
        self.ticks += 1;
        self.pulse = (self.pulse - DT * 2.8).max(0.);
        self.turbo = (self.turbo - DT * 0.7).max(0.);
        let cruise = self.track.design.speed;
        if self.respawn > 0. {
            self.respawn = (self.respawn - DT).max(0.);
            if self.respawn == 0. {
                self.pos = vec3(0., RADIUS, self.checkpoint);
                self.velocity = Vec3::Z * cruise;
                self.grace = GRACE;
                self.diving = false;
                self.turbo = 0.;
                return RETURN;
            }
            return 0;
        }
        let mut events = 0;
        if self.buffer > 0. {
            if self.grace > 0. {
                self.velocity.y = 10.;
                self.grace = 0.;
                self.buffer = 0.;
                events |= JUMP;
            } else if !self.diving && self.pos.y > RADIUS + 0.3 {
                self.velocity.y = -17.;
                self.diving = true;
                self.buffer = 0.;
                events |= DIVE;
            }
            self.buffer -= DT;
        }
        // Exponential steering response, including in the air. Let go to
        // brake sideways, never to brake forward.
        self.velocity.x += (steer * 9. - self.velocity.x) * (DT * 15.);
        self.velocity.z = cruise + 3.8 * self.turbo;
        self.velocity.y -= GRAVITY * DT;
        self.pos += self.velocity * DT;
        let omega = vec3(self.velocity.z, 0., -self.velocity.x) * (DT / RADIUS);
        self.spin = (glam::Quat::from_scaled_axis(omega) * self.spin).normalize();
        let floor = self
            .track
            .solid(self.pos.x.round() as i32, self.pos.z.floor() as i32);
        if floor && self.velocity.y <= 0. && self.pos.y <= RADIUS && self.pos.y >= RADIUS - 0.2 {
            if self.velocity.y < -3. {
                events |= LAND;
                self.pulse = if self.diving { 1. } else { 0.5 };
                if self.diving {
                    self.turbo = self.turbo.max(0.65);
                }
            }
            self.diving = false;
            self.pos.y = RADIUS;
            self.velocity.y = 0.;
            self.grace = GRACE;
        } else {
            self.grace = (self.grace - DT).max(0.);
        }
        if self.pos.y < -3. {
            self.respawn = 0.46;
            self.buffer = 0.;
            self.falls += 1;
            return FALL;
        }
        for (i, p) in self.track.shards.iter().enumerate() {
            if self.shards & (1 << i) == 0
                && (p.x - self.pos.x).abs() < 1.05
                && (p.z - self.pos.z).abs() < 0.8
                && self.pos.y > 0.
            {
                self.shards |= 1 << i;
                self.turbo = 1.;
                self.pulse = 1.;
                events |= SHARD;
            }
        }
        for &gate in &self.track.gates {
            if self.checkpoint < gate
                && self.pos.z >= gate
                && self.pos.y >= 0.
                && self.pos.x.abs() <= 4.5
            {
                self.checkpoint = gate;
                events |= GATE;
            }
        }
        if self.pos.z >= self.track.finish && self.pos.y >= 0. && self.pos.x.abs() <= 4.5 {
            self.finished = true;
            events |= FINISH;
        }
        events
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::course::{sponge, COURSES};

    #[test]
    fn ghosts_are_synchronized_and_noninteractive() {
        let mut a = Race::new(0);
        let mut b = Race::new(0);
        for tick in 0..180 {
            a.advance(DT, 0., tick == 30);
        }
        b.race_against(&a.trace());
        for tick in 0..180 {
            b.advance(DT, 0., tick == 30);
            if tick < 179 {
                assert!(b.ghost().unwrap().distance(b.pos) < 0.12);
            }
        }
        assert_eq!(b.pos, a.pos);
        assert_eq!(b.collected(), a.collected());
        assert_eq!(b.ghost(), None);
    }

    #[test]
    fn approach_cue_and_coyote_jump_clear_the_first_gap() {
        let mut r = Race::new(1);
        assert!(!r.takeoff());
        while r.pos.z < 28. {
            r.advance(DT, 0., false);
        }
        assert!(r.takeoff());
        while r.pos.z < 30.3 {
            r.advance(DT, 0., false);
        }
        assert_eq!(r.advance(DT, 0., true) & JUMP, JUMP);
        assert!(!r.takeoff());
        while r.pos.z < 39. {
            r.advance(DT, 0., false);
        }
        assert_eq!(r.falls, 0);
        assert_eq!(r.pos.y, RADIUS);
    }

    #[test]
    fn folds_are_aligned() {
        let solid = sponge();
        let mut count = 0;
        for x in -4..=4 {
            for y in -4..=4 {
                for z in -4..=4 {
                    count += usize::from(solid(x, y, z));
                }
            }
        }
        assert_eq!(count, 400);
        assert!(solid(-4, 4, 4));
        assert!(!solid(0, 4, 0));
    }

    #[test]
    fn missed_jump_returns_to_gate_without_refunding_time() {
        let mut r = Race::new(0);
        while r.checkpoint == START {
            assert!(r.seconds() < 15.);
            r.advance(DT, 0., false);
        }
        let t = r.seconds();
        let banked = r.shards;
        loop {
            assert!(r.seconds() < 18.);
            if r.advance(DT, 1., false) & RETURN != 0 {
                break;
            }
        }
        assert_eq!(r.falls, 1);
        assert_eq!(r.pos.z, r.checkpoint);
        assert!(r.seconds() > t + 1.);
        assert_eq!(banked, r.shards);
    }

    #[test]
    fn jump_dive_and_buffer_are_frame_independent() {
        let mut a = Race::new(0);
        let mut b = Race::new(0);
        for i in 0..60 {
            let press = matches!(i, 0 | 12 | 14);
            a.advance(DT * 2., 0., press);
            b.advance(DT, 0., press);
            b.advance(DT, 0., false);
            if i == 13 {
                assert!(a.diving);
            }
            if i == 21 {
                assert!(a.velocity.y > 0. && a.turbo > 0.);
            }
        }
        assert_eq!(a.pos, b.pos);
    }

    #[test]
    fn all_courses_winnable_at_par() {
        // Follow a piecewise line between shard centres, hold it across a
        // narrow section. Jump two metres before a full-width cut.
        for (index, design) in COURSES.iter().enumerate() {
            let mut r = Race::new(index);
            for _ in 0..2400 {
                let z = r.pos.z;
                let mut x = 0.;
                for p in &r.track.shards {
                    let d = p.z - z;
                    if d < -4.5 {
                        x = p.x;
                        continue;
                    }
                    x += (p.x - x) * ((13.5 - d) / 9.).clamp(0., 1.);
                    break;
                }
                let steer = ((x - r.pos.x) * 2.0).clamp(-1., 1.);
                let jump = r.grace > 0. && r.track.jump_lip((z + 1.).floor() as i32);
                let event = r.advance(DT * 2., steer, jump);
                assert!(event & FALL == 0, "{} fell at {:?}", design.name, r.pos);
                if r.finished {
                    break;
                }
            }
            eprintln!(
                "{} {:.2}s, {} shards",
                design.name,
                r.seconds(),
                r.collected()
            );
            assert_eq!(r.marks(), 7, "{}", design.name);
        }
    }
}
