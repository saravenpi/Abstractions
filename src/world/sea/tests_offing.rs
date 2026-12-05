//! Tests of the open sea: the near sea ends in the very colour the flat sea of the terrain is drawn with,
//! and the ground shader reads the numbers the water shader has.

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

/// Light of the night on the water, `OFFING_NIGHT` in `offing.wesl`.
const NIGHT: Vec3 = Vec3::new(0.07, 0.10, 0.22);

/// Reflectance of water seen straight down, `OFFING_F0` in `offing.wesl` and `WATER_F0` in `water.wesl`.
const F0: f32 = 0.02;

/// Replays `open_sea` of `offing.wesl` from the texels the ground shader reads: the colour of deep water
/// seen at the cosine `ndv`, at a place with the `day` and the sky `gain` given.
fn open_sea(texels: &[Vec4; TEXELS], (day, gain): (f32, f32), ndv: f32) -> Vec3 {
    let [zenith, horizon, deep, sun, _] = texels.map(Vec4::truncate);
    let lit = NIGHT.lerp(Vec3::ONE.lerp(sun, 0.4), day) + Vec3::splat(texels[2].w);
    let sky = horizon.lerp(zenith, ndv.clamp(0.0, 1.0).sqrt()) * gain;
    let fresnel = (F0 + (1.0 - F0) * (1.0 - ndv).powi(5)) * texels[1].w;
    (deep * lit).lerp(sky, fresnel)
}

/// Replays the near sea of `water.wesl` where it has dropped its waves, its foam and its glints: water of
/// the shade of its depth, 1 over deep water, under the same view and the same day.
fn near_sea(water: &WaterUniform, (day, gain): (f32, f32), ndv: f32, shade: f32) -> Vec3 {
    let light = NIGHT.lerp(Vec3::ONE.lerp(water.sun_color.truncate(), 0.4), day);
    let liquid = water.shallow.truncate().lerp(water.deep.truncate(), shade);
    let body = liquid * (light + Vec3::splat(water.shallow.w));
    let rise = ndv.clamp(0.0, 1.0).powf(0.5);
    let sky = water.horizon.truncate().lerp(water.zenith.truncate(), rise) * gain;
    let fresnel = (F0 + (1.0 - F0) * (1.0 - ndv).powi(5)) * water.deep.w;
    body.lerp(sky, fresnel)
}

/// Returns the values of the water shader at `hour` of the day, a share of it from 0 to 1, for `liquid`.
fn water_at(hour: f32, liquid: &Liquid) -> WaterUniform {
    let fog = FogLook::from_fog(None, Vec3::ONE);
    let water = WaterUniform::new(&Palette::at(hour), &Wind::default(), 0.0, &fog);
    water.of(liquid).over(Lands::of(&PlanetRecord::TEMPERATE))
}

/// On both sides of the seam the sea is one colour: the near sea over deep water, with its detail gone,
/// and the flat sea of the terrain drawn from the texels, at every hour, from every angle of view, at any
/// day of the place, for water and for a liquid that shines. Over shallow water the near sea differs, so
/// the check is not empty.
#[test]
fn the_near_sea_and_the_terrain_sea_are_one_colour_at_the_seam() {
    let lava = Liquid {
        glow: 4.0,
        mirror: 0.1,
        ..Liquid::WATER
    };
    for (hour, liquid) in [0.0, 0.25, 0.4, 0.5, 0.75]
        .into_iter()
        .flat_map(|hour| [Liquid::WATER, lava].map(|liquid| (hour, liquid)))
    {
        let water = water_at(hour, &liquid);
        let far = texels(&water, true);
        for (step, time) in
            (0..=20).flat_map(|s| [(0.0, 0.4), (0.3, 1.0), (1.0, 1.3)].map(|t| (s, t)))
        {
            let ndv = step as f32 / 20.0;
            let off = near_sea(&water, time, ndv, 1.0) - open_sea(&far, time, ndv);
            assert!(off.abs().max_element() < 1.0e-6, "{hour} {ndv}: {off}");
        }
        let shallow = near_sea(&water, (1.0, 1.0), 1.0, 0.0) - open_sea(&far, (1.0, 1.0), 1.0);
        assert!(shallow.abs().max_element() > 0.05);
    }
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
    let [zenith, horizon, deep, sun, key] = texels(&water, true);
    assert_eq!((zenith, sun), (water.zenith, water.sun_color));
    assert_eq!(horizon, water.horizon.truncate().extend(water.deep.w));
    assert_eq!(deep, water.deep.truncate().extend(water.shallow.w));
    let home = Lands::of(&PlanetRecord::TEMPERATE).sea_key();
    assert_eq!(key, Vec4::new(home.x, home.y, 1.0, 0.0));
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

/// The water shader holds the formulas replayed here: it ends in the open sea and keeps for its own body
/// the light, the sky and the mirror of it.
#[test]
fn the_shaders_share_the_open_sea() {
    let [water, ..] = SHADERS;
    for line in [
        "let light = mix(vec3<f32>(0.07, 0.10, 0.22), mix(vec3<f32>(1.0), water.sun_color.rgb, 0.4), day);",
        "let body = mix(water.shallow.rgb, water.deep.rgb, shade) * (light + vec3<f32>(water.shallow.w));",
        "var sky = sky_color(dot(r, up)) * time.z;",
        "let plain = vec4<f32>(open_sea(offing_of(), place, world, up, v), shelf);",
        "col = mix(col, plain, turned);",
        "offing.horizon = vec4<f32>(water.horizon.rgb, water.deep.w);",
        "offing.deep = vec4<f32>(water.deep.rgb, water.shallow.w);",
        "return vec4<f32>(aerial(vec4<f32>(col.rgb, 1.0), world, place).rgb, alpha);",
    ] {
        assert!(water.contains(line), "{line}");
    }
}

/// The shader of the open sea holds the numbers replayed here and reads its texels where they are written,
/// and the ground shader draws the flat sea of the terrain with it: a terrain fragment is open sea where
/// the sea share of its vertex colours is whole, any other fragment where its uv holds the offing key.
#[test]
fn the_ground_draws_the_open_sea() {
    let [_, offing, ground] = SHADERS;
    let at = format!("const OFFING_AT: i32 = {AT};");
    let edge = format!(
        "const OFFING_DAY_EDGE: vec2<f32> = vec2<f32>({:?}, {:?});",
        DAY_EDGE.0, DAY_EDGE.1
    );
    for line in [
        at.as_str(),
        edge.as_str(),
        "const OFFING_F0: f32 = 0.02;",
        "const OFFING_NIGHT: vec3<f32> = vec3<f32>(0.07, 0.10, 0.22);",
        "const OFFING_SUN_TINT: f32 = 0.4;",
        "return mix(body, sky, offing_fresnel(offing, ndv));",
    ] {
        assert!(offing.contains(line), "{line}");
    }
    for line in [
        "offing_uv = in.uv;",
        "let key = offing_key(place_map);",
        "offing_uv = select(vec2<f32>(-1.0), key.xy, soil.sea > 0.99);",
        "if (is_offing(key, place, offing_uv, in.world_position.xyz)) {",
    ] {
        assert!(ground.contains(line), "{line}");
    }
    assert!(ground.contains(
        "open_sea(offing_from(place_map), place, in.world_position.xyz, sea_up, pbr_input.V)"
    ));
}
