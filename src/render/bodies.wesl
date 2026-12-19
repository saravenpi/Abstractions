import bevy_pbr::render::forward_io::VertexOutput;
import bevy_pbr::render::mesh_view_bindings::view;
import bevy_pbr::render::pbr_types::{PbrInput, pbr_input_new};
import package::render::cloud_field::{OCTAVES, broad_cover, day_side, lone, puff, shade, space_noise};
import package::render::daylight::{
    Place, aerial, height_at, light_at, sky_around, sky_response, sun_response, transmit,
};
import package::render::common::ring_cover;
import package::render::bodies::photosphere::{Photosphere, bleached, saturated, surface_light};
import package::render::season::{Season, look_at, tinted};

struct Body {
    color: vec4<f32>,
    light: vec4<f32>,
    ember: vec4<f32>,
    axis: vec4<f32>,
    tone: vec4<f32>,
    storm: vec4<f32>,
    spot: vec4<f32>,
    rings: vec4<f32>,
    map: vec4<f32>,
    glow: vec4<f32>,
    sun: vec4<f32>,
    cloud: vec4<f32>,
    fixed_x: vec4<f32>,
    fixed_y: vec4<f32>,
    fixed_z: vec4<f32>,
    drift: vec4<f32>,
    orb: vec4<f32>,
    veil: vec4<f32>,
    occluders: array<vec4<f32>, 4>,
}

struct Out {
    @location(0) color: vec4<f32>,
    @builtin(frag_depth) depth: f32,
}

struct Seen {
    n: vec3<f32>,
    v: vec3<f32>,
    at: vec3<f32>,
    miss: f32,
}

@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> body: Body;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var cover_map: texture_cube<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(2) var cover_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(3) var surface_map: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(4) var surface_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(5) var relief_map: texture_2d_array<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(6) var relief_sampler: sampler;
@group(constants::MATERIAL_BIND_GROUP) @binding(10) var<uniform> place: Place;
@group(constants::MATERIAL_BIND_GROUP) @binding(11) var<uniform> season: Season;

const LIMB: f32 = 0.55;
const ROUGHNESS: f32 = 0.95;
const REFLECTANCE: f32 = 0.05;
const SHELL: f32 = 1.5;
const QUARTER: f32 = 0.78539816;
const SCATTER: f32 = 0.0795775;

fn ring_shade(n: vec3<f32>, l: vec3<f32>) -> f32 {
    let outer = body.rings.y;
    let axis = body.axis.xyz;
    let height = dot(n, axis);
    let rise = dot(l, axis);
    if (outer <= 0.0 || height * rise >= 0.0) {
        return 1.0;
    }
    let hit = n - l * (height / rise);
    return 1.0 - ring_cover(length(hit) / outer, body.rings.x / outer, body.rings.z);
}

fn disc_share(star: f32, other: f32, apart: f32) -> f32 {
    if (star <= 0.0 || other <= 0.0 || apart >= star + other) {
        return 0.0;
    }
    if (apart <= abs(other - star)) {
        let ratio = min(other / star, 1.0);
        return ratio * ratio;
    }
    let near = acos(clamp((apart * apart + star * star - other * other) / (2.0 * apart * star), -1.0, 1.0));
    let far = acos(clamp((apart * apart + other * other - star * star) / (2.0 * apart * other), -1.0, 1.0));
    let kite = sqrt(max((star + other - apart) * (apart + star - other) * (apart - star + other) * (apart + star + other), 0.0));
    return clamp((star * star * near + other * other * far - 0.5 * kite) / (3.14159265 * star * star), 0.0, 1.0);
}

fn share_under(q: vec3<f32>, toward: vec3<f32>, star: f32, occ: vec4<f32>) -> f32 {
    let w = occ.xyz - q;
    let along = dot(w, toward);
    if (occ.w <= 0.0 || along <= 0.0) {
        return 0.0;
    }
    let apart = atan2(length(w - toward * along), along);
    return disc_share(star, asin(min(occ.w / max(length(w), 0.000001), 1.0)), apart);
}

// The share of the light of the star, `toward` from the body, that reaches the point `q` of the body, in
// radii of the body from its centre, past the nearest bodies in the way, each of which hides its own share
// of the disc of the star, `star` radians across.
fn eclipsed(q: vec3<f32>, toward: vec3<f32>, star: f32) -> f32 {
    var lit = 1.0;
    for (var i = 0; i < 4; i = i + 1) {
        lit = lit * (1.0 - share_under(q, toward, star, body.occluders[i]));
    }
    return lit;
}

fn fbm_planet(p: vec3<f32>) -> f32 {
    var sum = 0.0;
    var amp = 0.5;
    var freq = 1.0;
    for (var i = 0; i < 4; i = i + 1) {
        sum = sum + amp * (space_noise(p * freq) - 0.5);
        freq = freq * 2.07;
        amp = amp * 0.5;
    }
    return sum;
}

fn surface(n: vec3<f32>) -> vec3<f32> {
    let to_fixed = mat3x3<f32>(body.fixed_x.xyz, body.fixed_y.xyz, body.fixed_z.xyz);
    let p = normalize(to_fixed * n);
    if (body.axis.w <= 0.0) {
        let grain = 0.84 + 0.34 * (space_noise(p * 4.5) - 0.5 + 0.5 * fbm_planet(p * 9.0));
        return body.color.rgb * clamp(grain, 0.72, 1.24);
    }
    let warp = vec3<f32>(
        fbm_planet(p * 2.4 + vec3<f32>(3.1, 1.7, 5.9)),
        fbm_planet(p * 2.4 + vec3<f32>(7.4, 2.3, 1.2)),
        fbm_planet(p * 2.4 + vec3<f32>(2.8, 8.6, 4.5)),
    );
    let q = p + warp * 0.28;
    let eddy = fbm_planet(q * vec3<f32>(1.8, 6.2, 1.8));
    let wave = sin(q.y * body.axis.w + body.tone.w + eddy * 4.2);
    let t = smoothstep(-0.65, 0.65, wave);
    let festoon = smoothstep(0.15, 0.55, abs(eddy));
    let mid = mix(body.tone.rgb, body.spot.rgb, 0.35);
    let zoned = mix(mix(body.color.rgb, body.tone.rgb, t), mid, festoon * 0.55);
    let polar = smoothstep(0.75, 1.0, abs(p.y));
    let banded = mix(zoned, body.tone.rgb * 0.72, polar * 0.65);
    let size = body.storm.w;
    let rim = dot(n, body.storm.xyz) + warp.y * 0.012;
    let spot = smoothstep(size, mix(size, 1.0, 0.45), rim);
    return mix(banded, body.spot.rgb, spot);
}

fn clouds(n: vec3<f32>, v: vec3<f32>, l: vec3<f32>, span: f32) -> vec4<f32> {
    let to_fixed = mat3x3<f32>(body.fixed_x.xyz, body.fixed_y.xyz, body.fixed_z.xyz);
    let dir = to_fixed * n;
    let cover = broad_cover(cover_map, cover_sampler, dir, body.cloud.w);
    let spot = dir * body.map.w;
    let cloud = puff(spot, body.drift, to_fixed * l, dot(n, v), cover, span * body.map.w, OCTAVES);
    let alpha = saturate(cloud.density * lone(cloud, cover) * body.sun.w * body.map.z * body.veil.w);
    if (alpha <= 0.004) {
        discard;
    }
    return vec4<f32>(shade(day_side(body.cloud.rgb, n, l), cloud, true), alpha);
}

fn face_of(d: vec3<f32>) -> vec3<f32> {
    let a = abs(d);
    var layer = 0.0;
    var n = vec3<f32>(1.0, 0.0, 0.0);
    var u = vec3<f32>(0.0, 0.0, 1.0);
    var v = vec3<f32>(0.0, 1.0, 0.0);
    if (a.x >= a.y && a.x >= a.z) {
        if (d.x <= 0.0) {
            layer = 1.0;
            n = vec3<f32>(-1.0, 0.0, 0.0);
            u = vec3<f32>(0.0, 1.0, 0.0);
            v = vec3<f32>(0.0, 0.0, 1.0);
        }
    } else if (a.y >= a.z) {
        layer = select(3.0, 2.0, d.y > 0.0);
        n = vec3<f32>(0.0, sign(d.y), 0.0);
        u = vec3<f32>(1.0, 0.0, 0.0);
        v = vec3<f32>(0.0, 0.0, sign(d.y));
    } else {
        layer = select(5.0, 4.0, d.z > 0.0);
        n = vec3<f32>(0.0, 0.0, sign(d.z));
        u = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 1.0, 0.0), d.z > 0.0);
        v = select(vec3<f32>(0.0, 1.0, 0.0), vec3<f32>(1.0, 0.0, 0.0), d.z > 0.0);
    }
    let depth = dot(d, n);
    let at = vec2<f32>(atan(dot(d, u) / depth), atan(dot(d, v) / depth)) / QUARTER;
    return vec3<f32>(at * 0.5 + 0.5, layer);
}

fn face_at(n: vec3<f32>, span: f32) -> vec4<f32> {
    let to_fixed = mat3x3<f32>(body.fixed_x.xyz, body.fixed_y.xyz, body.fixed_z.xyz);
    let at = face_of(to_fixed * n);
    let side = f32(textureDimensions(surface_map).x);
    let lod = max(log2(max(span, 1.0e-6) * side / (2.0 * QUARTER)), 0.0);
    return vec4<f32>(at, lod);
}

// The tilt of the ground in render axes, and in w the share of the open sky it sees.
fn lean(at: vec4<f32>) -> vec4<f32> {
    let stored = textureSampleLevel(relief_map, relief_sampler, at.xy, i32(at.z), at.w);
    let to_fixed = mat3x3<f32>(body.fixed_x.xyz, body.fixed_y.xyz, body.fixed_z.xyz);
    return vec4<f32>(transpose(to_fixed) * (stored.xyz * 2.0 - 1.0), stored.w);
}

fn seen(in: VertexOutput) -> Seen {
    let eye = view.world_position;
    var out: Seen;
    out.n = normalize(in.world_normal);
    out.v = normalize(eye - in.world_position.xyz);
    out.at = in.world_position.xyz;
    out.miss = 0.0;
    let radius = select(body.orb.w, body.map.x, in.uv.x > SHELL);
    if (radius <= 0.0) {
        return out;
    }
    let d = -out.v;
    let o = (eye - body.orb.xyz) / radius;
    let p = o - d * dot(o, d);
    let off = dot(p, p);
    out.n = normalize(p - d * sqrt(max(1.0 - off, 0.0)));
    out.at = body.orb.xyz + out.n * radius;
    out.miss = off - 1.0;
    return out;
}

fn veiled(lit: vec3<f32>, sun: vec3<f32>, facing: f32) -> vec3<f32> {
    let share = place.colour.w;
    if (share <= 0.0) {
        return lit;
    }
    let through = mix(vec3<f32>(1.0), transmit(facing, place.star.w), share);
    let haze = sun * (SCATTER * place.air.z) * view.exposure;
    return lit * through + haze * (vec3<f32>(1.0) - through);
}

fn depth_of(at: vec3<f32>) -> f32 {
    let clip = view.clip_from_world * vec4<f32>(at, 1.0);
    return clip.z / clip.w;
}

// The veil stands in the depth of the frame where the ray of the pixel first meets the sphere of
// `body.veil.y` radii over the highest ground, so it is drawn over every ground of the world under
// it; a camera inside that sphere sees it at the depth of the ball. Any other body keeps `rest`.
fn veil_depth(hit: Seen, rest: f32) -> f32 {
    let top = body.veil.y;
    if (top <= 1.0 || body.orb.w <= 0.0) {
        return rest;
    }
    let eye = view.world_position;
    let d = -hit.v;
    let o = (eye - body.orb.xyz) / body.orb.w;
    let b = dot(o, d);
    let c = dot(o, o) - top * top;
    if (c <= 0.0) {
        return depth_of(hit.at);
    }
    let t = -b - sqrt(max(b * b - c, 0.0));
    return depth_of(eye + d * (t * body.orb.w));
}

// The light the ground of the world gets at the point of `in`, by the rule `relit_under` of
// `daylight.wesl` gives it past the shadow maps and the occlusion pass: the sun of the place, and the
// sky over it by direction with the light the ground sends back and the twilight arch, by the same
// `sky_around`. `up` is the way up there and `open` the share of the sky the ground sees.
fn placed(in: PbrInput, site: Place, up: vec3<f32>, open: f32) -> vec3<f32> {
    let at = height_at(site, in.world_position.xyz);
    let here = light_at(site, at.x, at.y);
    let q = (in.world_position.xyz - site.centre.xyz) / max(site.centre.w, 0.000001);
    let sun = here.sun * (sun_response(in, site.star.xyz) * ring_shade(up, site.star.xyz) * eclipsed(q, site.star.xyz, body.light.w));
    let around = sky_around(in, site, here, at, up);
    return sun + around * open * sky_response(in);
}

// The light of a body seen from afar through its own air, lit point by point by the rule of its
// ground, with the light `ember` it gives off by itself.
fn afar(in: PbrInput, n: vec3<f32>, facing: f32, limb: f32, ember: vec3<f32>) -> vec3<f32> {
    let l = body.light.xyz;
    let here = light_at(place, dot(n, l), 0.0);
    let direct = here.sun * (sun_response(in, l) * (ring_shade(n, l) * eclipsed(n, l, body.light.w) * place.air.z));
    let around = sky_response(in) * here.sky * place.air.z;
    var lit = veiled((direct + around) * limb * view.exposure + ember, here.sun, facing);
    let luma = dot(lit, vec3<f32>(0.2126, 0.7152, 0.0722));
    let resolved = body.map.z;
    if (resolved < 0.999 && luma > 0.95) {
        let cap = 0.95 + (luma - 0.95) / (1.0 + (luma - 0.95) * 4.0);
        lit = lit * mix(cap / luma, 1.0, resolved);
    }
    return lit;
}

// The light of the planet under the camera: the light of its ground and the air between it and the
// camera, as `ground.wesl` draws them, with the light `ember` it gives off by itself.
fn below(in: PbrInput, n: vec3<f32>, open: f32, ember: vec3<f32>) -> vec3<f32> {
    let near = placed(in, place, n, open) * view.exposure + ember;
    return aerial(vec4<f32>(near, 1.0), in.world_position.xyz, place).rgb;
}

// The light of the disc of a star where its surface `n` faces the eye at the cosine `facing`, `span`
// the change of `n` from one pixel to the next: the light of its surface at its true luminance, through
// the exposure, as the eye records it.
fn star_disc(n: vec3<f32>, facing: f32, span: f32) -> vec3<f32> {
    let to_fixed = mat3x3<f32>(body.fixed_x.xyz, body.fixed_y.xyz, body.fixed_z.xyz);
    let star = Photosphere(body.tone.xy, body.tone.zw, body.storm, body.spot);
    let light = surface_light(to_fixed * n, facing, star, span);
    let seen = body.color.rgb * (body.color.w * light * view.exposure);
    return bleached(saturated(seen), seen, light, facing);
}

fn shown(color: vec3<f32>, alpha: f32, depth: f32) -> Out {
    var lit: Out;
    lit.color = vec4<f32>(color, alpha);
    lit.depth = depth;
    return lit;
}

@fragment
fn fragment(in: VertexOutput) -> Out {
    let hit = seen(in);
    let n = hit.n;
    let v = hit.v;
    let facing = max(dot(n, v), 0.0);
    let span = max(length(dpdx(n)), length(dpdy(n)));
    if (hit.miss > 0.0) {
        discard;
    }
    if (body.color.w > 0.0) {
        return shown(star_disc(n, facing, span), 1.0, in.position.z);
    }
    if (in.uv.x > SHELL) {
        let sky = clouds(n, v, body.light.xyz, span);
        return shown(sky.rgb, sky.a, in.position.z);
    }
    var mapped = vec4<f32>(body.color.rgb, 0.0);
    var tilt = vec4<f32>(0.0, 0.0, 0.0, 1.0);
    if (body.glow.w > 0.0) {
        let at = face_at(n, span);
        mapped = textureSampleLevel(surface_map, surface_sampler, at.xy, i32(at.z), at.w);
        tilt = lean(at);
    }
    let baked = tinted(mapped.rgb, look_at(season, n, 0.0));
    let albedo = mix(surface(n), baked, body.map.z);
    let ember = mix(body.ember.rgb, body.glow.rgb * mapped.a, body.map.z);
    let limb = select(1.0, mix(LIMB, 1.0, sqrt(facing)), body.axis.w > 0.0);
    let bent = normalize(n + tilt.xyz * body.map.z);
    var ground = pbr_input_new();
    ground.material.base_color = vec4<f32>(albedo, 1.0);
    ground.material.perceptual_roughness = ROUGHNESS;
    ground.material.reflectance = vec3<f32>(REFLECTANCE);
    ground.world_position = vec4<f32>(hit.at, 1.0);
    ground.world_normal = bent;
    ground.N = bent;
    ground.V = v;
    var lit = vec3<f32>(0.0);
    if (body.veil.z >= 1.0) {
        lit = below(ground, n, mix(1.0, tilt.w, body.map.z), ember);
    } else if (body.veil.z > 0.0) {
        let far = afar(ground, n, facing, limb, ember);
        let near = below(ground, n, mix(1.0, tilt.w, body.map.z), ember);
        lit = mix(far, near, body.veil.z);
    } else {
        lit = afar(ground, n, facing, limb, ember);
    }
    return shown(lit, body.veil.x, veil_depth(hit, in.position.z));
}
