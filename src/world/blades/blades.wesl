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
import package::render::daylight::{cloud_shade, place_from, light_of};
import package::world::turf::{Turf, cover};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var place_map: texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> turf: Turf;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var wind_map: texture_2d<f32>;

// Radius in metres within which every blade stands; past it the share kept falls with the square of the
// distance. END is the distance in metres past which none stands, FADE the metres before END over which
// every blade shrinks to nothing, SOFT the share of its keep over which a blade the distance thins out
// shrinks away, and SHORT the height of the farthest blades as a share of the nearest. `fade.rs` mirrors
// these and `tune.rs` holds the same values.
const FULL: f32 = 9.0;
const END: f32 = 50.0;
const FADE: f32 = 12.0;
const SOFT: f32 = 0.3;
const SHORT: f32 = 0.6;

// A blade is lit as a rough diffuse sheet that leans to the local up: the lights of the scene with the
// shadow of the ground under it, the point and spot lights of its cluster without shadow or specular, the light of the place of the planet the way `relit` adds it, and the
// ambient light. The colour of the carpet under a blade is two colours mixed by the share and the speckle
// baked into the second half of its vertex colour, as `carpet` in `turf.wesl` mixes them.
//
// A blade is a strip that narrows to a point: its corners carry how far up the blade they stand in the `y`
// of their first uv, 0 at the root and 1 at the tip, and which edge they are in its `x`. The strip follows a
// curve that leans further the higher it goes, by the wind and by a lean of its own, in a direction and by
// an amount drawn from its seed. Its two halves are lit as the two sides of a fold along its midrib: FOLD is
// how far each half turns from the local up, as the tangent of its angle.
const PI: f32 = 3.14159265;
const TAU: f32 = 6.2831853;
const FOLD: f32 = 0.35;

fn kept(distance: f32) -> f32 {
    let r = FULL / max(distance, FULL);
    return r * r;
}

fn grown(rank: f32, keep: f32, distance: f32) -> f32 {
    let thin = saturate((1.0 - rank / keep) / SOFT);
    let end = 1.0 - smoothstep(END - FADE, END, distance);
    return thin * end * mix(1.0, SHORT, smoothstep(FULL, END, distance));
}

fn pixel(distance: f32) -> f32 {
    return 2.0 * distance / (view.clip_from_view[1][1] * max(view.viewport.w, 1.0));
}

fn bend(root: vec3<f32>, up: vec3<f32>, seed: f32) -> vec3<f32> {
    let wind = textureLoad(wind_map, vec2<i32>(0, 0), 0);
    let flat = wind.xyz - up * dot(wind.xyz, up);
    let speed = length(flat);
    let along = select(vec3<f32>(0.0), flat / max(speed, 1e-4), speed > 1e-4);
    let wave = sin(globals.time * (1.6 + 0.8 * seed) + dot(root.xz, along.xz) * 0.35 + seed * 6.283);
    let push = (0.04 * speed + 0.35 * wind.w) * (0.65 + 0.35 * wave);
    let limp = 1.0 - turf.high.a * 0.7;
    return along * min(push * limp, 0.9);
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
    let height = turf.shape.x * (0.55 + 0.9 * seed) * (0.6 + 0.4 * thick) * grow;
    let across = cross(up, to_eye);
    let side = select(vec3<f32>(1.0, 0.0, 0.0), across / max(length(across), 1e-4), length(across) > 1e-4);
    let width = max(height * 0.08, pixel(distance) * 1.2 * saturate(grow * 3.0));
    let t = v.uv.y;
    let east = normalize((model * vec4<f32>(1.0, 0.0, 0.0, 0.0)).xyz);
    let turn = TAU * fract(seed * 61.0);
    let tilt = (east * cos(turn) + cross(up, east) * sin(turn)) * (0.08 + 0.34 * fract(seed * 29.0));
    let lean = bend(root, up, seed) + tilt;
    let spine = root + (up * (t - 0.35 * dot(lean, lean) * t * t) + lean * (t * t)) * height;
    let at = spine + side * (v.uv.x * width * 0.5 * (1.0 - t * t));
    let tone = 0.5 + 0.6 * t;
    let hue = fract(seed * 17.0) - 0.5;
    let dry = vec3<f32>(1.0 + 0.24 * hue, 1.0, 1.0 - 0.3 * hue);
    let carpet = mix(turf.low.rgb, turf.high.rgb, v.color.z) * (0.84 + 0.32 * v.color.w);
    let colour = carpet * dry * tone * (0.9 + 0.2 * seed);
    out.world_position = vec4<f32>(at, 1.0);
    out.position = position_world_to_clip(at);
    out.world_normal = up;
    out.uv = v.uv;
    out.uv_b = v.uv_b;
    out.color = vec4<f32>(colour, 1.0);
    return out;
}

fn sunlight(index: u32, world: vec4<f32>, up: vec3<f32>, frag: vec2<f32>, view_z: f32) -> vec3<f32> {
    let light = &lights.directional_lights[index];
    let facing = saturate(dot(up, (*light).direction_to_light));
    var shadow = 1.0;
    if (facing > 0.0 && ((*light).flags & DIRECTIONAL_LIGHT_FLAGS_SHADOWS_ENABLED_BIT) != 0u) {
        shadow = fetch_directional_shadow(index, world, up, view_z, frag);
    }
    return (*light).color.rgb * (shadow * facing);
}

fn lamps(world: vec3<f32>, up: vec3<f32>, frag: vec2<f32>, view_z: f32, ortho: bool) -> vec3<f32> {
    let cluster = view_fragment_cluster_index(frag, view_z, ortho);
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
    let base = in.color.rgb;
    let stand = normalize(in.world_normal);
    let wide = cross(stand, pbr_input.V);
    let crease = clamp(in.uv.x * 3.0, -1.0, 1.0) * FOLD;
    let up = normalize(stand + wide / max(length(wide), 1e-4) * crease);
    let place = place_from(place_map);
    let view_z = dot(vec4<f32>(
        view.view_from_world[0].z,
        view.view_from_world[1].z,
        view.view_from_world[2].z,
        view.view_from_world[3].z
    ), in.world_position);
    var sun = vec3<f32>(0.0);
    for (var i: u32 = 0u; i < lights.n_directional_lights; i = i + 1u) {
        sun += sunlight(i, in.world_position, up, in.position.xy, view_z);
    }
    sun += lamps(in.world_position.xyz, up, in.position.xy, view_z, pbr_input.is_orthographic);
    var sky = lights.ambient_color.rgb;
    if (place.air.z > 0.0) {
        let here = light_of(place, in.world_position.xyz);
        let cloud = cloud_shade(place_map, place, in.world_position.xyz);
        sun += (here.sun * cloud - place.eye_sun.rgb) * saturate(dot(up, place.star.xyz));
        sky += here.sky - place.eye_sky.rgb;
    }
    let facing = max(dot(up, pbr_input.V), 0.0001);
    let soft = EnvBRDFApprox(base, F_AB(1.0, facing));
    let lit = max(view.exposure * (base * sun * (1.0 / PI) + soft * sky), vec3<f32>(0.0));
    var out: FragmentOutput;
    out.color = main_pass_post_lighting_processing(pbr_input, vec4<f32>(lit, 1.0));
    return out;
}
