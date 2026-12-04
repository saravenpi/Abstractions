import bevy_pbr::render::forward_io::VertexOutput;

struct Crack {
    centre: vec4<f32>,
    across: vec4<f32>,
    up: vec4<f32>,
    grown: vec4<f32>,
    ink: vec4<f32>,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> crack: Crack;

const RAYS: u32 = 7u;
const TAU: f32 = 6.2831853;
const WIDTH: f32 = 0.035;
const THINNEST: f32 = 0.004;

fn hash(n: f32) -> f32 {
    return fract(sin(n * 127.1) * 43758.5453);
}

fn segment(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>) -> f32 {
    let ab = b - a;
    let t = clamp(dot(p - a, ab) / max(dot(ab, ab), 1e-6), 0.0, 1.0);
    return length(p - a - ab * t);
}

fn along(angle: f32) -> vec2<f32> {
    return vec2<f32>(cos(angle), sin(angle));
}

fn ray(p: vec2<f32>, k: f32, grown: f32, seed: f32) -> f32 {
    let turn = (k + 0.6 * hash(seed + k)) / f32(RAYS) * TAU;
    let reach = grown * (0.55 + 0.4 * hash(seed + k + 17.0));
    let bend = turn + 0.5 * (hash(seed + k + 31.0) - 0.5);
    let fork = turn + 1.4 * (hash(seed + k + 53.0) - 0.5);
    let mid = 0.5 * reach * along(bend);
    let tip = reach * along(turn);
    let branch = mid + 0.45 * reach * along(fork);
    let trunk = min(segment(p, vec2<f32>(0.0, 0.0), mid), segment(p, mid, tip));
    let dist = min(trunk, segment(p, mid, branch) + 0.01);
    let width = max(WIDTH * (1.0 - 0.7 * length(p) / max(reach, 1e-3)), THINNEST);
    return 1.0 - smoothstep(width * 0.4, width, dist);
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let d = in.world_position.xyz - crack.centre.xyz;
    let p = vec2<f32>(dot(d, crack.across.xyz), dot(d, crack.up.xyz)) / crack.centre.w;
    let grown = crack.grown.x;
    let seed = crack.grown.y;
    var ink = 0.0;
    for (var k = 0u; k < RAYS; k = k + 1u) {
        let fk = f32(k);
        let shown = step(fk, 2.0 + 5.0 * grown);
        ink = max(ink, shown * ray(p, fk, grown, seed));
    }
    let core = 1.0 - smoothstep(0.03, 0.09 + 0.06 * grown, length(p));
    let alpha = max(ink, core * grown) * crack.ink.w;
    if (alpha <= 0.01) {
        discard;
    }
    return vec4<f32>(crack.ink.rgb, alpha);
}
