// The fragment stage of a mineral node, a crystal cluster or an ore lump of a cave or of dug ground: the
// standard material with its glow scaled face by face by the grey ramp, under the surface of its stone, see
// `stone.wesl`. A node is lit by the lights of the cave alone, as the standard material lights it.

import bevy_pbr::render::forward_io::FragmentOutput;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
import package::world::ground::io::{GroundOut, standard};
@if(GROUND_STONE)
import package::world::ground::stone::{stone_at, stony};

@fragment
fn fragment(ground: GroundOut, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    let in = standard(ground);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    @if(GROUND_STONE)
    let stone = stone_at(ground.stone, ground.stone_at, in.world_position.xyz);
    @if(GROUND_STONE) {
        pbr_input = stony(pbr_input, stone);
    }
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
