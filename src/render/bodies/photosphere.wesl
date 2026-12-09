// The light of the surface of a star where the eye sees it, against the mean light of its disc
// centre: limb darkening, granulation, the facular network at the supergranule edges, and spots.
// `render/bodies/photosphere.rs` fills the values; `universe/photosphere.rs` and
// `universe/convection.rs` give their physics and sources.

import package::render::common::{hash, hash31};

struct Photosphere {
    limb: vec2<f32>,
    cells: vec2<f32>,
    ages: vec4<f32>,
    grain: vec4<f32>,
}

struct Cells {
    near: f32,
    edge: f32,
    life: f32,
}

const PI: f32 = 3.14159265;
const SATURATED: f32 = 9.0;
const GRAIN_MEAN: f32 = 0.086;
const GRAIN_RMS: f32 = 0.433;
const LANE: f32 = 0.12;
const SHARP: vec2<f32> = vec2<f32>(1.0, 3.0);
const SPOTS: i32 = 8;
const SPOT_BELT: vec2<f32> = vec2<f32>(0.087, 0.57);
const UMBRA: f32 = 0.25;
const PENUMBRA: f32 = 0.8;
const UMBRA_SHARE: f32 = 0.4;
const WHITE_CORE: f32 = 0.8;
const RELIEF: f32 = 0.7;
const CLIPPED: f32 = 4.0;

// Returns the cells of the unit-sized cellular field at `p`, `age` lives on, each cell born and
// fading over one life at its own phase, `salt` telling one field from another: the distance to the
// nearest centre, the gap to the second nearest, and how alive the nearest cell is, 0 to 1.
fn cells(p: vec3<f32>, age: f32, salt: f32) -> Cells {
    let base = floor(p);
    var out = Cells(8.0, 8.0, 0.0);
    var second = 8.0;
    for (var i = 0; i < 27; i++) {
        let cell = base + vec3<f32>(f32(i % 3) - 1.0, f32((i / 3) % 3) - 1.0, f32(i / 9) - 1.0);
        let lived = age + hash31(cell + vec3<f32>(salt, 0.0, 0.0));
        let key = cell + vec3<f32>(salt, floor(lived) * 17.0, 0.0);
        let jitter = vec3<f32>(hash31(key + vec3<f32>(0.0, 0.0, 101.0)), hash31(key + vec3<f32>(0.0, 0.0, 211.0)),
            hash31(key + vec3<f32>(0.0, 0.0, 307.0)));
        let d = length(cell + jitter - p);
        if (d < out.near) {
            second = out.near;
            out.near = d;
            out.life = sin(PI * fract(lived));
        } else if (d < second) {
            second = d;
        }
    }
    out.edge = second - out.near;
    return out;
}

// Returns the granulation at the point `m` of the unit star, mean 1, faded in as its cells grow
// from one pixel to three, `span` the change of `m` from one pixel to the next.
fn granulation(m: vec3<f32>, star: Photosphere, span: f32) -> f32 {
    let size = star.cells.x;
    let sharp = smoothstep(SHARP.x, SHARP.y, size / max(span, 1.0e-9)) * star.grain.x;
    if (sharp <= 0.0) {
        return 1.0;
    }
    let found = cells(m / size, star.ages.x, star.grain.z * 4096.0);
    let shape = found.life * (1.0 - found.near) - (1.0 - smoothstep(0.0, LANE, found.edge));
    return 1.0 + sharp * (shape - GRAIN_MEAN) / GRAIN_RMS;
}

// Returns the brightening of the facular network at the edges of the supergranules, which shows
// toward the limb, at the cosine `mu`.
fn faculae(m: vec3<f32>, mu: f32, star: Photosphere, span: f32) -> f32 {
    let size = star.cells.y;
    let sharp = smoothstep(SHARP.x, SHARP.y, size / max(span, 1.0e-9)) * star.grain.y;
    if (sharp <= 0.0) {
        return 1.0;
    }
    let found = cells(m / size, star.ages.y, star.grain.z * 4096.0 + 59.0);
    return 1.0 + sharp * (1.0 - mu) * (1.0 - smoothstep(0.0, LANE, found.edge));
}

// Returns the darkening of the spots at the point `m`: eight groups in the belts of latitude of the
// Sun, each born and fading over its life, sized so that together they cover the share `ages.w`.
fn spots(m: vec3<f32>, star: Photosphere) -> f32 {
    let share = star.ages.w;
    if (share <= 0.0) {
        return 1.0;
    }
    var light = 1.0;
    let most = sqrt(share * 0.5);
    for (var k = 0; k < SPOTS; k++) {
        let slot = f32(k);
        let lived = star.ages.z + hash(u32(k) * 7u + 3u);
        let key = vec3<f32>(slot, floor(lived), star.grain.z * 4096.0);
        let side = select(-1.0, 1.0, hash31(key) > 0.5);
        let lat = side * mix(SPOT_BELT.x, SPOT_BELT.y, hash31(key + vec3<f32>(0.0, 0.0, 17.0)));
        let lon = 2.0 * PI * hash31(key + vec3<f32>(0.0, 0.0, 29.0));
        let at = vec3<f32>(cos(lat) * cos(lon), sin(lat), cos(lat) * sin(lon));
        let r = max(most * sin(PI * fract(lived)), 1.0e-6);
        let d = length(m - at);
        let umbra = mix(UMBRA, PENUMBRA, smoothstep(0.8 * UMBRA_SHARE * r, 1.2 * UMBRA_SHARE * r, d));
        light = light * mix(umbra, 1.0, smoothstep(0.9 * r, r, d));
    }
    return light;
}

// Returns the light of the surface at the point `m` of the unit star, in its own turning axes, seen
// at the cosine `mu`, against the centre of its disc, `span` the change of `m` from one pixel to the
// next.
fn surface_light(m: vec3<f32>, mu: f32, star: Photosphere, span: f32) -> f32 {
    let off = 1.0 - clamp(mu, 0.0, 1.0);
    let limb = 1.0 - star.limb.x * off - star.limb.y * off * off;
    return limb * granulation(m, star, span) * faculae(m, mu, star, span) * spots(m, star);
}

// Returns the linear light `light` as an eye or a camera records it: the brightest it takes is
// `SATURATED`, past which the light keeps its hue and goes no brighter.
fn saturated(light: vec3<f32>) -> vec3<f32> {
    let top = max(max(light.r, light.g), light.b);
    return light * min(1.0, SATURATED / max(top, 1.0e-9));
}

// Returns the disc `kept` by [`saturated`] as a lens records a light far past its range, `seen` being the
// light before it was held, `light` the share of the centre the surface gives at this point and `mu` the
// cosine at which the eye faces it. Every channel of a clipped pixel is full, so the middle of the disc
// goes white while its rim keeps the colour of the star, and the limb darkening, the cells and the spots
// stay readable as the share of the centre they leave. Light inside the range, as through a filter, is
// returned as `kept`.
fn bleached(kept: vec3<f32>, seen: vec3<f32>, light: f32, mu: f32) -> vec3<f32> {
    let over = smoothstep(1.0, CLIPPED, max(max(seen.r, seen.g), seen.b) / SATURATED);
    let hue = kept / max(max(max(kept.r, kept.g), kept.b), 1.0e-9);
    let tone = mix(hue, vec3<f32>(1.0), WHITE_CORE * smoothstep(0.0, 1.0, mu));
    let relief = pow(clamp(light, 0.0, 1.0), RELIEF);
    return mix(kept, tone * (SATURATED * relief), over);
}
