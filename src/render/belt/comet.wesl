import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct CometGlow {
    color: vec4<f32>,
    shape: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> glow: CometGlow;

fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q = q + dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn streak(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = p - i;
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let a = mix(hash31(i), hash31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash31(i + vec3<f32>(0.0, 1.0, 0.0)), hash31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash31(i + vec3<f32>(0.0, 0.0, 1.0)), hash31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash31(i + vec3<f32>(0.0, 1.0, 1.0)), hash31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let ray = in.world_position.xyz - view.world_position;
    let dir = normalize(ray);
    let v = -dir;
    let facing = max(dot(n, v), 0.0);
    let edge = select(
        pow(facing, glow.shape.x),
        pow(facing, glow.shape.x) * 0.35 + pow(facing, 7.0) * 0.65,
        glow.shape.y > 0.5,
    );
    let wisp = 0.65 + 0.55 * streak(dir * 26.0 + n * 3.5);
    @if(VERTEX_COLORS) {
        let along = in.color.a * in.color.a;
        return vec4<f32>(glow.color.rgb * (glow.color.w * edge * along * wisp), 0.0);
    } @else {
        return vec4<f32>(glow.color.rgb * (glow.color.w * edge), 0.0);
    }
}
