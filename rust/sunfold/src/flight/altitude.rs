//! Two finite burns, with a ballistic arc in the moving body's frame.
//! The half-ellipse solution is a seed. We solve the departure speed in
//! the actual field because planetary gravity tapers and the sun exerts tides.
use super::*;
use std::f64::consts::{PI, TAU};

const METRES: f64 = 100.;
const DT: f64 = 4. * STEP;
const UNSAFE: &str = "Path too close to terrain";
const UNBOUND: &str = "Enter orbit first";

#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) struct BurnPair {
    // Selecting a destination to inspect must not retarget a queued burn.
    reference: usize,
    // Absolute ignition times and remaining inertial changes of velocity.
    at: [f64; 2],
    dv: [DVec3; 2],
    radius: f64,
}

impl BurnPair {
    pub(super) fn phase(self, time: f64) -> &'static str {
        if time + STEP * 0.5 < self.at[0] {
            "Coast to burn"
        } else if self.dv[0] != DVec3::ZERO {
            "Departing"
        } else if time + STEP * 0.5 < self.at[1] {
            "Transfer arc"
        } else {
            "Circularizing"
        }
    }

    pub(super) fn countdown(self, time: f64) -> f64 {
        let next = if time + STEP * 0.5 < self.at[0] {
            self.at[0]
        } else {
            self.at[1]
        };
        (next - time).max(0.)
    }

    pub(super) fn finished(self, time: f64) -> bool {
        time + STEP * 0.5 >= self.at[1] && self.dv[1] == DVec3::ZERO
    }

    pub(super) fn step(&mut self, time: f64, dt: f64, power: f64) -> DVec3 {
        let now = time + dt * 0.5;
        if now < self.at[0] {
            return DVec3::ZERO;
        }
        let k = usize::from(now >= self.at[1]);
        let impulse = self.dv[k].clamp_length_max(power * dt);
        self.dv[k] -= impulse;
        impulse
    }
}

// Sample only body-relative coordinates. The chart uses the exact same
// projection basis as for a manual burn.
#[wasm_bindgen]
pub struct AltitudePlan {
    pair: Option<BurnPair>,
    path: Vec<f64>,
    message: &'static str,
}

#[wasm_bindgen]
impl AltitudePlan {
    pub fn problem(&self) -> String {
        self.message.into()
    }
    pub fn path(&self) -> Vec<f64> {
        self.path.clone()
    }
    pub fn burns(&self) -> Vec<f64> {
        let Some(pair) = self.pair else {
            return Vec::new();
        };
        vec![
            pair.at[0],
            pair.dv[0].length() * METRES,
            pair.at[1],
            pair.dv[1].length() * METRES,
        ]
    }
}

#[wasm_bindgen]
impl Flight {
    pub fn reference_radius(&self, i: usize) -> f64 {
        if self.is_sirocco() && i == SAND {
            sirocco::RADIUS
        } else {
            RADIUS[i.min(SUN)]
        }
    }

    pub fn altitude_limits(&self) -> Vec<f64> {
        let i = self.nearest();
        if self.is_sirocco() {
            return vec![200., 1800.];
        }
        // Keep above non-radial inner fields and inside the stable part
        // of the outer gravity taper. Avoid the innermost planet at the sun.
        match i {
            SUN => vec![10., 250.],
            0 | 3 => vec![40., 175.],
            _ => vec![15., 175.],
        }
    }

    pub fn target_altitude(&self) -> f64 {
        match self.mode {
            Mode::Altitude(pair) => (pair.radius - self.reference_radius(pair.reference)) * METRES,
            _ => -1.,
        }
    }

    pub fn plan_altitude(&self, metres: f64, delay: f64) -> AltitudePlan {
        match self.solve_altitude(metres, delay) {
            Ok((pair, path)) => AltitudePlan {
                pair: Some(pair),
                path,
                message: "",
            },
            Err(message) => AltitudePlan {
                pair: None,
                path: Vec::new(),
                message,
            },
        }
    }

    pub fn active_altitude_plan(&self) -> Option<AltitudePlan> {
        let Mode::Altitude(pair) = self.mode else {
            return None;
        };
        let path = self.trace_pair(pair).ok()?;
        Some(AltitudePlan {
            pair: Some(pair),
            path,
            message: "",
        })
    }

    pub fn execute_altitude(&mut self, metres: f64, delay: f64) -> bool {
        // Recompute at the current epoch. A stale plan cannot fly from a
        // different state, and a failed request leaves existing guidance alone.
        let Ok((pair, _)) = self.solve_altitude(metres, delay) else {
            return false;
        };
        self.manual(false);
        self.target = pair.reference;
        self.mode = Mode::Altitude(pair);
        true
    }
}

#[derive(Clone, Copy)]
struct State {
    p: DVec3,
    v: DVec3,
}

fn circular_speed(i: usize, radius: f64) -> f64 {
    let factor = if i == SUN { 1. } else { envelope(radius) };
    (MU[i] * factor / radius).sqrt()
}

impl State {
    fn advance(&mut self, ship: &Flight, b: &System, next: &System, dv: DVec3) {
        let mid = self.v + ship.acceleration(self.p, b) * (DT * 0.5) + dv;
        self.p += mid * DT;
        self.v = mid + ship.acceleration(self.p, next) * (DT * 0.5);
    }

    fn safe(&self, ship: &Flight, i: usize, b: &System) -> bool {
        // The hull stays outside the whole folded body, including in the
        // gaps between chart samples. Reject encounters with another body.
        self.p.distance(b[i].p) > ship.envelope_radius(i) + HULL + 0.025
            && ship.primary(self.p, b) == i
    }
}

impl Flight {
    fn orbit_speed(&self, i: usize, radius: f64) -> f64 {
        if self.is_sirocco() {
            (self.mass_parameter(i) / radius).sqrt()
        } else {
            circular_speed(i, radius)
        }
    }
    fn solve_altitude(
        &self,
        metres: f64,
        delay: f64,
    ) -> Result<(BurnPair, Vec<f64>), &'static str> {
        let i = self.nearest();
        let bounds = self.altitude_limits();
        if !(bounds[0]..=bounds[1]).contains(&metres) || !(0.0..=60.).contains(&delay) {
            return Err("Outside transfer range");
        }
        let limit = if self.is_sirocco() {
            sirocco::RADIUS + 25.
        } else {
            RADIUS[i] + 3.
        };
        if self.park
            || self.contact
            || self.distance(i) > limit
            || self.distance(i) <= self.envelope_radius(i) + HULL + 0.025
        {
            return Err(UNBOUND);
        }

        let radius = self.reference_radius(i) + metres / METRES;
        let wait = (delay / DT).round() as usize;
        let bodies = |k: usize| self.ephemeris(self.time + k as f64 * DT);
        let mut start = State {
            p: self.p,
            v: self.v,
        };
        let mut b = self.bodies;
        for k in 0..wait {
            let next = bodies(k + 1);
            start.advance(self, &b, &next, DVec3::ZERO);
            if !start.safe(self, i, &next) {
                return Err(UNSAFE);
            }
            b = next;
        }
        let offset = start.p - b[i].p;
        let r = offset.length();
        let rel = start.v - b[i].v;
        let radial = offset.normalize_or_zero();
        let across = rel - radial * radial.dot(rel);
        let speed = self.orbit_speed(i, r);
        if !start.safe(self, i, &b)
            || r > limit
            || across.length() < speed * 0.4
            || rel.length() > speed * 1.45
        {
            return Err(UNBOUND);
        }
        let tangent = across.normalize();
        let a = (r + radius) * 0.5;
        let half = PI * (a.powi(3) / self.mass_parameter(i)).sqrt();
        // Strong tides can turn the far side of the ellipse into an
        // escape. Try a shorter arc if the half-lap solution fails.
        let mut problem = "Try another ignition time";
        let arc: Vec<_> = (0..=(half / DT).round() as usize)
            .map(|k| bodies(wait + k))
            .collect();
        for fraction in [1., 0.75, 0.5] {
            let half = (fraction * half / DT).round() as usize;
            let at = [
                self.time + wait as f64 * DT,
                self.time + (wait + half) as f64 * DT,
            ];
            let mut pair = BurnPair {
                reference: i,
                at,
                dv: [DVec3::ZERO; 2],
                radius,
            };
            // Reuse planet positions across shooting iterations. Only the ship
            // changes when the departure impulse changes.
            let mut velocity = (self.mass_parameter(i) * (2. / r - 1. / a)).sqrt();
            let mut slope = 4. * r / speed;
            let mut last = None;
            for _ in 0..8 {
                pair.dv[0] = tangent * velocity - rel;
                let mut firing = pair;
                let mut s = start;
                for k in 0..half {
                    let dv = firing.step(at[0] + k as f64 * DT, DT, self.engine_at(s.p, &arc[k]));
                    s.advance(self, &arc[k], &arc[k + 1], dv);
                }
                let q = s.p - arc[half][i].p;
                let error = q.length() - radius;
                if error.abs() < 0.00025 {
                    let v = s.v - arc[half][i].v;
                    pair.dv[1] = capture(self, i, radius, s, q.normalize(), v, at[1]);
                    match self.trace_pair(pair) {
                        Ok(path) => return Ok((pair, path)),
                        Err(err) => problem = err,
                    }
                    break;
                }
                if let Some((prev_v, prev_error)) = last {
                    slope = (error - prev_error) / (velocity - prev_v);
                }
                if !slope.is_finite() || slope < 0.1 {
                    break;
                }
                last = Some((velocity, error));
                velocity -= error / slope;
                if !(speed * 0.5..speed * 1.5).contains(&velocity) {
                    break;
                }
            }
        }
        Err(problem)
    }

    // Follow both impulses and a full revolution after arrival. This also
    // verifies that delayed and post-capture paths clear the envelope.
    fn trace_pair(&self, mut pair: BurnPair) -> Result<Vec<f64>, &'static str> {
        let i = pair.reference;
        let mut state = State {
            p: self.p,
            v: self.v,
        };
        let mut b = self.bodies;
        let ticks = |time: f64| ((time - self.time) / DT).round() as usize;
        let lap = TAU * pair.radius / self.orbit_speed(i, pair.radius);
        let [depart, arrive] = pair.at.map(ticks);
        let last = ticks(pair.at[1] + lap);
        let mut path = Vec::with_capacity((last / 9 + 4) * 4);
        for k in 0..=last {
            if !state.safe(self, i, &b) {
                return Err(UNSAFE);
            }
            if k >= arrive && (state.p.distance(b[i].p) - pair.radius).abs() > 0.55 {
                return Err("Unstable orbit · try another time");
            }
            if k % 9 == 0 || k == last || k == depart || k == arrive {
                let q = state.p - b[i].p;
                path.extend([k as f64 * DT, q.x, q.y, q.z]);
            }
            let t = self.time + k as f64 * DT;
            let next = self.ephemeris(t + DT);
            let dv = pair.step(t, DT, self.engine_at(state.p, &b));
            state.advance(self, &b, &next, dv);
            b = next;
        }
        Ok(path)
    }
}

// Tune the capture velocity in the orbital plane. A circular velocity
// from the central field alone can miss by over 100 m under solar tides.
// Fit the radial and tangential corrections to altitude over the next lap.
fn capture(
    ship: &Flight,
    i: usize,
    radius: f64,
    start: State,
    radial: DVec3,
    v: DVec3,
    time: f64,
) -> DVec3 {
    let along = tangent(radial, v);
    let speed = ship.orbit_speed(i, radius);
    let circular = along * speed - v;
    if i == SUN || ship.is_sirocco() {
        return circular;
    }
    let count = (TAU * radius / speed / DT).round() as usize;
    let frames: Vec<_> = (0..=count).map(|k| system(time + k as f64 * DT)).collect();
    let mut dv = circular;
    let mut best = dv;
    let mut least = f64::INFINITY;
    // Gradually extend the fit so that a poor initial guess can't escape
    // the field before the first correction. Keep the best full-lap fit.
    for pass in 0..6 {
        let samples = if pass == 0 {
            count / 3
        } else if pass == 1 {
            count * 2 / 3
        } else {
            count
        };
        let delta = 0.0001;
        let mut burns = [dv, dv + delta * radial, dv + delta * along];
        let mut states = [start; 3];
        let (mut aa, mut ab, mut bb, mut ae, mut be, mut cost) = (0., 0., 0., 0., 0., 0.);
        for k in 0..samples {
            let b = &frames[k];
            let next = &frames[k + 1];
            for (s, burn) in states.iter_mut().zip(&mut burns) {
                let impulse = if *burn == DVec3::ZERO {
                    DVec3::ZERO
                } else {
                    burn.clamp_length_max(engine(s.p, b) * DT)
                };
                *burn -= impulse;
                s.advance(ship, b, next, impulse);
            }
            if k % 9 == 0 {
                let [e, x, y] = states.map(|s| s.p.distance(next[i].p) - radius);
                let a = (x - e) / delta;
                let b = (y - e) / delta;
                aa += a * a;
                ab += a * b;
                bb += b * b;
                ae += a * e;
                be += b * e;
                cost += e * e;
            }
        }
        if samples == count {
            if cost >= least {
                break;
            }
            best = dv;
            least = cost;
        }
        let det = aa * bb - ab * ab;
        if det < 1e-8 {
            break;
        }
        let correction = (radial * (ab * be - bb * ae) + along * (ab * ae - aa * be)) / det;
        if samples == count && correction.length() < 0.00001 {
            break;
        }
        dv += correction.clamp_length_max(0.1 * speed);
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ticks(ship: &mut Flight, n: usize) {
        for _ in 0..n {
            ship.tick(DVec3::ZERO, false);
        }
    }

    fn orbit(i: usize, height: f64) -> Flight {
        let mut f = Flight::new();
        f.manual(false);
        f.contact = false;
        let r = RADIUS[i] + height / METRES;
        // Retrograde orbits are more stable near the sun.
        let (radial, along) = if i == 0 {
            (DVec3::X, -DVec3::Z)
        } else {
            (DVec3::Y, DVec3::X)
        };
        f.p = f.bodies[i].p + radial * r;
        f.v = f.bodies[i].v + along * circular_speed(i, r);
        f
    }

    #[test]
    fn raise_and_lower_in_moving_frames() {
        for i in 0..BODIES {
            let transfers = if i == 0 {
                [(50., 90., 0.), (95., 60., 4.)]
            } else {
                [(95., 155., 0.), (145., 60., 4.)]
            };
            for (from, to, delay) in transfers {
                let mut f = orbit(i, from);
                let plan = f.plan_altitude(to, delay);
                assert!(
                    plan.problem().is_empty(),
                    "{} to {to}: {}",
                    NAMES[i],
                    plan.problem()
                );
                let pair = plan.pair.unwrap();
                assert!(f.execute_altitude(to, delay));
                assert!((f.target_altitude() - to).abs() < 1e-8);
                assert_eq!(f.target, i);
                if delay > 0. {
                    assert_eq!(f.mode(), "Coast to burn");
                    assert_eq!(f.countdown(), delay);
                }
                ticks(&mut f, ((delay + 1.) / STEP).round() as usize);
                assert_eq!(f.mode(), "Transfer arc");
                assert!(f.active_altitude_plan().is_some());
                let remaining = ((pair.at[1] - f.time) / STEP).round() as usize;
                ticks(&mut f, remaining);
                let (samples, _) = plan.path.as_chunks::<4>();
                let predicted = samples
                    .iter()
                    .find(|s| (s[0] - pair.at[1]).abs() < 1e-5)
                    .unwrap();
                let actual = f.p - f.bodies[i].p;
                assert!(DVec3::from_slice(&predicted[1..]).distance(actual) < 0.01);
                assert_eq!(f.mode(), "Circularizing");
                for _ in 0..120 {
                    if f.mode == Mode::Coast {
                        break;
                    }
                    ticks(&mut f, 1);
                }
                assert_eq!(f.mode, Mode::Coast);
                assert_eq!(f.target_altitude(), -1.);
                assert!((f.distance(i) - pair.radius).abs() < 0.01);
                for _ in 0..(TAU * pair.radius / circular_speed(i, pair.radius)) as usize {
                    ticks(&mut f, 120);
                    assert!(f.distance(i) > RADIUS[i] + HULL);
                    let tolerance = if i == 0 { 0.55 } else { 0.15 };
                    assert!((f.distance(i) - pair.radius).abs() < tolerance);
                }
            }
        }
    }

    #[test]
    fn launch_transfer_and_warp_at_nonzero_epoch() {
        let mut f = Flight::new();
        f.orbit();
        while f.mode != Mode::Coast && f.time < 25. {
            ticks(&mut f, 1)
        }
        assert_eq!(f.mode, Mode::Coast);
        let plan = f.plan_altitude(150., 3.);
        let burns = plan.burns();
        assert_eq!(burns[0], f.clock() + 3.);
        assert!(burns[2] > burns[0] && burns[1] > 0. && burns[3] > 0.);
        assert!(f.execute_altitude(150., 3.));
        while f.mode != Mode::Coast && f.clock() < 100. {
            f.advance(1., 0., 0., 0., false);
        }
        assert_eq!(f.mode, Mode::Coast);
        assert!((f.distance(1) - RADIUS[1] - 1.5).abs() < 0.03);
    }

    #[test]
    fn invalid_plans_do_not_replace_guidance_and_thrust_cancels_both_burns() {
        let mut f = Flight::new();
        assert!(!f.execute_altitude(100., 0.));
        assert!(f.parked());
        let mut f = orbit(1, 95.);
        assert!(f.execute_altitude(60., 2.));
        let mode = f.mode;
        f.select(SUN);
        assert_eq!(f.mode, mode);
        assert!((f.target_altitude() - 60.).abs() < 1e-8);
        assert!(f.active_altitude_plan().is_some());
        for (height, delay) in [
            (0., 0.),
            (200., 0.),
            (50., 61.),
            (f64::NAN, 0.),
            (60., f64::NAN),
        ] {
            assert!(!f.execute_altitude(height, delay));
            assert_eq!(f.mode, mode);
        }
        f.gesture(0., 0., 0.1);
        assert_eq!(f.mode, Mode::Coast);
        assert!(f.active_altitude_plan().is_none());
        let mut f = orbit(1, 95.);
        assert!(f.execute_altitude(150., 0.));
        ticks(&mut f, 120);
        f.advance(STEP, 1., 0., 0., false);
        assert_eq!(f.mode, Mode::Coast);
        assert_eq!(f.countdown(), 0.);
    }

    #[test]
    fn blocks_unsafe_delayed_and_unstable_orbits() {
        let mut f = orbit(1, 95.);
        f.v -= DVec3::Y * 0.5;
        assert_eq!(f.plan_altitude(95., 3.).problem(), UNSAFE);
        assert!(!orbit(0, 95.).execute_altitude(155., 0.));
    }
}
