use crate::{space::COUNT, Explorer};
use marble_csg::codegen::{generate_scene_functions, HELPERS, MARCH_CORE};

/// All four param tables share one tree. Select a table once per intersected
/// bounding sphere and run the very same tracer as the Bevy scene browser.
pub(crate) fn source(explorer: &Explorer) -> String {
    let island = &explorer.islands[0];
    let slots = island.params.slots().len();
    let scene = generate_scene_functions(&island.tree);
    format!("const N:u32={COUNT}u;\nalias Slots=array<vec4f,{slots}>;\nvar<private> params: Slots;\n{HELPERS}\n{scene}\n{MARCH_CORE}\n{}",include_str!("sun.wgsl"))
}

#[test]
fn validate_full_ray_marcher() {
    let me = Explorer::new();
    let src = source(&me);
    let module =
        naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&module)
    .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&src)));
    for (i, b) in me.islands.iter().enumerate() {
        // These fields are also used by the colouring pass.
        let slots = b.params.slots();
        assert_eq!(slots.len(), 10);
        assert_eq!(slots[5].x, [11., 8., 13., 9.][i]);
        assert_eq!(slots[7].x, -1.);
        assert_eq!(slots[9].x, -1.);
        assert!(src.contains(&generate_scene_functions(&b.tree)));
    }
}
