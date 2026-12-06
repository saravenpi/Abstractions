// The surface of a stone: the grain of its host rock, the veins and specks of its ore in the colour of the
// mineral, the pattern of a crystal face (bands, crossing lines, specks or a milky cloud), its finish from
// `rocks/look.rs`, a fine relief that tilts the normal, and the weathered crust on the faces open to the sky.
//
// A stone mesh carries two attributes per corner: its mark, the number of the mineral plus one (0 on a mesh
// that is no stone), 1 on a face of the mineral itself and 0 on its host rock, and how far the face turns to
// the sky; and the place the noise is read at, in metres in the frame of the stone, so the pattern holds
// still on the stone while the render origin moves. The table of the minerals is the `Stones` block.
//
// The relief tilts the normal by the change of its height to the next pixel, read at the places of the next
// pixels across and down, with the surface gradient of
// https://jcgt.org/published/0009/03/04/ (Mikkelsen, Surface Gradient-Based Bump Mapping Framework).

import bevy_pbr::render::pbr_types::PbrInput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Stones {
    // Linear colour of each mineral in xyz and the number of its grain in w.
    tone: array<vec4<f32>, 24>,
    // Linear colour of its weathered crust in xyz and the share of an open face it covers in w.
    crust: array<vec4<f32>, 24>,
    // Metallic, perceptual roughness and reflectance of a fresh face, and 0.
    finish: array<vec4<f32>, 24>,
}

@if(GROUND_STONE)
@group(constants::MATERIAL_BIND_GROUP) @binding(115) var<uniform> stones: Stones;

const GRAIN_CELL: f32 = 0.05;
const BUMP: f32 = 0.006;
const VEIN_CELL: f32 = 0.6;
const VEIN_WIDTH: f32 = 0.05;
const FLECK_CELL: f32 = 0.03;
const FLECK_SHARE: f32 = 0.12;
const BAND_CELL: f32 = 0.04;
const CRUST_CELL: f32 = 0.25;
const HOST_ROUGH: f32 = 0.9;
const CRUST_ROUGH: f32 = 0.85;
const ORE_MEAN: f32 = 0.08;
const FADE: vec2<f32> = vec2<f32>(40.0, 120.0);
// Width of the milky cloud inside a clear crystal in metres, and how far it whitens the crystal.
const CLOUD_CELL: f32 = 0.15;
const MILK: f32 = 0.3;
// How far the bands of a banded mineral wander, in band spacings.
const BAND_WARP: f32 = 6.0;

struct Stone {
    // The mark of the corner: mineral number plus one, body, open to the sky.
    mark: vec4<f32>,
    // Where the noise is read, and its change to the next pixel across and down.
    at: vec3<f32>,
    at_dx: vec3<f32>,
    at_dy: vec3<f32>,
    // The change of the render position to the next pixel across and down.
    world_dx: vec3<f32>,
    world_dy: vec3<f32>,
}

// Returns the stone of a fragment with `mark` read at `at`, at render position `world`. Call it where every
// pixel runs it: it takes the change to the next pixel.
fn stone_at(mark: vec4<f32>, at: vec3<f32>, world: vec3<f32>) -> Stone {
    var s: Stone;
    s.mark = mark;
    s.at = at;
    s.at_dx = dpdx(at);
    s.at_dy = dpdy(at);
    s.world_dx = dpdx(world);
    s.world_dy = dpdy(world);
    return s;
}

fn hash3(cell: vec3<f32>) -> f32 {
    let c = vec3<i32>(floor(cell));
    var h = (u32(c.x) * 1597334677u) ^ (u32(c.y) * 3812015801u) ^ (u32(c.z) * 2798796415u);
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h & 16777215u) / 16777215.0;
}

// Smooth value noise from 0 to 1 over cells of side one.
fn noise(at: vec3<f32>) -> f32 {
    let i = floor(at);
    let f = fract(at);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash3(i), hash3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash3(i + vec3<f32>(0.0, 1.0, 0.0)), hash3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash3(i + vec3<f32>(0.0, 0.0, 1.0)), hash3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash3(i + vec3<f32>(0.0, 1.0, 1.0)), hash3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

// The grain of the rock at `at`, from 0 to 1: a fine noise over one four times wider.
fn relief(at: vec3<f32>) -> f32 {
    return 0.65 * noise(at / GRAIN_CELL) + 0.35 * noise(at / (4.0 * GRAIN_CELL));
}

// 1 on the middle line of an ore vein, 0 off it.
fn vein(at: vec3<f32>) -> f32 {
    let n = noise(at / VEIN_CELL + vec3<f32>(0.0, 0.4 * noise(at / (0.3 * VEIN_CELL)), 0.0));
    return 1.0 - smoothstep(0.0, VEIN_WIDTH, abs(n - 0.5));
}

// 1 on a speck of ore, 0 off it.
fn fleck(at: vec3<f32>) -> f32 {
    return step(1.0 - FLECK_SHARE, hash3(at / FLECK_CELL));
}

// The value of a banded face at `at`: light and dark growth bands that wander.
fn banded(at: vec3<f32>) -> f32 {
    let x = (at.y + BAND_WARP * BAND_CELL * noise(at / (8.0 * BAND_CELL))) / BAND_CELL;
    return mix(0.62, 1.12, 0.5 + 0.5 * sin(6.2831853 * x));
}

// Returns `colour`, a face of the mineral itself, with the pattern of its grain, `near` its share.
fn patterned(colour: vec3<f32>, grain: f32, at: vec3<f32>, near: f32) -> vec3<f32> {
    var shade = colour;
    switch u32(round(grain)) {
        case 1u: {
            shade = mix(colour, colour * 0.45, fleck(at));
        }
        case 2u: {
            shade = mix(colour, min(colour * 1.35, vec3<f32>(1.0)), vein(at));
        }
        case 3u: {
            shade = colour * banded(at);
        }
        case 4u: {
            shade = mix(colour, vec3<f32>(0.92), MILK * noise(at / CLOUD_CELL));
        }
        default: {}
    }
    return mix(colour, shade, near);
}

// Returns the normal `n` tilted by the relief of `s`, whose height in metres is `h` here and `hx`, `hy` at
// the next pixels across and down.
fn bumped(n: vec3<f32>, s: Stone, h: f32, hx: f32, hy: f32) -> vec3<f32> {
    let r1 = cross(s.world_dy, n);
    let r2 = cross(n, s.world_dx);
    let det = dot(s.world_dx, r1);
    if (abs(det) < 1.0e-12) {
        return n;
    }
    let grad = sign(det) * ((hx - h) * r1 + (hy - h) * r2);
    return normalize(abs(det) * n - grad);
}

// Lays the surface of stone `s` over `input`. A fragment of no stone keeps `input`.
@if(GROUND_STONE)
fn stony(input: PbrInput, s: Stone) -> PbrInput {
    let id = i32(round(s.mark.x * 255.0)) - 1;
    if (id < 0 || id >= 24) {
        return input;
    }
    var out = input;
    let tone = stones.tone[id];
    let crust = stones.crust[id];
    let finish = stones.finish[id];
    let body = step(0.5, s.mark.y);
    let near = 1.0 - smoothstep(FADE.x, FADE.y, distance(input.world_position.xyz, view.world_position));
    let h = relief(s.at);
    var colour = input.material.base_color.rgb * mix(1.0, 0.85 + 0.3 * h, near);
    var metal = finish.x * body;
    var rough = mix(HOST_ROUGH, finish.y, body);
    if (body > 0.5) {
        colour = patterned(colour, tone.w, s.at, near);
    } else {
        let ore = mix(ORE_MEAN, max(vein(s.at), fleck(s.at)), near);
        colour = mix(colour, tone.rgb, ore);
        metal = finish.x * ore;
        rough = mix(rough, finish.y, ore);
    }
    let weathered = crust.w * s.mark.z * smoothstep(0.4, 0.6, noise(s.at / CRUST_CELL));
    out.material.base_color = vec4<f32>(mix(colour, crust.rgb, weathered), input.material.base_color.a);
    out.material.metallic = metal * (1.0 - weathered);
    out.material.perceptual_roughness = mix(rough, CRUST_ROUGH, weathered);
    out.material.reflectance = vec3<f32>(mix(finish.z, 0.5, weathered));
    let depth = BUMP * near;
    let hx = relief(s.at + s.at_dx);
    let hy = relief(s.at + s.at_dy);
    out.N = bumped(input.N, s, h * depth, hx * depth, hy * depth);
    return out;
}
