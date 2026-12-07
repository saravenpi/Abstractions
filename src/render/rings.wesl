import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import package::render::common::ring_cover;

struct Ring {
    color: vec4<f32>,
    light: vec4<f32>,
    shape: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> ring: Ring;

const NIGHT_SIDE: f32 = 0.04;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let radius = length(in.uv);
    let cover = ring_cover(radius, ring.shape.x, ring.color.w);
    if (cover <= 0.001) {
        discard;
    }
    let p = vec3<f32>(in.uv.x, 0.0, in.uv.y);
    let l = ring.light.xyz;
    let l_len = length(l);
    var l_world = select(vec3<f32>(1.0, 0.0, 0.0), l / max(l_len, 0.001), l_len > 0.001);
    let along = dot(p, l_world);
    let miss = length(p - l_world * along) / max(ring.shape.y, 0.001);
    let open = select(1.0, smoothstep(0.97, 1.03, miss), l_len > 0.001 && along < 0.0);
    let t = clamp((radius - ring.shape.x) / max(1.0 - ring.shape.x, 0.001), 0.0, 1.0);
    let band_warm = sin(t * 14.0 + 0.7) * 0.5 + 0.5;
    let band_fine = sin(t * 47.0 - 1.3) * 0.5 + 0.5;
    let tint = mix(vec3<f32>(0.92, 0.90, 0.88), vec3<f32>(1.06, 1.04, 1.02), 0.65 * band_warm + 0.35 * band_fine);
    let ray = view.world_position - in.world_position.xyz;
    let v = ray / max(length(ray), 0.001);
    let n = normalize(in.world_normal);
    @if(VERTEX_TANGENTS) {
        let tx = normalize(in.world_tangent.xyz);
        let tz = normalize(cross(n, tx)) * in.world_tangent.w;
        l_world = normalize(tx * l_world.x + n * l_world.y + tz * l_world.z);
    }
    let cos_fwd = clamp(dot(-v, l_world), 0.0, 1.0);
    let cos_back = clamp(dot(v, l_world), 0.0, 1.0);
    let phase = 1.0 + (0.35 * pow(cos_fwd, 5.0) + 0.22 * pow(cos_back, 3.0)) * open;
    let grazing = 1.0 + 0.25 * (1.0 - abs(dot(v, n)));
    let lit = mix(NIGHT_SIDE, 1.0, open);
    return vec4<f32>(ring.color.rgb * tint * lit * phase, clamp(cover * grazing, 0.0, 0.96));
}
