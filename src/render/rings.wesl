import bevy_pbr::render::forward_io::VertexOutput;
import package::render::cloud_field::dither;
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
    let cover = ring_cover(length(in.uv), ring.shape.x, ring.color.w);
    if (cover <= dither(in.position.xy)) {
        discard;
    }
    let p = vec3<f32>(in.uv.x, 0.0, in.uv.y);
    let l = ring.light.xyz;
    let along = dot(p, l);
    let miss = length(p - l * along) / ring.shape.y;
    let open = select(1.0, smoothstep(0.97, 1.03, miss), along < 0.0);
    let lit = mix(NIGHT_SIDE, 1.0, open);
    return vec4<f32>(ring.color.rgb * lit, 1.0);
}
