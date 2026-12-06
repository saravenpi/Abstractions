// The prepass vertex stage of the ground material, which the depth prepass, the normal prepass and every
// shadow pass draw with: the prepass vertex stage of the standard material, line for line, and on a mesh
// that morphs the same move toward the shape of its parent as `vertex.wesl`, with the same arithmetic in the
// same order, so the depth of every vertex matches the main pass and neither shadows nor occlusion tear.
// The fragment stages stay those of the standard material.

import bevy_pbr::prepass::io::{Vertex, VertexOutput, decompress_vertex};
import bevy_pbr::render::{
    mesh_functions,
    skinning,
    view_transformations::position_world_to_clip,
};
@if(GROUND_PARENT)
import package::world::ground::parent::parent_share;

@vertex
fn vertex(
    vertex_in: Vertex,
    @if(GROUND_PARENT) @location(10) parent_position: vec3<f32>,
    @if(GROUND_PARENT) @location(11) parent_normal: vec3<f32>,
    @if(GROUND_PARENT) @location(12) parent_colour: vec4<f32>,
) -> VertexOutput {
    var out: VertexOutput;
    var vertex = decompress_vertex(vertex_in, vertex_in.instance_index);

@if(GROUND_PARENT)
    let share = parent_share(vertex_in.instance_index);
@if(GROUND_PARENT)
    vertex.position = mix(vertex.position, parent_position, share);
@if(GROUND_PARENT && NORMAL_PREPASS_OR_DEFERRED_PREPASS && VERTEX_NORMALS)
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

    out.world_position =
        mesh_functions::mesh_position_local_to_world(world_from_local, vec4<f32>(vertex.position, 1.0));
    out.position = position_world_to_clip(out.world_position.xyz);
@if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
    out.unclipped_depth = out.position.z;
    out.position.z = min(out.position.z, 1.0);
}

@if(VERTEX_UVS_A)
    out.uv = vertex.uv;
@if(VERTEX_UVS_B)
    out.uv_b = vertex.uv_b;

@if(NORMAL_PREPASS_OR_DEFERRED_PREPASS) {
@if(VERTEX_NORMALS && SKINNED)
    out.world_normal = skinning::skin_normals(world_from_local, vertex.normal);
@elif(VERTEX_NORMALS)
    out.world_normal = mesh_functions::mesh_normal_local_to_world(vertex.normal, vertex_in.instance_index);

@if(VERTEX_TANGENTS)
    out.world_tangent = mesh_functions::mesh_tangent_local_to_world(
        world_from_local,
        vertex.tangent,
        vertex_in.instance_index
    );
}

@if(VERTEX_COLORS)
    out.color = vertex.color;

@if(MOTION_VECTOR_PREPASS) {
@if(SKINNED && HAS_PREVIOUS_SKIN)
    let prev_model = skinning::skin_prev_model(
        vertex.joint_indices,
        vertex.joint_weights,
        vertex_in.instance_index
    );
@else
    let prev_model = mesh_functions::get_previous_world_from_local(vertex_in.instance_index);
    out.previous_world_position =
        mesh_functions::mesh_position_local_to_world(prev_model, vec4<f32>(vertex.position, 1.0));
}

@if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = vertex_in.instance_index;

@if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = mesh_functions::get_visibility_range_dither_level(
        vertex_in.instance_index, mesh_world_from_local[3]);

    return out;
}
