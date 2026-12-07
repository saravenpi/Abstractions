// What the vertex stage of the ground hands its fragment stage: the `VertexOutput` of the standard
// material, the same members at the same locations, and on a terrain mesh the shares of its ground
// materials and how much of the sky it sees, and on a stone where its pattern is read and its mark. A mesh
// without them, a leaf or a plant, matches the standard output exactly, so the leaves keep their own vertex
// stage and share this fragment stage.

import bevy_pbr::render::forward_io::VertexOutput;

struct GroundOut {
    @builtin(position) position: vec4<f32>,
    @location(0) world_position: vec4<f32>,
    @location(1) world_normal: vec3<f32>,
    @if(VERTEX_UVS_A)
    @location(2) uv: vec2<f32>,
    @if(VERTEX_UVS_B)
    @location(3) uv_b: vec2<f32>,
    @if(VERTEX_TANGENTS)
    @location(4) world_tangent: vec4<f32>,
    @if(VERTEX_COLORS)
    @location(5) color: vec4<f32>,
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    @location(6) @interpolate(flat) instance_index: u32,
    @if(VISIBILITY_RANGE_DITHER)
    @location(7) @interpolate(flat) visibility_range_dither: i32,
    @if(GROUND_STRATA)
    @location(8) strata: vec4<f32>,
    @if(GROUND_SHELTER)
    @location(9) shelter: f32,
    @if(GROUND_STONE)
    @location(10) stone_at: vec3<f32>,
    @if(GROUND_STONE)
    @location(11) @interpolate(flat) stone: vec4<f32>,
}

// Returns the members of `ground` the standard material reads.
fn standard(ground: GroundOut) -> VertexOutput {
    var out: VertexOutput;
    out.position = ground.position;
    out.world_position = ground.world_position;
    out.world_normal = ground.world_normal;
    @if(VERTEX_UVS_A)
    out.uv = ground.uv;
    @if(VERTEX_UVS_B)
    out.uv_b = ground.uv_b;
    @if(VERTEX_TANGENTS)
    out.world_tangent = ground.world_tangent;
    @if(VERTEX_COLORS)
    out.color = ground.color;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = ground.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = ground.visibility_range_dither;
    return out;
}
