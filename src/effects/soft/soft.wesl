import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(DEPTH_PREPASS)
import bevy_pbr::render::view_transformations::depth_ndc_to_view_z;
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

// The fragment stage of the soft sprites, see `material.rs`, `quad.rs` and `streak.rs`.
//
// The first uv set holds the place of the fragment in its sprite, -1 to 1 across and along: the opacity
// falls as (1 - r^2)^look.x from the middle to nothing at the rim, as `quad::radial` does, so a puff is a
// soft disc and a stretched streak a soft spindle.
// The second uv set holds a fade code in y. Over 0, a cool puff: x is its height over its ground in
// metres and y the metres it fades in over: none where it meets the ground, as `quad::faded` does, and
// with a depth prepass none where it nears whatever is behind it. From look.z (the hot code) to 0, a
// mark, a drop or a trail: minus its wetness, which makes it glossy. At or under look.z, a hot sprite: it
// glows with its colour times look.y and adds its light, fading in over look.z - y metres before what is
// behind it.
//
// The material blends premultiplied alpha, so a lit fragment returns its colour times its opacity with
// its opacity, and a glowing one its light times its opacity with no coverage, which adds it.
//
// WET is the roughness of a fully wet surface.
const WET: f32 = 0.12;

struct Softness {
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> softness: Softness;

fn radial(place: vec2<f32>) -> f32 {
    return pow(max(1.0 - dot(place, place), 0.0), softness.look.x);
}

fn behind(frag: vec4<f32>, fade: f32) -> f32 {
    var near = 1.0;
    @if(DEPTH_PREPASS) {
        let raw = prepass_depth(frag, 0u);
        if (raw > 0.0 && fade > 0.0) {
            let gap = depth_ndc_to_view_z(frag.z) - depth_ndc_to_view_z(raw);
            near = smoothstep(0.0, fade, gap);
        }
    }
    return near;
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var shape = 1.0;
    var wet = 0.0;
    var hot = false;
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        shape = radial(in.uv);
        let code = in.uv_b.y;
        if (code > 0.0) {
            shape = shape * smoothstep(0.0, code, in.uv_b.x) * behind(in.position, code);
        } else if (code > softness.look.z) {
            wet = -code;
        } else {
            hot = true;
            shape = shape * behind(in.position, softness.look.z - code);
        }
    }
    let alpha = pbr_input.material.base_color.a * shape;
    let rough = pbr_input.material.perceptual_roughness;
    pbr_input.material.perceptual_roughness = mix(rough, WET, wet);
    if (hot) {
        pbr_input.material.emissive = vec4<f32>(pbr_input.material.base_color.rgb * softness.look.y, 0.0);
        pbr_input.material.base_color = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        pbr_input.material.reflectance = vec3<f32>(0.0);
    } else {
        pbr_input.material.base_color.a = alpha;
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    if (hot) {
        out.color = vec4<f32>(out.color.rgb * alpha, 0.0);
    } else {
        out.color = vec4<f32>(out.color.rgb * out.color.a, out.color.a);
    }
    return out;
}
