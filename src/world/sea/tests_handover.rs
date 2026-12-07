//! Tests of the hand-over of the sea: the near sea, blended over its bed with one alpha, and the sea the
//! terrain paints over that bed from afar are one colour model, so nothing changes colour with distance.

use bevy::prelude::*;

use super::{open_sea, water_at};
use crate::world::sea::absorb;
use crate::world::sea::liquid::Liquid;
use crate::world::sea::offing::texels;
use crate::world::sea::tune::BED;
use crate::world::sea::uniform::WaterUniform;

/// Light of the night on the water, `OFFING_NIGHT` in `offing.wesl`.
const NIGHT: Vec3 = Vec3::new(0.005, 0.008, 0.018);

/// Reflectance of water seen straight down, `OFFING_F0` in `offing.wesl` and `WATER_F0` in `water.wesl`.
const F0: f32 = 0.02;

/// Light of the place on the water at `day`, without the light the liquid gives off: `offing_lit`.
fn lit(water: &WaterUniform, day: f32) -> Vec3 {
    NIGHT.lerp(Vec3::ONE.lerp(water.sun_color.truncate(), 0.4), day)
}

/// Returns the liquid the water shader draws, from its values.
fn liquid_of(water: &WaterUniform) -> Liquid {
    Liquid {
        shallow: water.shallow.truncate(),
        deep: water.deep.truncate(),
        cover: water.foam.w,
        ..Liquid::WATER
    }
}

/// Replays `sea_over` of `offing.wesl`, the sea the terrain paints from afar: water `depth` metres deep over
/// a lit bed of colour `bed`, seen at the cosine `ndv`, at a place with the `day` and the sky `gain` given.
fn painted(water: &WaterUniform, bed: Vec3, depth: f32, (day, gain): (f32, f32), ndv: f32) -> Vec3 {
    let liquid = liquid_of(water);
    let path = absorb::path(depth, ndv);
    let kept = absorb::through(&liquid, path);
    let light = lit(water, day) + Vec3::splat(water.shallow.w);
    let body = bed * kept + absorb::scatter(&liquid, path) * light * (Vec3::ONE - kept);
    let sky = water
        .horizon
        .truncate()
        .lerp(water.zenith.truncate(), ndv.clamp(0.0, 1.0).sqrt())
        * gain;
    let fresnel = (F0 + (1.0 - F0) * (1.0 - ndv).powi(5)) * water.deep.w;
    body.lerp(sky, fresnel)
}

/// Replays the near sea of `water.wesl` where it has dropped its waves, its foam and its glints, blended
/// over a lit bed of colour `bed` with its one alpha: the water `depth` metres deep, under the same view and
/// the same day.
fn near_sea(
    water: &WaterUniform,
    bed: Vec3,
    depth: f32,
    (day, gain): (f32, f32),
    ndv: f32,
) -> Vec3 {
    let liquid = liquid_of(water);
    let path = absorb::path(depth, ndv);
    let kept = absorb::through(&liquid, path);
    let clear = kept.min_element();
    let light = lit(water, day) + Vec3::splat(water.shallow.w);
    let scattered = absorb::scatter(&liquid, path) * light * (Vec3::ONE - kept);
    let body = scattered + BED * lit(water, day) * (kept - Vec3::splat(clear));
    let rise = ndv.clamp(0.0, 1.0).powf(0.5);
    let sky = water.horizon.truncate().lerp(water.zenith.truncate(), rise) * gain;
    let fresnel = (F0 + (1.0 - F0) * (1.0 - ndv).powi(5)) * water.deep.w;
    let cover = fresnel + (1.0 - fresnel) * (1.0 - clear);
    let colour = (sky * fresnel + body * (1.0 - fresnel)) / cover.max(0.001);
    colour * cover + bed * (1.0 - cover)
}

/// On both sides of the hand-over the sea is one colour: the near sea, with its detail gone, blended over a
/// sand bed, and the sea the terrain paints over that bed, at every hour, from every angle of view, at any
/// day of the place, at every depth, for water and for a liquid that shines and covers its bed.
#[test]
fn the_near_sea_and_the_painted_sea_are_one_colour_at_the_hand_over() {
    let lava = Liquid {
        glow: 4.0,
        mirror: 0.1,
        cover: 1.0,
        ..Liquid::WATER
    };
    for (hour, liquid) in [0.0, 0.25, 0.4, 0.5, 0.75]
        .into_iter()
        .flat_map(|hour| [Liquid::WATER, lava].map(|liquid| (hour, liquid)))
    {
        let water = water_at(hour, &liquid);
        for (step, time) in
            (0..=20).flat_map(|s| [(0.0, 0.4), (0.3, 1.0), (1.0, 1.3)].map(|t| (s, t)))
        {
            let ndv = step as f32 / 20.0;
            let sand = BED * lit(&water, time.0);
            for depth in [0.0, 0.1, 0.5, 1.0, 3.0, 6.0, 12.0] {
                let off = near_sea(&water, sand, depth, time, ndv)
                    - painted(&water, sand, depth, time, ndv);
                assert!(
                    off.abs().max_element() < 1.0e-5,
                    "{hour} {ndv} {depth}: {off}"
                );
            }
        }
    }
}

/// Over a bed that is not sand the near sea differs from the painted sea in the shallows, so the check
/// above is not empty, and deep water hides any bed on both sides.
#[test]
fn only_the_shallows_tell_a_dark_bed_from_sand() {
    let rock = Vec3::new(0.05, 0.05, 0.05);
    for hour in [0.0, 0.25, 0.5] {
        let water = water_at(hour, &Liquid::WATER);
        let deep = near_sea(&water, rock, 40.0, (1.0, 1.0), 1.0)
            - painted(&water, rock, 40.0, (1.0, 1.0), 1.0);
        assert!(deep.abs().max_element() < 1.0e-4, "{hour}: {deep}");
    }
    let water = water_at(0.25, &Liquid::WATER);
    let shallow =
        near_sea(&water, rock, 1.0, (1.0, 1.0), 1.0) - painted(&water, rock, 1.0, (1.0, 1.0), 1.0);
    assert!(shallow.abs().max_element() > 0.02, "{shallow}");
}

/// Deep water painted by the terrain is the open sea of the ponds: the same colour from every angle.
#[test]
fn deep_painted_water_is_the_open_sea() {
    let water = water_at(0.3, &Liquid::WATER);
    let far = texels(&water, true);
    for step in 0..=20 {
        let ndv = step as f32 / 20.0;
        let off =
            painted(&water, Vec3::ONE, 60.0, (1.0, 1.0), ndv) - open_sea(&far, (1.0, 1.0), ndv);
        assert!(off.abs().max_element() < 1.0e-4, "{ndv}: {off}");
    }
}
