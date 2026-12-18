import bevy_pbr::render::forward_io::{VertexOutput, FragmentOutput};
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{alpha_discard, apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The fragment stage of the base, see `hull.rs`: the surface of every box, bar and drum the base is built
// of, drawn from what each triangle carries (`soup.rs`), with no texture.
//
// The first uv set holds where the fragment lies on its face in metres, in the frame the piece was drawn
// in: across and up on a wall, along the level axes on a floor. The second holds in x the code of the
// triangle, four times its finish plus two on the chamfer of an edge plus one on a face that looks up, and
// in y how high it stands above the ground in metres. The vertex colour is the paint.
//
// Each finish gives a pattern: the cladding is cut into panels by seams, each panel a little lighter or
// darker than the next; the floor plates carry a raised tread; the cells of a solar panel are parted by
// bright ribbons; every surface has a slow mottle and a fine grain. The pattern lifts the normal by the
// slope of its height (Mikkelsen 2010, "Bump mapping unparametrized surfaces on the GPU") and fades where a
// pixel spans more than its detail. The chamfers of painted metal and cladding are worn to bare metal in
// patches. Dust in the colour of the ground of the planet, `hull.dust`, climbs the foot of every wall and
// lies thin on what looks up.
//
// Every constant below is the one of `home/tune.rs`, which a test reads.

const FINISHES: u32 = 11u;
const CLAD: u32 = 0u;
const PAINT: u32 = 1u;
const ANODISED: u32 = 2u;
const GRATE: u32 = 3u;
const DECK: u32 = 4u;
const CELL: u32 = 5u;

const ROUGH = array<f32, 11>(0.6, 0.48, 0.36, 0.55, 0.9, 0.12, 0.82, 0.95, 0.65, 0.7, 0.97);
const METAL = array<f32, 11>(0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
const PANEL: vec2<f32> = vec2<f32>(1.2, 1.4);
const SEAM: f32 = 0.016;
const PLATE: f32 = 0.6;
const STUD: f32 = 0.05;
const TONE: f32 = 0.06;
const GRAIN: f32 = 0.05;
const DUST_RISE: f32 = 0.9;
const DUST_FOOT: f32 = 0.6;
const DUST_TOP: f32 = 0.12;
const WEAR_MOST: f32 = 0.5;
const WEAR_CELLS: f32 = 7.0;

// The side of the cells of a solar panel and the width of the ribbon between two, in metres; the colour of
// bare metal where paint is worn off, linear; how deep a seam is against its width.
const SOLAR_CELL: f32 = 0.16;
const RIBBON: f32 = 0.008;
const BARE: vec3<f32> = vec3<f32>(0.55, 0.56, 0.57);
const SEAM_DEPTH: f32 = 0.5;

struct Hull {
    dust: vec4<f32>,
}

struct HullLayers {
    means: array<vec4<f32>, 4>,
    live: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> hull: Hull;
@if(HOME_TEXTURES)
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var albedo_array: texture_2d_array<f32>;
@if(HOME_TEXTURES)
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var hull_sampler: sampler;
@if(HOME_TEXTURES)
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var pack_array: texture_2d_array<f32>;
@if(HOME_TEXTURES)
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var<uniform> layers: HullLayers;

@if(HOME_TEXTURES)
fn layer_of(kind: u32) -> i32 {
    if (kind == CLAD) {
        return 0;
    }
    if (kind == ANODISED) {
        return 1;
    }
    if (kind == GRATE) {
        return 2;
    }
    if (kind == DECK) {
        return 3;
    }
    return -1;
}

// What a pattern gives a fragment: a factor on its colour, the height of its relief in metres, and a
// change of its roughness.
struct Surface {
    shade: f32,
    height: f32,
    rough: f32,
}

fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q = q + vec3<f32>(dot(q, q.yzx + vec3<f32>(33.33)));
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (vec2<f32>(3.0) - 2.0 * f);
    let a = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}

// How much of a seam of `width` metres the fragment at `uv` lies in, on a grid of cells of `size`, from 0
// on a cell to 1 in a seam, blurred over `blur` metres.
fn seam(uv: vec2<f32>, size: vec2<f32>, width: f32, blur: f32) -> f32 {
    let off = abs(fract(uv / size + vec2<f32>(0.5)) - vec2<f32>(0.5)) * size;
    let edge = vec2<f32>(1.0) - smoothstep(vec2<f32>(width * 0.5), vec2<f32>(width * 0.5 + blur), off);
    return max(edge.x, edge.y);
}

// Cladding: panels parted by seams, each its own tone.
fn clad(uv: vec2<f32>, blur: f32) -> Surface {
    let line = seam(uv, PANEL, SEAM, blur);
    var s: Surface;
    s.shade = 1.0 + TONE * (2.0 * hash(floor(uv / PANEL)) - 1.0) - 0.45 * line;
    s.height = -SEAM * SEAM_DEPTH * line;
    s.rough = 0.15 * line;
    return s;
}

// Floor plates: square plates parted by seams, each with a raised stud in every cell of its tread, the
// studs fading where a pixel spans a cell.
fn grate(uv: vec2<f32>, blur: f32) -> Surface {
    let line = seam(uv, vec2<f32>(PLATE), SEAM * 0.5, blur);
    let fine = 1.0 - smoothstep(STUD * 0.2, STUD * 0.6, blur);
    let stud = (1.0 - smoothstep(0.15, 0.3, length(fract(uv / STUD) - vec2<f32>(0.5)))) * fine;
    var s: Surface;
    s.shade = 1.0 + TONE * (2.0 * hash(floor(uv / PLATE)) - 1.0) + 0.12 * stud - 0.4 * line;
    s.height = STUD * 0.04 * stud - SEAM * SEAM_DEPTH * 0.5 * line;
    s.rough = -0.15 * stud;
    return s;
}

// Every other finish: the slabs of the pad get broad stains, the cells of a solar panel their ribbons,
// the rest a plain face.
fn plain(kind: u32, uv: vec2<f32>, blur: f32) -> Surface {
    var s: Surface;
    s.shade = 1.0;
    s.height = 0.0;
    s.rough = 0.0;
    if (kind == DECK) {
        s.shade = 1.0 + 0.16 * (noise(uv * 0.9) - 0.5) + 0.08 * (noise(uv * 6.0 + vec2<f32>(5.0)) - 0.5);
        s.rough = 0.05 * (noise(uv * 2.0) - 0.5);
    }
    if (kind == CELL) {
        let ribbon = seam(uv, vec2<f32>(SOLAR_CELL), RIBBON, blur);
        s.shade = 1.0 + 2.5 * ribbon;
        s.rough = 0.3 * ribbon;
    }
    return s;
}

fn surface(kind: u32, uv: vec2<f32>, blur: f32) -> Surface {
    if (kind == CLAD) {
        return clad(uv, blur);
    }
    if (kind == GRATE) {
        return grate(uv, blur);
    }
    return plain(kind, uv, blur);
}

// The slow mottle and the fine grain every surface has, as a factor on its colour; the grain fades where a
// pixel spans it.
fn grain(uv: vec2<f32>, blur: f32) -> f32 {
    let fine = 1.0 - smoothstep(0.01, 0.03, blur);
    let slow = 2.0 * noise(uv * 3.0 + vec2<f32>(11.0)) - 1.0;
    let quick = 2.0 * noise(uv * 25.0 + vec2<f32>(3.0)) - 1.0;
    return 1.0 + GRAIN * slow + 0.5 * GRAIN * quick * fine;
}

// How much dust lies on a fragment `rise` metres above the ground, from 0 to 1: thick at the foot of a
// wall, thinning up to DUST_RISE, and a thin film on a face that looks up, both in patches.
fn dusted(uv: vec2<f32>, rise: f32, up: bool) -> f32 {
    let foot = (1.0 - smoothstep(0.0, DUST_RISE, rise)) * DUST_FOOT;
    let film = select(0.0, DUST_TOP, up);
    let patches = 0.45 + 0.55 * noise(uv * 2.0 + vec2<f32>(17.0));
    return clamp(max(foot, film) * patches, 0.0, 1.0);
}

@fragment
fn fragment(vertex_output: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    var in = vertex_output;
    var uv = vec2<f32>(0.0);
    var code = 4u;
    var rise = 10.0;
    @if(VERTEX_UVS_A && VERTEX_UVS_B) {
        uv = in.uv;
        code = u32(max(in.uv_b.x, 0.0) + 0.5);
        rise = in.uv_b.y;
    }
    let blur = max(length(fwidth(uv)), 1.0e-5);
    let dpx = dpdx(in.world_position.xyz);
    let dpy = dpdy(in.world_position.xyz);
    @if(HOME_TEXTURES)
    let duv_dx = dpdx(uv);
    @if(HOME_TEXTURES)
    let duv_dy = dpdy(uv);
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    @if(VERTEX_COLORS) {
        in.color = vec4<f32>(in.color.rgb, 1.0);
    }
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    let kind = min(code / 4u, FINISHES - 1u);
    let edge = (code & 2u) != 0u;
    let up = (code & 1u) != 0u;
    let here = surface(kind, uv, blur);
    let hx = dpdx(here.height);
    let hy = dpdy(here.height);
    var rough_of = ROUGH;
    var metal_of = METAL;
    var base = pbr_input.material.base_color.rgb * here.shade * grain(uv, blur);
    var rough = rough_of[kind] + here.rough;
    var metal = metal_of[kind];
    @if(HOME_TEXTURES) {
        let layer = layer_of(kind);
        if (layer >= 0 && layers.live.x > 0.5) {
            let tile = max(layers.means[layer].w, 1.0e-3);
            let tex_uv = uv / tile;
            let tex_dx = duv_dx / tile;
            let tex_dy = duv_dy / tile;
            let tex_albedo = textureSampleGrad(albedo_array, hull_sampler, tex_uv, layer, tex_dx, tex_dy).rgb;
            let tex_pack = textureSampleGrad(pack_array, hull_sampler, tex_uv, layer, tex_dx, tex_dy);
            let mean = max(layers.means[layer].rgb, vec3<f32>(0.002));
            let detail = clamp(tex_albedo / mean, vec3<f32>(0.4), vec3<f32>(2.2));
            base = base * detail;
            rough = mix(rough_of[kind], tex_pack.b, 0.75) + here.rough;
            let xy = tex_pack.rg * 2.0 - vec2<f32>(1.0);
            let nz = sqrt(max(1.0 - dot(xy, xy), 0.001));
            let n_base = pbr_input.N;
            let r1_tex = cross(dpy, n_base);
            let r2_tex = cross(n_base, dpx);
            let det_tex = dot(dpx, r1_tex);
            if (abs(det_tex) > 1.0e-12) {
                let t_raw = r1_tex * duv_dx.x + r2_tex * duv_dy.x;
                let b_raw = r1_tex * duv_dx.y + r2_tex * duv_dy.y;
                let norm_len = max(dot(t_raw, t_raw), dot(b_raw, b_raw));
                if (norm_len > 1.0e-12) {
                    let s = sign(det_tex) * inverseSqrt(norm_len);
                    let tex_n = normalize((t_raw * s) * xy.x + (b_raw * s) * xy.y + n_base * nz);
                    pbr_input.N = tex_n;
                    pbr_input.clearcoat_N = tex_n;
                }
            }
        }
    }
    let wears = edge && (kind == CLAD || kind == PAINT || kind == GRATE);
    let worn = select(0.0, smoothstep(1.0 - WEAR_MOST, 1.05 - WEAR_MOST, noise(uv * WEAR_CELLS)), wears);
    base = mix(base, BARE, worn);
    rough = mix(rough, 0.35, worn);
    metal = mix(metal, 1.0, worn);
    let dust = dusted(uv, rise, up) * hull.dust.w;
    base = mix(base, hull.dust.rgb, dust);
    rough = mix(rough, 0.95, dust);
    metal = mix(metal, 0.0, dust);
    let n = pbr_input.N;
    let r1 = cross(dpy, n);
    let r2 = cross(n, dpx);
    let det = dot(dpx, r1);
    if (abs(det) > 1.0e-12) {
        let bent = normalize(abs(det) * n - sign(det) * (hx * r1 + hy * r2));
        pbr_input.N = bent;
        pbr_input.clearcoat_N = bent;
    }
    pbr_input.material.perceptual_roughness = clamp(rough, 0.05, 1.0);
    pbr_input.material.metallic = clamp(metal, 0.0, 1.0);
    pbr_input.material.base_color = alpha_discard(
        pbr_input.material.flags,
        pbr_input.material.alpha_cutoff,
        vec4<f32>(base, pbr_input.material.base_color.a)
    );
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
