import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};
import bevy_pbr::render::mesh_functions::get_world_from_local;
import bevy_pbr::render::mesh_view_bindings::{view, globals, lights};
import bevy_pbr::render::mesh_view_bindings::clustered_lights;
import bevy_pbr::render::mesh_view_types::{
    DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT, POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE,
};
import bevy_pbr::render::clustered_forward::{
    view_fragment_cluster_index, unpack_clusterable_object_index_ranges, get_clusterable_object_id,
};
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::main_pass_post_lighting_processing;
import bevy_pbr::render::pbr_lighting::{EnvBRDFApprox, F_AB, getDistanceAttenuation};
import bevy_pbr::render::shadows::fetch_directional_shadow;
import package::render::daylight::{altitude_at, place_from, shaded_light, through_air, view_z};
import package::render::season::{look_at, season_from, tinted};
import package::world::turf::{Turf, SHEEN, cover, gust, spot};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var place_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> turf: Turf;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var wind_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var season_map: texture_2d<f32>;

// The share of the blades kept is the cap of the density in `turf.shape.z` near the camera, then its far
// share in `turf.shape.w` times the square of REACH over the distance. END is the distance in metres past
// which none stands, FADE the metres before END over which every blade shrinks to nothing, SOFT the share
// of its keep over which a blade the distance thins out shrinks away, and SHORT the height of the farthest
// blades as a share of the nearest. From BLEND_FROM to BLEND_TO metres a blade takes on the look of the
// ground under it: the carpet colour without its root-to-tip shading and its clump tint, the normal of
// the ground leant to the local up by LEVEL as `ground.wesl` leans it (its SOFT), and no fold. Its width
// on screen grows from WIDE_NEAR to WIDE_FAR pixels at least as the blades thin out, and a gust bends it
// by GUST_PUSH more. `fade.rs` mirrors these and `tune.rs` holds the same values.
const REACH: f32 = 6.2;
const END: f32 = 50.0;
const FADE: f32 = 12.0;
const SOFT: f32 = 0.3;
const SHORT: f32 = 0.6;
const BLEND_FROM: f32 = 8.0;
const BLEND_TO: f32 = 38.0;
const LEVEL: f32 = 0.6;
const WIDE_NEAR: f32 = 1.2;
const WIDE_FAR: f32 = 1.6;
const GUST_PUSH: f32 = 0.5;

// A blade keeps the way it faces, drawn from its seed, as real grass does, and turns toward the eye only as it
// comes edge on, by up to EDGE of the way, and wholly from BLEND_FROM to BLEND_TO, where a blade is a smudge
// of the ground. SLIM is its width as a share of its height: a blade is a narrow sheet, not a tongue.
const EDGE: f32 = 0.6;
const SLIM: f32 = 0.055;
const SSS: f32 = 0.45;

// A blade is lit as a rough diffuse sheet that leans to the local up: the lights of the scene with the
// shadow of the ground under it, the point and spot lights of its cluster without shadow or specular, and
// the ambient light, all by hand: the standard lighting would add the specular and the shadows of the lamps
// a blade never shows, at a cost per blade. The light of the place of the planet, under its clouds, comes
// from `shaded_light` and the air from `through_air`, as for the ground. The colour of the carpet under a
// blade is two colours mixed by the share and the speckle baked into the second half of its vertex colour,
// as `carpet` in `turf.wesl` mixes them.
//
// A blade is a strip that narrows to a point: its corners carry how far up the blade they stand in the `y`
// of their first uv, 0 at the root and 1 at the tip, and which edge they are in its `x`. The strip follows a
// curve that leans further the higher it goes, by the wind and by the lean its clump gives it, held in the
// `xy` of its tangent along the chart axes, with its height and width in `zw`. Its two halves are lit as the
// two sides of a fold along its midrib: FOLD is how far each half turns from the local up, as the tangent of
// its angle. The vertex normal is the normal of the ground under it.
const PI: f32 = 3.14159265;
const FOLD: f32 = 0.35;

fn kept(distance: f32) -> f32 {
    let r = REACH / max(distance, 0.01);
    return min(turf.shape.z, turf.shape.w * r * r);
}

fn grown(rank: f32, keep: f32, distance: f32) -> f32 {
    let thin = saturate((1.0 - rank / keep) / SOFT);
    let end = 1.0 - smoothstep(END - FADE, END, distance);
    return thin * end * mix(1.0, SHORT, smoothstep(BLEND_FROM, END, distance));
}

fn pixel(distance: f32) -> f32 {
    return 2.0 * distance / (view.clip_from_view[1][1] * max(view.viewport.w, 1.0));
}

fn bend(root: vec3<f32>, up: vec3<f32>, seed: f32, blow: f32) -> vec3<f32> {
    let wind = textureLoad(wind_map, vec2<i32>(0, 0), 0);
    let flat = wind.xyz - up * dot(wind.xyz, up);
    let speed = length(flat);
    let along = select(vec3<f32>(0.0), flat / max(speed, 1e-4), speed > 1e-4);
    let wave = sin(globals.time * (1.6 + 0.8 * seed) + dot(root.xz, along.xz) * 0.35 + seed * 6.283);
    let push = (0.04 * speed + 0.35 * wind.w) * (0.65 + 0.35 * wave) + GUST_PUSH * blow;
    let limp = 1.0 - turf.high.a * 0.7;
    return along * min(push * limp, 0.9);
}

fn facing(up: vec3<f32>, to_eye: vec3<f32>, own: vec3<f32>, far: f32) -> vec3<f32> {
    let across = cross(up, to_eye);
    let seen = select(vec3<f32>(1.0, 0.0, 0.0), across / max(length(across), 1e-4), length(across) > 1e-4);
    let flat = normalize(own - up * dot(own, up));
    let lined = select(-flat, flat, dot(flat, seen) >= 0.0);
    let edge = 1.0 - abs(dot(flat, seen));
    return normalize(mix(lined, seen, max(EDGE * edge * edge, far)));
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(packed, packed.instance_index);
    let model = get_world_from_local(packed.instance_index);
    let root = (model * vec4<f32>(v.position, 1.0)).xyz;
    let up = normalize((model * vec4<f32>(0.0, 1.0, 0.0, 0.0)).xyz);
    let rank = v.color.x;
    let seed = v.color.y;
    let to_eye = view.world_position - root;
    let distance = length(to_eye);
    let thick = cover(turf, v.uv_b);
    let keep = kept(distance) * thick;
    if (rank >= keep) {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let grow = grown(rank, keep, distance);
    if (grow <= 0.0) {
        out.position = vec4<f32>(0.0, 0.0, 0.0, 1.0);
        return out;
    }
    let far = smoothstep(BLEND_FROM, BLEND_TO, distance);
    let height = turf.shape.x * v.tangent.z * (0.6 + 0.4 * thick) * grow;
    let east = (model * vec4<f32>(1.0, 0.0, 0.0, 0.0)).xyz;
    let ahead = (model * vec4<f32>(0.0, 0.0, 1.0, 0.0)).xyz;
    let side = facing(up, to_eye, east * cos(seed * 2.0 * PI) + ahead * sin(seed * 2.0 * PI), far);
    let wide = mix(WIDE_NEAR, WIDE_FAR, far);
    let width = max(height * SLIM * v.tangent.w, pixel(distance) * wide * saturate(grow * 3.0));
    let t = v.uv.y;
    let blow = gust(place_map, spot(v.uv_b));
    let lean = bend(root, up, seed, blow) + east * v.tangent.x + ahead * v.tangent.y;
    let spine = root + (up * (t - 0.35 * dot(lean, lean) * t * t) + lean * (t * t)) * height;
    let profile = (1.0 - t * t) * (0.9 + 0.25 * sin(t * PI));
    let at = spine + side * (v.uv.x * width * 0.5 * profile);
    let tone = mix(mix(0.55, 1.0, t), 1.0, far);
    let hue = (fract(seed * 17.0) - 0.5) * (1.0 - far);
    let shift = (fract(seed * 43.0) - 0.5) * (1.0 - far);
    let dry = vec3<f32>(1.0 + 0.28 * hue, 1.0 + 0.1 * shift, 1.0 - 0.32 * hue);
    let carpet = mix(turf.low.rgb, turf.high.rgb, v.color.z) * v.color.w;
    let clump = mix((0.9 + 0.2 * seed) * (1.0 + 0.1 * shift), 1.0, far);
    let colour = carpet * dry * tone * clump * (1.0 + SHEEN * blow * thick);
    let ground = normalize((model * vec4<f32>(v.normal, 0.0)).xyz);
    let level = normalize(mix(ground, up, LEVEL * thick));
    out.world_position = vec4<f32>(at, 1.0);
    out.position = position_world_to_clip(at);
    out.world_normal = normalize(mix(up, level, far));
    out.uv = vec2<f32>(v.uv.x * (1.0 - far), v.uv.y);
    out.uv_b = v.uv_b;
    out.color = vec4<f32>(colour, 1.0);
    return out;
}

struct StarLight {
    sun: vec3<f32>,
    sss: vec3<f32>,
}

fn starlight(
    index: u32,
    world: vec4<f32>,
    up: vec3<f32>,
    view_dir: vec3<f32>,
    frag: vec2<f32>,
    depth: f32,
    tip: f32,
) -> StarLight {
    let light = &lights.directional_lights[index];
    let dir = (*light).direction_to_light;
    let facing = saturate(dot(up, dir));
    let back = pow(saturate(dot(-view_dir, dir)), 3.0) * tip;
    var shadow = 1.0;
    if ((facing > 0.0 || back > 0.0) && ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u) {
        shadow = fetch_directional_shadow(index, world, up, depth, frag);
    }
    var out: StarLight;
    out.sun = (*light).color.rgb * (shadow * facing);
    out.sss = (*light).color.rgb * (shadow * back);
    return out;
}

fn lamps(world: vec3<f32>, up: vec3<f32>, frag: vec2<f32>, depth: f32, ortho: bool) -> vec3<f32> {
    let cluster = view_fragment_cluster_index(frag, depth, ortho);
    let ranges = unpack_clusterable_object_index_ranges(cluster);
    var total = vec3<f32>(0.0);
    for (var i: u32 = ranges.first_point_light_index_offset; i < ranges.first_rect_light_index_offset; i = i + 1u) {
        let light = &clustered_lights.data[get_clusterable_object_id(i)];
        let to_light = (*light).position_radius.xyz - world;
        let square = dot(to_light, to_light);
        var reach = getDistanceAttenuation(square, (*light).color_inverse_square_range.w);
        if (i >= ranges.first_spot_light_index_offset) {
            var axis = vec3<f32>((*light).light_custom_data.x, 0.0, (*light).light_custom_data.y);
            axis.y = sqrt(max(0.0, 1.0 - axis.x * axis.x - axis.z * axis.z));
            if (((*light).flags & POINT_LIGHT_FLAGS_SPOT_LIGHT_Y_NEGATIVE) != 0u) {
                axis.y = -axis.y;
            }
            let cone = saturate(dot(-axis, normalize(to_light)) * (*light).light_custom_data.z + (*light).light_custom_data.w);
            reach = reach * cone * cone;
        }
        total += (*light).color_inverse_square_range.rgb * (reach * saturate(dot(up, normalize(to_light))));
    }
    return total;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let place = place_from(place_map);
    var base = in.color.rgb;
    let season = season_from(season_map);
    if (season.axis.w > 0.0 && place.centre.w > 0.0) {
        let dir = normalize(in.world_position.xyz - place.centre.xyz);
        base = tinted(base, look_at(season, dir, altitude_at(place, in.world_position.xyz)));
    }
    let stand = normalize(in.world_normal);
    let wide = cross(stand, pbr_input.V);
    let crease = clamp(in.uv.x * 3.0, -1.0, 1.0) * FOLD;
    let up = normalize(stand + wide / max(length(wide), 1e-4) * crease);
    let depth = view_z(in.world_position);
    let far = smoothstep(BLEND_FROM, BLEND_TO, length(view.world_position - in.world_position.xyz));
    let tip = in.uv.y * (1.0 - far);
    var sun = vec3<f32>(0.0);
    var sss = vec3<f32>(0.0);
    for (var i: u32 = 0u; i < lights.n_directional_lights; i = i + 1u) {
        let hit = starlight(i, in.world_position, up, pbr_input.V, in.position.xy, depth, tip);
        sun += hit.sun;
        sss += hit.sss;
    }
    sun += lamps(in.world_position.xyz, up, in.position.xy, depth, pbr_input.is_orthographic);
    var sky = lights.ambient_color.rgb;
    if (place.air.z > 0.0) {
        let here = shaded_light(place_map, place, in.world_position.xyz);
        let back = pow(saturate(dot(-pbr_input.V, place.star.xyz)), 3.0) * tip;
        sun += (here.sun - place.eye_sun.rgb) * saturate(dot(up, place.star.xyz));
        sss += (here.sun - place.eye_sun.rgb) * back;
        sky += (here.sky - place.eye_sky.rgb) * place.shelter.x;
    }
    sss = max(sss, vec3<f32>(0.0));
    let warm = base * vec3<f32>(1.25, 1.1, 0.55);
    let facing = max(dot(up, pbr_input.V), 0.0001);
    let soft = EnvBRDFApprox(base, F_AB(1.0, facing));
    let lit = max(view.exposure * ((base * sun + warm * sss * SSS) * (1.0 / PI) + soft * sky), vec3<f32>(0.0));
    var out: FragmentOutput;
    out.color = vec4<f32>(lit, 1.0);
    out.color = through_air(&pbr_input, out.color, place);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
