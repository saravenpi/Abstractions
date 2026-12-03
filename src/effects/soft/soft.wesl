import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(DEPTH_PREPASS)
import bevy_pbr::render::view_transformations::depth_ndc_to_view_z;
@if(DEPTH_PREPASS)
import bevy_pbr::prepass::utils::prepass_depth;

// The fragment stage of the soft sprites, see `material.rs` and `quad.rs`.
//
// The first uv set holds the place of the fragment in its sprite, -1 to 1 across and up: the opacity
// falls as (1 - r^2)^look.x from the middle to nothing at the rim, as `quad::radial` does.
// The second uv set holds, for a puff, its height over its ground in metres in x and the metres it fades
// in over in y: none where it meets the ground, as `quad::faded` does. With a depth prepass the puff also
// fades where it nears whatever is behind it, over the same metres. For a mark laid on a surface or a
// trail, y holds minus its wetness, which makes it glossy.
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
        if (raw > 0.0) {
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
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        shape = radial(in.uv);
        let fade = in.uv_b.y;
        if (fade > 0.0) {
            shape = shape * smoothstep(0.0, fade, in.uv_b.x) * behind(in.position, fade);
        } else {
            wet = -fade;
        }
    }
    let rough = pbr_input.material.perceptual_roughness;
    pbr_input.material.perceptual_roughness = mix(rough, WET, wet);
    pbr_input.material.base_color.a = pbr_input.material.base_color.a * shape;
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
