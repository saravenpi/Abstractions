import bevy_pbr::render::forward_io::{Vertex, VertexOutput, decompress_vertex};
import bevy_pbr::render::mesh_functions::{
    get_world_from_local, mesh_normal_local_to_world, mesh_position_local_to_world, mesh_tangent_local_to_world,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::view_transformations::position_world_to_clip;

@group(constants::MATERIAL_BIND_GROUP) @binding(103) var wind_map: texture_2d<f32>;

// The vertex stage of the leaves of near plants: the vertex stage of the standard material, with every
// corner moved by the wind. The fragment stage is the one of the ground, `ground.wesl`.
//
// The wind is the one texel the blades of grass read: its velocity in metres per second in render axes, and
// its gust strength from 0 to 1 in `w`. The second uv set of a leaf mesh holds, in `x`, how many metres a
// corner swings when the push is 1: nothing at the foot of a leaf card, the most at its tip; and in `y` a
// phase from 0 to 1 that all the corners of one card share, so a card swings as one piece and no two
// cards swing together. The fragment stage reads the second uv set as turf, so it is handed on as zero.
//
// PUSH is the push per metre per second of wind and GUST the push of a full gust, both as a share of the
// swing of a corner; MOST is the most they add up to. A card rocks about its own face by FLUTTER of that.
const TAU: f32 = 6.2831853;
const PUSH: f32 = 0.03;
const GUST: f32 = 0.25;
const MOST: f32 = 0.6;
const FLUTTER: f32 = 0.3;

fn sway(at: vec3<f32>, normal: vec3<f32>, mark: vec2<f32>) -> vec3<f32> {
    let wind = textureLoad(wind_map, vec2<i32>(0, 0), 0);
    let speed = length(wind.xyz);
    let along = select(vec3<f32>(0.0), wind.xyz / max(speed, 1e-4), speed > 1e-4);
    let wave = sin(globals.time * (1.3 + 0.9 * mark.y) + dot(at, along) * 0.25 + mark.y * TAU);
    let rock = sin(globals.time * (4.3 + 2.0 * mark.y) + mark.y * 40.0);
    let push = min(PUSH * speed + GUST * wind.w, MOST) * (0.6 + 0.4 * wave);
    return (along + normal * (FLUTTER * rock)) * (push * mark.x);
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(packed, packed.instance_index);
    let model = get_world_from_local(packed.instance_index);
    var world = mesh_position_local_to_world(model, vec4<f32>(v.position, 1.0));
    let normal = mesh_normal_local_to_world(v.normal, packed.instance_index);
    @if(VERTEX_UVS_B) {
        world = vec4<f32>(world.xyz + sway(world.xyz, normal, v.uv_b), world.w);
    }
    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    out.world_normal = normal;
    @if(VERTEX_UVS_A)
    out.uv = v.uv;
    @if(VERTEX_UVS_B)
    out.uv_b = vec2<f32>(0.0, 0.0);
    @if(VERTEX_TANGENTS)
    out.world_tangent = mesh_tangent_local_to_world(model, v.tangent, packed.instance_index);
    @if(VERTEX_COLORS)
    out.color = v.color;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(packed.instance_index, model[3]);
    return out;
}
