import bevy_pbr::render::forward_io::FragmentOutput;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import bevy_pbr::render::pbr_types::STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
@if(VERTEX_COLORS && VERTEX_UVS_B && MORPH_TARGETS && VERTEX_OUTPUT_INSTANCE_INDEX)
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
// `offing.wesl`: a fragment whose three vertices all lie on the flat sea.

// How far the normal of a fully turfed triangle leans to the local up: a carpet of blades catches
// the light as level ground does, whatever the facet under it.
const SOFT: f32 = 0.6;

// Steps of the morph factor that the tag of a morphing mesh holds: the `STEPS` of `chunks/morph.rs`.
const MORPH_STEPS: f32 = 255.0;

// What the alpha of a terrain vertex colour starts from, the `TERRAIN` of `mesh/smooth.rs`: from it on
// land to it plus 1 on the flat sea. Props drawn with this material keep their alpha at 1 or under.
const TERRAIN: f32 = 2.0;

// A terrain vertex carries its linear colour in the vertex colour, not through the colour lookup, so
// the rasteriser blends it across the triangle. A turfed chunk has how thick its turf grows in the
// first uv `x` and the wrapped turf position in the second uv set. A coarse node that morphs to the
// shape of its parent has a morph target, which moves its vertices and turns their normals in the
// vertex stage of every pass, and the colour of the parent at each vertex: red and green in the first
// uv set, blue and the sea share in the second. The colour follows by the same factor here.
struct Ground {
    // Linear colour of the ground.
    colour: vec3<f32>,
    // Share of the flat sea, 1 where all three vertices lie on it.
    sea: f32,
    // How thick the turf grows, 0 to 1.
    thick: f32,
    // Wrapped chart position of the turf.
    spot: vec2<f32>,
    // True on a terrain mesh.
    terrain: bool,
}

// Returns what the vertex stage hands over of the ground: on a terrain mesh its colour, sea and turf,
// and on any other mesh the turf of the second uv set as `turf.wesl` reads it.
fn ground_of(in: VertexOutput) -> Ground {
    var ground: Ground;
    ground.terrain = false;
    ground.thick = 0.0;
    @if(VERTEX_UVS_B && !MORPH_TARGETS) {
        ground.thick = cover(turf, in.uv_b);
        ground.spot = spot(in.uv_b);
    }
    @if(VERTEX_COLORS) {
        if (in.color.a > TERRAIN - 0.5) {
            ground.terrain = true;
            ground.colour = in.color.rgb;
            ground.sea = in.color.a - TERRAIN;
            ground.thick = 0.0;
            @if(VERTEX_UVS_A && VERTEX_UVS_B && !MORPH_TARGETS) {
                ground.thick = clamp(in.uv.x, 0.0, 1.0) * turf.low.a;
                ground.spot = in.uv_b;
            }
            @if(VERTEX_UVS_A && VERTEX_UVS_B && MORPH_TARGETS && VERTEX_OUTPUT_INSTANCE_INDEX) {
                let share = f32(get_tag(in.instance_index) & 255u) / MORPH_STEPS;
                ground.colour = mix(in.color.rgb, vec3<f32>(in.uv, in.uv_b.x), share);
                ground.sea = mix(ground.sea, in.uv_b.y, share);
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
    var out: FragmentOutput;
    let cloud = cloud_shade(place_map, place, in.world_position.xyz);
    out.color = relit_under(pbr_input, apply_pbr_lighting(pbr_input), place, cloud);
    @if(GROUND_SHELTER) {
        out.color = vec4<f32>(out.color.rgb + sheltered(pbr_input, place, cloud, ground.shelter), out.color.a);
    }
    var offing_uv = vec2<f32>(-1.0);
    @if(VERTEX_UVS_A) {
        offing_uv = in.uv;
    }
    let key = offing_key(place_map);
    if (soil.terrain) {
        offing_uv = select(vec2<f32>(-1.0), key.xy, soil.sea > 0.99);
    }
    if (is_offing(key, place, offing_uv, in.world_position.xyz)) {
        let sea_up = normalize(in.world_position.xyz - place.centre.xyz);
        let sea = open_sea(offing_from(place_map), place, in.world_position.xyz, sea_up, pbr_input.V);
        out.color = vec4<f32>(sea, out.color.a);
    }
    if ((pbr_input.material.flags & STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT) != 0u) {
        out.color = aerial(out.color, in.world_position.xyz, place);
        pbr_input.material.flags = pbr_input.material.flags & ~STANDARD_MATERIAL_FLAGS_FOG_ENABLED_BIT;
    }
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
