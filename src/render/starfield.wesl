import bevy_pbr::render::forward_io::{UncompressedVertex, Vertex, decompress_vertex};
import bevy_pbr::render::mesh_functions;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import package::render::common::{glow_halo, hash, hash31};

struct Stars {
    params: vec4<f32>,
    heading: vec4<f32>,
    drift: vec4<f32>,
    flow: vec4<f32>,
    dome: vec4<f32>,
    base: vec4<f32>,
    sun: vec4<f32>,
    twinkle: vec4<f32>,
}

struct StarVertex {
    @builtin(position) position: vec4<f32>,
    @location(0) spot: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) half: f32,
    @location(3) knee: f32,
}

struct Seen {
    dir: vec3<f32>,
    along: vec3<f32>,
    factor: f32,
    turn: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> stars: Stars;

const LOG10: f32 = 2.302585;
const BEAM: f32 = 1.5;
const BEAM_LEAST: f32 = 0.08;
const BEAM_MOST: f32 = 3.0;
const SHIFT_SPAN: f32 = 2.0;
const BLUE: vec3<f32> = vec3<f32>(0.8, 0.92, 1.25);
const RED: vec3<f32> = vec3<f32>(1.2, 0.8, 0.55);
const FOUR_OVER_PI: f32 = 1.2732395;
const TAU: f32 = 6.2831853;
const DUST: f32 = -100.0;
const MOTES: u32 = 160u;
const DEPTH_AHEAD: f32 = 8.0;
const DEPTH_BEHIND: f32 = -2.0;
const TUBE_NEAR: f32 = 0.12;
const TUBE_FAR: f32 = 1.0;
const FADE_IN: f32 = 0.2;
const FADE_OUT: f32 = 0.85;
const EXPOSURE: f32 = 0.041666668;
const GRAIN: f32 = 0.002;
const GRAIN_ASPECT: f32 = 4.0;
const GRAIN_REACH: f32 = 0.02;
const GRAIN_LIGHT: f32 = 0.08;
const GRAIN_PACE: f32 = 0.01;
const STREAK_MOST: f32 = 0.25;
const SIGHT: f32 = 40.0;
const SIGHT_FADE: f32 = 2.5;
const DAY_FLUX: f32 = 1.0;
const SKY_DAY: f32 = 0.3;
const SKY_SPAN: f32 = 3.0;
const SKY_LEAST: f32 = 0.0001;
const LUMA: vec3<f32> = vec3<f32>(0.2126, 0.7152, 0.0722);
const HEART: f32 = 5.0;
const HALO: f32 = 0.3;
const WHITEN: f32 = 0.85;
const TWINKLE_RATE: vec2<f32> = vec2<f32>(1.3, 2.9);
const TWINKLE_LOW: f32 = 0.2;
const TWINKLE_MOST: f32 = 0.9;
const SPIKE_REACH: f32 = 6.0;
const SPIKE_SHARP: f32 = 40.0;
const SPIKE_GAIN: f32 = 0.35;
const CORE_RADIUS: f32 = 0.0035;
const HALO_GAIN: f32 = 4.0;
const HALO_MOST: f32 = 8.0;
const STAR_UNIT: f32 = 2.0;
const GAIN_FLOOR: f32 = 0.5;
const GAIN_CEIL: f32 = 3.5;
const SUN_TOP: f32 = 2.0;
const SUN_SLOPE: f32 = 0.06;
const WING: f32 = 0.12;

fn halo(dir: vec3<f32>) -> f32 {
    return glow_halo(dir, stars.sun.xyz, stars.sun.w);
}

fn outshone(light: f32, glow: f32) -> f32 {
    return clamp(1.0 - max(glow, 0.0) / max(light, 0.000001), 0.0, 1.0);
}

fn lit_by_night(flux: f32, dir: vec3<f32>) -> f32 {
    let height = clamp(dot(dir, stars.dome.xyz), 0.0, 1.0);
    let sky = mix(stars.base.x, stars.dome.w, sqrt(height));
    let hide = min(DAY_FLUX + SKY_SPAN * log(max(sky, SKY_LEAST) / SKY_DAY) / LOG10, DAY_FLUX);
    return smoothstep(hide, hide + 1.0, flux);
}

fn shine(flux: f32) -> vec2<f32> {
    let lin = pow(10.0, flux);
    let spread = clamp(1.0 + HALO_GAIN * sqrt(lin), 1.0, HALO_MOST);
    return vec2<f32>(CORE_RADIUS * spread, clamp(STAR_UNIT * lin, GAIN_FLOOR, GAIN_CEIL));
}

fn excess(flux: f32) -> f32 {
    return pow(10.0, SUN_SLOPE * max(flux - SUN_TOP, 0.0));
}

fn tint(factor: f32) -> vec3<f32> {
    let shift = clamp(log2(max(factor, 0.000001)) / SHIFT_SPAN, -1.0, 1.0);
    let toward = mix(RED, BLUE, step(0.0, shift));
    return mix(vec3<f32>(1.0), toward, abs(shift));
}

fn aside(axis: vec3<f32>) -> vec3<f32> {
    let pick = mix(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), step(0.9, abs(axis.y)));
    return normalize(cross(axis, pick));
}

fn see(dir: vec3<f32>) -> Seen {
    let axis = stars.heading.xyz;
    let beta = stars.heading.w;
    let cos_true = dot(dir, axis);
    let radial = dir - axis * cos_true;
    let sin_true = length(radial);
    let outward = select(aside(axis), radial / max(sin_true, 0.000001), sin_true > 0.0001);
    let lorentz = sqrt(max(1.0 - beta * beta, 0.000001));
    let cos_seen = clamp((cos_true + beta) / (1.0 + beta * cos_true), -1.0, 1.0);
    let sin_seen = sin_true * lorentz / (1.0 + beta * cos_true);
    var seen: Seen;
    seen.dir = axis * cos_seen + outward * sin_seen;
    seen.along = outward * cos_seen - axis * sin_seen;
    seen.factor = (1.0 + beta * cos_true) / lorentz;
    seen.turn = sin_true;
    return seen;
}

fn twinkle(dir: vec3<f32>, seed: f32) -> f32 {
    let mass = 1.0 / max(dot(dir, stars.dome.xyz), TWINKLE_LOW);
    let amp = min(stars.twinkle.y * mass, TWINKLE_MOST);
    let wave = sin(TAU * (TWINKLE_RATE.x * stars.twinkle.x + seed))
        + sin(TAU * (TWINKLE_RATE.y * stars.twinkle.x + 0.61 * seed));
    return 1.0 + 0.5 * amp * wave;
}

fn spike(spot: vec2<f32>) -> f32 {
    let row = exp(-abs(spot.x) * SPIKE_REACH - abs(spot.y) * SPIKE_SHARP);
    let column = exp(-abs(spot.y) * SPIKE_REACH - abs(spot.x) * SPIKE_SHARP);
    return row + column;
}

fn window(t: f32) -> f32 {
    let rise = smoothstep(0.0, 1.0, t / FADE_IN);
    let fall = smoothstep(0.0, 1.0, (1.0 - t) / (1.0 - FADE_OUT));
    return rise * fall;
}

fn beamed(factor: f32, half: f32) -> vec3<f32> {
    let beam = clamp(pow(factor, BEAM), BEAM_LEAST, BEAM_MOST);
    return tint(factor) * (beam / (1.0 + half * FOUR_OVER_PI));
}

fn emit(seen: Seen, corner: vec2<f32>, size: f32, reach: f32, light: vec4<f32>) -> StarVertex {
    var out: StarVertex;
    let half = reach / size;
    let across = cross(seen.dir, seen.along);
    let place = seen.dir + across * (corner.x * size) + seen.along * (corner.y * (size + reach));
    out.position = vec4<f32>(place, 1.0);
    out.spot = vec2<f32>(corner.x, corner.y * (1.0 + half));
    out.color = light;
    out.half = half;
    out.knee = 1.0;
    return out;
}

fn placed(out: StarVertex, world_from_local: mat4x4<f32>) -> StarVertex {
    var moved = out;
    let shell = length(world_from_local[0].xyz);
    let clip = position_world_to_clip(world_from_local[3].xyz + out.position.xyz * shell);
    moved.position = vec4<f32>(clip.x, clip.y, 0.0, clip.w);
    return moved;
}

fn star(vertex: UncompressedVertex, world_from_local: mat4x4<f32>, corner: vec2<f32>) -> StarVertex {
    let built = -vertex.normal;
    let range = max(vertex.uv_b.x, 0.0001);
    let far = built * range - stars.drift.xyz;
    let now = max(length(far), 0.0001);
    let was = shine(vertex.uv_b.y);
    let flux = vertex.uv_b.y - 2.0 * log(now / range) / LOG10;
    let lit = shine(flux);
    let sized = vec2<f32>(lit.x, lit.y / was.y * excess(flux) / excess(vertex.uv_b.y));

    let seen = see(normalize((world_from_local * vec4<f32>(far / now, 0.0)).xyz));
    let flick = twinkle(seen.dir, hash31(floor(built * 4096.0)));
    let size = sized.x;
    let reach = min(0.5 * stars.params.y * seen.turn / (now * seen.factor), STREAK_MOST);
    let near = 1.0 - smoothstep(SIGHT - SIGHT_FADE, SIGHT, now);
    let share = stars.params.z * near;
    let day = smoothstep(DAY_FLUX, DAY_FLUX + 1.0, flux);
    let sky = max(day, lit_by_night(flux, seen.dir));
    let light = vertex.color.rgb * (sized.y * sky * share * flick) * beamed(seen.factor, reach / CORE_RADIUS);
    let kept = outshone(dot(light, LUMA), halo(seen.dir));
    var out = emit(seen, corner, size, reach, vec4<f32>(light * kept, vertex.color.a));
    out.knee = CORE_RADIUS / size;
    return out;
}

fn dust(vertex: UncompressedVertex, corner: vec2<f32>) -> StarVertex {
    let axis = stars.heading.xyz;
    let index = u32(vertex.uv_b.x);
    let run = hash(index * 4u) + stars.flow.x;
    let lap = u32(i32(floor(run)) & 1023);
    let key = (index + MOTES * (lap + 1u)) * 4u;
    let t = fract(run);
    let reach = mix(TUBE_NEAR * TUBE_NEAR, TUBE_FAR * TUBE_FAR, hash(key + 1u));
    let turn = TAU * hash(key + 2u);
    let side = aside(axis);
    let across = (side * cos(turn) + cross(axis, side) * sin(turn)) * sqrt(reach);
    let offset = axis * mix(DEPTH_AHEAD, DEPTH_BEHIND, t) + across;
    let thin = clamp((stars.flow.z * 1.5 - hash(key + 3u)) * 2.0, 0.0, 1.0);
    let light = window(t) * thin / (1.0 + dot(offset, offset));

    let speed = stars.flow.y * (DEPTH_AHEAD - DEPTH_BEHIND);
    let before = see(normalize(offset + axis * (speed * EXPOSURE)));
    let now = see(normalize(offset));
    let swept = now.dir - before.dir;
    let span = length(swept);
    var seen = now;
    seen.dir = normalize(before.dir + now.dir);
    seen.along = select(now.along, swept / max(span, 0.000001), span > 0.000001);
    let half = clamp(0.5 * span, GRAIN * GRAIN_ASPECT, GRAIN_REACH);
    let moving = smoothstep(0.0, GRAIN_PACE, span);
    let grey = GRAIN_LIGHT * light * moving * stars.params.x * stars.params.z;
    return emit(seen, corner, GRAIN, half, vec4<f32>(vec3<f32>(grey), vertex.color.a));
}

@vertex
fn vertex(vertex_in: Vertex) -> StarVertex {
    let vertex = decompress_vertex(vertex_in, vertex_in.instance_index);
    let world_from_local = mesh_functions::get_world_from_local(vertex_in.instance_index);
    let corner = vertex.uv * 2.0 - vec2<f32>(1.0, 1.0);
    if (vertex.uv_b.y < DUST * 0.5) {
        return placed(dust(vertex, corner), world_from_local);
    }
    return placed(star(vertex, world_from_local, corner), world_from_local);
}

@fragment
fn fragment(in: StarVertex) -> @location(0) vec4<f32> {
    let q = vec2<f32>(in.spot.x, max(abs(in.spot.y) - in.half, 0.0)) / in.knee;
    let core = clamp(1.0 - dot(q, q), 0.0, 1.0);
    let wide = pow(core, in.color.a);
    let heart = pow(core, in.color.a * HEART);
    let tone = mix(in.color.rgb, vec3<f32>(dot(in.color.rgb, LUMA)), WHITEN * heart);
    let glint = SPIKE_GAIN * spike(in.spot / in.knee);
    let wing = WING * pow(1.0 + dot(q, q), -1.5);
    return vec4<f32>(tone * (mix(heart, wide, HALO) + glint + wing), 0.0);
}
