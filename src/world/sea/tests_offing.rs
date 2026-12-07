//! Tests of the sea from afar: the near sea and the sea the terrain paints are one colour where they hand
//! over, and the ground shader reads the numbers the water shader has.

use super::*;
use crate::render::Palette;
use crate::universe::PlanetRecord;
use crate::wind::Wind;
use crate::world::ground::{GUST_AT, place_map};
use crate::world::lands::Lands;
use crate::world::sea::uniform::{DAY_EDGE, FogLook};

/// The water shader, the shader of the open sea and the ground shader.
const SHADERS: [&str; 3] = [
    include_str!("water.wesl"),
    include_str!("offing.wesl"),
    include_str!("../ground.wesl"),
];

/// Lines of the shader of the open sea that hold the numbers replayed here and read its texels.
const OFFING_LINES: [&str; 6] = [
    "const OFFING_F0: f32 = 0.02;",
    "const OFFING_NIGHT: vec3<f32> = vec3<f32>(0.07, 0.10, 0.22);",
    "const OFFING_SUN_TINT: f32 = 0.4;",
    "offing.shallow = textureLoad(map, vec2<i32>(OFFING_AT + 5, 0), 0);",
    "return mix(body, sky, offing_fresnel(offing, ndv));",
    "return mix(body, offing_sky(offing, ndv) * time.y, offing_fresnel(offing, ndv));",
];

/// Light of the night on the water, `OFFING_NIGHT` in `offing.wesl`.
const NIGHT: Vec3 = Vec3::new(0.07, 0.10, 0.22);

/// Reflectance of water seen straight down, `OFFING_F0` in `offing.wesl` and `WATER_F0` in `water.wesl`.
const F0: f32 = 0.02;

/// Replays `open_sea` of `offing.wesl` from the texels the ground shader reads: the colour of deep water
/// seen at the cosine `ndv`, at a place with the `day` and the sky `gain` given.
fn open_sea(texels: &[Vec4; TEXELS], (day, gain): (f32, f32), ndv: f32) -> Vec3 {
    let [zenith, horizon, deep, sun, ..] = texels.map(Vec4::truncate);
    let lit = NIGHT.lerp(Vec3::ONE.lerp(sun, 0.4), day) + Vec3::splat(texels[2].w);
    let sky = horizon.lerp(zenith, ndv.clamp(0.0, 1.0).sqrt()) * gain;
    let fresnel = (F0 + (1.0 - F0) * (1.0 - ndv).powi(5)) * texels[1].w;
    (deep * lit).lerp(sky, fresnel)
}

/// Returns the values of the water shader at `hour` of the day, a share of it from 0 to 1, for `liquid`.
fn water_at(hour: f32, liquid: &Liquid) -> WaterUniform {
    let fog = FogLook::from_fog(None, Vec3::ONE);
    let water = WaterUniform::new(&Palette::at(hour), &Wind::default(), 0.0, &fog);
    water.of(liquid).over(Lands::of(&PlanetRecord::TEMPERATE))
}

/// From straight above deep water is its own dark colour, and toward the horizon it is the sky: the look
/// the owner likes close by now holds at every distance.
#[test]
fn the_open_sea_is_dark_from_above_and_the_sky_at_the_horizon() {
    let water = water_at(0.25, &Liquid::WATER);
    let far = texels(&water, true);
    let down = open_sea(&far, (1.0, 1.0), 1.0);
    let level = open_sea(&far, (1.0, 1.0), 0.0);
    assert!(down.max_element() < 0.3 && down.z > down.x, "{down}");
    assert!((level - water.horizon.truncate()).abs().max_element() < 1.0e-6);
    assert!(level.element_sum() > down.element_sum());
}

/// The texels carry what the water shader has, where the shaders read them: after the light of the place
/// and the cloud shadow in a texture that has room for them, with the key of the flat sea and whether a
/// sea shows. The gusts of the turf follow in the last texel.
#[test]
fn the_ground_reads_the_numbers_of_the_water() {
    let water = water_at(0.3, &Liquid::WATER);
    let [zenith, horizon, deep, sun, key, shallow] = texels(&water, true);
    assert_eq!((zenith, sun), (water.zenith, water.sun_color));
    assert_eq!(horizon, water.horizon.truncate().extend(water.deep.w));
    assert_eq!(deep, water.deep.truncate().extend(water.shallow.w));
    assert_eq!(shallow, water.shallow.truncate().extend(0.0));
    let home = Lands::of(&PlanetRecord::TEMPERATE).sea_key();
    assert_eq!(key, Vec4::new(home.x, home.y, 1.0, water.foam.w));
    assert_eq!(texels(&water, false)[4].z, 0.0);
    let map = place_map();
    let room = map.data.as_ref().map_or(0, |data| data.len());
    assert_eq!(GUST_AT, AT + TEXELS);
    assert_eq!(room, 16 * (GUST_AT + 1));
    assert_eq!(map.texture_descriptor.size.width as usize, GUST_AT + 1);
    let packed = bytes(&texels(&water, true));
    assert_eq!(packed[..4], water.zenith.x.to_le_bytes());
    assert_eq!(packed[16 * 4..16 * 4 + 4], home.x.to_le_bytes());
}

/// The water shader holds the formulas replayed here: it draws its water with the model of the open sea,
/// blends over the bed with one alpha and adds what that alpha misses of a sand bed.
#[test]
fn the_shaders_share_the_open_sea() {
    let [water, ..] = SHADERS;
    for line in [
        "let path = offing_path(column, ndv);",
        "let through = offing_through(offing, path);",
        "let clear = min(through.r, min(through.g, through.b));",
        "let scattered = offing_scatter(offing, path) * offing_light(offing, day) * (1.0 - through);",
        "let body = scattered + BED * offing_lit(offing, day) * (through - vec3<f32>(clear));",
        "var sky = sky_color(dot(r, up)) * time.z;",
        "var cover = fresnel + (1.0 - fresnel) * (1.0 - clear);",
        "var color = (sky * fresnel + body * (1.0 - fresnel)) / max(cover, 0.001);",
        "offing.horizon = vec4<f32>(water.horizon.rgb, water.deep.w);",
        "offing.deep = vec4<f32>(water.deep.rgb, water.shallow.w);",
        "offing.key = vec4<f32>(water.far.xy, 1.0, water.foam.w);",
        "offing.shallow = vec4<f32>(water.shallow.rgb, 0.0);",
        "return vec4<f32>(aerial(vec4<f32>(col.rgb, 1.0), world, place).rgb, alpha);",
    ] {
        assert!(water.contains(line), "{line}");
    }
}

/// The shader of the open sea holds the numbers replayed here and reads its texels where they are written,
/// and the ground shader paints the sea over the terrain with it from the height of each pixel, and draws
/// any other fragment whose uv holds the offing key as the open sea.
#[test]
fn the_ground_draws_the_open_sea() {
    let [_, offing, ground] = SHADERS;
    let at = format!("const OFFING_AT: i32 = {AT};");
    let edge = format!(
        "const OFFING_DAY_EDGE: vec2<f32> = vec2<f32>({:?}, {:?});",
        DAY_EDGE.0, DAY_EDGE.1
    );
    for line in [at.as_str(), edge.as_str()].into_iter().chain(OFFING_LINES) {
        assert!(offing.contains(line), "{line}");
    }
    for line in [
        "offing_uv = in.uv;",
        "let key = offing_key(place_map);",
        "let altitude = vec2<f32>(height, fwidth(height));",
        "} else if (is_offing(key, place, offing_uv, in.world_position.xyz)) {",
    ] {
        assert!(ground.contains(line), "{line}");
    }
    assert!(ground.contains(
        "coast(offing_from(place_map), place, in.world_position.xyz, pbr_input.V, out.color.rgb, altitude)"
    ));
    assert!(ground.contains(
        "open_sea(offing_from(place_map), place, in.world_position.xyz, sea_up, pbr_input.V)"
    ));
}

#[path = "tests_handover.rs"]
mod handover;
