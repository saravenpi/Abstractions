import bevy_pbr::render::forward_io::FragmentOutput;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
@if(VERTEX_UVS_B && MORPH_TARGETS && VERTEX_OUTPUT_INSTANCE_INDEX)
import bevy_pbr::render::mesh_functions::get_tag;
import package::render::daylight::{aerial, altitude_at, cloud_shade, place_from, relit_under};
import package::render::season::{look_at, season_from, tinted};
import package::world::turf::{Turf, SHEEN, carpet, cover, gust, spot};
import package::world::sea::offing::{offing_from, offing_key, is_offing, open_sea};
import package::world::ground::io::{GroundOut, standard};
@if(GROUND_STRATA)
import package::world::ground::layers::{layered, probe_at};
@if(GROUND_SHELTER)
import package::world::ground::shelter::sheltered;

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var place_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> turf: Turf;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var season_map: texture_2d<f32>;

// The flat sea of a terrain mesh is drawn as the open sea, the look the near sea ends in, see
// `offing.wesl`: a triangle that reads the texel of the sea, under the sea level.

// How far the normal of a fully turfed triangle leans to the local up: a carpet of blades catches
// the light as level ground does, whatever the facet under it.
const SOFT: f32 = 0.6;

// Steps of the morph factor that the tag of a morphing mesh holds: the `STEPS` of `chunks/morph.rs`.
const MORPH_STEPS: f32 = 255.0;

// A coarse node that morphs to the shape of its parent has a morph target, which moves its vertices
// and turns its normals in the vertex stage of every pass, and its second uv set points at the texel
// of the colour of the parent, not at turf. The colour follows by the same factor here.
//
// Returns the linear colour of the texel of the colour lookup at `uv`, without the texture: 32 levels
// of red along 32 tiles of blue, by 32 levels of green, each stored as 8-bit sRGB, as `colormap.rs`
// lays them out.
fn lookup(uv: vec2<f32>) -> vec3<f32> {
    let column = u32(uv.x * 1024.0);
    let level = vec3<f32>(f32(column % 32u), floor(uv.y * 32.0), f32(column / 32u));
    let stored = round(level * 255.0 / 31.0) / 255.0;
    let low = stored / 12.92;
    let high = pow((stored + 0.055) / 1.055, vec3<f32>(2.4));
    return select(high, low, stored <= vec3<f32>(0.04045));
}

@fragment
fn fragment(ground: GroundOut, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = standard(ground);
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        pbr_input.material.base_color
    );
    let place = place_from(place_map);
    @if(GROUND_STRATA)
    let probe = probe_at(in.world_position.xyz, in.world_normal);
    @if(VERTEX_UVS_B && MORPH_TARGETS && VERTEX_OUTPUT_INSTANCE_INDEX) {
        let share = f32(get_tag(in.instance_index) & 255u) / MORPH_STEPS;
        let base = pbr_input.material.base_color;
        pbr_input.material.base_color = vec4<f32>(mix(base.rgb, lookup(in.uv_b), share), base.a);
    }
    @if(GROUND_STRATA) {
        let rise = in.world_position.xyz - place.centre.xyz;
        let up = select(in.world_normal, normalize(rise), place.centre.w > 0.0);
        pbr_input = layered(pbr_input, probe, ground.strata, up);
    }
    @if(VERTEX_UVS_B && !MORPH_TARGETS) {
        let thick = cover(turf, in.uv_b);
        if (thick > 0.0) {
            let base = pbr_input.material.base_color;
            let mean = 0.5 * (turf.low.rgb + turf.high.rgb);
            let grass = carpet(turf, spot(in.uv_b)) - mean;
            let sway = 1.0 + SHEEN * gust(place_map, spot(in.uv_b)) * thick;
            pbr_input.material.base_color = vec4<f32>(max(base.rgb + grass * thick, vec3<f32>(0.0)) * sway, base.a);
            let rise = in.world_position.xyz - place.centre.xyz;
            let up = select(pbr_input.N, normalize(rise), place.centre.w > 0.0);
            pbr_input.N = normalize(mix(pbr_input.N, up, SOFT * thick));
        }
    }
    let season = season_from(season_map);
    if (season.axis.w > 0.0 && place.centre.w > 0.0) {
        let dir = normalize(in.world_position.xyz - place.centre.xyz);
        let look = look_at(season, dir, altitude_at(place, in.world_position.xyz));
        let base = pbr_input.material.base_color;
        pbr_input.material.base_color = vec4<f32>(tinted(base.rgb, look), base.a);
    }
    var out: FragmentOutput;
    let cloud = cloud_shade(place_map, place, in.world_position.xyz);
    out.color = relit_under(pbr_input, apply_pbr_lighting(pbr_input), place, cloud);
    @if(GROUND_SHELTER) {
        out.color = vec4<f32>(out.color.rgb + sheltered(pbr_input, place, cloud, ground.shelter), out.color.a);
    }
    @if(VERTEX_UVS_A) {
        if (is_offing(offing_key(place_map), place, in.uv, in.world_position.xyz)) {
            let sea_up = normalize(in.world_position.xyz - place.centre.xyz);
            let sea = open_sea(offing_from(place_map), place, in.world_position.xyz, sea_up, pbr_input.V);
            out.color = vec4<f32>(sea, out.color.a);
        }
    }
    if ((pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT) != 0u) {
        out.color = aerial(out.color, in.world_position.xyz, place);
        pbr_input.material.flags = pbr_input.material.flags & ~STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
