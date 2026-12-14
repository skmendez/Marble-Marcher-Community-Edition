//! Ship dynamics in the inertial solar frame. Controls produce acceleration.
//! The camera is a viewer, never part of a collision or a source of velocity.
use crate::stellar::{cycle, Star, Weather};
use crate::{
    orb::{Orb, TRAVEL},
    planetoids::{Gallery, SAND},
    space::{Island, COUNT},
    system::*,
};
use glam::{dvec3, DVec3, Mat3, Quat, Vec3};
use wasm_bindgen::prelude::*;

mod altitude;
mod course;
mod handling;
mod local;
mod roll;
use crate::sirocco;
use altitude::BurnPair;

pub const HULL: f64 = 0.01877108;
const STEP: f64 = 1. / 120.;
const SKIN: f64 = 0.000025;
fn sand_phase(t: f64) -> f32 {
    (t.rem_euclid(320.) / 320.) as f32
}
fn sand_gap(q: DVec3, phase: f32) -> f64 {
    use marble_csg::dunes::{radius, SEED};
    let at = |p: Vec3| (radius(p, phase) - SEED) as f64;
    shell_gap(q, at)
}
fn shell_gap(q: DVec3, at: impl Fn(Vec3) -> f64) -> f64 {
    let centre = q.as_vec3();
    let far = at(centre) - HULL;
    if far > HULL {
        return far;
    }
    // The global slope bound is deliberately conservative. Close to the
    // surface, test the actual shell of the marble instead. Use a fixed
    // set of directions so changing terrain normals never rotate the probes.
    static TIPS: std::sync::OnceLock<Vec<Vec3>> = std::sync::OnceLock::new();
    let tips = TIPS.get_or_init(|| {
        let mut tips = Vec::with_capacity(98);
        for x in -2..=2 {
            for y in -2..=2 {
                for z in -2..=2 {
                    let p = Vec3::new(x as f32, y as f32, z as f32);
                    if p.abs().max_element() == 2. {
                        tips.push(p.normalize() * (HULL as f32 * 1.022));
                    }
                }
            }
        }
        tips
    });
    let near = tips
        .iter()
        .map(|offset| at(centre + *offset))
        .fold(f64::INFINITY, f64::min);
    near.min(2. * HULL - far)
}
fn sand_radius(ray: DVec3, phase: f32) -> f64 {
    use marble_csg::dunes::{height, BASE, LIP};
    let mut r = BASE as f64 + height(ray.as_vec3() * 4., phase) as f64 + HULL;
    // A height sample is radial. Even at the edge of the hull a radial
    // increment changes its direction by less than .006 times that step.
    for _ in 0..2 {
        r += (1.5 * SKIN - sand_gap(ray * r, phase)) * LIP as f64;
    }
    r
}
const HOME: DVec3 = dvec3(-0.9437606, 2.4698691, 2.0948374);
// Ground roll is unconstrained. Airborne angular rates are in radians/s.
const SLEW: f32 = 1.45;

const DIVE_SPEED: f64 = 0.52;

// Displace the polar course towards a diagonal door, then curve back
// between the rose windows. The opposite hemisphere mirrors the path.
// Return transverse position, slope and curvature as functions of depth.
fn solar_course(z: f64) -> (f64, f64, f64) {
    let (mut x, mut dx, mut ddx) = (0., 0., 0.);
    let k = 1. / (1.23 * 1.23);
    for sign in [1., -1.] {
        let d = z - 3.70 * sign;
        let lobe = sign * 1.135 * (-k * d * d).exp();
        x += lobe;
        dx += -2. * k * d * lobe;
        ddx += (4. * k * k * d * d - 2. * k) * lobe;
    }
    (x, dx, ddx)
}

fn solar_axis(p: DVec3) -> DVec3 {
    let axis = [DVec3::X, DVec3::Y, DVec3::Z]
        .into_iter()
        .max_by(|a, b| a.dot(p).abs().total_cmp(&b.dot(p).abs()))
        .unwrap();
    axis * axis.dot(p).signum()
}

// Signed axis permutations give the same clearance at all six poles.
fn solar_steer(p: DVec3, v: DVec3, axis: DVec3, target: f64) -> DVec3 {
    let z = p.dot(axis);
    let speed = v.dot(axis);
    let side = (DVec3::ONE - axis.abs()).normalize();
    let (x, slope, second) = solar_course(z);
    let target = target.clamp(-DIVE_SPEED, DIVE_SPEED);
    let accel = ((target - speed) * 3.).clamp(-0.25, 0.25);
    // Feed the second derivative of x(z(t)) to the lateral thrusters.
    // Correct remaining cross-track error with damped feedback.
    axis * accel
        + side * (second * speed * speed + slope * accel)
        + (side * x - (p - axis * z)) * 6.
        + (side * (slope * speed) - (v - axis * speed)) * 4.8
}

fn course_angle(z: f64) -> f32 {
    let t = ((1.86 - z) / 3.72).clamp(0., 1.);
    let turn = std::f64::consts::PI * t * t * (3. - 2. * t);
    let tilt = (-solar_course(z).1).atan();
    (turn + tilt) as f32
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Mode {
    Assist,
    Coast,
    Roll,
    Transit,
    Insert,
    Transfer,
    Align,
    Descend,
    Waiting,
    Burn,
    Altitude(BurnPair),
    Match,
}
#[wasm_bindgen]
pub struct Flight {
    pub(crate) islands: [Island; COUNT],
    pub(crate) gallery: Gallery,
    zoom: f64,
    // The camera orbits this body even when another body passes closer.
    // The planner can independently select a different destination.
    pub(crate) overview: Option<usize>,
    pub(crate) star: Star,
    pub(crate) bodies: System,
    pub(crate) p: DVec3,
    v: DVec3,
    time: f64,
    remainder: f64,
    pub(crate) attitude: Quat,
    pub(crate) hull: Quat,
    pub(crate) orb: Orb,
    trim: Quat,
    bank: Vec3,
    spin: Vec3,
    pub(crate) thrust: Vec3,
    pub(crate) drive_age: f32,
    mode: Mode,
    drive: roll::Drive,
    course: course::Run,
    handling: handling::Handling,
    target: usize,
    normal: DVec3,
    ground_up: Vec3,
    contact: bool,
    park: bool,
    burn: DVec3,
    ignition: f64,
    burn_frame: usize,
    impulse: DVec3,
    pub(crate) awake: u8,
    impact: f32,
}
impl Default for Flight {
    fn default() -> Self {
        Self::new()
    }
}
fn camera_rotation(dir: Vec3, up: Vec3) -> Quat {
    let f = dir.normalize();
    let mut right = f.cross(up).normalize_or_zero();
    if right.length_squared() < 0.5 {
        right = f.any_orthonormal_vector();
    }
    Quat::from_mat3(&Mat3::from_cols(right, right.cross(f), -f)).normalize()
}
fn tangent(n: DVec3, dir: DVec3) -> DVec3 {
    let v = dir - n * dir.dot(n);
    if v.length_squared() < 1e-8 {
        n.any_orthonormal_vector()
    } else {
        v.normalize()
    }
}
#[wasm_bindgen]
impl Flight {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        let mut f = Self {
            islands: std::array::from_fn(Island::new),
            gallery: Gallery::Off,
            zoom: 0.,
            overview: None,
            star: star(),
            bodies: system(0.),
            time: 0.,
            remainder: 0.,
            p: DVec3::ZERO,
            v: DVec3::ZERO,
            attitude: Quat::IDENTITY,
            hull: Quat::IDENTITY,
            orb: Orb::default(),
            trim: Quat::IDENTITY,
            bank: Vec3::ZERO,
            spin: Vec3::ZERO,
            thrust: Vec3::ZERO,
            drive_age: 0.,
            mode: Mode::Assist,
            drive: roll::Drive::default(),
            course: course::Run::default(),
            handling: handling::Handling::default(),
            target: 1,
            normal: DVec3::Y,
            ground_up: Vec3::Y,
            contact: false,
            park: false,
            burn: DVec3::ZERO,
            ignition: 0.,
            burn_frame: SUN,
            impulse: DVec3::ZERO,
            awake: 0,
            impact: 0.,
        };
        f.home();
        f
    }
    /// Called once on page load before the first flight.
    pub fn seed_sun(&mut self, seed: u32) {
        if self.time == 0. && self.distance(SUN) > 6.1 {
            self.star.reset(seed, 0);
        }
    }
    pub fn use_planetoids(&mut self) {
        self.set_gallery(Gallery::Planetoids);
    }
    /// Populate the world picker without building the other two systems.
    pub fn voyage_name(&self, id: usize) -> String {
        if id >= 12 {
            return String::new();
        }
        Gallery::Voyage(id / 4).name(id % 4).into()
    }
    pub fn use_voyage(&mut self, system: usize) {
        self.set_gallery(Gallery::Voyage(system.min(2)));
    }
    pub fn use_sand(&mut self) {
        self.set_gallery(Gallery::Sand);
    }
    pub fn sand_overview(&self) -> bool {
        self.gallery == Gallery::Sand && self.overview == Some(SAND)
    }
    pub fn sand_name(&self, index: usize) -> String {
        [
            "Sirocco",
            "High Drift",
            "Slip Face",
            "Red Basin",
            "Last Light",
        ]
        .get(index)
        .unwrap_or(&"Sirocco")
        .to_string()
    }
    pub fn visit_sand(&mut self, index: usize) {
        if self.gallery != Gallery::Sand || index > 4 {
            return;
        }
        self.time = 0.;
        self.bodies = system(0.);
        self.star.reset(self.star.weather().seed, 0);
        self.wind(0.);
        self.zoom = 0.;
        let (ray, way) = match index {
            1 => (dvec3(-0.49, 0.22, 0.85), dvec3(-0.35, 1., 0.)),
            2 => (
                dvec3(-0.321032, 0.001772, 0.947067),
                dvec3(-0.386709, 0.593948, -0.705466),
            ),
            3 => (
                dvec3(-0.90836, 0.351655, 0.226321),
                dvec3(0.509952, -0.523565, 0.682517),
            ),
            4 => (dvec3(-0.24, 0.17, 0.96), dvec3(-1., 0.35, 0.)),
            _ => (
                self.gallery.pose(SAND).0,
                dvec3(-0.279739, 0.725337, -0.628994),
            ),
        };
        let ray = ray.normalize();
        if index == 0 {
            self.attitude = camera_rotation(-ray.as_vec3(), way.as_vec3());
            self.start_at(SAND, ray * self.gallery.pose(SAND).1, false);
            self.overview = Some(SAND);
        } else if index == 1 {
            let view = tangent(ray, way) - ray * 0.57;
            self.attitude = camera_rotation(view.as_vec3(), ray.as_vec3());
            self.start_at(SAND, ray * 4.68, false);
        } else {
            self.dune_landing(ray, way);
        }
    }
    pub fn land_sand(&mut self) {
        if !self.sand_overview() {
            return;
        }
        let ray = (self.p - self.bodies[SAND].p).normalize();
        self.dune_landing(ray, (self.attitude * Vec3::Y).as_dvec3());
    }
    pub fn orbit_sand(&mut self) {
        if self.gallery != Gallery::Sand {
            return;
        }
        let ray = (self.p - self.bodies[SAND].p).normalize_or_zero();
        if ray == DVec3::ZERO {
            return;
        }
        let up = tangent(ray, (self.attitude * Vec3::NEG_Z).as_dvec3());
        self.attitude = camera_rotation(-ray.as_vec3(), up.as_vec3());
        self.zoom = 0.;
        self.start_at(SAND, ray * self.gallery.pose(SAND).1, false);
        self.overview = Some(SAND);
    }
    pub fn use_relief(&mut self) {
        self.set_gallery(Gallery::Relief);
    }
    fn set_gallery(&mut self, gallery: Gallery) {
        self.gallery = gallery;
        self.handling = handling::Handling::default();
        for (i, island) in self.islands.iter_mut().enumerate() {
            let handle = island.fold.iters;
            island.stone = self.gallery.flight_body(i, &island.fold);
            if gallery == Gallery::Relief {
                island.params.set_int(handle, 9);
            }
        }
        self.home();
    }
    pub fn relief_overview(&self) -> bool {
        self.gallery == Gallery::Relief && self.overview.is_some()
    }
    pub fn relief_levels(&mut self, n: i32) {
        if !self.relief_overview() {
            return;
        }
        for island in &mut self.islands {
            island.params.set_int(island.fold.iters, n.clamp(1, 9));
        }
        self.zoom_relief(self.zoom);
    }

    /// A chapter always opens at the same solar time for repeatable light.
    pub fn visit(&mut self, i: usize, land: bool) {
        if self.gallery == Gallery::Off || i >= COUNT {
            return;
        }
        self.time = 0.;
        self.star.reset(self.star.weather().seed, 0);
        self.bodies = system(0.);
        self.wind(0.);
        let (ray, distance, mut approach, mut way) = self.gallery.pose(i);
        if land && self.relief_overview() && self.overview == Some(i) {
            // Keep the patch under the centre of the zoomed view.
            approach = (self.attitude * Vec3::Z).as_dvec3();
            way = (self.attitude * Vec3::Y).as_dvec3();
        }
        let mut q = ray.normalize() * distance;
        self.attitude = camera_rotation(-ray.as_vec3(), Vec3::Y);
        let mut parked = false;
        if land {
            let up = approach.normalize();
            if let Some(r) = self.landing_radius(i, up) {
                q = up * r;
                let n = self.outward(i, q);
                let forward = tangent(n, way) - n * if i == 2 { 0.4 } else { 0.19 };
                self.attitude = camera_rotation(forward.as_vec3(), n.as_vec3());
                parked = true;
            }
        }
        self.start_at(i, q, parked);
        self.overview = (!self.park).then_some(i);
        self.zoom = 0.;
    }
    pub fn sun_name(&self, index: usize) -> String {
        [
            "Sun",
            "Dawn Rim",
            "Skylight",
            "Halo Rail",
            "Arcades",
            "Inner Sea",
            "Rose Heart",
            "Transit",
        ]
        .get(index)
        .unwrap_or(&"Sun")
        .to_string()
    }
    pub fn sun_overview(&self) -> bool {
        self.overview == Some(SUN)
    }
    /// Highlight a straight, hull-sized passage through the outer shell.
    pub fn sun_entry_clear(&self) -> bool {
        self.sun_overview()
            && self
                .star
                .clear_entry(self.attitude * Vec3::Z, self.time, HULL as f32)
    }
    /// Leave the orbit viewer over the exact point beneath the reticle.
    pub fn drop_in(&mut self) {
        if self.sun_overview() {
            let ray = (self.attitude * Vec3::Z).as_dvec3().normalize();
            self.start_at(SUN, ray * 6.32, false);
            self.v = -ray * 0.18;
        }
    }
    pub fn visit_sun(&mut self, index: usize) {
        if self.gallery != Gallery::Off || index >= 8 {
            return;
        }
        self.time = 0.;
        self.star.reset(self.star.weather().seed, index);
        self.bodies = system(0.);
        self.zoom = 0.;
        let rim = dvec3(1., 0.051, -0.069).normalize();
        // Hover starts are in free space. For the rolling starts trace
        // the actual inflated CSG, including the rail's curved crown.
        let (mut q, mut forward, mut up) = match index {
            1 => (rim * 6.2, -dvec3(0., 0.051, -0.069), rim),
            // Point down the throat so early thrust can wait on the
            // closed crust without glancing off the future opening.
            2 => (DVec3::Z * 8.29, DVec3::NEG_Z, dvec3(0.37, 1., 0.)),
            3 => (dvec3(4.97, 0.91924, 0.91924), dvec3(0., -1., 1.), DVec3::X),
            4 => (dvec3(4.35, 1.6, 1.37), dvec3(-0.26, 0.15, -1.), DVec3::X),
            5 => (
                dvec3(1., 0.41, 0.2).normalize() * 3.84,
                -DVec3::Y,
                dvec3(1., 0.41, 0.2).normalize(),
            ),
            6 => (dvec3(0., 0., 0.21), DVec3::ONE, DVec3::Y),
            7 => (DVec3::Z * 7.42, DVec3::NEG_Z, DVec3::Y),
            _ => {
                let ray = self
                    .star
                    .orbit_direction(HULL as f32)
                    .as_dvec3()
                    .normalize();
                (ray * 13.5, -ray, DVec3::Y)
            }
        };
        let mut parked = false;
        if matches!(index, 1 | 3 | 5) {
            for _ in 0..96 {
                let step = self.field(SUN, q) - HULL;
                if step < SKIN * 1.6 {
                    up = self.outward(SUN, q);
                    forward = tangent(up, forward) - up * if index == 3 { 0.26 } else { 0.62 };
                    parked = true;
                    break;
                }
                q -= up * step;
            }
        }
        self.attitude = camera_rotation(forward.as_vec3(), up.as_vec3());
        if index == 0 {
            self.attitude *= Quat::from_rotation_z(-0.49);
        }
        self.start_at(SUN, q, parked);
        self.overview = (index == 0).then_some(SUN);
        if index == 7 {
            self.mode = Mode::Transit;
            self.v = DVec3::NEG_Z * DIVE_SPEED;
        }
    }
    pub fn home(&mut self) {
        if self.is_sirocco() {
            return self.visit_sirocco(0);
        }
        if self.gallery == Gallery::Sand {
            return self.visit_sand(0);
        }
        if self.gallery != Gallery::Off {
            return self.visit(
                if self.gallery == Gallery::Relief {
                    2
                } else {
                    1
                },
                false,
            );
        }
        self.time = 0.;
        self.star.reset(self.star.weather().seed, 0);
        self.bodies = system(0.);
        self.attitude = camera_rotation(Vec3::new(-1., 0.22, -0.28), HOME.as_vec3().normalize());
        self.attitude =
            (self.attitude * Quat::from_scaled_axis(Vec3::new(-0.31, 0.33, 0.))).normalize();
        self.start_at(1, HOME, true);
        // Frame the swept collar and the seat through the glass at home.
        let up = HOME.normalize().as_vec3();
        let across = (self.attitude * Vec3::Z).reject_from_normalized(up);
        self.hull = camera_rotation(across, up) * Quat::from_rotation_y(0.39);
        self.orb = Orb::at(-1.01, 0.);
        self.trim = self.hull;
    }
    pub fn clock(&self) -> f64 {
        self.time
    }
    pub fn nearest(&self) -> usize {
        self.primary(self.p, &self.bodies)
    }
    /// Body-relative readouts and pins follow the framed world in overview.
    /// Flight planning and collision queries still use physical proximity.
    pub fn view_body(&self) -> usize {
        self.overview.unwrap_or_else(|| self.nearest())
    }
    pub fn distance(&self, i: usize) -> f64 {
        self.p.distance(self.bodies[i.min(SUN)].p)
    }
    pub fn clearance_in_radii(&self) -> f64 {
        self.clearance() / HULL
    }
    pub fn clearance(&self) -> f64 {
        self.gap_to(self.view_body(), self.p, &self.bodies).max(0.)
    }
    pub fn voices(&self) -> u8 {
        self.awake
    }
    pub fn restore_voices(&mut self, mask: u8) {
        self.awake = mask & 31;
    }
    pub fn target(&self) -> usize {
        self.target
    }
    pub fn name(&self, i: usize) -> String {
        if self.gallery != Gallery::Off && i < COUNT {
            return self.gallery.name(i).into();
        }
        NAMES[i.min(SUN)].into()
    }
    pub fn period(&self, i: usize) -> f64 {
        if i < SUN {
            period(i)
        } else {
            0.
        }
    }
    pub fn velocity(&self, i: usize) -> Vec<f64> {
        (self.v - self.bodies[i.min(SUN)].v).to_array().to_vec()
    }
    pub fn speed(&self, i: usize) -> f64 {
        self.v.distance(self.bodies[i.min(SUN)].v)
    }
    pub fn mode(&self) -> String {
        if self.park && !self.rolling() {
            return "Parked".into();
        }
        if self.contact && !self.rolling() {
            return "Rolling".into();
        }
        match self.mode {
            Mode::Assist => "Assist",
            Mode::Coast => "Coast",
            Mode::Roll => "Roll",
            Mode::Transit => "Transit",
            Mode::Insert => "Orbit burn",
            Mode::Transfer => "Transfer",
            Mode::Align | Mode::Descend if self.target == SUN => "Ingress",
            Mode::Align | Mode::Descend => "Landing",
            Mode::Burn => "Burn",
            Mode::Altitude(pair) => pair.phase(self.time),
            Mode::Waiting => "Coast to burn",
            Mode::Match => "Braking",
        }
        .into()
    }
    pub fn assisted(&self) -> bool {
        self.mode == Mode::Assist
    }
    pub fn parked(&self) -> bool {
        self.park
    }
    pub fn power(&self) -> f32 {
        self.thrust.length()
    }
    pub fn landing(&mut self) -> f32 {
        std::mem::take(&mut self.impact)
    }
    pub fn manual(&mut self, assist: bool) {
        // Explicitly leaving Roll for Coast should let the pilot freewheel
        // until liftoff. Re-arm automatic Roll for the next touchdown.
        self.reset_touchdown(!assist && self.rolling() && self.contact);
        self.overview = None;
        self.mode = if assist { Mode::Assist } else { Mode::Coast };
        self.burn = DVec3::ZERO;
        self.impulse = DVec3::ZERO;
        if !assist {
            self.park = false
        }
    }
    pub fn select(&mut self, i: usize) {
        if self.is_sirocco() {
            return;
        }
        if i <= SUN && self.target != i {
            if matches!(
                self.mode,
                Mode::Insert | Mode::Transfer | Mode::Match | Mode::Align | Mode::Descend
            ) {
                self.manual(false);
            }
            self.target = i;
        }
    }
    pub fn aim(&mut self) {
        let dir = (self.bodies[self.target].p - self.p).as_vec3();
        if dir.length_squared() > 0.0001 {
            self.attitude = camera_rotation(dir, self.attitude * Vec3::Y);
        }
    }
    pub fn zoom_sun(&mut self, fraction: f64) {
        if self.sun_overview() && fraction.is_finite() {
            self.zoom = fraction.clamp(0., 1.);
            self.look(0., 0., 0.);
        }
    }
    pub fn zoom_relief(&mut self, fraction: f64) {
        if !(self.sand_overview() || self.relief_overview()) || !fraction.is_finite() {
            return;
        }
        self.zoom = fraction.clamp(0., 1.);
        self.look(0., 0., 0.);
    }
    pub fn look(&mut self, dx: f32, dy: f32, twist: f32) {
        if self.rolling() {
            return;
        }
        let rot = Vec3::new(dy, -dx, -twist);
        if rot.is_finite() {
            if let Some(i) = self.overview {
                let (wide, scale) = if i == SUN {
                    (13.5, 0.10_f64.powf(self.zoom))
                } else {
                    (self.gallery.pose(i).1, 0.005_f64.powf(self.zoom))
                };
                let turn = rot * Vec3::new(scale as f32, scale as f32, 1.);
                self.attitude = (self.attitude * Quat::from_scaled_axis(turn)).normalize();
                let ray = (self.attitude * Vec3::Z).as_dvec3().normalize();
                let mut radius = wide;
                if i == SUN {
                    // Hold a constant altitude even across an open well.
                    radius = 6.04 + (wide - 6.04) * (scale - 0.1) / 0.9;
                } else if self.sand_overview() && self.zoom > 0. {
                    let r = sand_radius(ray, sand_phase(self.time));
                    radius = r + (wide - r) * scale;
                } else if self.zoom > 0. {
                    if let Some(r) = self.landing_radius(i, ray) {
                        radius = r + (wide - r) * scale;
                    }
                }
                self.p = self.bodies[i].p + ray * radius;
                self.hull = self.attitude * Quat::from_rotation_y(-2.51);
                self.trim = self.hull;
                return;
            }
            if !self.park && !self.contact {
                // Accumulate the angle of a drag once. A free look gives
                // a small, temporary bank without changing our heading.
                let turn = Vec3::new(dy * 0.52, -dx * 0.35, -dx * 0.79 - twist * 0.48);
                self.bank = (self.bank + self.attitude * turn).clamp_length_max(0.27);
            }
            self.attitude = (self.attitude * Quat::from_scaled_axis(rot)).normalize();
        }
    }
    // A pinch contributes delta-v once, independent of fixed ticks per frame.
    pub fn gesture(&mut self, side: f32, lift: f32, forward: f32) {
        if self.rolling() {
            return;
        }
        let d = Vec3::new(side, lift, -forward);
        if !d.is_finite() || d.length_squared() < 1e-12 {
            return;
        }
        self.take_control();
        let scale = if self.is_sirocco() && self.mode == Mode::Coast {
            // A 5% change of finger span gives 0.86 m/s of orbital trim.
            0.075
        } else {
            self.engine() * 0.92
        };
        self.impulse += (self.attitude * d).as_dvec3() * scale;
        self.impulse = self.impulse.clamp_length_max(2.2 * scale);
    }
    pub fn brake(&mut self) {
        self.manual(true);
        self.mode = Mode::Match;
        self.target = self.nearest();
        if self.contact {
            self.park = true;
            self.mode = Mode::Assist;
        }
    }
    pub fn orbit(&mut self) {
        self.manual(false);
        self.target = self.nearest();
        let radial = (self.p - self.bodies[self.target].p).normalize_or_zero();
        let plane = radial.cross(tangent(radial, (self.attitude * Vec3::NEG_Z).as_dvec3()));
        self.normal = if plane.length_squared() > 0.5 {
            plane.normalize()
        } else {
            DVec3::Y
        };
        self.mode = Mode::Insert;
    }
    pub fn transfer(&mut self) {
        if self.is_sirocco() {
            return self.orbit();
        }
        self.manual(false);
        // Keep the selected exit fixed even when crossing a symmetry plane.
        self.normal = if self.distance(SUN) < 1.5 {
            solar_axis(self.p)
        } else {
            DVec3::ZERO
        };
        self.mode = Mode::Transfer;
    }
    pub fn can_descend(&self) -> bool {
        let i = self.target;
        i == self.nearest()
            && !self.contact
            && (self.is_sirocco() || (RADIUS[i] - 0.1..RADIUS[i] + 2.5).contains(&self.distance(i)))
    }
    pub fn descend(&mut self) {
        if !self.can_descend() {
            return;
        }
        let i = self.target;
        let up = (self.p - self.bodies[i].p).normalize();
        let right = up.any_orthonormal_vector();
        let forward = up.cross(right);
        // Find an approach from orbit. A planet's bounding sphere can
        // contain large holes, so look for rock on the actual field.
        let mut course = None;
        if i == SUN {
            // Pick the closest mouth. The descent steers around its landing bowl.
            course = Some(solar_axis(up));
        } else {
            for j in 0..180 {
                let angle = (j as f64).sqrt() * 0.10;
                let (s, c) = (j as f64 * 2.39996323).sin_cos();
                let dir = up * angle.cos() + (right * s + forward * c) * angle.sin();
                let mut h = self.envelope_radius(i);
                for _ in 0..120 {
                    if h < 0.5 {
                        break;
                    }
                    let gap = self.hull_gap(i, dir * h);
                    if gap < 0.0002 {
                        if self.outward(i, dir * h).dot(dir) > 0.38 {
                            course = Some(dir);
                        }
                        break;
                    }
                    h -= gap;
                }
                if course.is_some() {
                    break;
                }
            }
        }
        if let Some(course) = course {
            self.manual(false);
            self.normal = course;
            self.mode = Mode::Align;
        } else {
            self.brake();
        }
    }
    pub fn countdown(&self) -> f64 {
        match self.mode {
            Mode::Waiting => (self.ignition - self.time).max(0.),
            Mode::Altitude(pair) => pair.countdown(self.time),
            _ => 0.,
        }
    }
    pub fn execute(&mut self, reference: usize, pro: f64, out: f64, normal: f64, delay: f64) {
        if reference > SUN || ![pro, out, normal, delay].iter().all(|v| v.is_finite()) {
            return;
        }
        self.manual(false);
        self.burn = dvec3(pro, out, normal);
        if self.burn.length_squared() == 0. {
            return;
        }
        self.ignition = self.time + delay.clamp(0., 300.);
        self.burn_frame = reference;
        self.mode = Mode::Waiting;
    }
    pub fn advance(&mut self, seconds: f64, x: f32, y: f32, z: f32, boost: bool) {
        let input = Vec3::new(x, y, -z);
        if !seconds.is_finite() || !input.is_finite() {
            return;
        }
        if self.crossing() && (self.crossing_progress() == 12 || !self.rolling()) {
            return;
        }
        if !self.rolling() && input.length_squared() > 0. {
            self.take_control();
        }
        // Animated worlds keep their clock running under the orbit viewer.
        if self.overview.is_some() {
            if self.sun_overview() || self.sand_overview() {
                self.time += seconds.clamp(0., 2.);
                self.bodies = system(self.time);
                self.star.set(self.star.at(self.time));
                if self.sand_overview() {
                    self.wind(self.time);
                    self.v = self.bodies[SAND].v;
                    self.look(0., 0., 0.);
                }
            }
            return;
        }
        let command = if self.rolling() {
            dvec3(x.clamp(-1., 1.) as f64, 0., z.clamp(-1., 1.) as f64)
        } else {
            (self.attitude * input.clamp_length_max(1.)).as_dvec3()
        };
        self.remainder += seconds.clamp(0., 2.);
        while self.remainder >= STEP {
            let returns = self.returns();
            self.tick(command, boost);
            if self.crossing() && (self.returns() != returns || self.crossing_progress() == 12) {
                self.remainder = 0.;
                break;
            }
            self.remainder -= STEP;
        }
    }

    // One sample contains XYZ for each body and the ship. Keep the true
    // positions so the chart can switch reference frames without re-solving.
    pub fn positions(&self, offset: f64) -> Vec<f64> {
        let mut v = Vec::new();
        for b in self.ephemeris(self.time + offset) {
            v.extend(b.p.to_array())
        }
        v.extend(self.p.to_array());
        v
    }
    pub fn project(
        &self,
        reference: usize,
        pro: f64,
        out: f64,
        normal: f64,
        duration: f64,
        delay: f64,
    ) -> Vec<f64> {
        let mut track = Vec::new();
        let mut forecast = None;
        let (mut p, mut v, mut b) = (self.p, self.v, self.bodies);
        let mut burn = DVec3::ZERO;
        let dt = duration.clamp(1., 300.) / 1200.;
        let ignition = (delay.max(0.) / dt).round() as usize;
        for j in 0..=1200 {
            if j % 4 == 0 {
                track.push(j as f64 * dt);
                for body in b {
                    track.extend(body.p.to_array());
                }
                track.extend(p.to_array());
            }
            if j == ignition {
                burn = self.manoeuvre(p, v, b[reference.min(SUN)], dvec3(pro, out, normal));
            }
            let next = self.ephemeris(self.time + (j + 1) as f64 * dt);
            let thrust = burn.clamp_length_max(self.engine_at(p, &b) * dt);
            burn -= thrust;
            let w = v + self.acceleration(p, &b) * (0.5 * dt) + thrust;
            let q = p + w * dt;
            // Keep the preview from drawing a course through solid ground.
            let i = self.primary(p, &b);
            let near = p.distance(b[i].p) < self.envelope_radius(i) + 0.5 + w.length() * dt;
            if !near || i != SUN {
                forecast = None;
            }
            if near {
                let mut d = 0.;
                let start = p - b[i].p;
                let travel = q - next[i].p - start;
                let len = travel.length();
                if i == SUN {
                    // On arrival from orbit start at the predicted epoch,
                    // retaining any occupied gate on the first step.
                    let sun = forecast.get_or_insert_with(|| {
                        let mut sun = star();
                        sun.set(if j == 0 {
                            self.star.weather()
                        } else {
                            self.star.at(self.time + j as f64 * dt)
                        });
                        sun
                    });
                    sun.advance(
                        self.time + (j + 1) as f64 * dt,
                        dt,
                        start.as_vec3(),
                        HULL as f32,
                        None,
                    );
                }
                for _ in 0..48 {
                    if d >= len {
                        break;
                    }
                    let pos = start + travel * (d / len);
                    let gap = if let Some(sun) = &forecast {
                        sun.de(pos.as_vec3()) as f64 - HULL
                    } else if self.is_sirocco() {
                        self.sirocco_gap(pos, sand_phase(self.time + (j + 1) as f64 * dt))
                    } else if self.gallery == Gallery::Sand && i == SAND {
                        sand_gap(pos, sand_phase(self.time + (j + 1) as f64 * dt))
                    } else {
                        self.field(i, pos) - HULL
                    };
                    if gap < -SKIN {
                        return track;
                    }
                    d += gap.max(0.002);
                }
            }
            v = w + self.acceleration(q, &next) * (0.5 * dt);
            p = q;
            b = next;
        }
        track
    }

    // Body-relative pins restore the ephemeris and velocity together.
    pub fn snapshot(&self) -> Vec<f64> {
        let i = self.view_body();
        let mut s = vec![
            self.time,
            i as f64,
            self.target as f64,
            self.assisted() as u8 as f64,
            self.park as u8 as f64,
        ];
        s.extend((self.p - self.bodies[i].p).to_array());
        s.extend((self.v - self.bodies[i].v).to_array());
        for q in [self.attitude, self.hull] {
            s.extend(q.as_dquat().to_array());
        }
        if i == SUN {
            self.star.weather().save(&mut s);
        }
        s.extend([self.orb.roll as f64, self.orb.stroke as f64]);
        s
    }
    pub fn restore(&mut self, s: &[f64]) -> bool {
        if !matches!(s.len(), 19 | 21 | 23 | 32 | 34)
            || s.iter().any(|v| !v.is_finite())
            || !(0.0..1e9).contains(&s[0])
        {
            return false;
        }
        let (i, t) = (s[1] as usize, s[2] as usize);
        if i > SUN || t > SUN || (self.is_sirocco() && (i != SAND || t != SAND)) {
            return false;
        }
        let b = self.ephemeris(s[0]);
        let p = b[i].p + DVec3::from_slice(&s[5..]);
        let v = b[i].v + DVec3::from_slice(&s[8..]);
        let camera = Quat::from_slice(&s[11..15].iter().map(|x| *x as f32).collect::<Vec<_>>());
        let hull = Quat::from_slice(&s[15..19].iter().map(|x| *x as f32).collect::<Vec<_>>());
        // A 23- or 32-value solar pin has weather at index 19. Only
        // new pins (21 or 34 values) end in the two Orb B2 coordinates.
        let (roll, stroke) = if matches!(s.len(), 21 | 34) {
            (s[s.len() - 2] as f32, s[s.len() - 1] as f32)
        } else {
            (0., 0.)
        };
        if roll.abs() > std::f32::consts::TAU
            || stroke.abs() > TRAVEL
            || p.length() > 1e6
            || v.length() > 1000.
            || !camera.is_normalized()
            || !hull.is_normalized()
        {
            return false;
        }
        let weather = if matches!(s.len(), 32 | 34) {
            let Some(saved) = Weather::load(&s[19..32]) else {
                return false;
            };
            saved
        } else {
            // Older pins predate the migrating fissures. Check the
            // reconstructed surface at their timestamp before landing.
            cycle(s[0])
        };
        let old = self.star.weather();
        self.star.set(weather);
        self.wind(s[0]);
        if self.gap(p, &b) < -0.0001 {
            self.star.set(old);
            self.wind(self.time);
            return false;
        }
        self.bodies = b;
        self.time = s[0];
        self.target = t;
        self.p = p;
        self.v = v;
        self.attitude = camera;
        self.hull = hull;
        self.trim = hull;
        self.orb = Orb::at(roll, stroke);
        self.bank = Vec3::ZERO;
        self.spin = Vec3::ZERO;
        self.manual(s[3] > 0.5);
        self.contact = self.gap(p, &b) < 0.0002;
        self.park = s[4] > 0.5 && self.contact;
        self.remainder = 0.;
        self.thrust = Vec3::ZERO;
        self.drive_age = 0.;
        true
    }
}

fn engine(p: DVec3, b: &System) -> f64 {
    let i = nearest(p, b);
    let altitude = (p.distance(b[i].p) - RADIUS[i]).max(0.);
    0.46 + 0.94 * (altitude / 6.).min(1.)
}
impl Flight {
    fn wind(&mut self, time: f64) {
        if self.gallery == Gallery::Sand || self.is_sirocco() {
            let terrain = &mut self.islands[SAND];
            terrain
                .params
                .set_scalar(terrain.fold.scale, sand_phase(time));
        }
    }
    fn dune_landing(&mut self, ray: DVec3, way: DVec3) {
        let q = ray * sand_radius(ray, sand_phase(self.time));
        let normal = self.outward(SAND, q);
        let view = tangent(normal, way) - normal * 0.32;
        self.attitude = camera_rotation(view.as_vec3(), normal.as_vec3());
        self.start_at(SAND, q, true);
    }
    fn landing_radius(&self, i: usize, ray: DVec3) -> Option<f64> {
        let mut r = RADIUS[i];
        for _ in 0..256 {
            let d = self.hull_gap(i, ray * r);
            if d < SKIN * 1.6 {
                return Some(r);
            }
            r -= d;
            if r < 0. {
                break;
            }
        }
        None
    }

    fn start_at(&mut self, i: usize, q: DVec3, parked: bool) {
        self.p = self.bodies[i].p + q;
        self.v = self.bodies[i].v;
        // Face the windshield towards the camera at rest.
        self.hull = self.attitude * Quat::from_rotation_y(-2.51);
        self.trim = self.hull;
        self.bank = Vec3::ZERO;
        self.spin = Vec3::ZERO;
        self.thrust = Vec3::ZERO;
        self.orb = Orb::default();
        self.drive_age = 0.;
        self.contact = parked;
        self.park = parked;
        self.target = i;
        self.remainder = 0.;
        self.impact = 0.;
        self.manual(true);
    }

    #[cfg(test)]
    fn stabilizing(&self) -> bool {
        self.orb.moving()
            || (!self.park
                && !self.contact
                && (self.spin.length_squared() > 0.0001 || self.bank.length_squared() > 0.0001))
    }
    fn engine(&self) -> f64 {
        self.engine_at(self.p, &self.bodies)
    }
    fn take_control(&mut self) {
        self.overview = None;
        if self.mode == Mode::Transit {
            self.manual(true);
        }
        if !matches!(self.mode, Mode::Assist | Mode::Coast) {
            self.manual(false);
        }
        self.park = false;
    }
    fn manoeuvre(&self, p: DVec3, v: DVec3, reference: Body, dv: DVec3) -> DVec3 {
        let r = (p - reference.p).normalize_or_zero();
        let v = v - reference.v;
        let f = if v.length() > 1e-4 {
            v.normalize()
        } else {
            (self.attitude * Vec3::NEG_Z).as_dvec3()
        };
        (dv.x * f + dv.y * r + dv.z * r.cross(f).normalize_or_zero()).clamp_length_max(6.)
    }
    fn field(&self, i: usize, q: DVec3) -> f64 {
        if self.is_sirocco() {
            let terrain = &self.islands[SAND];
            let h = sirocco::dunes(q.as_vec3(), terrain.params.scalar(terrain.fold.scale)) as f64;
            h.min(self.temple(q))
        } else if i == SUN {
            self.star.de(q.as_vec3()) as f64
        } else if self.gallery != Gallery::Off {
            let island = &self.islands[i];
            island.stone.de(q.as_vec3().extend(1.), &island.params) as f64
        } else {
            self.islands[i].local_de(q.as_vec3()) as f64
        }
    }
    fn temple(&self, q: DVec3) -> f64 {
        let local = q.as_vec3() - sirocco::CENTRE;
        if self.gallery == Gallery::Drive {
            let terrain = &self.islands[SAND];
            return terrain.stone.de(local.extend(1.), &terrain.params) as f64;
        }
        // Outside the precinct the enclosing box is a safe lower bound.
        let bound = (local.abs() - glam::vec3(2.3, 1.56, 2.1)).max_element();
        let terrain = &self.islands[SAND];
        let door = if bound > 0.20 {
            bound
        } else {
            terrain.stone.de(local.extend(1.), &terrain.params)
        };
        if self.crossing() {
            let p = local.extend(1.);
            let mut d = door.min(crate::crossing::stone().de(p, &terrain.params));
            if self.seal_mask() != 3 {
                d = d.min(crate::crossing::sill().de(p, &terrain.params));
            }
            d as f64
        } else {
            door as f64
        }
    }
    fn sirocco_gap(&self, q: DVec3, phase: f32) -> f64 {
        shell_gap(q, |p| sirocco::dunes(p, phase) as f64).min(self.temple(q) - HULL)
    }
    fn hull_gap(&self, i: usize, q: DVec3) -> f64 {
        if self.is_sirocco() {
            let terrain = &self.islands[SAND];
            return self.sirocco_gap(q, terrain.params.scalar(terrain.fold.scale));
        }
        if self.gallery == Gallery::Sand && i == SAND {
            let terrain = &self.islands[SAND];
            return sand_gap(q, terrain.params.scalar(terrain.fold.scale));
        }
        self.field(i, q) - HULL
    }
    fn gap(&self, p: DVec3, b: &System) -> f64 {
        self.gap_to(self.primary(p, b), p, b)
    }
    fn gap_to(&self, i: usize, p: DVec3, b: &System) -> f64 {
        let q = p - b[i].p;
        if self.is_sirocco() && q.length() > sirocco::BOUND + 0.1 {
            q.length() - sirocco::RADIUS - HULL
        } else if !self.is_sirocco() && q.length() > RADIUS[i] + 0.6 {
            q.length() - RADIUS[i] - HULL
        } else {
            self.hull_gap(i, q)
        }
    }
    fn outward(&self, i: usize, q: DVec3) -> DVec3 {
        let d = |axis: DVec3| self.field(i, q + axis * 0.00015) - self.field(i, q - axis * 0.00015);
        dvec3(d(DVec3::X), d(DVec3::Y), d(DVec3::Z)).normalize_or_zero()
    }
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn contact_normal(&self) -> Vec3 {
        if self.clearance() > HULL * 24. {
            return Vec3::ZERO;
        }
        let i = self.view_body();
        self.outward(i, self.p - self.bodies[i].p).as_vec3()
    }
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn eye(&self, first: bool) -> DVec3 {
        if first {
            return self.p;
        }
        let ray = (self.attitude * Vec3::new(0., 0.19, 1.).normalize()).as_dvec3();
        let mut t = 0.;
        let limit = if self.rolling() {
            self.drive.arm
        } else {
            HULL * 11.6
        };
        for _ in 0..36 {
            let d = self.gap(self.p + ray * t, &self.bodies) + HULL * 0.8;
            if d < SKIN {
                break;
            }
            t = (t + d).min(limit);
            if t >= limit {
                break;
            }
        }
        self.p + ray * t
    }
    fn guidance(&mut self, i: usize) -> DVec3 {
        let to = self.target;
        let goal = self.bodies[to];
        let r = self.p - goal.p;
        let dir = r.normalize_or_zero();
        let radius = if self.is_sirocco() {
            local::ORBIT
        } else {
            RADIUS[to] + 0.95
        };
        let dr = r.length() - radius;
        let rel = self.v - goal.v;
        if self.mode == Mode::Align {
            // Stay above the envelope while slewing to a clear approach.
            let arc = self.normal - dir * self.normal.dot(dir);
            let target =
                (arc * radius * 0.85).clamp_length_max(0.82) - dir * (dr * 1.1).clamp(-0.45, 0.45);
            if r.distance(self.normal * radius) < 0.038 && rel.length() < 0.045 {
                self.mode = Mode::Descend;
            }
            return (target - rel) * 3. - dir * rel.length_squared() / radius;
        }
        if self.mode == Mode::Descend {
            if to == SUN {
                if (r.dot(self.normal) - 1.3).abs() < 0.012 && rel.length() < 0.02 {
                    self.mode = Mode::Assist;
                }
                return solar_steer(r, rel, self.normal, 1.3 - r.dot(self.normal));
            }
            let sideways = r - self.normal * r.dot(self.normal);
            let h = (self.hull_gap(to, r)).max(0.);
            let down = (h * 1.7 + 0.038).min((h * 0.43).sqrt() + 0.038).min(0.43);
            return (-self.normal * down - sideways * 1.4 - rel) * 4.;
        }
        if self.mode == Mode::Insert {
            let tangent = self.normal.cross(dir).normalize_or_zero();
            let speed = (self.mass_parameter(to) / radius).sqrt();
            let desired = tangent * speed * (((dr + 1.35) / 1.35).clamp(0., 1.))
                - dir * (dr * 0.85).clamp(-0.56, 0.56);
            let captured = if self.is_sirocco() {
                dr.abs() < 0.001 && rel.distance(tangent * speed) < 0.00025
            } else {
                dr.abs() < 0.022 && rel.distance(desired) < 0.025
            };
            if captured {
                self.mode = Mode::Coast;
            }
            return (desired - rel) * 3. - dir * speed.powi(2) / radius;
        }
        if self.mode == Mode::Match {
            if rel.length() < 0.006 {
                self.mode = Mode::Assist;
            }
            return -rel * 6.;
        }
        if self.normal != DVec3::ZERO {
            if self.p.dot(self.normal) < 6.2 {
                return solar_steer(self.p, self.v, self.normal, DIVE_SPEED);
            }
            self.normal = DVec3::ZERO;
        }
        let offset = self.p - self.bodies[i].p;
        let local = offset.normalize_or_zero();
        let length = offset.length();
        let mut desired =
            goal.v - dir * dr.signum() * (0.62 * dr.abs()).sqrt().min(3.0).min(1.4 * dr.abs());
        if i != to && length < RADIUS[i] + 1.0 {
            // Lift clear before accelerating sideways over the horizon.
            desired = self.bodies[i].v + local * 0.68;
        } else {
            // Steer around intervening bodies. A clear path through a
            // cavern still takes a pilot.
            for j in 0..BODIES {
                if j == to {
                    continue;
                }
                let c = self.bodies[j].p - self.p;
                let ahead = -c.dot(dir);
                let side = c + dir * ahead;
                let margin = RADIUS[j] + 1.6;
                if ahead > 0.
                    && ahead < r.length()
                    && side.length() < margin
                    && c.length() < margin + 9.
                {
                    let escape = if side.length() < 0.01 {
                        dir.any_orthonormal_vector()
                    } else {
                        -side.normalize()
                    };
                    let away = (self.p - self.bodies[j].p).normalize();
                    let around = tangent(away, -dir + escape * 0.4);
                    let avoid = self.bodies[j].v
                        + around * 1.14
                        + away * ((margin - c.length()) * 0.8).clamp(-0.6, 0.6);
                    desired = desired.lerp(avoid, ((margin - side.length()) * 2.).min(1.));
                }
            }
        }
        if dr.abs() < 0.018 && rel.length() < 0.025 {
            self.mode = Mode::Assist;
        }
        (desired - self.v) * 2.5
    }
    // A visual entry cue scaled to Sunfold's speeds and air model. Use
    // motion in the planet's frame so a parked hull never lights up.
    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn airflow(&self) -> glam::Vec4 {
        let i = self.nearest();
        let radius = match i {
            1 if self.is_sirocco() => 47.,
            1 => 4.78,
            3 => 4.60,
            _ => return glam::Vec4::ZERO,
        };
        let h = self.distance(i) / radius;
        if h >= 1. {
            return glam::Vec4::ZERO;
        }
        let v = self.v - self.bodies[i].v;
        let density = ((-13. * (h - 0.68).max(0.)).exp() - 0.0156).max(0.);
        let heat = ((v.length() / 2.).powi(3) * density.sqrt()).min(1.);
        v.normalize_or_zero().as_vec3().extend(heat as f32)
    }

    #[cfg(any(test, target_arch = "wasm32"))]
    pub(crate) fn pod_correction(&self) -> f32 {
        // Counter the temporary bank, allowing the whole assembly to turn.
        let up = self.hull.conjugate() * (self.trim * Vec3::Y);
        if self.contact {
            0.
        } else {
            0.91 * up.x.clamp(-0.259, 0.259)
        }
    }
    // The flight computer can torque the hull independently of the jets.
    // This runs at the physics rate, including during accelerated time.
    fn rotate_hull(&mut self, grounded: bool, pilot: Vec3, thrust: Vec3) {
        let dt = STEP as f32;
        if self.contact {
            // The axle follows the tangent. Choose the closer heading so
            // reversing rolls the shell backwards instead of flipping the pod.
            let axis = self.spin.normalize_or_zero();
            if self.rolling() {
                self.align_axle();
            } else if axis.length_squared() > 0.5 {
                let up = self.ground_up;
                let side = axis.dot(self.hull * Vec3::X).signum();
                let frame = camera_rotation(up.cross(axis * side), up);
                self.hull = self.hull.rotate_towards(frame, 3. * dt);
            }
            self.spin = Vec3::ZERO;
            self.bank = Vec3::ZERO;
        } else {
            if grounded {
                // Leave just a little follow-through from a rolling launch.
                self.spin = self.spin.clamp_length_max(SLEW);
                self.trim = (Quat::from_scaled_axis(self.spin * 0.11) * self.hull).normalize();
            }
            let forward = -(self.attitude.conjugate() * pilot).z;
            if forward > 0.02 {
                // A short pinch should only nudge the bow, even if the
                // pilot was looking straight back over the ship.
                self.trim = self
                    .trim
                    .rotate_towards(self.attitude, dt * SLEW * forward.min(1.));
            } else if self.mode == Mode::Transfer {
                let direction = (self.bodies[self.target].p - self.p).as_vec3();
                if direction.length_squared() > 0.01 {
                    self.trim = camera_rotation(direction, self.trim * Vec3::Y);
                }
            } else if self.mode == Mode::Insert {
                let radial = self.p - self.bodies[self.target].p;
                let tangent = self.normal.cross(radial);
                if radial.length() > self.reference_radius(self.target)
                    && tangent.length_squared() > 0.01
                {
                    let prograde = camera_rotation(tangent.as_vec3(), radial.as_vec3().normalize());
                    self.trim = self.trim.rotate_towards(prograde, dt * 0.86);
                }
            }
            let local = self.trim.conjugate() * thrust;
            let lean = Vec3::new(
                local.z * 0.105 + local.y * 0.085,
                local.x * -0.06,
                local.x * -0.21,
            );
            let wanted =
                Quat::from_scaled_axis(self.bank) * self.trim * Quat::from_scaled_axis(lean);
            let error = wanted * self.hull.conjugate();
            // Choose the short arc even when a pin stores the opposite
            // quaternion sign. The spring has critical damping near trim.
            let axis = error.xyz() * (2. * error.w.signum());
            let frequency = 9.;
            self.spin = (self.spin + (axis * frequency - self.spin * 2.) * (frequency * dt))
                .clamp_length_max(SLEW);
            self.bank *= (-4.2 * dt).exp();
        }
        if self.spin.length_squared() > 1e-12 {
            self.hull = (Quat::from_scaled_axis(self.spin * dt) * self.hull).normalize();
        }
    }
    fn tick(&mut self, command: DVec3, boost: bool) {
        let dt = STEP;
        let last_z = self.p.z;
        let i = self.nearest();
        let current = self.bodies[i];
        let next = self.ephemeris(self.time + dt);
        if i == SUN {
            let guide = match self.mode {
                Mode::Align | Mode::Descend if self.target == SUN => Some(self.normal.as_vec3()),
                Mode::Transfer if self.normal != DVec3::ZERO => Some(self.normal.as_vec3()),
                _ => None,
            };
            self.star
                .advance(self.time + dt, dt, self.p.as_vec3(), HULL as f32, guide);
            // A berth can open under a parked marble. Release it once
            // there is no support and let assist take over the hover.
            if self.contact && self.field(SUN, self.p) > HULL + SKIN * 3. {
                self.park = false;
                self.contact = false;
            }
        } else {
            self.star.set(self.star.at(self.time + dt));
        }
        if self.is_sirocco() {
            self.wind(self.time + dt);
            // The course only supports the Orb on masonry. A contact
            // earlier in a sweep can linger a tick beyond a launch lip.
            if !self.crossing()
                && self.p.length() < sirocco::RADIUS + 0.65
                && (self.park || self.contact)
                && self.temple(self.p) > HULL + SKIN * 4.
            {
                // Transport dune contacts radially, never move the static masonry.
                let ray = self.p.normalize();
                let phase = sand_phase(self.time + dt);
                for _ in 0..2 {
                    let d = shell_gap(self.p, |p| sirocco::dunes(p, phase) as f64);
                    // A sweep can lose support at the edge of a ramp.
                    // Transport only nearby sand, never pull a jump back to earth.
                    if self.fast_roll() && self.rolling() && d > 0.00045 {
                        break;
                    }
                    // Keep the wheels on receding sand, too. The next
                    // sweep can still take the Orb airborne over a crest.
                    if !self.park && !matches!(self.mode, Mode::Roll | Mode::Coast) && d >= SKIN {
                        break;
                    }
                    let next = self.p + ray * ((1.5 * SKIN - d) / 0.63);
                    if self.temple(next) < HULL {
                        break;
                    }
                    self.p = next;
                }
            }
        } else if self.gallery == Gallery::Sand {
            self.wind(self.time + dt);
            if i == SAND
                && self.distance(i) < 4.4
                && (self.contact || self.park || self.field(i, self.p - current.p) < HULL)
            {
                // Transport contacts with the height field before the
                // ordinary relative sweep. Do not drag a hovering ship.
                let q = self.p - current.p;
                let ray = q.normalize_or_zero();
                let phase = self.islands[SAND]
                    .params
                    .scalar(self.islands[SAND].fold.scale);
                let ground = sand_radius(ray, phase);
                if self.park || self.contact || q.length() < ground {
                    self.p = current.p + ray * ground;
                }
            }
        }
        // In Roll the axes are steering and throttle. Ground traction
        // changes momentum without firing the flight engines.
        let (command, traction) = if self.rolling() {
            (
                DVec3::ZERO,
                self.drive_tick(command.x, command.z, i, next[i]),
            )
        } else {
            (command, DVec3::ZERO)
        };
        if self.park {
            if self.rolling() {
                self.align_axle();
            }
            self.p += next[i].p - current.p;
            self.v = next[i].v;
            self.orb.tick(dt as f32, Some(0.), 0.);
            self.spin = Vec3::ZERO;
            self.thrust = Vec3::ZERO;
        } else {
            let g = self.acceleration(self.p, &self.bodies);
            let power = self.engine();
            let rel = self.v - current.v;
            if self.mode == Mode::Waiting && self.time + STEP * 0.5 >= self.ignition {
                self.burn = self.manoeuvre(self.p, self.v, self.bodies[self.burn_frame], self.burn);
                self.mode = Mode::Burn;
            }
            let mut force = match self.mode {
                Mode::Altitude(ref mut pair) => {
                    let dv = pair.step(self.time, dt, power);
                    if pair.finished(self.time) {
                        self.mode = Mode::Coast;
                    }
                    dv / dt
                }
                Mode::Burn => {
                    let dv = self.burn.clamp_length_max(power * dt);
                    self.burn -= dv;
                    if self.burn.length() < 1e-8 {
                        self.mode = Mode::Coast;
                    }
                    dv / dt
                }
                Mode::Insert | Mode::Match | Mode::Transfer | Mode::Align | Mode::Descend => {
                    let a = (next[self.target].v - self.bodies[self.target].v) / dt;
                    self.guidance(i) + a - g
                }
                Mode::Transit => {
                    // Constant speed through the core, then brake outside
                    // the far lip. Input can interrupt guidance at any time.
                    if self.p.z < -6.49 {
                        if self.v.z >= -0.01 {
                            self.manual(true);
                        }
                        -g + (-self.v * 3.).clamp_length_max(0.39)
                    } else {
                        solar_steer(self.p, self.v, DVec3::Z, -DIVE_SPEED) - g
                    }
                }
                Mode::Assist if !self.contact => {
                    // Only damp relative to a nearby planet. In deep space
                    // the pilot can coast with no automatic change of frame.
                    let d = self.p.distance(current.p) - self.reference_radius(i);
                    let local = if self.is_sirocco() {
                        1.
                    } else {
                        ((5. - d) / 3.5).clamp(0., 1.)
                    };
                    let base = (next[i].v - current.v) / dt;
                    let damp =
                        if command.length_squared() > 0. || self.impulse.length_squared() > 0. {
                            0.14
                        } else {
                            0.95
                        };
                    (base - g - rel * damp) * local
                }
                _ => DVec3::ZERO,
            };
            force += command * power * if boost { 3. } else { 0.86 };
            force = force.clamp_length_max(power * if boost { 3. } else { 1. });
            // A phone gesture commands a short burn. A large change of
            // span takes several ticks, even on a slow rendering device.
            let dv = self.impulse.clamp_length_max(2. * power * dt);
            self.impulse -= dv;
            self.thrust = self.thrust.lerp(
                ((force + dv / dt) / power).clamp_length_max(1.).as_vec3(),
                0.18,
            );
            if dv.length_squared() > 0. {
                self.thrust = dv.normalize().as_vec3();
            }
            let mid = self.v + g * dt * 0.5 + (force + traction) * dt + dv;
            let p = self.p + mid * dt;
            let v = mid + self.acceleration(p, &next) * dt * 0.5;
            if self.mode == Mode::Transit {
                // Add a half-turn over the central crossing. A drag
                // still changes the pilot's view throughout the turn.
                let axis = Vec3::new(1., -1., 0.).normalize();
                let delta = course_angle(p.z) - course_angle(self.p.z);
                self.attitude = (Quat::from_axis_angle(axis, delta) * self.attitude).normalize();
            }
            let grounded = self.contact;
            self.contact = false;
            let old_p = self.p;
            if self.p.distance(current.p)
                > self.envelope_radius(i) + HULL + mid.length() * dt + 0.02
            {
                self.p = p;
                self.v = v;
            } else {
                let (local, rel) = self.sweep(i, self.p - current.p, p - next[i].p, v - next[i].v);
                self.p = next[i].p + local;
                self.v = next[i].v + rel;
            }
            if self.is_sirocco() && !self.rolling() {
                self.carry_horizon(old_p);
            }
            // Save the ground rotation separately from the attitude servo.
            let roll = self.contact.then(|| self.spin.dot(self.hull * Vec3::X));
            let dv_up = (self.v - v).as_vec3().dot(self.hull * Vec3::Y);
            self.orb.tick(dt as f32, roll, dv_up * (3. / HULL as f32));
            // Hovering thrust supports the ship without pitching its nose.
            let support = if matches!(
                self.mode,
                Mode::Assist
                    | Mode::Transit
                    | Mode::Match
                    | Mode::Transfer
                    | Mode::Descend
                    | Mode::Align
                    | Mode::Insert
            ) {
                ((next[i].v - current.v) / dt - g) / power
            } else {
                DVec3::ZERO
            };
            self.rotate_hull(
                grounded,
                (command + dv / (power * dt)).as_vec3(),
                (self.thrust - support.as_vec3()).clamp_length_max(1.),
            );
        }
        // Advance the ignition front on the flight clock, including short
        // gesture burns. The full wake forms within the first second.
        self.drive_age = if self.thrust.length_squared() >= 0.025 * 0.025 {
            (self.drive_age + dt as f32).min(1.)
        } else {
            0.
        };
        self.bodies = next;
        self.time += dt;
        if self.crossing() {
            self.visit_stones(last_z);
        }
        if self.mode == Mode::Coast {
            self.coast_touchdown(i, command != DVec3::ZERO || self.drive_age > 0.);
        }
        if !self.is_sirocco() && self.distance(i) < if i == SUN { 2.35 } else { 0.72 } {
            self.awake |= 1 << i
        }
    }

    fn sweep(&mut self, i: usize, mut q: DVec3, end: DVec3, mut vel: DVec3) -> (DVec3, DVec3) {
        let mut remaining = end - q;
        // Conservative travel in the moving body's frame. At a contact,
        // project the remaining segment onto its tangent and keep rolling.
        for _ in 0..48 {
            let d = self.hull_gap(i, q);
            let fast = self.fast_roll() && self.rolling();
            let step = remaining.clamp_length_max(d.max(HULL * if fast { 0.40 } else { 0.10 }));
            let mut at = q + step;
            remaining -= step;
            let gap = self.hull_gap(i, at);
            if gap < 2. * SKIN {
                if matches!(self.mode, Mode::Altitude(_)) {
                    self.manual(false);
                }
                let n = self.outward(i, at);
                if n.length_squared() < 0.5 {
                    return (q, DVec3::ZERO);
                }
                at += n * (SKIN * 1.5 - gap);
                for _ in 0..5 {
                    let slack = self.hull_gap(i, at);
                    if slack >= 0. {
                        break;
                    }
                    at += self.outward(i, at) * (SKIN - slack);
                }
                if self.hull_gap(i, at) < -SKIN {
                    return (q, DVec3::ZERO);
                }
                let into = vel.dot(n).min(0.);
                self.impact = self.impact.max(-into as f32);
                let tangent = vel - n * into;
                remaining -= n * remaining.dot(n).min(0.);
                // The course motor models rolling losses once per tick.
                // A long sweep can touch the surface several times.
                vel = if fast || self.crossing() {
                    tangent
                } else {
                    tangent * 0.995
                };
                if into < -0.24 {
                    vel -= n * into * 0.14;
                } else {
                    self.contact = true;
                    if self.mode == Mode::Waiting {
                        self.manual(false);
                    }
                    self.spin = (n.cross(tangent) / HULL).as_vec3();
                    self.ground_up = n.as_vec3();
                    if matches!(self.mode, Mode::Match | Mode::Descend)
                        || (vel.length() < 0.00025
                            && self.mode == Mode::Assist
                            && self.impulse == DVec3::ZERO)
                    {
                        self.park = true;
                        self.mode = Mode::Assist;
                        return (at, DVec3::ZERO);
                    }
                }
            }
            q = at;
            if remaining.length() < 1e-10 {
                break;
            }
        }
        (q, vel)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn run(s: &mut Flight, n: usize) {
        for _ in 0..n {
            s.tick(DVec3::ZERO, false);
        }
    }
    #[test]
    fn sand_landing_and_pin_share_the_moving_globe() {
        let mut f = Flight::new();
        f.use_sand();
        for j in 0..32 {
            f.visit_sand(0);
            f.look(j as f32 * 0.68, (j as f32 * 0.67).cos(), 0.);
            f.zoom_relief(j as f64 / 31.);
            let ray = (f.p - f.bodies[SAND].p).normalize();
            f.select(0);
            for _ in 0..23 {
                f.advance(2., 0., 0., 0., false);
            }
            assert!(f.sand_overview() && f.clearance() > 0.);
            assert_eq!(f.view_body(), SAND);
            assert_eq!(f.speed(f.view_body()), 0.);
            assert_eq!(f.snapshot()[1], SAND as f64);
            f.land_sand();
            assert!(f.parked() && f.gap(f.p, &f.bodies).abs() < 2. * SKIN);
            assert!(ray.dot((f.p - f.bodies[SAND].p).normalize()) > 0.999999);
            let saved = f.snapshot();
            f.orbit_sand();
            assert!(f.sand_overview() && f.clock() == saved[0]);
            f.land_sand();
            assert!((f.p - f.bodies[SAND].p).distance(DVec3::from_slice(&saved[5..])) < 0.00001);
            f.visit_sand(0);
            assert!(f.restore(&saved) && f.parked());
            assert!(f.gap(f.p, &f.bodies).abs() < 2. * SKIN);
        }
    }

    #[test]
    fn shifting_dunes_support_rest_roll_and_lift() {
        let mut f = Flight::new();
        f.use_sand();
        for site in 2..5 {
            f.visit_sand(site);
            let start = f.p - f.bodies[SAND].p;
            let mut travel = 0_f64;
            for _ in 0..1200 {
                run(&mut f, 1);
                let q = f.p - f.bodies[SAND].p;
                assert!(f.parked() && f.gap(f.p, &f.bodies).abs() < 2. * SKIN);
                assert!(q.normalize().dot(start.normalize()) > 0.999999);
                travel = travel.max((q.length() - start.length()).abs());
            }
            println!("site {site} height change {travel}");
            assert!(travel > 0.005);
            f.visit_sand(site);
            let mut contact = 0;
            for _ in 0..120 {
                f.advance(STEP, 0., 0., 1., false);
                contact += usize::from(f.contact);
                assert!(f.gap(f.p, &f.bodies) > -SKIN);
            }
            let distance = (f.p - f.bodies[SAND].p).distance(start) / HULL;
            println!("sand {site}: {contact} ticks, {distance:.1} radii");
            assert!(contact >= 60 && distance > 4.);
            f.visit_sand(site);
            f.advance(0.25, 0., 1., 0., true);
            assert!(!f.parked() && f.clearance() > 0.002);
        }
    }

    #[test]
    fn solar_routes_are_clear_and_rollable() {
        let mut f = Flight::new();
        for index in 0..8 {
            f.visit_sun(index);
            let name = f.sun_name(index);
            assert!(f.gap(f.p, &f.bodies) >= -SKIN, "{name}");
            let roll = matches!(index, 1 | 3 | 5);
            assert_eq!(f.parked(), roll);
            if !roll {
                continue;
            }
            assert!(f.eye(false).distance(f.p) > HULL * 10., "{name}");
            let start = f.p;
            let mut ticks = 0;
            for _ in 0..120 {
                f.advance(STEP, 0., 0., 1., false);
                ticks += usize::from(f.contact);
                assert!(f.gap(f.p, &f.bodies) >= -SKIN, "{name}");
            }
            let travel = f.p.distance(start) / HULL;
            println!("{name}: {ticks} ticks, {travel:.2} radii");
            assert!(ticks >= 60 && travel > 4., "{name}");
            f.visit_sun(index);
            f.advance(0.15, 0., 1., 0., true);
            assert!(!f.parked() && f.clearance() > 0.001, "{name}");
        }
        f.visit_sun(0);
        for i in 0..100 {
            f.zoom_sun(i as f64 / 99.);
            f.look(0.4, -0.2, 0.);
            assert!(f.sun_overview() && f.clearance() > 0.);
            assert!(f.p.normalize().dot((f.attitude * Vec3::Z).as_dvec3()) > 0.99999);
        }
        let ray = f.p.normalize();
        f.drop_in();
        assert!(f.overview.is_none() && f.assisted() && f.clearance() > 0.29);
        assert!(f.p.normalize().dot(ray) > 0.99999 && f.v.dot(ray) < 0.);
    }

    #[test]
    fn entry_cue_tracks_the_aim_and_leaves_time_to_fly() {
        let mut f = Flight::new();
        assert!(!f.sun_entry_clear());
        f.visit_sun(0);
        f.star.reset(0, 2);
        f.attitude = Quat::IDENTITY;
        assert!(!f.sun_entry_clear());
        f.advance(2., 0., 0., 0., false);
        f.advance(2., 0., 0., 0., false);
        f.advance(2., 0., 0., 0., false);
        assert!(f.sun_entry_clear());
        f.look(0.65, 0.65, 0.);
        assert!(!f.sun_entry_clear());
        f.look(-0.65, -0.65, 0.);
        assert!(f.sun_entry_clear());
        for _ in 0..5 {
            f.advance(2., 0., 0., 0., false);
        }
        // The hole is still open now, but too narrow by arrival.
        assert!(f.field(SUN, DVec3::Z * 5.7) > HULL);
        assert!(!f.sun_entry_clear());
    }

    #[test]
    fn opening_view_avoids_arch_tops() {
        let mut ship = Flight::new();
        // Seed 102 in particular puts an arch through the center of the cut.
        for seed in 0..256u32 {
            ship.home();
            ship.seed_sun(seed.wrapping_mul(0x9e3779b9));
            ship.visit_sun(0);
            for _ in 0..4 {
                ship.advance(2., 0., 0., 0., false);
            }
            assert!(ship.sun_entry_clear(), "blocked on seed {seed}");
            ship.drop_in();
            assert!(!ship.sun_entry_clear());
            for _ in 0..240 {
                ship.advance(STEP, 0., 0., 1., false);
                assert!(!ship.contact, "hit an arch on seed {seed}");
            }
            assert!(ship.distance(SUN) < 5.3, "missed on seed {seed}");
        }
    }

    #[test]
    fn fly_through_the_first_warning_without_guidance() {
        fn fly(ship: &mut Flight, delay: usize) {
            for _ in 0..delay {
                ship.advance(1., 0., 0., 0., false);
            }
            if ship.sun_overview() {
                ship.drop_in();
            }
            for _ in 0..960 {
                ship.advance(STEP, 0., 0., 1., false);
                if ship.distance(SUN) < 5.3 {
                    return;
                }
            }
            panic!(
                "Missed after {delay}s, seed {}, {:?}",
                ship.star.weather().seed,
                ship.p
            );
        }

        for seed in 0..16u32 {
            for delay in [4, 6, 12, 15] {
                let mut ship = Flight::new();
                ship.seed_sun(seed.wrapping_mul(0x9e3779b9));
                ship.visit_sun(0);
                fly(&mut ship, delay);
            }
        }
        for delay in [0, 4, 6, 12] {
            let mut ship = Flight::new();
            ship.visit_sun(2);
            fly(&mut ship, delay);
        }
    }

    #[test]
    fn solar_transit_turns_brakes_and_releases() {
        let mut f = Flight::new();
        f.visit_sun(7);
        for _ in 0..3900 {
            run(&mut f, 1);
            assert!(f.clearance() > 0.1, "{:?} {}", f.p, f.clearance());
        }
        assert!(f.p.z < -6.3 && f.p.z > -7.5 && f.awake & 16 != 0);
        assert!(f.assisted() && f.speed(SUN) < 0.01);
        assert!((f.attitude * Vec3::NEG_Z).z > 0.999);
        f.visit_sun(7);
        f.advance(0.1, 1., 0., 0., false);
        assert!(f.assisted() && f.v.x > 0.);
    }
    #[test]
    fn voyage_land_roll_and_lift() {
        let mut f = Flight::new();
        for system in 0..3 {
            f.use_voyage(system);
            for i in 0..COUNT {
                let name = f.name(i);
                assert_eq!(name, f.voyage_name(4 * system + i));
                f.visit(i, false);
                f.look(-0.7, 0.2, 0.);
                f.visit(i, true);
                assert!(f.parked() && f.contact && f.nearest() == i, "{name}");
                assert!(f.eye(false).distance(f.p) > 10. * HULL, "{name}");
                let start = f.p - f.bodies[i].p;
                let mut ticks = 0;
                for _ in 0..120 {
                    f.advance(STEP, 0., 0., 1., false);
                    if f.contact {
                        ticks += 1;
                    }
                    assert!(f.gap(f.p, &f.bodies) >= -SKIN, "{name}");
                }
                let travel = (f.p - f.bodies[i].p - start).length() / HULL;
                println!("{name} {ticks} contact ticks {travel:.2} hull radii");
                assert!(ticks >= 60 && travel > 4., "{name}");
                f.visit(i, true);
                f.advance(0.15, 0., 1., 0., true);
                assert!(!f.parked() && f.clearance() > 0.001, "{name}");
            }
        }
    }

    #[test]
    fn voyage_transfers() {
        for system in 0..3 {
            check_transfers(Gallery::Voyage(system));
        }
    }

    #[test]
    fn relief_roll() {
        let mut f = Flight::new();
        f.use_relief();
        for i in 0..4 {
            f.visit(i, false);
            f.zoom_relief(1.);
            assert!(f.clearance() > 0.);
            let dir = (f.p - f.bodies[i].p).normalize();
            f.visit(i, true);
            assert!(f.parked());
            let start = f.p - f.bodies[i].p;
            let eye = f.eye(false).distance(f.p) / HULL;
            assert!(eye > 10.);
            assert!(dir.dot(start.normalize()) > 0.999999);
            let mut tick = 0;
            for _ in 0..120 {
                f.advance(STEP, 0., 0., 1., false);
                if f.contact {
                    tick += 1;
                }
                assert!(f.gap(f.p, &f.bodies) >= -SKIN);
            }
            let travel = (f.p - f.bodies[i].p - start).length() / HULL;
            assert!(
                tick > 40 && travel > 3.,
                "world {i}, {tick} contact ticks, travel {travel}"
            );
        }
    }

    #[test]
    fn planetoids_visit_roll_and_lift() {
        let mut f = Flight::new();
        f.use_planetoids();
        for i in 0..COUNT {
            f.visit(i, false);
            let wide = f.distance(i);
            f.advance(1., 0., 0., 0., false);
            assert!(f.overview.is_some() && f.clock() == 0.);
            f.look(0.82, 0.27, 0.1);
            assert!((f.distance(i) - wide).abs() < 0.00001);
            f.visit(i, true);
            assert_eq!(f.nearest(), i);
            assert!(f.parked() && f.contact && f.clearance() < 2. * SKIN);
            assert!(f.eye(false).distance(f.p) > 3. * HULL);
            let start = f.p - f.bodies[i].p;
            let hull = f.hull;

            for k in 0..120 {
                f.advance(STEP, 0., 0., 1., false);
                assert!(f.contact, "left world {i} on tick {k}");
                assert!(f.gap(f.p, &f.bodies) >= -SKIN);
            }
            let travel = (f.p - f.bodies[i].p - start).length() / HULL;
            assert!(travel > 7., "world {i}, only {travel} radii");
            assert!(f.hull.angle_between(hull) > 0.05);
            f.visit(i, true);
            f.advance(0.15, 0., 1., 0., true);
            assert!(!f.parked() && f.clearance() > 0.001);
        }
    }

    #[test]
    fn rotating_an_overview_keeps_the_hud_and_pin_on_the_framed_body() {
        let mut f = Flight::new();
        f.seed_sun(9);
        f.visit_sun(0);
        f.look(0.95, 0., 0.);
        f.advance(2., 0., 0., 0., false);
        assert_eq!(f.nearest(), 0);
        assert!(f.speed(f.nearest()) > 0.6);
        f.select(2);
        assert_eq!(f.view_body(), SUN);
        assert_eq!(f.speed(f.view_body()), 0.);
        assert!((f.clearance() - (13.5 - RADIUS[SUN] - HULL)).abs() < 1e-6);
        assert!(f.gap(f.p, &f.bodies) < f.clearance());
        let pin = f.snapshot();
        assert_eq!(pin.len(), 34);
        assert_eq!(pin[1], SUN as f64);
        assert_eq!(pin[2], 2.);
        assert_eq!(&pin[8..11], &[0.; 3]);
        let mut restored = Flight::new();
        assert!(restored.restore(&pin));
        assert_eq!(restored.p, f.p);
        assert_eq!(restored.v, f.v);
        assert_eq!(restored.star.weather(), f.star.weather());

        // Leave the viewer at the same position. Flight should immediately
        // report the speed relative to The Choir again.
        f.manual(true);
        assert_eq!(f.view_body(), 0);
        assert!(f.speed(f.view_body()) > 0.6);
    }

    #[test]
    fn solar_pins_preserve_the_gate_and_seat_independently() {
        let mut f = Flight::new();
        f.seed_sun(8712);
        f.visit_sun(0);
        f.orb = Orb::at(1.7, -0.07);
        let weather = f.star.weather();
        let pin = f.snapshot();
        assert_eq!(pin.len(), 34);

        let mut restored = Flight::new();
        for n in [34, 32, 23, 19] {
            assert!(restored.restore(&pin[..n]), "{n}-value pin");
            if n >= 32 {
                assert_eq!(restored.star.weather(), weather);
            }
            let seat = (restored.orb.roll, restored.orb.stroke);
            assert_eq!(seat, if n == 34 { (1.7, -0.07) } else { (0., 0.) });
        }
        let mut invalid = pin;
        invalid[33] = 0.9;
        let before = restored.snapshot();
        assert!(!restored.restore(&invalid));
        assert_eq!(before, restored.snapshot());
    }

    #[test]
    fn orb_pins_restore_the_mount_and_accept_older_views() {
        let mut f = Flight::new();
        f.orb = Orb::at(-2.2, TRAVEL);
        let mut pin = f.snapshot();
        f.home();
        assert!(f.restore(&pin));
        assert_eq!((f.orb.roll, f.orb.stroke), (-2.2, TRAVEL));
        pin[20] = 0.3;
        assert!(!f.restore(&pin));
        assert!(f.restore(&pin[..19]));
        assert_eq!((f.orb.roll, f.orb.stroke), (0., 0.));
    }

    #[test]
    fn the_cabin_does_not_follow_the_rolling_glass() {
        let mut f = Flight::new();
        let start = f.hull;
        let roll = f.orb.roll;
        f.ground_up = start * Vec3::Y;
        for _ in 0..120 {
            f.spin = (start * Vec3::X) * 9.;
            f.orb.tick(STEP as f32, Some(9.), 0.);
            f.rotate_hull(true, Vec3::ZERO, Vec3::ZERO);
        }
        assert!((f.orb.roll - roll).abs() > 0.5);
        assert!(f.hull.angle_between(start) < 0.002);
        f.contact = false;
        f.hull = f.trim * Quat::from_rotation_z(0.2);
        assert!((f.pod_correction() - 0.181).abs() < 0.002);
    }

    #[test]
    fn drive_ignites_on_the_physics_clock_and_resets_after_coasting() {
        let mut f = Flight::new();
        f.manual(false);
        f.p = DVec3::Y * 25.;
        f.contact = false;
        for _ in 0..30 {
            f.tick(DVec3::X, false);
        }
        assert!((f.drive_age - 0.25).abs() < 1e-6);
        run(&mut f, 60);
        assert_eq!(f.drive_age, 0.);
        f.tick(DVec3::Y, false);
        assert_eq!(f.drive_age, STEP as f32);
        assert!(f.restore(&f.snapshot()));
        assert_eq!(f.drive_age, 0.);
    }

    #[test]
    fn heating_needs_both_air_and_relative_speed() {
        let mut f = Flight::new();
        assert_eq!(f.airflow().w, 0.);
        f.v += DVec3::Z * 3.;
        assert!(f.airflow().w > 0.9);
        f.p = f.bodies[2].p + HOME;
        assert_eq!(f.airflow().w, 0.);
    }

    #[test]
    fn orbit_and_coast() {
        let mut f = Flight::new();
        run(&mut f, 600);
        assert!(f.p.distance(f.bodies[1].p + HOME) < 1e-8);
        f.orbit();
        for _ in 0..35 {
            run(&mut f, 120);
            if f.mode == Mode::Coast {
                break;
            }
        }
        assert_eq!(f.mode, Mode::Coast, "r={} v={}", f.distance(1), f.speed(1));
        assert!(f.eye(false).distance(f.p) > HULL * 10.);
        let v = f.v;
        f.look(0.7, -0.3, 1.1);
        f.manual(true);
        f.manual(false);
        assert_eq!(f.v, v);
        let prediction = f.project(1, 0., 0., 0., 60., 0.);
        for _ in 0..60 {
            run(&mut f, 120);
            assert!((4.55..6.3).contains(&f.distance(1)), "{}", f.distance(1));
        }
        assert!(DVec3::from_slice(&prediction[prediction.len() - 3..]).distance(f.p) < 0.002);
    }
    #[test]
    fn planetoids_transfers() {
        for gallery in [Gallery::Planetoids, Gallery::Relief] {
            check_transfers(gallery);
        }
    }

    fn check_transfers(gallery: Gallery) {
        for (start, end) in [(0, 1), (1, 2), (2, 3), (3, 0)] {
            let mut f = Flight::new();
            f.set_gallery(gallery);
            f.visit(start, true);
            f.select(end);
            f.transfer();
            for _ in 0..120 {
                run(&mut f, 120);
                if f.mode == Mode::Assist {
                    break;
                }
            }
            assert!(f.can_descend());
            f.descend();
            for _ in 0..60 {
                run(&mut f, 120);
                if f.parked() {
                    break;
                }
            }
            assert!(
                f.parked(),
                "{start} to {end} {:?} {}",
                f.mode,
                f.distance(end)
            );
        }
    }

    #[test]
    fn transfer_from_bloom() {
        for i in [2, 0, 3, SUN] {
            let mut f = Flight::new();
            f.select(i);
            f.transfer();
            for _ in 0..120 {
                run(&mut f, 120);
                if f.mode == Mode::Assist {
                    break;
                }
            }
            eprintln!(
                "destination {i} after {}s, r={} v={} mode={:?}",
                f.clock(),
                f.distance(i),
                f.speed(i),
                f.mode
            );
            assert!((f.distance(i) - RADIUS[i] - 0.95).abs() < 0.1);
            assert!(f.speed(i) < 0.06);
        }
    }
    #[test]
    fn dock_and_relaunch() {
        for i in [1, 2, 0, 3, SUN] {
            let mut s = Flight::new();
            s.select(i);
            s.transfer();
            for _ in 0..55 {
                run(&mut s, 120);
                if s.mode == Mode::Assist {
                    break;
                }
            }
            assert!(s.can_descend(), "{i} {:?} {}", s.mode, s.distance(i));
            s.descend();
            for _ in 0..50 {
                run(&mut s, 120);
                if s.mode == Mode::Assist {
                    break;
                }
            }
            if i == SUN {
                assert!(
                    s.distance(i) < 1.5 && s.awake & 16 != 0 && !s.parked(),
                    "{:?} {}",
                    s.mode,
                    s.distance(i)
                );
            } else {
                assert!(
                    s.parked(),
                    "{i} {:?} {} {}",
                    s.mode,
                    s.distance(i),
                    s.speed(i)
                );
                let pos = s.p - s.bodies[i].p;
                run(&mut s, 240);
                assert!((s.p - s.bodies[i].p).distance(pos) < 1e-7);
                assert!(s.clearance_in_radii() < 0.01);
            }
            s.transfer();
            run(&mut s, 2400);
            assert!(
                s.distance(i) > RADIUS[i] + 0.5,
                "relaunch {i} {:?} {}",
                s.mode,
                s.distance(i)
            );
        }
    }

    #[test]
    fn same_impulse_for_separate_gesture_samples() {
        let mut a = Flight::new();
        a.p = DVec3::new(0., 20., 0.);
        a.manual(false);
        let mut b = Flight::new();
        b.p = a.p;
        b.manual(false);
        for _ in 0..8 {
            a.gesture(0.01, 0.015, 0.08)
        }
        b.gesture(0.08, 0.12, 0.64);
        run(&mut a, 1);
        assert!(a.impulse.length() > 0.1);
        run(&mut a, 59);
        run(&mut b, 60);
        assert!(a.v.distance(b.v) < 1e-6);
        assert!(a.impulse == DVec3::ZERO);
    }

    #[test]
    fn approach_and_leave_all_solar_poles() {
        for axis in [
            DVec3::X,
            DVec3::Y,
            DVec3::Z,
            DVec3::NEG_X,
            DVec3::NEG_Y,
            DVec3::NEG_Z,
        ] {
            let mut f = Flight::new();
            f.start_at(SUN, axis * 6.95, false);
            f.descend();
            for entering in [true, false] {
                for _ in 0..2400 {
                    run(&mut f, 1);
                    assert!(f.clearance() > 0.1, "{axis} {:?} {}", f.p, f.clearance());
                    if f.assisted() {
                        break;
                    }
                }
                assert!(f.assisted());
                let z = f.p.dot(axis);
                if entering {
                    assert!((z - 1.3).abs() < 0.02);
                    f.transfer();
                } else {
                    assert!(z > 6.5);
                }
            }
        }
    }

    #[test]
    fn fresh_suns_keep_their_landings_and_reproduce_saved_weather() {
        let mut f = Flight::new();
        let mut restored = Flight::new();
        for seed in 0..64u32 {
            f.home();
            f.seed_sun(seed.wrapping_mul(0x9e3779b9));
            f.visit_sun(1);
            assert!(f.parked() && f.distance(SUN) > 5.8);
            f.visit_sun(0);
            assert!(f.clearance() > 0. && f.sun_overview());
            let saved = f.snapshot();
            assert!(restored.restore(&saved));
            assert_eq!(f.star.at(55.), restored.star.at(55.));
        }
    }

    #[test]
    fn solar_clock_changes_locations_without_moving_camera() {
        let mut f = Flight::new();
        f.visit_sun(0);
        f.star.reset(0, 2);
        let eye = f.p;
        let points = [DVec3::Z * 5.7, dvec3(1., 0.23, 0.23).normalize() * 3.37];
        let mut low = [f64::MAX; 2];
        let mut high = [f64::MIN; 2];
        let initial = f.star.weather();
        for _ in 0..396 {
            f.advance(0.1, 0., 0., 0., false);
            for (j, p) in points.iter().enumerate() {
                let v = f.field(SUN, *p);
                low[j] = low[j].min(v);
                high[j] = high[j].max(v);
            }
        }
        assert!(f.p == eye && f.sun_overview());
        for j in 0..2 {
            assert!(
                low[j] < -HULL && high[j] > 0.25,
                "{j}: {:?} {:?}",
                low,
                high
            );
        }
        let now = f.star.weather();
        assert_ne!(initial.keys[..4], now.keys[..4]);
        assert!((now.petals - initial.petals).abs() < 1e-5);
    }

    #[test]
    fn solar_gates_wait_through_relocation_and_pins_keep_the_opening() {
        for (position, peak, wait) in [
            (DVec3::Z * 5.7, 5.8, 18.),
            (dvec3(1., 0.23, 0.23).normalize() * 3.37, 6.3, 10.),
        ] {
            let mut f = Flight::new();
            f.time = peak;
            f.bodies = system(f.time);
            f.star.reset(381, 2);
            f.star.set(f.star.at(f.time));
            f.start_at(SUN, position, false);
            assert!(f.clearance() > 0.25);
            for _ in 0..(120. * wait) as usize {
                run(&mut f, 1);
                assert!(f.clearance() >= 0.055, "{}", f.clearance());
            }
            let saved = f.snapshot();
            let held = f.star.weather();
            if position.length() > 5. {
                assert_ne!(held.keys[0], f.star.at(f.time).keys[0]);
            }
            let mut other = Flight::new();
            assert!(other.restore(&saved));
            assert_eq!(other.star.weather(), held);
            assert!(!other.restore(&saved[..19]));
            assert_eq!(other.star.weather(), held);
            let mut bad = saved.clone();
            bad[26] = 100.;
            assert!(!other.restore(&bad));
            f.start_at(SUN, position.normalize() * 6.45, false);
            run(&mut f, 600);
            assert_eq!(f.star.weather().keys, f.star.at(f.time).keys);
            assert!((f.star.weather().petals - f.star.at(f.time).petals).abs() < 0.001);
        }
    }

    #[test]
    fn opening_releases_a_parked_marble() {
        let mut f = Flight::new();
        f.star.reset(0, 2);
        let r = f.landing_radius(SUN, DVec3::Z).unwrap();
        f.start_at(SUN, DVec3::Z * r, true);
        assert!(f.parked());
        run(&mut f, 720);
        assert!(!f.parked() && !f.contact && f.clearance() > 0.2);
    }

    #[test]
    fn solar_wells_have_floors() {
        let mut f = Flight::new();
        const N: usize = 32768;
        for epoch in [0., 13., 57., 122.] {
            f.star.reset(0, 7);
            let mut w = f.star.at(epoch);
            w.keys[4] = 5;
            w.widths.fill(0.39);
            w.petals = 0.39;
            f.star.set(w);
            if epoch == 0. {
                for axis in [DVec3::X, DVec3::NEG_Y, DVec3::Z] {
                    assert!(f.field(SUN, axis * 5.7) > 0.34);
                    assert!(f.field(SUN, axis * 4.33) < -HULL);
                }
            }
            let mut openings = 0;
            for i in 0..N {
                let z = 1. - (2 * i + 1) as f64 / N as f64;
                let (s, c) = (2.399963229728653 * i as f64).sin_cos();
                let r = (1. - z * z).sqrt();
                let ray = dvec3(c * r, s * r, z);
                if f.field(SUN, ray * 5.6) > 0. {
                    openings += 1;
                    assert!(f.field(SUN, ray * 3.37) < -HULL, "{ray}");
                }
            }
            let fraction = openings as f64 / N as f64;
            println!(
                "{openings} open directions of {N}, {:.2}% of the shell",
                100. * fraction
            );
            assert!((0.003..0.025).contains(&fraction));
        }
    }
    #[test]
    fn lift_roll_and_park() {
        let mut f = Flight::new();
        let launch = f.p;
        let up = HOME.normalize();
        assert!(f.contact_normal().as_dvec3().dot(up) > 0.98);
        f.manual(false);
        for _ in 0..90 {
            f.tick(up * 0.8, false)
        }
        assert!(f.distance(1) > HOME.length() + 0.02);
        let mut impact = false;
        for _ in 0..300 {
            run(&mut f, 1);
            assert!(f.gap(f.p, &f.bodies) > -0.00005);
            if f.contact {
                impact = true;
                break;
            }
        }
        assert!(impact && launch.distance(f.p) > 0.1);
        let landed = f.hull;
        run(&mut f, 24);
        assert!(landed.angle_between(f.hull) > 0.005);
        let saved = f.snapshot();
        let v = f.v;
        f.home();
        assert!(f.restore(&saved));
        assert!(f.v.distance(v) < 1e-8);
    }
    #[test]
    fn rolling_launch_stops_spinning_in_free_fall() {
        let mut f = Flight::new();
        f.manual(false);
        f.spin = Vec3::X * 43.;
        let launch = f.hull;
        // Moving away from the contact plane, already at speed.
        f.v += HOME.normalize() * 0.55;
        run(&mut f, 1);
        assert!(!f.contact && f.spin.length() <= SLEW + 0.0001);
        for _ in 0..180 {
            run(&mut f, 1);
            assert!(launch.angle_between(f.hull) < 0.20);
        }
        assert!(launch.angle_between(f.hull) > 0.06);
        assert!(f.spin.length() < 0.001 && !f.stabilizing());
        let settled = f.hull;
        run(&mut f, 120);
        assert!(settled.angle_between(f.hull) < 0.001);
    }

    #[test]
    fn a_short_pinch_cannot_flip_the_ship() {
        let mut f = Flight::new();
        f.manual(false);
        f.p = DVec3::Y * 25.;
        f.contact = false;
        let facing = f.hull;
        f.gesture(0., 0., 0.17);
        run(&mut f, 160);
        assert!((0.05..0.17).contains(&facing.angle_between(f.hull)));
        assert!(!f.stabilizing());
        for _ in 0..300 {
            f.tick((f.attitude * Vec3::NEG_Z).as_dvec3(), false);
        }
        run(&mut f, 160);
        assert!(f.hull.angle_between(f.attitude) < 0.002);
    }

    #[test]
    fn steering_banks_temporarily_without_bending_the_orbit() {
        let mut a = Flight::new();
        a.p = DVec3::Y * 25.;
        a.manual(false);
        a.contact = false;
        let mut b = Flight::new();
        assert!(b.restore(&a.snapshot()));
        let level = a.hull;
        // The same turn sampled at 30 and 120 fps.
        for _ in 0..15 {
            a.look(0.06, -0.01, 0.);
            run(&mut a, 4);
            for _ in 0..4 {
                b.look(0.015, -0.0025, 0.);
                run(&mut b, 1);
            }
        }
        assert!((0.07..0.30).contains(&a.hull.angle_between(level)));
        assert!(a.hull.angle_between(b.hull) < 0.015);
        let mut untouched = Flight::new();
        untouched.p = DVec3::Y * 25.;
        untouched.manual(false);
        run(&mut untouched, 60);
        assert_eq!((a.p, a.v), (untouched.p, untouched.v));
        run(&mut a, 240);
        assert!(a.hull.angle_between(level) < 0.002);
        assert!(!a.stabilizing());
        let saved = a.snapshot();
        for _ in 0..45 {
            a.tick((level * Vec3::X).as_dvec3(), false)
        }
        assert!(a.hull.angle_between(level) > 0.05);
        assert!(a.restore(&saved));
        assert!(!a.stabilizing());
    }
    #[test]
    fn finite_burn_follows_plan() {
        let mut f = Flight::new();
        f.p = f.bodies[2].p + DVec3::Y * 5.;
        f.v = f.bodies[2].v + DVec3::X * 0.36;
        let preview = f.project(2, 0.12, 0.04, -0.02, 12., 5.);
        f.execute(2, 0.12, 0.04, -0.02, 5.);
        run(&mut f, 480);
        assert_eq!(f.mode, Mode::Waiting);
        assert!((f.countdown() - 1.).abs() < 1e-6);
        run(&mut f, 960);
        assert_eq!(f.mode, Mode::Coast);
        assert!(DVec3::from_slice(&preview[preview.len() - 3..]).distance(f.p) < 0.004);
    }
}
