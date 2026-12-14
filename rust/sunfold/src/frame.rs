//! Shared vec4 offsets for the CPU upload and the WGSL layout checks.
use crate::{
    planetoids::SAND,
    space::COUNT,
    stellar::{SEGMENTS, VENTS},
};
use glam::Vec3;

pub const WORLDS: usize = 7;
pub const BODY: usize = 15; // sphere plus fourteen parameter slots
pub const CRACKS: usize = WORLDS + COUNT * BODY;
pub const OPENINGS: usize = CRACKS + VENTS * (2 + 2 * SEGMENTS);
pub const HORIZON: usize = OPENINGS + 1;
pub const AIRFLOW: usize = HORIZON + 1;
pub const LINKS: usize = AIRFLOW + 1;
pub const ORB: usize = LINKS + 3;
pub const STAR: usize = ORB + 1;
pub const ROTATION: usize = STAR + 1;
pub const ENGINE: usize = ROTATION + 1;
pub const VECTORS: usize = ENGINE + 1;
pub const DISPLAY_VECTORS: usize = 18;
pub type Frame = [[f32; 4]; VECTORS];

// Near the Sun compare the vent segments and petal width only. The ship
// clock changes on every draw and must never invalidate the terrain.
pub fn moving_surface(frame: &Frame, old: &Frame) -> bool {
    let nearby = |i: usize, r: f32| Vec3::from_slice(&frame[i]).length_squared() < r * r;
    let sand = WORLDS + SAND * BODY;
    let phase = sand + 1 + 4;
    (frame[STAR][3] > 0. && nearby(STAR, 20.) && frame[CRACKS..HORIZON] != old[CRACKS..HORIZON])
        || (nearby(sand, 12.0_f32.max(frame[sand][3] + 4.)) && frame[phase] != old[phase])
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{shader, Explorer};

    // Naga computes member offsets in bytes. Check the actual generated
    // WGSL against the indices used by the CPU, including the shared
    // prefix bound to the sample pass and the longer resolve buffer.
    fn check(module: &naga::Module, name: &str, count: usize, slots: &[(&str, usize)]) {
        let ty = module
            .types
            .iter()
            .find(|(_, ty)| ty.name.as_deref() == Some(name))
            .unwrap()
            .1;
        let naga::TypeInner::Struct { members, span } = &ty.inner else {
            panic!("{name} must be a struct")
        };
        assert_eq!(*span as usize, count * 16, "{name}");
        for &(field, slot) in slots {
            let item = members
                .iter()
                .find(|m| m.name.as_deref() == Some(field))
                .unwrap();
            assert_eq!(item.offset as usize, slot * 16, "{name}.{field}");
        }
    }

    #[test]
    fn frame_and_display_match_generated_shader_offsets() {
        let mut me = Explorer::new();
        me.use_sand();
        let m = naga::front::wgsl::parse_str(&shader::samples(&me)).unwrap();
        check(&m, "Body", BODY, &[("sphere", 0), ("slots", 1)]);
        check(
            &m,
            "Field",
            VECTORS,
            &[
                ("eye", 0),
                ("pearl", 4),
                ("touch", 6),
                ("worlds", WORLDS),
                ("vents", CRACKS),
                ("openings", OPENINGS),
                ("horizonUp", HORIZON),
                ("airflow", AIRFLOW),
                ("links", LINKS),
                ("orb", ORB),
                ("star", STAR),
                ("rotation", ROTATION),
                ("engine", ENGINE),
            ],
        );
        check(
            &m,
            "Reprojection",
            13,
            &[("output", 1), ("hull", 5), ("offsets", 6)],
        );
        let m = naga::front::wgsl::parse_str(shader::RESOLVE).unwrap();
        check(
            &m,
            "Display",
            DISPLAY_VECTORS,
            &[
                ("output", 1),
                ("centre", 13),
                ("previous", 14),
                ("rotation", 15),
                ("axle", 16),
                ("rolling", 17),
            ],
        );
    }

    #[test]
    fn moving_surface_flag_excludes_ship_motion() {
        let mut previous = [[0.; 4]; VECTORS];
        previous[STAR][3] = 6.;
        let mut frame = previous;
        frame[HORIZON..STAR].fill([1.; 4]);
        frame[ROTATION][0] = 0.1;
        frame[6][3] = 22.;
        assert!(!moving_surface(&frame, &previous));
        for index in [CRACKS, OPENINGS - 1, OPENINGS, WORLDS + SAND * BODY + 5] {
            frame[index][3] += 1.;
            assert!(moving_surface(&frame, &previous));
            frame[index] = previous[index];
        }
    }
}
