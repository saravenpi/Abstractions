// The small helpers several shaders of the game share: whole-number hashes, the sRGB curve, the glow round
// the disc of the star, the band of a low star along the horizon, the cover of a ring, and the height of a
// point above the sea level of a planet. Each one was written out in two or more shaders; here it is
// written once, so the shaders that draw the same thing cannot drift apart. This module binds nothing and
// imports nothing, so any stage can import it: a mesh material, a post pass or a full screen pass.
//
// `render/daylight.rs` embeds and loads it with the other shared modules, before any material asks for a
// shader that imports it.

const GLOW_PEAK: f32 = 40.0;
const GLOW_CORE: f32 = 0.01;
const SUNSET_SPREAD: f32 = 3.0;
const SUNSET_RISE: f32 = 10.0;
const SUNSET_GAIN: f32 = 0.45;
const SUNSET_HIGH: f32 = 0.35;
const TAU: f32 = 6.2831853;
const RINGLETS: f32 = 5.0;
const RING_DEPTH: f32 = 0.6;
const RING_EDGE: f32 = 0.04;

// Returns a value from 0 to 1 that only depends on the bits of `h`: the last rounds of the hash every
// whole-number hash below shares, the same as `hash` of `render/warp/dust.rs` and `hash31` of
// `weather/puff`.
fn mixed(h0: u32) -> f32 {
    var h = (h0 ^ (h0 >> 15u)) * 0x2c1b3c6du;
    h = (h ^ (h >> 12u)) * 0x297a2d39u;
    h = h ^ (h >> 15u);
    return f32(h >> 8u) / 16777216.0;
}

// Returns a value from 0 to 1 that only depends on `key`.
fn hash(key: u32) -> f32 {
    return mixed(key * 0x27d4eb2du);
}

// Returns a value from 0 to 1 that only depends on the whole point `p`.
fn hash21(p: vec2<f32>) -> f32 {
    let q = bitcast<vec2<u32>>(vec2<i32>(p));
    return mixed(q.x * 0x27d4eb2du + q.y * 0x165667b1u);
}

// Returns a value from 0 to 1 that only depends on the whole point `p`.
fn hash31(p: vec3<f32>) -> f32 {
    let q = bitcast<vec3<u32>>(vec3<i32>(p));
    return mixed(q.x * 0x27d4eb2du + q.y * 0x165667b1u + q.z * 0x9e3779b1u);
}

// Returns the sRGB colour `c` in linear light.
fn to_linear(c: vec3<f32>) -> vec3<f32> {
    let low = c / 12.92;
    let high = pow((max(c, vec3<f32>(0.0)) + vec3<f32>(0.055)) / 1.055, vec3<f32>(2.4));
    return select(high, low, c <= vec3<f32>(0.04045));
}

// Returns the linear colour `c` in sRGB.
fn to_srgb(c: vec3<f32>) -> vec3<f32> {
    let low = c * 12.92;
    let high = 1.055 * pow(max(c, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.4)) - vec3<f32>(0.055);
    return select(high, low, c <= vec3<f32>(0.0031308));
}

// Returns the glow round the disc of a star toward the unit `sun`, seen along the unit `v`, at the
// `strength` of the glow: `glow` of `render/glare.rs`.
fn glow_halo(v: vec3<f32>, sun: vec3<f32>, strength: f32) -> f32 {
    let spread = max(2.0 * (1.0 - dot(v, sun)), 0.0) / (GLOW_CORE * GLOW_CORE);
    return GLOW_PEAK * max(strength, 0.0) / pow(1.0 + spread, 1.5);
}

// Returns the strength of the warm band a low star lights along the horizon under it, for a ray `v` from
// an eye whose way up is `up`, the star toward `sun`, the ray `over` the horizon by that sine. The dome of
// the sky and the haze over the ground both take it, so they meet at the horizon with no seam.
fn sunset_band(v: vec3<f32>, sun: vec3<f32>, up: vec3<f32>, over: f32) -> f32 {
    let rise = dot(sun, up);
    let flat_v = v - up * dot(v, up);
    let flat_sun = sun - up * rise;
    let lengths = vec2<f32>(length(flat_v), length(flat_sun));
    if (min(lengths.x, lengths.y) < 0.0001) {
        return 0.0;
    }
    let across = 1.0 - dot(flat_v / lengths.x, flat_sun / lengths.y);
    let low = 1.0 - smoothstep(0.0, SUNSET_HIGH, rise);
    return SUNSET_GAIN * low * exp(-across * SUNSET_SPREAD) * exp(-max(over, 0.0) * SUNSET_RISE);
}

// Returns how much of a ring of `density` covers the point `u` outer radii from the planet centre, where
// the ring starts `inner` outer radii out: soft edges and ringlets.
fn ring_cover(u: f32, inner: f32, density: f32) -> f32 {
    if (u < inner || u > 1.0) {
        return 0.0;
    }
    let t = (u - inner) / max(1.0 - inner, 0.0001);
    let edge = smoothstep(inner, inner + RING_EDGE, u) * (1.0 - smoothstep(1.0 - RING_EDGE, 1.0, u));
    let wave = TAU * RINGLETS * t + 1.7 * sin(TAU * 1.3 * t);
    return density * edge * (1.0 - RING_DEPTH * (0.5 + 0.5 * cos(wave)));
}

// Returns the height in metres above the sea level of a planet of `radius` metres of the point `p` metres
// from an eye `height` metres up, where `up.xyz` points away from the centre at the eye and `up.w` is
// `height * (2 radius + height)`. The height is `(|p|^2 + 2 (R + a) p.u + a^2 + 2 R a) / (|q| + R)`, `|q|`
// the distance of the point from the centre: unlike `|q| - R`, no term loses the metres in the size of the
// planet.
fn height_over(p: vec3<f32>, up: vec4<f32>, radius: f32, height: f32) -> f32 {
    let rise = dot(p, p) + 2.0 * (radius + height) * dot(p, up.xyz) + up.w;
    return rise / max(sqrt(max(radius * radius + rise, 0.0)) + radius, 0.001);
}
