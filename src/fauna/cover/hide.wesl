import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;
import package::render::daylight::lit_by_place;

// The fragment stage of the hides of the animals and of the shells of their fur, see `pelt.rs`.
//
// A hide is one skinned mesh, so nothing here reads where a fragment is now: the pattern is drawn from
// where its point sits on the body at rest, which the mesh carries (`skin/lay.rs`). The first uv set
// holds that place across and up and the second, in x, along, all counted in features: one lock of fur,
// one scale, one gap between two folds. The place is already stretched along the bone of each part, so
// the patterns below are round and come out as long locks or as rings around a limb. The second uv set
// holds in y the size of a feature in whole millimetres and, in its fraction, how much of a crease the
// point lies in: CREASE_LOW for none to CREASE_LOW + CREASE_SPAN in the middle of a joint.
//
// look.x is the number of the pattern, look.y the height of its relief in features, look.z its tone step
// and look.w the tone swing of the broad mottling, both as shares of the colour. Each pattern returns its
// height from 0 to 1 and its shade from -1, the darkest, to 1.
//
// The relief turns the normal by the slope of the height, measured over PROBE features along both screen
// axes and carried to the world through the screen derivatives of the place and of the position
// (Mikkelsen 2010, "Bump mapping unparametrized surfaces on the GPU"). Past FADE_FROM features per pixel
// the pattern fades, gone at FADE_TO, where it would only flicker: the broad mottling stays.
//
// The finest detail, the strands of fur, fades on its own before the rest, from FINE_FROM to FINE_TO
// features per pixel, so short hair never shimmers.
//
// A shell of fur carries its height in the fur, from over 0 to 1 at the tips, in the alpha of its vertex
// colours. Each shell is cut into strands, STRANDS across a feature, each of its own height and thinner
// to its tip: a fragment is kept where its strand stands at least TUFT_TOP of that high. So the coat
// thins out evenly from the skin to the tips instead of ending in slabs, and is a little paler with
// height. The grid of the strands is bent by a slow noise, so its rows never line up with the shells in
// chevrons, and the strands shorten to nothing before they are smaller than a pixel: far off the hide alone is seen.
//
// A hide is lit as the ground under it is: the lights of the scene, then the light of its own place under
// the shadow of the cloud over it, and the air between it and the camera, by `lit_by_place` from the light
// texture `place_map` the ground material reads (`lit.rs`).
const FUR: i32 = 0;
const SCALES: i32 = 1;
const SKIN: i32 = 2;
const SHELL: i32 = 3;
const HORN: i32 = 4;
const TUFT: i32 = 6;

const CREASE_LOW: f32 = 0.05;
const CREASE_SPAN: f32 = 0.9;
const PROBE: f32 = 0.12;
const FADE_FROM: f32 = 0.6;
const FADE_TO: f32 = 1.6;
const MOTTLE_RATE: f32 = 0.22;
const GLOSS: f32 = 0.1;
const TUFT_TOP: f32 = 0.85;
const STRANDS: f32 = 5.0;
const FINE_FROM: f32 = 0.1;
const FINE_TO: f32 = 0.3;
const JITTER: f32 = 0.8;

// The way the free edge of a scale points in the pattern: to the tail, +z, and down.
const LAP: vec3<f32> = vec3<f32>(0.0, -0.35, 0.7);
// The way the growth rings of a shell follow one another, in rings per feature.
const GROW: vec3<f32> = vec3<f32>(0.25, 0.45, 0.6);

struct Pelt {
    look: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> pelt: Pelt;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var place_map: texture_2d<f32>;

// One cell of the scales: how far the fragment is from the edge of its cell, the tone of the cell from 0
// to 1, and where the fragment is from the middle of the cell.
struct Cell {
    edge: f32,
    tone: f32,
    off: vec3<f32>,
}

fn hash(p: vec3<f32>) -> f32 {
    var a = fract(p * 0.1031);
    a = a + vec3<f32>(dot(a, a.zyx + vec3<f32>(31.32)));
    return fract((a.x + a.y) * a.z);
}

fn hash3(p: vec3<f32>) -> vec3<f32> {
    var a = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
    a = a + vec3<f32>(dot(a, a.yxz + vec3<f32>(33.33)));
    return fract((a.xxy + a.yxx) * a.zyx);
}

fn noise(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
    let a = mix(hash(i), hash(i + vec3<f32>(1.0, 0.0, 0.0)), u.x);
    let b = mix(hash(i + vec3<f32>(0.0, 1.0, 0.0)), hash(i + vec3<f32>(1.0, 1.0, 0.0)), u.x);
    let c = mix(hash(i + vec3<f32>(0.0, 0.0, 1.0)), hash(i + vec3<f32>(1.0, 0.0, 1.0)), u.x);
    let d = mix(hash(i + vec3<f32>(0.0, 1.0, 1.0)), hash(i + vec3<f32>(1.0, 1.0, 1.0)), u.x);
    return mix(mix(a, b, u.y), mix(c, d, u.y), u.z);
}

fn cells(p: vec3<f32>) -> Cell {
    let base = floor(p);
    var near = 64.0;
    var next = 64.0;
    var cell: Cell;
    cell.tone = 0.5;
    cell.off = vec3<f32>(0.0);
    for (var x = -1; x <= 1; x++) {
        for (var y = -1; y <= 1; y++) {
            for (var z = -1; z <= 1; z++) {
                let corner = base + vec3<f32>(f32(x), f32(y), f32(z));
                let roll = hash3(corner);
                let off = p - (corner + vec3<f32>(0.5) + (roll - vec3<f32>(0.5)) * JITTER);
                let far = dot(off, off);
                if (far < near) {
                    next = near;
                    near = far;
                    cell.off = off;
                    cell.tone = roll.y;
                } else if (far < next) {
                    next = far;
                }
            }
        }
    }
    cell.edge = sqrt(next) - sqrt(near);
    return cell;
}

// Fur: short hair that lies along the body. Soft locks, a little lower and darker where two part, carry
// fine strands, which `fine` fades from 1 to 0 as they shrink to a pixel. The low of a parting is a soft
// dip, never a dark gap.
fn fur(q: vec3<f32>, fine: f32) -> vec2<f32> {
    let lock = noise(q * 2.2);
    let strand = noise(q * 5.5 + vec3<f32>(7.7));
    let part = smoothstep(0.0, 0.35, abs(2.0 * lock - 1.0));
    let high = mix(0.6, 1.0, part) * (1.0 - 0.3 * fine * (1.0 - strand));
    return vec2<f32>(high, clamp((high - 0.72) * 2.5, -1.0, 1.0));
}

// The height of the hair of a shell at a place, from 0 to 1: one strand in each cell, of its own height,
// taller in the middle of a lock, and thinner the higher it is cut.
fn tuft(q: vec3<f32>, fine: f32) -> f32 {
    let slow = q * 1.3;
    let bend = vec3<f32>(
        noise(slow + vec3<f32>(3.1)),
        noise(slow + vec3<f32>(17.0)),
        noise(slow + vec3<f32>(31.0)),
    );
    let p = q * STRANDS + 2.0 * bend;
    let off = fract(p) - vec3<f32>(0.5);
    let tall = mix(hash(floor(p)), noise(q * 2.2), 0.3);
    return fine * tall * (1.0 - 1.6 * dot(off, off));
}

// Scales: plates, each its own tone and raised to its free edge, which laps over the next to the tail,
// in darker grooves of soft skin that widen where the hide bends. Their size drifts along the body, so
// the hide is not one even cobble.
fn scales(q: vec3<f32>, joint: f32) -> vec2<f32> {
    let cell = cells(q * (0.85 + 0.4 * noise(q * 0.21 + vec3<f32>(9.0))));
    let plate = smoothstep(0.04, mix(0.2, 0.42, joint), cell.edge);
    let tilt = clamp(0.5 + dot(cell.off, LAP), 0.0, 1.0);
    let high = plate * (0.5 + 0.5 * tilt);
    let shade = mix(-0.5, 0.25 + 1.2 * (cell.tone - 0.5) + 0.3 * (tilt - 0.5), plate);
    return vec2<f32>(high, clamp(shade, -1.0, 1.0));
}

// Bare skin: pebbles, and folds over them. On the trunk a fold is a faint hairline; where the hide
// bends, at a joint and between the links of a neck, the folds widen and darken.
fn skin(q: vec3<f32>, joint: f32) -> vec2<f32> {
    let cell = cells(q * 1.7);
    let pebble = smoothstep(0.02, 0.16, cell.edge);
    let fold = noise(q * 2.3 + vec3<f32>(3.3));
    let line = 1.0 - smoothstep(0.0, mix(0.02, 0.2, joint), abs(2.0 * fold - 1.0));
    let crease = line * mix(0.1, 1.0, joint);
    let high = (0.6 + 0.4 * pebble) * (1.0 - crease);
    let shade = 0.3 + 0.5 * (cell.tone - 0.5) - 0.4 * (1.0 - pebble) - 1.3 * crease;
    return vec2<f32>(high, clamp(shade, -1.0, 1.0));
}

// Shell: wavy growth rings with a dark groove between two, and a few chips.
fn shell(q: vec3<f32>) -> vec2<f32> {
    let wave = noise(q * 0.45) * 2.4;
    let ring = abs(2.0 * fract(dot(q, GROW) + wave) - 1.0);
    let ridge = smoothstep(0.0, 0.3, ring);
    let chip = smoothstep(0.74, 0.8, noise(q * 1.9 + vec3<f32>(11.0)));
    let high = ridge * (1.0 - 0.8 * chip);
    return vec2<f32>(high, clamp(mix(-1.0, 0.3, ridge) - chip, -1.0, 1.0));
}

// Horn: fibres along the part, in broad paler and darker bands.
fn horn(q: vec3<f32>) -> vec2<f32> {
    let fibre = smoothstep(0.0, 0.16, abs(2.0 * noise(q * 2.0) - 1.0));
    let band = noise(q * 0.5 + vec3<f32>(5.0));
    return vec2<f32>(fibre, clamp(mix(-1.0, 0.2, fibre) + 1.2 * (band - 0.5), -1.0, 1.0));
}

fn surface(kind: i32, q: vec3<f32>, joint: f32, fine: f32) -> vec2<f32> {
    if (kind == FUR) {
        return fur(q, fine);
    }
    if (kind == SCALES) {
        return scales(q, joint);
    }
    if (kind == SKIN) {
        return skin(q, joint);
    }
    if (kind == SHELL) {
        return shell(q);
    }
    if (kind == HORN) {
        return horn(q);
    }
    return vec2<f32>(0.5, 0.0);
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    var q = vec3<f32>(0.0);
    var mark = 0.0;
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        q = vec3<f32>(in.uv, in.uv_b.x);
        mark = in.uv_b.y;
    }
    let dqx = dpdx(q);
    let dqy = dpdy(q);
    let dpx = dpdx(in.world_position.xyz);
    let dpy = dpdy(in.world_position.xyz);
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var layer = 1.0;
    @if(VERTEX_COLORS) {
        layer = in.color.a;
        in.color = vec4<f32>(in.color.rgb, 1.0);
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let kind = i32(pelt.look.x + 0.5);
    let feature = floor(mark) * 0.001;
    let joint = clamp((fract(mark) - CREASE_LOW) / CREASE_SPAN, 0.0, 1.0);
    let spread = max(length(dqx), length(dqy));
    let sharp = 1.0 - smoothstep(FADE_FROM, FADE_TO, spread);
    let fine = 1.0 - smoothstep(FINE_FROM, FINE_TO, spread);
    var base = pbr_input.material.base_color;
    var tone = 1.0 + (noise(q * MOTTLE_RATE + vec3<f32>(17.0)) - 0.5) * 2.0 * pelt.look.w;
    if (kind == TUFT) {
        base = vec4<f32>(base.rgb, step(layer * TUFT_TOP, tuft(q, fine)));
        tone = tone * (1.0 + pelt.look.z * (2.0 * layer - 1.0));
    } else {
        let here = surface(kind, q, joint, fine);
        let ex = dqx / max(length(dqx), 1e-6) * PROBE;
        let ey = dqy / max(length(dqy), 1e-6) * PROBE;
        let lift = pelt.look.y * feature * sharp / PROBE;
        let hx = (surface(kind, q + ex, joint, fine).x - here.x) * length(dqx) * lift;
        let hy = (surface(kind, q + ey, joint, fine).x - here.x) * length(dqy) * lift;
        let r1 = cross(dpy, pbr_input.N);
        let r2 = cross(pbr_input.N, dpx);
        let det = dot(dpx, r1);
        if (abs(det) > 1e-12) {
            let bent = normalize(abs(det) * pbr_input.N - sign(det) * (hx * r1 + hy * r2));
            pbr_input.N = bent;
            pbr_input.clearcoat_N = bent;
        }
        tone = tone * (1.0 + pelt.look.z * here.y * sharp);
        let rough = pbr_input.material.perceptual_roughness + (0.5 - here.x) * GLOSS * sharp;
        pbr_input.material.perceptual_roughness = clamp(rough, 0.05, 1.0);
        base = vec4<f32>(base.rgb, 1.0);
    }
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        vec4<f32>(base.rgb * tone, base.a)
    );
    var out: FragmentOutput;
    out.color = lit_by_place(place_map, &pbr_input, apply_pbr_lighting(pbr_input));
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
