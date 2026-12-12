use crate::{
    space::{COUNT, LIP, RELIEF},
    Explorer,
};
use marble_csg::codegen::{generate_named_scene_functions, HELPERS, MARCH_CORE};

/// All four param tables share one tree. Select a table once per intersected
/// bounding sphere and run the very same tracer as the Bevy scene browser.
pub(crate) fn source(explorer: &Explorer) -> String {
    let island = &explorer.islands[0];
    let slots = island.params.slots().len();
    let stone = generate_named_scene_functions(&island.stone, "stone");
    let cuts = generate_named_scene_functions(&island.cuts, "cuts");
    let material = include_str!("sun.wgsl");
    format!(
        "const N:u32={COUNT}u;
const RELIEF:f32={RELIEF};
const LIP:f32={LIP};
alias Slots=array<vec4f,{slots}>;
var<private> params: Slots;
{HELPERS}
{stone}
{cuts}
{MARCH_CORE}
{material}"
    )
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
        assert_eq!(slots.len(), 13);
        assert_eq!(slots[8].x, [11., 9., 13., 9.][i]);
        assert_eq!(slots[10].x, -1.);
        assert_eq!(slots[12].x, -1.);
        assert!(src.contains(&generate_named_scene_functions(&b.stone, "stone")));
        assert!(src.contains(&generate_named_scene_functions(&b.cuts, "cuts")));
    }
}
