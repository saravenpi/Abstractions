import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Halo {
    color: vec4<f32>,
    light: vec4<f32>,
    orb: vec4<f32>,
    height: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> halo: Halo;

const RAYLEIGH: vec3<f32> = vec3<f32>(0.045, 0.10, 0.23);
const SUN_EDGE: vec2<f32> = vec2<f32>(-0.12, 0.65);
const MIN_MU: f32 = 0.05;
const RIM_CAP: f32 = 0.75;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let ro = (view.world_position - halo.orb.xyz) / halo.orb.w;
    let rd = normalize(in.world_position.xyz - view.world_position);
    if dot(ro, ro) <= 1.0 || dot(ro, rd) >= 0.0 {
        return vec4<f32>(0.0);
    }
    let p = (in.world_position.xyz - halo.orb.xyz) / halo.orb.w;
    let perp = p - rd * dot(p, rd);
    let reach = halo.light.w;
    let alt = length(perp) * reach - 1.0;
    if alt <= 0.0 {
        return vec4<f32>(0.0);
    }
    let fade = 1.0 - smoothstep(0.35, 1.0, alt / max(reach - 1.0, 1.0e-6));
    let glow = exp(-alt / max(halo.height.x, 1.0e-6)) * (fade * fade);
    let mu = dot(normalize(perp), halo.light.xyz);
    let sun = smoothstep(SUN_EDGE.x, SUN_EDGE.y, mu);
    let mass = 1.0 / max(mu, MIN_MU);
    let tint = exp(-RAYLEIGH * (mass - 1.0));
    var out = halo.color.rgb * tint * (halo.color.w * glow * sun * view.exposure);
    let peak = max(out.r, max(out.g, out.b));
    if peak > RIM_CAP {
        out = out * (RIM_CAP + (peak - RIM_CAP) / (1.0 + (peak - RIM_CAP) * 4.0)) / peak;
    }
    return vec4<f32>(out, 0.0);
}
