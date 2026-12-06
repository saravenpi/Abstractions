import bevy_pbr::render::forward_io::{Vertex, VertexOutput, FragmentOutput, decompress_vertex};
import bevy_pbr::render::mesh_functions::{
    get_world_from_local, mesh_normal_local_to_world, mesh_position_local_to_world, mesh_tangent_local_to_world,
};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::mesh_functions::get_visibility_range_dither_level;
import bevy_pbr::render::mesh_view_bindings::globals;
import bevy_pbr::render::view_transformations::position_world_to_clip;
import bevy_pbr::render::pbr_fragment::pbr_input_from_standard_material;
import bevy_pbr::render::pbr_functions::{apply_pbr_lighting, main_pass_post_lighting_processing};
@if(VISIBILITY_RANGE_DITHER)
import bevy_pbr::render::pbr_functions::visibility_range_dither;

// The living flora of a cave: its giant fungi and the roots, leaves and glow-worm threads that hang from
// its roof, see `caves/flora/skin.rs`. The alpha of the vertex colour names the part, the k-th as k / 5:
// cap, gill, stem, bark, leaf, thread. The first uv set is the place on the pattern, around or across and
// metres along; the second is how far a corner swings in a full sway and the phase it swings in.
//
// The vertex stage sways the hanging flora in the slow draught of the cave, in the frame of the mesh,
// whose y is up. The fragment stage paints each part from its pattern: speckles on a cap, which glow,
// fine lamellae between the gills, which glow, fibres along a stem or a root, veins on a leaf, which glow,
// and droplets on a thread, whose larva glows where it meets the roof. The glow of the material is scaled
// by that mask, so only the parts that glow in life give light. No derivative is taken: the part varies
// per pixel, and a derivative in a branch on it would not be uniform.
//
// GRAIN is the material uniform: speckles per metre on a cap, lamellae per turn under a cap, fibres per
// turn round a stem or a root, and the metres the tip of a strand of full swing moves.
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> grain: vec4<f32>;

const TAU: f32 = 6.2831853;

// What the pattern of a part asks of the standard look: the factor on its colour, the share of the glow
// it gives and its roughness.
struct Look {
    shade: f32,
    glow: f32,
    rough: f32,
}

fn sway(mark: vec2<f32>) -> vec3<f32> {
    let t = globals.time;
    let phase = mark.y * TAU;
    let across = sin(t * 0.55 + phase) + 0.35 * sin(t * 1.7 + phase * 3.0);
    let along = 0.8 * cos(t * 0.43 + phase * 1.3);
    return vec3<f32>(across, 0.0, along) * (mark.x * grain.w);
}

@vertex
fn vertex(packed: Vertex) -> VertexOutput {
    var out: VertexOutput;
    let v = decompress_vertex(packed, packed.instance_index);
    let model = get_world_from_local(packed.instance_index);
    var local = v.position;
    @if(VERTEX_UVS_B) {
        local = local + sway(v.uv_b);
    }
    let world = mesh_position_local_to_world(model, vec4<f32>(local, 1.0));
    out.world_position = world;
    out.position = position_world_to_clip(world.xyz);
    out.world_normal = mesh_normal_local_to_world(v.normal, packed.instance_index);
    @if(VERTEX_UVS_A)
    out.uv = v.uv;
    @if(VERTEX_UVS_B)
    out.uv_b = v.uv_b;
    @if(VERTEX_TANGENTS)
    out.world_tangent = mesh_tangent_local_to_world(model, v.tangent, packed.instance_index);
    @if(VERTEX_COLORS)
    out.color = v.color;
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index = packed.instance_index;
    @if(VISIBILITY_RANGE_DITHER)
    out.visibility_range_dither = get_visibility_range_dither_level(packed.instance_index, model[3]);
    return out;
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn hash3(p: vec3<f32>) -> vec4<f32> {
    let q = vec4<f32>(
        dot(p, vec3<f32>(127.1, 311.7, 74.7)),
        dot(p, vec3<f32>(269.5, 183.3, 246.1)),
        dot(p, vec3<f32>(113.5, 271.9, 124.6)),
        dot(p, vec3<f32>(191.3, 97.1, 331.9)),
    );
    return fract(sin(q) * 43758.5453);
}

// Value noise from 0 to 1, smooth between the lattice points.
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let s = f * f * (3.0 - 2.0 * f);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, s.x), mix(c, d, s.x), s.y);
}

// How much of a speckle covers the point p, in cells: one speckle of its own size near the middle of each
// cell, the nearest one counting.
fn speckle(p: vec3<f32>) -> f32 {
    let cell = floor(p);
    let f = fract(p);
    var best = 2.0;
    var size = 0.0;
    for (var z: i32 = -1; z <= 1; z = z + 1) {
        for (var y: i32 = -1; y <= 1; y = y + 1) {
            for (var x: i32 = -1; x <= 1; x = x + 1) {
                let o = vec3<f32>(f32(x), f32(y), f32(z));
                let h = hash3(cell + o);
                let d = length(o + 0.2 + 0.6 * h.xyz - f);
                if (d < best) {
                    best = d;
                    size = h.w;
                }
            }
        }
    }
    let radius = 0.1 + 0.22 * size;
    return 1.0 - smoothstep(radius - 0.05, radius + 0.05, best);
}

// Returns the look of the part `part` at the place `uv` on its pattern and `at` in the world.
fn paint(part: u32, uv: vec2<f32>, at: vec3<f32>) -> Look {
    var look = Look(1.0, 0.0, 0.6);
    if (part == 0u) {
        let mottle = noise(vec2<f32>(uv.x * 24.0, uv.y * 6.0));
        let spot = speckle(at * grain.x);
        look = Look(mix(0.8 + 0.35 * mottle, 1.7, spot), spot, 0.45);
    } else if (part == 1u) {
        let groove = smoothstep(0.0, 0.3, abs(fract(uv.x * grain.y) - 0.5) * 2.0);
        look = Look(0.6 + 0.45 * groove, 0.5 + 0.5 * groove, 0.8);
    } else if (part == 2u) {
        let fibre = noise(vec2<f32>(uv.x * grain.z, uv.y * 3.0));
        look = Look(0.8 + 0.35 * fibre, 0.0, 0.7);
    } else if (part == 3u) {
        let fibre = noise(vec2<f32>(uv.x * grain.z * 0.5, uv.y * 8.0));
        let crack = smoothstep(0.15, 0.3, noise(vec2<f32>(uv.x * 4.0, uv.y * 30.0)));
        look = Look((0.55 + 0.6 * fibre) * (0.6 + 0.4 * crack), 0.0, 0.9);
    } else if (part == 4u) {
        let side = abs(uv.x - 0.5) * 2.0;
        let rib = 1.0 - smoothstep(0.0, 0.15, side);
        let veins = 1.0 - smoothstep(0.0, 0.25, abs(fract(uv.y * 45.0 - side * 2.5) - 0.5) * 2.0);
        let vein = max(rib, 0.5 * veins * (1.0 - side));
        look = Look(0.8 + 0.4 * vein, 0.55 + 0.45 * vein, 0.55);
    } else {
        let bead = 1.0 - smoothstep(0.15, 0.35, abs(fract(uv.y * 60.0) - 0.5));
        let larva = 1.0 - smoothstep(0.02, 0.05, uv.y);
        look = Look(0.8 + 0.6 * bead, larva, 0.15);
    }
    return look;
}

@fragment
fn fragment(in: VertexOutput, @builtin(front_facing) is_front: bool) -> FragmentOutput {
    @if(VISIBILITY_RANGE_DITHER)
    visibility_range_dither(in.position, in.visibility_range_dither);
    var pbr_input = pbr_input_from_standard_material(in, is_front);
    var part = 0.0;
    @if(VERTEX_COLORS) {
        part = in.color.a * 5.0;
    }
    var uv = vec2<f32>(0.0);
    @if(VERTEX_UVS_A) {
        uv = in.uv;
    }
    let look = paint(u32(round(part)), uv, in.world_position.xyz);
    let base = pbr_input.material.base_color.rgb * look.shade;
    pbr_input.material.base_color = vec4<f32>(base, 1.0);
    pbr_input.material.perceptual_roughness = look.rough;
    let glow = pbr_input.material.emissive;
    pbr_input.material.emissive = vec4<f32>(glow.rgb * look.glow, glow.a);
    var out: FragmentOutput;
    out.color = apply_pbr_lighting(pbr_input);
    out.color = main_pass_post_lighting_processing(pbr_input, out.color);
    return out;
}
