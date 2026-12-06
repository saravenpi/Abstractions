// The vertex stage of the ground material: the vertex stage of the standard material, line for line, so the
// main pass puts every vertex where the depth prepass and the shadow passes put it, see `prepass.wesl`. On a
// stone it hands on where its pattern is read and its mark, see `stone.wesl`. On a terrain mesh it hands on
// the shares of the ground materials and the share of the sky each vertex sees, and
// on a mesh that morphs it moves, turns and tints each vertex toward the shape of its parent by the share its
// tag holds. No mesh drawn with the ground material has a Bevy morph target.

import bevy_pbr::render::{
    mesh_functions,
    skinning,
    forward_io::{Vertex, decompress_vertex},
    view_transformations::position_world_to_clip,
};
import package::world::ground::io::GroundOut;
@if(GROUND_PARENT)
import package::world::ground::parent::parent_share;

@vertex
fn vertex(
    vertex_in: Vertex,
    @if(GROUND_STRATA) @location(8) strata: vec4<f32>,
    @if(GROUND_SHELTER) @location(9) shelter: f32,
    @if(GROUND_PARENT) @location(10) parent_position: vec3<f32>,
    @if(GROUND_PARENT) @location(11) parent_normal: vec3<f32>,
    @if(GROUND_PARENT) @location(12) parent_colour: vec4<f32>,
    @if(GROUND_STONE) @location(13) stone_at: vec3<f32>,
    @if(GROUND_STONE) @location(14) stone: vec4<f32>,
) -> GroundOut {
    var out: GroundOut;
    var vertex = decompress_vertex(vertex_in, vertex_in.instance_index);

@if(GROUND_PARENT)
    let share = parent_share(vertex_in.instance_index);
@if(GROUND_PARENT)
    vertex.position = mix(vertex.position, parent_position, share);
@if(GROUND_PARENT && VERTEX_NORMALS)
    vertex.normal = mix(vertex.normal, parent_normal, share);
@if(GROUND_PARENT && VERTEX_COLORS)
    vertex.color = mix(vertex.color, parent_colour, share);

    let mesh_world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);

@if(SKINNED)
    var world_from_local = skinning::skin_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_in.instance_index
    );
@else
    var world_from_local = mesh_world_from_local;

@if(VERTEX_NORMALS && SKINNED)
    out.world_normal = skinning::skin_normals(world_from_local, vertex.normal);
@if(VERTEX_NORMALS && !SKINNED)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);

@if(VERTEX_POSITIONS)
    out.world_position =
        mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
@if(VERTEX_POSITIONS)
    out.position = position_world_to_clip(out.world_position.xyz);

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_in.instance_index
    );

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_in.instance_index, mesh_world_from_local[3]);

@if(GROUND_STRATA)
    out.strata = strata;
@if(GROUND_SHELTER)
    out.shelter = shelter;
@if(GROUND_STONE)
    out.stone_at = stone_at;
@if(GROUND_STONE)
    out.stone = stone;
    return out;
}
