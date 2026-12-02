//! Tests of the cost of the bands of blades: wherever the camera stands, at the Medium grass density the vertex
//! shader takes up no more blades than it did for the rings of 0.11.0 and fewer triangles than the four bands
//! of 0.13.0, and every step of the setting keeps its blades per square metre, by ring, within its budget.

use bevy::prelude::*;

use super::fade::{kept, ranks};
use super::shape::fine;
use super::tiles::{Eye, within};
use super::tune::{BANDS, DENSE, Density, TILE};
use crate::settings::GrassDensity;

/// Blades per square metre of the dense rings of 0.11.0 and of the bands of 0.13.0.
const DENSE_BEFORE: f32 = 50.0;

/// Returns how many blades and triangles the vertex shader takes up around a camera at `at` on the ground at
/// `density`: each band in the tiles whose nearest point lies within the distance it is built at, a bent blade
/// five triangles and a plain one one.
fn taken_up(at: Vec2, density: Density) -> (f32, f32) {
    let span = 8;
    let keys = (-span..=span).flat_map(|x| (-span..=span).map(move |y| IVec2::new(x, y)));
    let (mut blades, mut tris) = (0.0, 0.0);
    for key in keys {
        let away = Eye::new(at, 1.7, density).away(key);
        for band in (0..BANDS.len()).filter(|band| away < within(*band, density)) {
            let n = (ranks(band).end - ranks(band).start) * TILE * TILE * DENSE;
            blades += n;
            tris += n * if fine(ranks(band).start) { 5.0 } else { 1.0 };
        }
    }
    (blades, tris)
}

/// Returns how many blades the vertex shader took up around a camera at `at` in the rings of 0.11.0: dense
/// blades in tiles whose middle lies within 23 m and eight a square metre in those within 48 m.
fn rings_before(at: Vec2) -> f32 {
    let span = 8;
    let keys = (-span..=span).flat_map(|x| (-span..=span).map(move |y| IVec2::new(x, y)));
    let area = TILE * TILE;
    keys.map(|key| match ((key.as_vec2() + 0.5) * TILE).distance(at) {
        d if d < 23.0 => area * DENSE_BEFORE,
        d if d < 48.0 => area * 8.0,
        _ => 0.0,
    })
    .sum()
}

/// Returns the most and the mean of `f` over the places the camera may stand in its tile.
fn over_spots(f: impl Fn(Vec2) -> f32) -> (f32, f32) {
    let spots = (0..8).flat_map(|x| (0..4).map(move |y| Vec2::new(x as f32, y as f32 * 2.0)));
    let values: Vec<f32> = spots.map(f).collect();
    let most = values.iter().copied().fold(0.0, f32::max);
    (most, values.iter().sum::<f32>() / values.len() as f32)
}

/// The triangles the four bands of 0.13.0 took up at their most: 390,016, worked out from their bands and
/// their dense blades the same way.
const TRIS_BEFORE: f32 = 390_016.0;

/// At the Medium density the bands hold no more blades than the rings of 0.11.0, at most or on average, and
/// take up fewer triangles than the bands of 0.13.0; at High they take up at most a third more triangles.
#[test]
fn the_bands_cost_no_more_than_before() {
    let medium = Density::of(GrassDensity::Medium);
    let high = Density::of(GrassDensity::High);
    let before = over_spots(rings_before);
    let now = over_spots(|at| taken_up(at, medium).0);
    let tris = over_spots(|at| taken_up(at, medium).1);
    let most = over_spots(|at| taken_up(at, high).1);
    println!(
        "blades {now:?} at Medium, {before:?} in 0.11.0; triangles {tris:?} at Medium, {most:?} at High"
    );
    assert!(
        now.0 <= before.0 && now.1 <= before.1,
        "{now:?} blades, {before:?} in the rings"
    );
    assert!(tris.0 < TRIS_BEFORE, "{tris:?} triangles at Medium");
    assert!(
        most.0 < TRIS_BEFORE * 4.0 / 3.0,
        "{most:?} triangles at High"
    );
}

/// By ring around the camera, the blades a square metre of fully covered ground stay within each step: Low
/// never more than 30, Medium 60 and High 100; from 25 m on every step stands thinner than 10, so the far rings
/// cost little.
#[test]
fn blades_per_square_metre_by_ring() {
    for (step, near) in GrassDensity::ALL.into_iter().zip([30.0, 60.0, 100.0]) {
        let density = Density::of(step);
        for ring in (1..50).map(|r| r as f32) {
            let per = kept(ring, density) * DENSE;
            assert!(
                per <= near + 1e-3,
                "{step:?}: {per} a square metre at {ring} m"
            );
            if ring >= 25.0 {
                assert!(per < 10.0, "{step:?}: {per} a square metre at {ring} m");
            }
        }
        assert!((kept(1.0, density) * DENSE - near).abs() < 1e-3);
    }
}
