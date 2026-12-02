//! The site search: a dry, gentle, inland spot near the terrain spawn, clear of the cube edges and
//! out of the heart of a taiga or a desert.

use std::f32::consts::TAU;
use std::f64::consts::SQRT_2;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::ground::{firm, fringe, harsh};
use super::tune::{
    DRY, EDGE_CLEAR, FOOTPRINT, HABITAT_GROUND, HABITAT_RELIEF, MAX_RELIEF, PAD, PAD_HALF,
    PAD_RELIEF, RELIEF_COST, SEARCH, SHORE_CLEAR,
};
use crate::world::Terrain;

/// Distance in metres between the rings of samples taken across a disc of ground.
const RING_STEP: f32 = 8.0;

/// Circles checked for sea between the footprint and the end of its clearance, and the
/// distance in metres between two samples on a circle.
const SHORE: (u32, f32) = (4, 6.0);

/// What one pass of the search allows.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Pass {
    /// How many times the relief limits the pass allows.
    pub slack: f32,
    /// Whether the pass takes the heart of a taiga or a desert, which the others keep clear of.
    pub heart: bool,
}

/// The passes of the search around one start, in order: flat ground before bumpy ground, and out of the
/// heart of a desert before inside it, for a home planet that is mostly one.
pub const PASSES: [Pass; 4] = [
    Pass {
        slack: 1.0,
        heart: false,
    },
    Pass {
        slack: 1.0,
        heart: true,
    },
    Pass {
        slack: 2.0,
        heart: false,
    },
    Pass {
        slack: 2.0,
        heart: true,
    },
];

/// Returns `count` points evenly spaced on the circle of `radius` around `at`.
fn circle(at: Vec2, radius: f32, count: u32) -> impl Iterator<Item = Vec2> {
    (0..count).map(move |i| at + Vec2::from_angle(i as f32 / count as f32 * TAU) * radius)
}

/// Returns the sample points of the disc of `radius` around `at`: its centre and rings.
fn disc(at: Vec2, radius: f32) -> impl Iterator<Item = Vec2> {
    let rings = (radius / RING_STEP).ceil() as u32;
    let ring = move |k: u32| circle(at, radius * k as f32 / rings as f32, (8 * k).max(1));
    (0..=rings).flat_map(ring)
}

/// Returns the distance in metres from the point in direction `dir` of a globe of `radius` to
/// the nearest edge of the cube face that holds it.
pub fn edge_distance(dir: DVec3, radius: f64) -> f64 {
    let mut size = dir.normalize().abs().to_array();
    size.sort_by(f64::total_cmp);
    ((size[2] - size[1]) / SQRT_2).asin() * radius
}

/// Returns the difference in metres between the highest and the lowest ground of the disc of
/// `radius` around `at` in the metric `view`, or nothing when part of it is low, in a pond or in a
/// river bed, or when the difference passes `limit`.
pub fn relief(view: &Terrain, at: Vec2, radius: f32, limit: f32) -> Option<f32> {
    let mut span = (f32::MAX, f32::MIN);
    for p in disc(at, radius) {
        let height = view.height(p.x, p.y);
        span = (span.0.min(height), span.1.max(height));
        let wet = view.pond_at(p.x, p.y) || view.river_at(p.x, p.y);
        if height < DRY || span.1 - span.0 > limit || wet {
            return None;
        }
    }
    Some(span.1 - span.0)
}

/// Returns true when no sea lies between the footprint around `at` and the end of its clearance.
pub fn inland(view: &Terrain, at: Vec2) -> bool {
    let reach = |k: u32| FOOTPRINT as f32 + SHORE_CLEAR * k as f32 / SHORE.0 as f32;
    (1..=SHORE.0)
        .flat_map(|k| circle(at, reach(k), (TAU * reach(k) / SHORE.1) as u32))
        .all(|p| view.height(p.x, p.y) > 0.0)
}

/// Returns what a site at `at` costs in metres, its distance plus its relief, or nothing when
/// the ground there cannot take the base within `pass`, is not firm, or lies in the heart of a taiga or a
/// desert that `pass` keeps clear of. Taiga or desert near the site adds to its cost.
fn cost(view: &Terrain, at: Vec2, pass: Pass) -> Option<f32> {
    let slack = pass.slack;
    let edge = edge_distance(view.up(at.x, at.y), view.globe().radius());
    if edge < FOOTPRINT + EDGE_CLEAR || view.height(at.x, at.y) < DRY {
        return None;
    }
    let pad = relief(view, at + PAD.at, PAD_HALF * 1.5, PAD_RELIEF * slack)?;
    let (house, reach) = (at + HABITAT_GROUND.0, HABITAT_GROUND.1);
    let house = relief(view, house, reach, HABITAT_RELIEF * slack)?;
    let whole = relief(view, at, FOOTPRINT as f32, MAX_RELIEF * slack)?;
    let ground = inland(view, at) && (pass.heart || !harsh(view, at)) && firm(view, at);
    let relief = whole * RELIEF_COST.0 + (pad + house) * RELIEF_COST.1;
    ground.then(|| at.length() + relief + fringe(view, at))
}

/// Returns the cheapest site on rings around the origin of `view` within `pass`.
fn search(view: &Terrain, pass: Pass) -> Option<Vec2> {
    let (first, step, rings) = SEARCH;
    let mut best: Option<(f32, Vec2)> = None;
    for reach in (0..rings).map(|k| first + step * k as f32) {
        if best.is_some_and(|(cost, _)| reach > cost) {
            break;
        }
        let rated = circle(Vec2::ZERO, reach, (TAU * reach / step) as u32)
            .filter_map(|at| Some((cost(view, at, pass)?, at)));
        best = rated.chain(best).min_by(|a, b| a.0.total_cmp(&b.0));
    }
    best.map(|(_, at)| at)
}

/// Returns the site of the base in the metric `view` centred on a terrain spawn: the cheapest fit
/// within `pass`, or nothing when no ground within reach takes the base.
pub fn find(view: &Terrain, pass: Pass) -> Option<Vec2> {
    search(view, pass)
}
