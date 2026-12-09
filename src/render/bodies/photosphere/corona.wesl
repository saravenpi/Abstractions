import bevy_pbr::render::forward_io::{Vertex, decompress_vertex};
import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::view_transformations::position_world_to_clip;

struct Corona {
    disc: vec4<f32>,
    shape: vec4<f32>,
}

struct CoronaVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) corner: vec2<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> corona: Corona;

const FADE: f32 = 0.6;

@vertex
fn vertex(vertex_in: Vertex) -> CoronaVertex {
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);
    let corner = vertex.uv * 2.0 - vec2<f32>(1.0, 1.0);
    let across = view.world_from_view[0].xyz * corner.x + view.world_from_view[1].xyz * corner.y;
    var out: CoronaVertex;
    out.position = position_world_to_clip(world_from_local[3].xyz + across * length(world_from_local[0].xyz));
    out.corner = corner;
    return out;
}

@fragment
fn fragment(in: CoronaVertex) -> @location(0) vec4<f32> {
    let rho = length(in.corner) * corona.shape.x;
    if (rho < 1.0) {
        discard;
    }
    let fall = (1.0 - smoothstep(FADE * corona.shape.x, corona.shape.x, rho)) / (rho * rho);
    let light = corona.shape.y * corona.shape.z * corona.disc.w * fall * view.exposure;
    return vec4<f32>(corona.disc.rgb * light, 0.0);
}
