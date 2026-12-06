// The ground materials of a terrain mesh: photographed rock, cliff, soil, sand, grass ground, snow, scree and
// wet beach, laid by the shares the strata give each vertex and drawn around the colour of the place.
//
// Each material is read from three sides in the frame of the planet, so the pattern holds still on the
// ground while the render origin moves and turns, and a cliff is as sharp as a plain. The frame comes from
// `frame_map`: the turn from render axes to planet axes and the render origin in the planet frame, wrapped by
// the period of `kinds`, which is a whole number of repeats of every map and every noise. Each side is read
// twice, at two offsets a slow noise picks, and the two cross-fade where the noise turns (method 3 of
// https://iquilezles.org/articles/texturerepetition/), so no repeat lines up. The three sides cross over by
// the height of the texture, as do the two materials a texel shows, so sand settles between stones and no
// side or material shows through another as a ghost.
//
// A material is drawn as its detail: the texel over the mean of the material, times the colour the mesh
// carries. The mean of the detail is one, so the place keeps the colour the far ground and the ball show.
// Near, the repeat is the one of `kinds`; past the first reach it gives way to a repeat eight times wider;
// past the second the detail fades and the ground keeps its colour alone, which is where the mipmaps end in
// the mean anyway.

import bevy_pbr::render::pbr_types::PbrInput;
import bevy_pbr::render::mesh_view_bindings::view;

struct Kinds {
    // Mean linear colour of each material in xyz, and the side of its near repeat in metres in w.
    means: array<vec4<f32>, 8>,
    // Where the near scale starts and ends giving way to the far one, and where the detail starts and ends
    // fading to the plain colour, in metres from the camera.
    reach: vec4<f32>,
    // Period of the wrapped planet frame in metres, the factor from the near to the far repeat, and 1 once
    // the textures are bound.
    shape: vec4<f32>,
}

@if(GROUND_STRATA)
@group(constants::MATERIAL_BIND_GROUP) @binding(110) var albedo_array: texture_2d_array<f32>;
@if(GROUND_STRATA)
@group(constants::MATERIAL_BIND_GROUP) @binding(111) var ground_sampler: sampler;
@if(GROUND_STRATA)
@group(constants::MATERIAL_BIND_GROUP) @binding(112) var pack_array: texture_2d_array<f32>;
@if(GROUND_STRATA)
@group(constants::MATERIAL_BIND_GROUP) @binding(113) var frame_map: texture_2d<f32>;
@if(GROUND_STRATA)
@group(constants::MATERIAL_BIND_GROUP) @binding(114) var<uniform> kinds: Kinds;

// Power on the normal that sets how fast one side gives way to the next, the least share of a side that is
// read at all, and how far the height of the texture moves the crossing of two sides, in shares.
const SIDE_SHARP: f32 = 4.0;
const SIDE_LEAST: f32 = 0.02;
const SIDE_HEIGHT: f32 = 0.3;
const SIDE_DEPTH: f32 = 0.1;
// How far the height of the texture moves the crossing of two materials, and over what depth they mix.
const KIND_HEIGHT: f32 = 1.0;
const KIND_DEPTH: f32 = 0.2;
// Noise cells per repeat of the offsets that break the repeat, and the noise steps between offsets.
const VARY_CELLS: f32 = 0.5;
const VARY_STEPS: f32 = 8.0;
// Width in metres of the slow variation of the value of the ground, and the share of value it moves.
const MASS_CELL: f32 = 64.0;
const MASS_SHARE: f32 = 0.06;
// Steepness, one less the cosine of the slope, over which bare rock turns from a slab to a cliff face.
const CLIFF: vec2<f32> = vec2<f32>(0.35, 0.6);
// Share of green in the colour of the place over which open ground turns from soil to grass ground.
const GREEN: vec2<f32> = vec2<f32>(0.38, 0.46);
// Most the detail may raise a channel over its mean, and the share of light a hollow of the texture loses.
const DETAIL_MOST: f32 = 3.0;
const HOLLOW: f32 = 0.35;
// Least perceptual roughness of dry ground: `MATTE` of `ground/tune.rs`.
const GROUND_MATTE: f32 = 0.8;

struct Probe {
    // Position in the planet frame, wrapped by the period, and its change to the next pixel across and down.
    q: vec3<f32>,
    dx: vec3<f32>,
    dy: vec3<f32>,
    // Normal of the mesh in planet axes, the share of each side, and which way the normal faces each axis.
    n: vec3<f32>,
    sides: vec3<f32>,
    signs: vec3<f32>,
    // The turn from render axes to planet axes, and 1 where the textures and the frame can be read.
    to_frame: mat3x3<f32>,
    live: f32,
}

struct Pair {
    albedo: vec3<f32>,
    pack: vec4<f32>,
}

struct Texel {
    // Detail of the colour, the texel over the mean of its material, per channel.
    detail: vec3<f32>,
    // Normal in planet axes, roughness and height from 0 to 1.
    normal: vec3<f32>,
    rough: f32,
    height: f32,
}

fn hash(cell: vec2<f32>, period: f32) -> f32 {
    let wrapped = cell - period * floor(cell / period);
    var h = (u32(wrapped.x) * 1597334677u) ^ (u32(wrapped.y) * 3812015801u);
    h = (h ^ (h >> 16u)) * 2246822519u;
    h = (h ^ (h >> 13u)) * 3266489917u;
    h = h ^ (h >> 16u);
    return f32(h & 16777215u) / 16777215.0;
}

// Smooth value noise from 0 to 1 over cells of side one, repeating every `period` cells.
fn lattice(at: vec2<f32>, period: f32) -> f32 {
    let i = floor(at);
    let f = fract(at);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash(i, period);
    let b = hash(i + vec2<f32>(1.0, 0.0), period);
    let c = hash(i + vec2<f32>(0.0, 1.0), period);
    let d = hash(i + vec2<f32>(1.0, 1.0), period);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

// The sign the first texture axis of side `axis` takes for a normal facing that axis on side `side`, so
// every side reads the texture the right way round.
fn flip(axis: u32, side: f32) -> f32 {
    return select(side, -side, axis == 2u);
}

// The texture coordinates of `v` on the side of `axis`, its first axis turned by `turn`.
fn plane(v: vec3<f32>, axis: u32, turn: f32) -> vec2<f32> {
    switch axis {
        case 0u: {
            return vec2<f32>(v.z * turn, v.y);
        }
        case 1u: {
            return vec2<f32>(v.x * turn, v.z);
        }
        default: {
            return vec2<f32>(v.x * turn, v.y);
        }
    }
}

// The normal of a texel of the side of `axis` in planet axes, laid over the normal `n` of the mesh: the
// whiteout blend of https://bgolus.medium.com/normal-mapping-for-a-triplanar-shader-10bf39dca05a.
fn lift(packed: vec2<f32>, n: vec3<f32>, axis: u32, turn: f32) -> vec3<f32> {
    let xy = packed * 2.0 - 1.0;
    let t = vec3<f32>(xy.x * turn, xy.y, sqrt(max(1.0 - dot(xy, xy), 0.0)));
    switch axis {
        case 0u: {
            return vec3<f32>(t.z * n.x, t.y + n.y, t.x + n.z);
        }
        case 1u: {
            return vec3<f32>(t.x + n.x, t.z * n.y, t.y + n.z);
        }
        default: {
            return vec3<f32>(t.x + n.x, t.y + n.y, t.z * n.z);
        }
    }
}

fn frame_texel(i: i32) -> vec4<f32> {
    return textureLoad(frame_map, vec2<i32>(i, 0), 0);
}

// Returns where the fragment at render position `world` with the mesh normal `normal` lies in the planet
// frame. Call it where every pixel runs it: it takes the change to the next pixel.
fn probe_at(world: vec3<f32>, normal: vec3<f32>) -> Probe {
    let origin = frame_texel(3);
    var p: Probe;
    p.to_frame = mat3x3<f32>(frame_texel(0).xyz, frame_texel(1).xyz, frame_texel(2).xyz);
    p.q = p.to_frame * world + origin.xyz;
    p.dx = dpdx(p.q);
    p.dy = dpdy(p.q);
    p.n = normalize(p.to_frame * normal + vec3<f32>(0.0, 0.0, 1.0e-6));
    let w = pow(abs(p.n), vec3<f32>(SIDE_SHARP));
    p.sides = w / max(w.x + w.y + w.z, 1.0e-5);
    p.signs = select(vec3<f32>(-1.0), vec3<f32>(1.0), p.n >= vec3<f32>(0.0));
    p.live = origin.w * kinds.shape.z;
    return p;
}

fn fetch(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, layer: i32) -> Pair {
    var pair: Pair;
    pair.albedo = textureSampleGrad(albedo_array, ground_sampler, uv, layer, dx, dy).rgb;
    pair.pack = textureSampleGrad(pack_array, ground_sampler, uv, layer, dx, dy);
    return pair;
}

// Reads layer `layer` at `uv`, in repeats, with no repeat lining up: two reads at offsets a slow noise of
// `period` repeats picks, cross-faded where the noise steps.
fn untiled(uv: vec2<f32>, dx: vec2<f32>, dy: vec2<f32>, layer: i32, period: f32) -> Pair {
    let turnover = lattice(uv * VARY_CELLS, period * VARY_CELLS) * VARY_STEPS;
    let low = floor(turnover);
    let a = fetch(uv + sin(vec2<f32>(3.0, 7.0) * low), dx, dy, layer);
    let b = fetch(uv + sin(vec2<f32>(3.0, 7.0) * (low + 1.0)), dx, dy, layer);
    let t = smoothstep(0.2, 0.8, fract(turnover) - 0.1 * dot(a.albedo - b.albedo, vec3<f32>(1.0)));
    var pair: Pair;
    pair.albedo = mix(a.albedo, b.albedo, t);
    pair.pack = mix(a.pack, b.pack, t);
    return pair;
}

// Reads material `layer` from the three sides at a repeat of `tile` metres, the sides crossing by height.
fn projected(p: Probe, layer: i32, tile: f32) -> Texel {
    var pairs: array<Pair, 3>;
    var rise = vec3<f32>(-1.0e9);
    for (var axis = 0u; axis < 3u; axis++) {
        let turn = flip(axis, p.signs[axis]);
        if (p.sides[axis] > SIDE_LEAST) {
            let at = plane(p.q, axis, turn) / tile;
            let dx = plane(p.dx, axis, turn) / tile;
            let dy = plane(p.dy, axis, turn) / tile;
            pairs[axis] = untiled(at, dx, dy, layer, kinds.shape.x / tile);
            rise[axis] = p.sides[axis] + pairs[axis].pack.a * SIDE_HEIGHT;
        }
    }
    let w = max(rise - vec3<f32>(max(rise.x, max(rise.y, rise.z)) - SIDE_DEPTH), vec3<f32>(0.0));
    let share = w / max(w.x + w.y + w.z, 1.0e-5);
    let mean = max(kinds.means[layer].rgb, vec3<f32>(0.002));
    var texel: Texel;
    for (var axis = 0u; axis < 3u; axis++) {
        let pair = pairs[axis];
        let turn = flip(axis, p.signs[axis]);
        texel.detail += pair.albedo / mean * share[axis];
        texel.normal += lift(pair.pack.xy, p.n, axis, turn) * share[axis];
        texel.rough += pair.pack.b * share[axis];
        texel.height += pair.pack.a * share[axis];
    }
    return texel;
}

fn mixed(a: Texel, b: Texel, t: f32) -> Texel {
    var out: Texel;
    out.detail = mix(a.detail, b.detail, t);
    out.normal = mix(a.normal, b.normal, t);
    out.rough = mix(a.rough, b.rough, t);
    out.height = mix(a.height, b.height, t);
    return out;
}

// Reads material `layer` at the near repeat, the far one or both, `far` being the share of the far one.
fn material(p: Probe, layer: i32, far: f32) -> Texel {
    let tile = kinds.means[layer].w;
    var near: Texel;
    var wide: Texel;
    if (far < 1.0) {
        near = projected(p, layer, tile);
    }
    if (far > 0.0) {
        wide = projected(p, layer, tile * kinds.shape.y);
    }
    return mixed(near, wide, far);
}

// The share of each material, in the order of `lands::KINDS`, from the shares of rock, scree, snow less the
// soaked share, and sand the mesh carries, how steep the ground is, and the colour of the place.
fn weights(strata: vec4<f32>, steep: f32, colour: vec3<f32>) -> array<f32, 8> {
    let snow = max(strata.z, 0.0);
    let dry = 1.0 - max(-strata.z, 0.0);
    let open = max(1.0 - strata.x - strata.y - snow - strata.w, 0.0);
    let cliff = smoothstep(CLIFF.x, CLIFF.y, steep);
    let green = smoothstep(GREEN.x, GREEN.y, colour.g / max(colour.r + colour.g + colour.b, 1.0e-4));
    return array<f32, 8>(
        strata.x * (1.0 - cliff) * dry,
        strata.x * cliff * dry,
        open * (1.0 - green) * dry,
        strata.w * dry,
        open * green * dry,
        snow * dry,
        strata.y * dry,
        1.0 - dry,
    );
}

// The two materials with the most share and their shares, less the share of the third so a material comes
// in and goes out of the two at nothing: in xy the layers, in zw their shares, which sum to one.
fn two_most(shares: array<f32, 8>) -> vec4<f32> {
    var w = shares;
    var v = vec3<f32>(-1.0);
    var id = vec3<f32>(0.0);
    for (var i = 0; i < 8; i++) {
        let x = w[i];
        if (x > v.x) {
            v = vec3<f32>(x, v.x, v.y);
            id = vec3<f32>(f32(i), id.x, id.y);
        } else if (x > v.y) {
            v = vec3<f32>(v.x, x, v.y);
            id = vec3<f32>(id.x, f32(i), id.y);
        } else if (x > v.z) {
            v.z = x;
            id.z = f32(i);
        }
    }
    let a = v.x - v.z;
    let b = v.y - v.z;
    let total = a + b;
    if (total < 1.0e-5) {
        return vec4<f32>(id.x, id.y, 1.0, 0.0);
    }
    return vec4<f32>(id.x, id.y, a / total, b / total);
}

// The slow variation of the value of the ground, from 0 to 1, read from the three sides.
fn mass(p: Probe) -> f32 {
    let period = kinds.shape.x / MASS_CELL;
    let x = lattice(plane(p.q, 0u, 1.0) / MASS_CELL, period);
    let y = lattice(plane(p.q, 1u, 1.0) / MASS_CELL, period);
    let z = lattice(plane(p.q, 2u, 1.0) / MASS_CELL, period);
    return dot(p.sides, vec3<f32>(x, y, z));
}

// The texel of the two materials with the most share, crossed by their height, `far` the share of the far
// repeat.
fn ground_texel(p: Probe, strata: vec4<f32>, steep: f32, colour: vec3<f32>, far: f32) -> Texel {
    let two = two_most(weights(strata, steep, colour));
    let a = material(p, i32(two.x), far);
    if (two.w <= 0.0) {
        return a;
    }
    let b = material(p, i32(two.y), far);
    let ha = two.z * (1.0 + KIND_HEIGHT * (a.height - 0.5));
    let hb = two.w * (1.0 + KIND_HEIGHT * (b.height - 0.5));
    let top = max(ha, hb) - KIND_DEPTH;
    let wa = max(ha - top, 0.0);
    let wb = max(hb - top, 0.0);
    return mixed(a, b, wb / max(wa + wb, 1.0e-5));
}

// Returns the roughness `rough` of ground carrying `strata` raised over the matte floor on its dry share. The
// photographed sets carry the roughness of a close look, 0.46 for grass to 0.77 for a cliff, and their
// mipmaps flatten the relief that roughens the ground from afar, so read as they are they shine like wet
// ground at a grazing view. Dry ground keeps their variation between `GROUND_MATTE` and 1; only the foot of a
// beach the sea soaks keeps the sheen of its set.
fn matte(rough: f32, strata: vec4<f32>) -> f32 {
    let dry = 1.0 - max(-strata.z, 0.0);
    return mix(rough, GROUND_MATTE + (1.0 - GROUND_MATTE) * rough, dry);
}

// Lays the ground materials over `input`, a fragment of a terrain mesh carrying `strata`, at the probe `p`,
// where `up` points away from the centre of the planet.
fn layered(input: PbrInput, p: Probe, strata: vec4<f32>, up: vec3<f32>) -> PbrInput {
    var out = input;
    let colour = input.material.base_color.rgb;
    let value = 1.0 + MASS_SHARE * (2.0 * mass(p) - 1.0);
    let seen = distance(input.world_position.xyz, view.world_position);
    let fade = (1.0 - smoothstep(kinds.reach.z, kinds.reach.w, seen)) * p.live;
    if (fade <= 0.0) {
        out.material.base_color = vec4<f32>(colour * value, input.material.base_color.a);
        return out;
    }
    let far = smoothstep(kinds.reach.x, kinds.reach.y, seen);
    let steep = 1.0 - dot(input.world_normal, up);
    let texel = ground_texel(p, strata, steep, colour, far);
    let detail = mix(vec3<f32>(1.0), clamp(texel.detail, vec3<f32>(0.0), vec3<f32>(DETAIL_MOST)), fade);
    out.material.base_color = vec4<f32>(colour * detail * value, input.material.base_color.a);
    let normal = normalize(mix(p.n, normalize(texel.normal), fade));
    out.N = normalize(transpose(p.to_frame) * normal);
    out.material.perceptual_roughness = matte(mix(input.material.perceptual_roughness, texel.rough, fade), strata);
    out.diffuse_occlusion = input.diffuse_occlusion * mix(1.0, 1.0 - HOLLOW * (1.0 - texel.height), fade);
    return out;
}
