import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Halo {
    color: vec4<f32>,
    light: vec4<f32>,
    orb: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> halo: Halo;

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    var n = normalize(in.world_normal);
    let v = normalize(view.world_position - in.world_position.xyz);
    var facing = max(dot(n, v), 0.0);
    if halo.orb.w > 0.0 {
        let ro = (view.world_position - halo.orb.xyz) / halo.orb.w;
        if dot(ro, ro) > 1.0 {
            let p = (in.world_position.xyz - halo.orb.xyz) / halo.orb.w;
            let rd = normalize(in.world_position.xyz - view.world_position);
            let perp = p - rd * dot(p, rd);
            let h = 1.0 - dot(perp, perp);
            if dot(ro, rd) >= 0.0 || h <= 0.0 {
                discard;
            }
            let s = sqrt(h);
            n = perp - rd * s;
            facing = s;
        }
    }
    let limb = max(halo.light.w, 1.0e-4);
    let outside = smoothstep(0.0, limb, facing);
    let inner = 1.0 - smoothstep(limb * 0.96, limb * 1.04, facing);
    let glow = outside * outside * inner;
    let day = smoothstep(-0.3, 0.3, dot(n, halo.light.xyz));
    return vec4<f32>(halo.color.rgb * (halo.color.w * glow * day), 0.0);
}
