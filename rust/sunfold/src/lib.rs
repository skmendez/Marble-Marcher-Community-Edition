//! Sunfold. Positions are in course metres (+z forward, +y up).
mod course;
#[cfg(target_arch = "wasm32")]
mod gpu;
#[cfg(any(test, target_arch = "wasm32"))]
mod mesh;
mod race;

#[test]
fn validate_shader() {
    let src = include_str!("sun.wgsl");
    let shader =
        naga::front::wgsl::parse_str(src).unwrap_or_else(|e| panic!("{}", e.emit_to_string(src)));
    naga::valid::Validator::new(
        naga::valid::ValidationFlags::all(),
        naga::valid::Capabilities::empty(),
    )
    .validate(&shader)
    .unwrap();
}
