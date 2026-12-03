@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> rim: vec4<f32>;

@fragment
fn fragment() -> @location(0) vec4<f32> {
    return rim;
}
