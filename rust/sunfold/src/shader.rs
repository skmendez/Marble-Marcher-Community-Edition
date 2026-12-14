use crate::{
    space::{passage, COUNT, LIP, RELIEF},
    Explorer,
};
use marble_csg::codegen::{generate_named_scene_functions, HELPERS, MARCH_CORE};

// Pipeline constants let the compiler remove whole paths. No per-pixel
// diagnostic switch or extra bindings in normal flight or survey.
pub(crate) const PROFILES: [&str; 8] = [
    "BOUNDS",
    "RAYS",
    "NORMALS",
    "SHADOWS",
    "OCCLUSION",
    "NOISE",
    "AIR",
    "HULL",
];

/// Default flight and survey share one tree. Select a table once per intersected
/// bounding sphere and run the very same tracer as the Bevy scene browser.
pub(crate) fn source(explorer: &Explorer, flight: bool, profile: Option<&str>) -> String {
    let switches = PROFILES
        .map(|name| format!("const TEST_{name}:bool={};", profile == Some(name)))
        .join("\n");
    let island = &explorer.islands[0];
    let slots = island.params.slots().len();
    let gallery = flight && explorer.gallery != crate::planetoids::Gallery::Off;
    let crossing = gallery && explorer.gallery == crate::planetoids::Gallery::Crossing;
    let practice = gallery && explorer.gallery == crate::planetoids::Gallery::Drive;
    let sirocco =
        practice || crossing || gallery && explorer.gallery == crate::planetoids::Gallery::Sirocco;
    let sand = sirocco || gallery && explorer.gallery == crate::planetoids::Gallery::Sand;
    let relief = gallery && explorer.gallery == crate::planetoids::Gallery::Relief;
    let voyage = match explorer.gallery {
        crate::planetoids::Gallery::Voyage(system) if flight => system + 1,
        _ => 0,
    };
    let stone = if sirocco {
        let (gate, posts) = crate::sirocco::pieces();
        let doors = generate_named_scene_functions(&gate, "gate")
            + &generate_named_scene_functions(&posts, "posts");
        let waves = marble_csg::dunes::height_wgsl("params[4].x");
        let route = if practice {
            generate_named_scene_functions(&crate::practice::track(), "course")
        } else if crossing {
            generate_named_scene_functions(crate::crossing::stone(), "bed")
                + &generate_named_scene_functions(crate::crossing::sill(), "sill")
                + "fn de_course(p:vec4f)->f32{let bed=de_bed(p); if f.light.z<2.5{return min(bed,de_sill(p));}return bed;}"
        } else {
            "fn de_course(p:vec4f)->f32{return 1e5;}".into()
        };
        doors + &route + &include_str!("sirocco.wgsl").replace("DUNE_PROFILE", &waves)
    } else if gallery {
        gallery_functions(explorer)
    } else {
        generate_named_scene_functions(&island.stone, "stone")
    };
    // Both survey tools stay at the local origin with radius -1 in flight.
    // Their distance |p| + 1 always exceeds the chamber's |p| - INNER.
    // Omit both sphere evaluations from every march, normal and shadow ray.
    let cuts = if flight {
        generate_named_scene_functions(&passage(), "cuts")
    } else {
        generate_named_scene_functions(&island.cuts, "cuts")
    };
    let sun = crate::system::star();
    let deck = generate_named_scene_functions(&sun.deck, "deck");
    let inside = generate_named_scene_functions(&sun.inside, "inside");
    let vents = crate::stellar::VENTS;
    let segments = crate::stellar::SEGMENTS;
    let desert = if sirocco {
        concat!(
            include_str!("crossing.wgsl"),
            include_str!("sirocco_light.wgsl")
        )
    } else {
        include_str!("sand.wgsl")
    };
    let solar = include_str!("solar.wgsl");
    let orb = include_str!("orb.wgsl");
    let material = include_str!("sun.wgsl");
    format!(
        "const FLIGHT:bool={flight};
const GALLERY:bool={gallery};
const SAND:bool={sand};
const SIROCCO:bool={sirocco};
const CROSSING:bool={crossing};
const PRACTICE:bool={practice};
const TERRAIN:bool={relief};
const VOYAGE:u32={voyage}u;
{switches}
const N:u32={COUNT}u;
const RELIEF:f32={RELIEF};
const LIP:f32={LIP};
alias Slots=array<vec4f,{slots}>;
var<private> params: Slots;
{HELPERS}
{stone}
{cuts}
{deck}
{inside}
const VENTS:u32={vents}u;
const SEGMENTS:u32={segments}u;
{MARCH_CORE}
{material}
{desert}
{solar}
{orb}"
    )
}

#[test]
fn validate_full_ray_marcher() {
    let me = Explorer::new();
    for flight in [true, false] {
        validate(&me, flight, None);
    }
    for profile in PROFILES {
        validate(&me, true, Some(profile));
    }
    validate_module(&samples(&me));
    validate_module(RESOLVE);
}

pub(crate) const RESOLVE: &str = include_str!("resolve.wgsl");

pub(crate) fn samples(me: &Explorer) -> String {
    source(me, true, None) + include_str!("samples.wgsl")
}

#[cfg(test)]
fn validate(me: &Explorer, flight: bool, profile: Option<&str>) {
    let src = source(me, flight, profile);
    if let Some(name) = profile {
        assert!(
            src.matches(&format!("TEST_{name}")).count() > 1,
            "{name} has no effect"
        );
    }
    validate_module(&src);
    for (i, b) in me.islands.iter().enumerate() {
        // These fields are also used by the colouring pass.
        let slots = b.params.slots();
        assert_eq!(slots.len(), 14);
        assert_eq!(slots[9].x, [11., 9., 13., 9.][i]);
        assert_eq!(slots[11].x, -1.);
        assert_eq!(slots[13].x, -1.);
        assert!(src.contains(&generate_named_scene_functions(&b.stone, "stone")));
        let permanent = passage();
        let cuts = if flight { &permanent } else { &b.cuts };
        assert!(src.contains(&generate_named_scene_functions(cuts, "cuts")));
    }
}

#[cfg(test)]
fn validate_module(src: &str) {
    let module =
        naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
}

#[test]
fn flight_cuts_match_the_collision_field() {
    use glam::Vec4;
    let permanent = passage();
    for island in crate::Flight::new().islands {
        let slots = island.params.slots();
        for i in [10, 12] {
            assert_eq!(slots[i], Vec4::ZERO);
            assert_eq!(slots[i + 1].x, -1.);
        }
        for p in [
            Vec4::W,
            Vec4::new(0.31, 0., 2., 1.),
            Vec4::new(0., crate::space::INNER, 0., 1.),
            Vec4::new(-1., 2., 3., 1.),
        ] {
            assert_eq!(
                permanent.de(p, &island.params),
                island.cuts.de(p, &island.params)
            );
        }
    }
}

// Reuse one spare flight slot as the dispatch key. All the existing
// primary, secondary and eclipse paths already select the body's slots.
fn gallery_functions(explorer: &Explorer) -> String {
    use crate::planetoids::TREE_SLOT;
    use std::fmt::Write;
    let mut src = String::new();
    for i in 0..COUNT {
        src.push_str(&generate_named_scene_functions(
            &explorer.gallery.flight_body(i, &explorer.islands[i].fold),
            &format!("moon{i}"),
        ));
    }
    for (name, ty) in [("de", "f32"), ("col", "vec4f")] {
        writeln!(
            src,
            "fn {name}_stone(p:vec4f)->{ty} {{ switch u32(params[{TREE_SLOT}].x) {{"
        )
        .unwrap();
        for i in 0..COUNT - 1 {
            writeln!(src, "case {i}u: {{return {name}_moon{i}(p);}}").unwrap();
        }
        writeln!(
            src,
            "default: {{return {name}_moon{}(p);}} }} }}",
            COUNT - 1
        )
        .unwrap();
    }
    src
}

#[test]
fn validate_gallery() {
    let mut me = Explorer::new();
    me.use_planetoids();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
    for system in 0..3 {
        me.use_voyage(system);
        validate_module(&source(&me, true, None));
        validate_module(&samples(&me));
    }
    me.use_drive();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
    me.use_crossing();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
    me.use_sirocco();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
    me.use_sand();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
    me.use_relief();
    validate_module(&source(&me, true, None));
    validate_module(&samples(&me));
}
