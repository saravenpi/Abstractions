import bevy_pbr::render::forward_io::{FragmentOutput, VertexOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::render::daylight::{altitude_at, place_from, relit_here, through_air};
import package::render::season::{look_at, season_from, tinted};
import package::world::turf::{Turf, SHEEN, carpet, cover, gust, spot};
import package::world::sea::offing::{offing_from, offing_key, is_offing, open_sea, coast};
import package::world::ground::io::{GroundOut, standard};
@if(GROUND_STRATA)
import package::world::ground::layers::{layered, probe_at};
@if(GROUND_STONE)
import package::world::ground::stone::{stone_at, stony};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var place_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> turf: Turf;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var season_map: texture_2d<f32>;

// A terrain mesh draws its wet shore, and past where the near sea fades out the sea over its ground, by
// the colour model of the near sea, see `coast` in `offing.wesl`. Any other mesh whose uv reads the flat
// sea of the colour lookup, as a pond does, is drawn as the open sea.

// How far the normal of a fully turfed triangle leans to the local up: a carpet of blades catches
// the light as level ground does, whatever the facet under it.
const SOFT: f32 = 0.6;

// What the alpha of a terrain vertex colour starts from, the `TERRAIN` of `mesh/smooth.rs`: from it on
// land to it plus 1 on the flat sea. Props drawn with this material keep their alpha at 1 or under.
const TERRAIN: f32 = 2.0;

// A terrain vertex carries its linear colour in the vertex colour, not through the colour lookup, so
// the rasteriser blends it across the triangle. A turfed chunk has how thick its turf grows in the
// first uv `x` and the wrapped turf position in the second uv set. A mesh that morphs to the shape of
// its parent has its colour mixed with its parent's in the vertex stage, see `ground/vertex.wesl`, so
// it reaches here as the colour drawn.
struct Ground {
    // Linear colour of the ground.
    colour: vec3<f32>,
    // How thick the turf grows, 0 to 1.
    thick: f32,
    // Wrapped chart position of the turf.
    spot: vec2<f32>,
    // True on a terrain mesh.
    terrain: bool,
}

// Returns what the vertex stage hands over of the ground: on a terrain mesh its colour and turf,
// and on any other mesh the turf of the second uv set as `turf.wesl` reads it.
fn ground_of(in: VertexOutput) -> Ground {
    var ground: Ground;
    ground.terrain = false;
    ground.thick = 0.0;
    @if(VERTEX_UVS_B) {
        ground.thick = cover(turf, in.uv_b);
        ground.spot = spot(in.uv_b);
    }
    @if(VERTEX_COLORS) {
        if (in.color.a > TERRAIN - 0.5) {
            ground.terrain = true;
            ground.colour = in.color.rgb;
            ground.thick = 0.0;
            @if(VERTEX_UVS_A && VERTEX_UVS_B) {
                ground.thick = clamp(in.uv.x, 0.0, 1.0) * turf.low.a;
                ground.spot = in.uv_b;
            }
        }
    }
    return ground;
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
    let soil = ground_of(in);
    if (soil.terrain) {
        pbr_input.material.base_color = vec4<f32>(soil.colour, 1.0);
    }
    @if(GROUND_STRATA)
    let probe = probe_at(in.world_position.xyz, in.world_normal);
    @if(GROUND_STRATA) {
        let rise = in.world_position.xyz - place.centre.xyz;
        let up = select(in.world_normal, normalize(rise), place.centre.w > 0.0);
        pbr_input = layered(pbr_input, probe, ground.strata, up);
    }
    @if(GROUND_STONE)
    let stone = stone_at(ground.stone, ground.stone_at, in.world_position.xyz);
    @if(GROUND_STONE) {
        pbr_input = stony(pbr_input, stone);
    }
    let thick = soil.thick;
    if (thick > 0.0) {
        let base = pbr_input.material.base_color;
        let mean = 0.5 * (turf.low.rgb + turf.high.rgb);
        let grass = carpet(turf, soil.spot) - mean;
        let sway = 1.0 + SHEEN * gust(place_map, soil.spot) * thick;
        pbr_input.material.base_color = vec4<f32>(max(base.rgb + grass * thick, vec3<f32>(0.0)) * sway, base.a);
        let rise = in.world_position.xyz - place.centre.xyz;
        let up = select(pbr_input.N, normalize(rise), place.centre.w > 0.0);
        pbr_input.N = normalize(mix(pbr_input.N, up, SOFT * thick));
    }
    let season = season_from(season_map);
    if (season.axis.w > 0.0 && place.centre.w > 0.0) {
        let dir = normalize(in.world_position.xyz - place.centre.xyz);
        let look = look_at(season, dir, altitude_at(place, in.world_position.xyz));
        let base = pbr_input.material.base_color;
        pbr_input.material.base_color = vec4<f32>(tinted(base.rgb, look), base.a);
    }
    var open = 1.0;
    @if(GROUND_SHELTER) {
        open = ground.shelter;
    }
    let height = altitude_at(place, in.world_position.xyz);
    let altitude = vec2<f32>(height, fwidth(height));
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    if (open >= 0.0) {
        out.color = relit_here(place_map, pbr_input, out.color, open);
    }
    var offing_uv = vec2<f32>(-1.0);
    @if(VERTEX_UVS_A) {
        offing_uv = in.uv;
    }
    let key = offing_key(place_map);
    if (soil.terrain) {
        let shore = coast(offing_from(place_map), place, in.world_position.xyz, pbr_input.V, out.color.rgb, altitude);
        out.color = vec4<f32>(shore, out.color.a);
    } else if (is_offing(key, place, offing_uv, in.world_position.xyz)) {
        let sea_up = normalize(in.world_position.xyz - place.centre.xyz);
        let sea = open_sea(offing_from(place_map), place, in.world_position.xyz, sea_up, pbr_input.V);
        out.color = vec4<f32>(sea, out.color.a);
    }
    out.color = through_air(&pbr_input, out.color, place);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
