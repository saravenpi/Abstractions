import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};

// The fragment stage of the belt asteroids, see `material.rs`. The craters and ridges are the geometry
// of the mesh (`shape.rs`); this stage adds the fine pits of the surface, bumped into the normal, and the
// mottle and cavity shade of its albedo. The place of a fragment on the rock is the vertex place the mesh
// carries in its uv sets, so the pattern turns with the rock and not with the camera.
//
// The bump is the derivative bump of Mikkelsen (2010), "Bump mapping unparametrized surfaces on the GPU":
// the height of the pits is measured in radii of the rock and carried to the world by the share of a
// metre one radius covers on screen, `scale`.

const PITS: f32 = 7.0;
const FINE: f32 = 19.0;
const MOTTLE: f32 = 2.6;
const CAVITY: f32 = 0.78;

struct Grain {
    grain: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> rock: Grain;

fn hash(p: vec3<f32>) -> f32 {
    var a = fract(p * 0.1031);
    a = a + vec3<f32>(dot(a, a.zyx + vec3<f32>(31.32)));
    return fract((a.x + a.y) * a.z);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let a = mix(hash(i), hash(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash(i + vec3<f32>(0.0, 1.0, 0.0)), hash(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash(i + vec3<f32>(0.0, 0.0, 1.0)), hash(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash(i + vec3<f32>(0.0, 1.0, 1.0)), hash(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

fn pits(place: vec3<f32>) -> f32 {
    return 0.6 * noise(place * PITS) + 0.4 * noise(place * FINE);
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    var place = vec3<f32>(0.0);
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        place = vec3<f32>(in.uv, in.uv_b.x);
    }
    let dpx = dpdx(in.world_position.xyz);
    let dpy = dpdy(in.world_position.xyz);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let h = pits(place);
    let scale = length(dpx) / max(length(dpdx(place)), 1.0e-6);
    let hx = dpdx(h) * scale * rock.grain.x;
    let hy = dpdy(h) * scale * rock.grain.x;
    let n = pbr_input.N;
    let r1 = cross(dpy, n);
    let r2 = cross(n, dpx);
    let det = dot(dpx, r1);
    if (abs(det) > 1.0e-12) {
        let bent = normalize(abs(det) * n - sign(det) * (hx * r1 + hy * r2));
        pbr_input.N = bent;
        pbr_input.clearcoat_N = bent;
    }
    let mottle = 1.0 + rock.grain.y * (2.0 * noise(place * MOTTLE) - 1.0);
    let cavity = mix(CAVITY, 1.0, h);
    let base = pbr_input.material.base_color.rgb * mottle * cavity;
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        vec4<f32>(base, pbr_input.material.base_color.a)
    );
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
