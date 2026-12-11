//! The observatory is built in bays of 9 metres. At this scale two folds of
//! the Menger sponge carve exact metre-wide holes. Sample only cell centres.
//! Collision and rendering both use these bit rows, never independent paths.
use glam::{vec3, Vec3};
use marble_csg::{scenes, Object, Params, Vec3Value};
use wasm_bindgen::prelude::*;

pub struct Course {
    pub name: &'static str,
    pub par: f32,
    pub speed: f32,
    // . full deck, l/r half, | bridge, Y fork, ^ jump, # sponge,
    // < > narrow outside lines, = checkpoint, ! long jump
    pub route: &'static str,
    // (bay, lateral position). One shard per decision, never on a gate.
    pub shards: &'static [(usize, i8)],
}

pub const COURSES: &[Course] = &[
    Course {
        name: "First Light",
        par: 16.8,
        speed: 8.,
        route: "...l..r.=..Y..|..",
        shards: &[(1, 0), (3, -2), (6, 2), (11, 3), (14, 0)],
    },
    Course {
        name: "Cloudbreak",
        par: 18.5,
        speed: 8.5,
        route: "...^..l.^.=.r..^.Y..",
        shards: &[(2, 0), (5, -2), (8, -2), (12, 2), (15, 2), (17, -3)],
    },
    Course {
        name: "The Weave",
        par: 20.5,
        speed: 9.,
        route: "..lY..#..rY.=.##..|.Y..",
        shards: &[
            (2, -3),
            (6, 2),
            (10, 3),
            (14, -2),
            (15, -2),
            (18, 0),
            (20, 3),
        ],
    },
    Course {
        name: "High Tide",
        par: 21.9,
        speed: 9.5,
        route: "..^.>..^.^.=.l..<.!.r..!..",
        shards: &[
            (2, 2),
            (4, 3),
            (7, 0),
            (9, -2),
            (13, -2),
            (16, -3),
            (20, 2),
            (23, 0),
        ],
    },
    Course {
        name: "Mirage",
        par: 23.3,
        speed: 10.,
        route: "..r#..l#.^.Y.=.>..#.!..<#.Y..",
        shards: &[
            (2, 2),
            (6, -2),
            (9, 0),
            (11, -3),
            (15, 3),
            (18, 2),
            (20, -1),
            (23, -3),
            (26, 3),
        ],
    },
    Course {
        name: "Totality",
        par: 28.5,
        speed: 10.5,
        route: "..|.!.<.##.>.=.^.^.Y.l#.!=..#..!.|..",
        shards: &[
            (2, 0),
            (6, -3),
            (9, -2),
            (11, 3),
            (15, 1),
            (17, 3),
            (21, -2),
            (24, -1),
            (28, 2),
            (31, 0),
            (33, 0),
        ],
    },
];

#[wasm_bindgen]
pub fn course_count() -> usize {
    COURSES.len()
}
#[wasm_bindgen]
pub fn course_name(i: usize) -> String {
    COURSES[i].name.into()
}
#[wasm_bindgen]
pub fn par(i: usize) -> f32 {
    COURSES[i].par
}

pub struct Track {
    pub design: &'static Course,
    rows: Vec<u16>,
    pub gates: Vec<f32>,
    pub shards: Vec<Vec3>,
    pub finish: f32,
}

// Fold the same volume for the great towers and the surface of a # bay.
// Grid indices are centred on 0, with y=4 the roof.
pub fn sponge() -> impl Fn(i32, i32, i32) -> bool {
    let mut params = Params::new();
    let (shape, handles) = scenes::menger_sponge(&mut params);
    scenes::set_menger_params(&mut params, &handles, 2, Vec3::ONE);
    move |x, y, z| {
        let p = vec3(x as f32, y as f32, z as f32) / (4.5 * 0.33);
        shape.de(p.extend(1.), &params) < 0.
    }
}

fn block(width: f32, length: f32) -> Object {
    Object::Cuboid {
        half_extent: Vec3Value::Const(vec3(width * 0.5, 0.5, length * 0.5)),
    }
}

impl Track {
    pub fn new(index: usize) -> Self {
        let design = &COURSES[index];
        let roof = sponge();
        let mut rows = vec![];
        let mut gates = vec![];
        let params = Params::new();
        for (i, bay) in design.route.bytes().enumerate() {
            let full = || block(9., 9.);
            let cut = |w, h| Object::Difference(Box::new(full()), Box::new(block(w, h)));
            let (shape, center) = match bay {
                b'Y' => (cut(3., 9.), 0.),
                b'^' => (cut(9., 3.), 0.),
                b'!' => (cut(9., 5.), 0.),
                b'|' => (block(3., 9.), 0.),
                b'l' => (block(5., 9.), -2.),
                b'r' => (block(5., 9.), 2.),
                b'<' => (block(3., 9.), -3.),
                b'>' => (block(3., 9.), 3.),
                b'=' => {
                    gates.push(i as f32 * 9. + 4.5);
                    (full(), 0.)
                }
                b'.' | b'#' => (full(), 0.),
                _ => panic!("unknown bay"),
            };
            for z in -4..=4 {
                let mut row = 0u16;
                for x in -4..=4 {
                    let p = vec3(x as f32 - center, 0., z as f32);
                    if shape.de(p.extend(1.), &params) < 0. && (bay != b'#' || roof(x, 4, z)) {
                        row |= 1 << (x + 4);
                    }
                }
                rows.push(row);
            }
        }
        let shards = design
            .shards
            .iter()
            .map(|&(i, x)| vec3(x as f32, 1.05, 9. * i as f32 + 4.5))
            .collect();
        Self {
            design,
            finish: rows.len() as f32 - 4.5,
            rows,
            gates,
            shards,
        }
    }

    pub fn solid(&self, x: i32, z: i32) -> bool {
        (-4..=4).contains(&x)
            && self
                .rows
                .get(z as usize)
                .is_some_and(|r| r & (1 << (x + 4)) != 0)
    }

    pub fn jump_lip(&self, z: i32) -> bool {
        z >= 0
            && self.rows.get(z as usize).is_some_and(|r| *r != 0)
            && self.rows.get(z as usize + 1) == Some(&0)
    }
}
