import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct CometGlow {
    color: vec4<f32>,
    shape: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: CometGlow;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    let facing = max(dot(n, v), 0.0);
    let edge = select(
        pow(facing, glow.shape.x),
        pow(facing, glow.shape.x) * 0.35 + pow(facing, 8.0) * 0.65,
        glow.shape.y > 0.5,
    );
    @if(VERTEX_COLORS) {
        let along = in.color.a * in.color.a;
        return vec4<f32>(glow.color.rgb * (glow.color.w * edge * along), 0.0);
    } @else {
        return vec4<f32>(glow.color.rgb * (glow.color.w * edge), 0.0);
    }
}
