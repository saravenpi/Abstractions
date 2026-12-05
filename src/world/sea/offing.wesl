// The open sea: the one look of deep water, shared by the near sea and by the flat sea of every terrain
// mesh. The near sea adds its waves, its shallows, its foam and its glints to it close to the camera and
// is this look alone where it hands over, and the ground shader draws the flat sea of a terrain mesh with
// the same function from the same numbers, so both sides of the seam are one colour from every height and
// at every hour. `offing.rs` holds the same formulas on the CPU and writes the numbers.

import bevy_pbr::render::mesh_view_bindings::view;
import package::render::daylight::{Place, altitude_at, height_at, sky_gain};

struct Offing {
    // Linear sky colour straight up.
    zenith: vec4<f32>,
    // Linear sky colour at the horizon in xyz, and in w the share of the sky the liquid mirrors.
    horizon: vec4<f32>,
    // Linear colour of the deep liquid in xyz, and in w the light it gives off by itself.
    deep: vec4<f32>,
    // Linear colour of the star in xyz, and in w how much of the day the camera has.
    sun: vec4<f32>,
    // Texture coordinates of the texel of the flat sea in the colour lookup in xy, and in z 1 where a
    // sea shows.
    key: vec4<f32>,
}

const OFFING_AT: i32 = 14;
const OFFING_F0: f32 = 0.02;
const OFFING_DAY_EDGE: vec2<f32> = vec2<f32>(-0.1, 0.3);
const OFFING_NIGHT: vec3<f32> = vec3<f32>(0.07, 0.10, 0.22);
const OFFING_SUN_TINT: f32 = 0.4;
const OFFING_KEY_REACH: vec2<f32> = vec2<f32>(0.00024414062, 0.0078125);
const OFFING_SUNK: f32 = -0.5;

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

fn offing_light(offing: Offing, day: f32) -> vec3<f32> {
    let lit = mix(OFFING_NIGHT, mix(vec3<f32>(1.0), offing.sun.rgb, OFFING_SUN_TINT), day);
    return lit + vec3<f32>(offing.deep.w);
}

fn offing_day(offing: Offing, place: Place, world: vec3<f32>) -> vec2<f32> {
    if (place.air.z <= 0.0) {
        return vec2<f32>(offing.sun.w, 1.0);
    }
    let here = height_at(place, world).x;
    let eye = height_at(place, view.world_position).x;
    let moved = smoothstep(OFFING_DAY_EDGE.x, OFFING_DAY_EDGE.y, here)
        - smoothstep(OFFING_DAY_EDGE.x, OFFING_DAY_EDGE.y, eye);
    return vec2<f32>(saturate(offing.sun.w + moved), sky_gain(place, world, view.world_position));
}

fn open_sea(offing: Offing, place: Place, world: vec3<f32>, up: vec3<f32>, v: vec3<f32>) -> vec3<f32> {
    let time = offing_day(offing, place, world);
    let ndv = saturate(dot(up, v));
    let body = offing.deep.rgb * offing_light(offing, time.x);
    let sky = offing_sky(offing, ndv) * time.y;
    return mix(body, sky, offing_fresnel(offing, ndv));
}
