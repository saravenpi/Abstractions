// The sea seen from any distance: one colour model of water over its bed, shared by the near sea and by
// the sea the terrain paints over its ground from afar. Light crosses the water by Beer-Lambert, channel
// by channel, so shallow water shows its bed tinted and deep water is its own colour; the surface mirrors
// the sky by Schlick's Fresnel; the waterline fades in over the first centimetres and the shore above it
// is wet and darker. `absorb.rs` and `offing.rs` hold the same formulas on the CPU and write the numbers.

import bevy_pbr::render::mesh_view_bindings::view;
import package::render::daylight::{Place, air, altitude_at, height_at, light_at, sky_gain};

struct Offing {
    // Linear sky colour straight up.
    zenith: vec4<f32>,
    // Linear sky colour at the horizon in xyz, and in w the share of the sky the liquid mirrors.
    horizon: vec4<f32>,
    // Linear colour of the deep liquid in xyz, and in w the light it gives off by itself.
    deep: vec4<f32>,
    // Linear colour of the star in xyz, and in w how much of the day the camera has.
    sun: vec4<f32>,
    // Texture coordinates of the texel of the flat sea in the colour lookup in xy, in z 1 where a sea
    // shows, and in w the least opacity of the liquid, 1 where it covers its bed.
    key: vec4<f32>,
    // Linear colour a thin layer of the liquid scatters back in xyz.
    shallow: vec4<f32>,
}

const OFFING_AT: i32 = 15;
const OFFING_F0: f32 = 0.02;
const OFFING_DAY_EDGE: vec2<f32> = vec2<f32>(-0.1, 0.3);
const OFFING_NIGHT: vec3<f32> = vec3<f32>(0.005, 0.008, 0.018);
const OFFING_SUN_TINT: f32 = 0.4;
const OFFING_KEY_REACH: vec2<f32> = vec2<f32>(0.00024414062, 0.0078125);
const OFFING_SUNK: f32 = -0.5;
const OFFING_EXTINCTION: vec3<f32> = vec3<f32>(0.4, 0.17, 0.16);
const OFFING_IOR: f32 = 1.333;
const OFFING_SCATTER_RATE: f32 = 0.5;
const OFFING_EDGE: f32 = 0.08;
const OFFING_WET_HEIGHT: f32 = 0.4;
const OFFING_WET_FLOOR: f32 = 1.5;
const OFFING_WET_DARK: f32 = 0.55;
const OFFING_HANDOVER: f32 = 1550.0;
const OFFING_PAINT_START: f32 = 0.75;
const OFFING_HAND_SOFT: f32 = 0.83;

fn offing_key(map: texture_2d<f32>) -> vec4<f32> {
    return textureLoad(map, vec2<i32>(OFFING_AT + 4, 0), 0);
}

fn offing_from(map: texture_2d<f32>) -> Offing {
    var offing: Offing;
    offing.zenith = textureLoad(map, vec2<i32>(OFFING_AT, 0), 0);
    offing.horizon = textureLoad(map, vec2<i32>(OFFING_AT + 1, 0), 0);
    offing.deep = textureLoad(map, vec2<i32>(OFFING_AT + 2, 0), 0);
    offing.sun = textureLoad(map, vec2<i32>(OFFING_AT + 3, 0), 0);
    offing.key = offing_key(map);
    offing.shallow = textureLoad(map, vec2<i32>(OFFING_AT + 5, 0), 0);
    return offing;
}

fn is_offing(key: vec4<f32>, place: Place, uv: vec2<f32>, world: vec3<f32>) -> bool {
    if (key.z <= 0.0 || place.air.z <= 0.0) {
        return false;
    }
    let off = abs(uv - key.xy);
    if (off.x > OFFING_KEY_REACH.x || off.y > OFFING_KEY_REACH.y) {
        return false;
    }
    return altitude_at(place, world) < OFFING_SUNK;
}

fn offing_sky(offing: Offing, rise: f32) -> vec3<f32> {
    return mix(offing.horizon.rgb, offing.zenith.rgb, pow(clamp(rise, 0.0, 1.0), 0.5));
}

fn offing_fresnel(offing: Offing, ndv: f32) -> f32 {
    return (OFFING_F0 + (1.0 - OFFING_F0) * pow(1.0 - ndv, 5.0)) * offing.horizon.w;
}

fn offing_lit(offing: Offing, day: f32) -> vec3<f32> {
    return mix(OFFING_NIGHT, mix(vec3<f32>(1.0), offing.sun.rgb, OFFING_SUN_TINT), day);
}

fn offing_light(offing: Offing, day: f32) -> vec3<f32> {
    return offing_lit(offing, day) + vec3<f32>(offing.deep.w);
}

fn offing_day(offing: Offing, place: Place, world: vec3<f32>) -> vec2<f32> {
    if (place.air.z <= 0.0) {
        return vec2<f32>(offing.sun.w, 1.0);
    }
    let here = height_at(place, world).x;
    return vec2<f32>(
        smoothstep(OFFING_DAY_EDGE.x, OFFING_DAY_EDGE.y, here),
        sky_gain(place, world, view.world_position),
    );
}

// Metres the light crosses in water `depth` metres deep seen at the cosine `ndv` from the vertical: down
// from the sky to the bed, and back up along the view bent by refraction.
fn offing_path(depth: f32, ndv: f32) -> f32 {
    let bent = (1.0 - ndv * ndv) / (OFFING_IOR * OFFING_IOR);
    let down = max(sqrt(max(1.0 - bent, 0.0)), 0.5);
    return max(depth, 0.0) * (1.0 + 1.0 / down);
}

// Share of the light of the bed that crosses `path` metres of the liquid, per channel.
fn offing_through(offing: Offing, path: f32) -> vec3<f32> {
    return exp(-OFFING_EXTINCTION * path) * (1.0 - offing.key.w);
}

// Colour the liquid scatters back along `path` metres, unlit.
fn offing_scatter(offing: Offing, path: f32) -> vec3<f32> {
    return mix(offing.shallow.rgb, offing.deep.rgb, 1.0 - exp(-OFFING_SCATTER_RATE * path));
}

// How much of the water shows at `depth` metres when the depth changes by `width` across a pixel: none at
// the waterline, all of it a few centimetres, or one pixel, further out.
fn offing_edge(depth: f32, width: f32) -> f32 {
    return smoothstep(0.0, max(OFFING_EDGE, width), depth);
}

fn sea_over(offing: Offing, place: Place, world: vec3<f32>, up: vec3<f32>, v: vec3<f32>, bed: vec3<f32>, depth: f32) -> vec3<f32> {
    let time = offing_day(offing, place, world);
    let ndv = saturate(dot(up, v));
    let path = offing_path(depth, ndv);
    let through = offing_through(offing, path);
    let body = bed * through + offing_scatter(offing, path) * offing_light(offing, time.x) * (1.0 - through);
    let eye_air = select(1.0, air(place.eye.w, place.air.x) * place.colour.w, place.air.z > 0.0);
    let space_sky = light_at(place, height_at(place, world).x, 0.0).sky * view.exposure;
    let sky = mix(space_sky, offing_sky(offing, ndv) * time.y, eye_air);
    return mix(body, sky, offing_fresnel(offing, ndv));
}

fn open_sea(offing: Offing, place: Place, world: vec3<f32>, up: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    let time = offing_day(offing, place, world);
    let ndv = saturate(dot(up, v));
    let body = offing.deep.rgb * offing_light(offing, time.x);
    let eye_air = select(1.0, air(place.eye.w, place.air.x) * place.colour.w, place.air.z > 0.0);
    let space_sky = light_at(place, height_at(place, world).x, 0.0).sky * view.exposure;
    let sky = mix(space_sky, offing_sky(offing, ndv) * time.y, eye_air);
    return mix(body, sky, offing_fresnel(offing, ndv));
}

// How wet the ground `altitude` metres above sea level is: all of it under the sea, none above the swash.
fn offing_wet(altitude: f32) -> f32 {
    let shore = 1.0 - smoothstep(0.0, OFFING_WET_HEIGHT, altitude);
    return shore * smoothstep(-OFFING_WET_FLOOR - 0.5, -OFFING_WET_FLOOR, altitude);
}

// The ground of a terrain mesh lit `lit`, with its wet shore darker and, past where the near sea fades
// out, the sea painted over it from its height: `altitude` holds the metres above sea level and how much
// they change across the pixel. The zero of the interpolated height is the coast, anti-aliased by that
// change, so the coast follows the ground through every triangle instead of stepping along their edges.
fn coast(offing: Offing, place: Place, world: vec3<f32>, v: vec3<f32>, lit: vec3<f32>, altitude: vec2<f32>) -> vec3<f32> {
    if (offing.key.z <= 0.0 || place.air.z <= 0.0) {
        return lit;
    }
    let bed = lit * mix(1.0, OFFING_WET_DARK, offing_wet(altitude.x));
    let dist = length(view.world_position - world);
    let far = smoothstep(OFFING_HANDOVER * OFFING_PAINT_START, OFFING_HANDOVER * OFFING_HAND_SOFT, dist);
    let depth = max(-altitude.x, 0.0);
    let cover = far * offing_edge(depth, altitude.y);
    if (cover <= 0.0) {
        return bed;
    }
    let up = normalize(world - place.centre.xyz);
    return mix(bed, sea_over(offing, place, world, up, v, bed, depth), cover);
}
