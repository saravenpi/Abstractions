//! Tests of the lights of a cave against the rock over them: a light has no shadows, so its range must
//! stop short of the nearest ground, or it lights the ground over the cave and the slopes beside it.

use bevy::prelude::*;

use std::f32::consts::PI;

use super::flora::grow::tended;
use super::flora::rest::Rock;
use super::lights::{cover, glow_at, lamps, lumens};
use super::plan::{CaveBiome, CavePlan};
use super::rig::caves;
use super::tune::{ADAPTED, COVER_SKIN, LIGHT_LEAST, LIGHT_REACH};
use crate::render::DARKEST_EV;
use crate::world::Terrain;

/// Metres between two reads of the ground in the brute search for the ground nearest a light.
const FINE: f32 = 0.5;

/// Returns the metres from `pos`, in the frame of a cave whose mouth is at `entry`, to the nearest ground
/// of `terrain` read on a square grid of [`FINE`] metres out to `out` metres each way.
fn nearest_ground(terrain: &Terrain, entry: Vec2, pos: Vec3, out: f32) -> f32 {
    let steps = (out / FINE).ceil() as i32;
    let grid = (-steps..=steps)
        .flat_map(|i| (-steps..=steps).map(move |j| Vec2::new(i as f32, j as f32) * FINE));
    grid.map(|off| {
        let at = entry + pos.xz() + off;
        Vec2::new(off.length(), terrain.height(at.x, at.y) - pos.y).length()
    })
    .fold(f32::INFINITY, f32::min)
}

/// Every light of the first caves of a world reaches no further than the rock over and beside it: the
/// nearest ground on a fine grid lies past its range, and its range never passes [`LIGHT_REACH`] times
/// the half-width of the cave nor falls under [`LIGHT_LEAST`].
#[test]
fn a_cave_light_stops_short_of_the_ground() {
    let terrain = Terrain::new(42);
    let mut hung = 0;
    for plan in caves(&terrain, 3) {
        for lamp in lamps(&terrain, &plan) {
            assert!(lamp.range <= lamp.wide * LIGHT_REACH, "{lamp:?}");
            assert!(lamp.range >= LIGHT_LEAST, "{lamp:?}");
            let ground = nearest_ground(&terrain, plan.entry_xz, lamp.pos, lamp.range + 1.0);
            assert!(
                ground > lamp.range,
                "ground {ground} m within reach of {lamp:?}"
            );
            hung += 1;
        }
    }
    assert!(hung > 0, "no cave kept a light");
}

/// The rock around the middle of a chamber is read within [`COVER_SKIN`] of the nearest ground a fine
/// grid finds, and never deeper than the ground straight over it.
#[test]
fn cover_is_the_depth_of_the_rock_over_a_spot() {
    let terrain = Terrain::new(42);
    let plan = &caves(&terrain, 1)[0];
    let spot = plan.chamber_center;
    let read = cover(&terrain, plan.entry_xz, spot, 200.0);
    let fine = nearest_ground(&terrain, plan.entry_xz, spot, read + 1.0);
    assert!(
        (read - fine).abs() <= COVER_SKIN,
        "cover {read} against {fine}"
    );
    let over = terrain.height(plan.entry_xz.x + spot.x, plan.entry_xz.y + spot.z) - spot.y;
    assert!(
        read <= over + 1e-3 && read > 0.0,
        "cover {read} over {over}"
    );
}

/// Least and most illuminance in lux a cave light gives the far wall across the cave, one and a half
/// half-widths from the growth beside the near wall: what 100 to 2,000 lux showed through the exposure
/// of the day, dim against the day and never black, for the eye opened for the dark. Unit: lux.
const WALL_LUX: (f32, f32) = (100.0 * ADAPTED, 2000.0 * ADAPTED);

/// Every light of the first caves of a world, in each biome, shines from a glowing growth, never from
/// the air, and lights the far wall of the cave within [`WALL_LUX`].
#[test]
fn a_cave_light_shines_from_a_growth() {
    let terrain = Terrain::new(42);
    let biomes = [
        CaveBiome::BioluminescentGrotto,
        CaveBiome::CrystalSpire,
        CaveBiome::MycelialDepths,
    ];
    let mut hung = 0;
    for plan in caves(&terrain, 3) {
        for biome in biomes {
            let plan = CavePlan {
                biome,
                ..plan.clone()
            };
            let glows: Vec<Vec3> = tended(&Rock::of(&plan), &plan)
                .iter()
                .map(|(_, g)| glow_at(g))
                .collect();
            for lamp in lamps(&terrain, &plan) {
                assert!(
                    glows.iter().any(|g| g.distance(lamp.pos) < 1e-4),
                    "{lamp:?}"
                );
                let far = 1.5 * lamp.wide;
                let lux = lumens(&plan, &lamp) / (4.0 * PI * far * far);
                assert!((WALL_LUX.0..=WALL_LUX.1).contains(&lux), "{lux} lux");
                hung += 1;
            }
        }
    }
    assert!(hung > 0, "no growth kept a light");
}

/// The cave lights and the glowing life give the share of their tuned light that the eye, opened from
/// the exposure of the day to its limit under rock, shows as bright as before.
#[test]
fn the_cave_light_is_scaled_for_the_eye_under_rock() {
    let opened = (DARKEST_EV - bevy::camera::Exposure::EV100_BLENDER).exp2();
    assert!((ADAPTED / opened - 1.0).abs() < 1.0e-2, "{opened}");
}
