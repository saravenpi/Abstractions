//! Tests of the ground of the home base as the herds read it: a herd whose walk crosses that ground on a
//! planet with no base walks round it once the base reserves it.

use std::sync::Arc;

use bevy::math::DVec3;

use super::herds::{Land, herd_arc, read};
use super::rig::{SEED, START, herd_of, planet};
use super::senses::stance::plant_eater;
use super::tune::LOT_CLEAR;
use crate::life::herd::{Herd, Search, Watch};
use crate::life::{Life, Species};
use crate::universe::{PlanetSpec, Universe};
use crate::world::Globe;
use crate::world::globe::Reserve;

/// Radius in metres of the ground the base reserves: its footprint.
const FOOTPRINT: f64 = 45.0;

/// First universe time looked at: past the hunts a watch plans, so no chase bends the herd.
const FROM: f64 = START + 600.0;

/// Universe times looked at, ten seconds apart.
const TIMES: usize = 900;

/// Returns herd `id` of `life` on `globe` at every time looked at, read through one watch around `at`.
fn walk(globe: &Arc<Globe>, (life, spec): (&Life, &PlanetSpec), id: u64, at: DVec3) -> Vec<Herd> {
    let land = Land {
        globe,
        life,
        planet: spec,
    };
    let search = Search {
        at,
        radius: 2000.0,
        planet: globe.radius(),
        time: START,
    };
    let mut watch = read(land, START, |g| Watch::new(life, g, &search));
    let times = (0..TIMES).map(|k| FROM + 10.0 * k as f64);
    times
        .filter_map(|t| read(land, t, |g| watch.herd(life, g, id, t)))
        .collect()
}

/// Returns `globe` with the footprint of a base reserved around the unit direction `at`.
fn based(globe: &Arc<Globe>, at: DVec3) -> Arc<Globe> {
    let reserve = Reserve {
        centre: at * globe.radius(),
        up: at,
        radius: FOOTPRINT,
        pad: None,
        floor: None,
    };
    Arc::new(globe.as_ref().clone().reserving(reserve))
}

/// A walking herd of plant eaters, which no chase bends, is given a base on the walked stretch farthest
/// from its home, which lies past the footprint and its clearance so the base leaves the home free: with
/// the ground of the base reserved, its centre never comes over the footprint in the two and a half
/// hours looked at, though without it the herd walked right across it. The herd is of a species whose
/// home range reaches twice past the footprint and its clearance: a small plant eater of a few kilograms
/// has a home range under 55 m, so its walk never leaves room for a base beside its home.
#[test]
fn a_herd_walks_round_the_ground_of_the_base() {
    let (body, globe, life) = planet(true);
    let life = life.expect("the rig's home planet lives");
    let spec = Universe::new(SEED).planet(body);
    let roams = 2.0 * (FOOTPRINT + LOT_CLEAR);
    let grazes = |s: &Species| plant_eater(s.role.guild) && f64::from(s.history.range) > roams;
    let herd = herd_of(&globe, &life, body, grazes).expect("a herd of plant eaters");
    let radius = globe.radius();
    let before = walk(&globe, (&life, &spec), herd.id, herd.centre);
    let out = |h: &Herd| herd_arc(h.centre, h.home) * radius;
    let crossed = before
        .iter()
        .filter(|h| h.speed > 0.1)
        .max_by(|a, b| out(*a).total_cmp(&out(*b)))
        .filter(|h| out(*h) > FOOTPRINT + LOT_CLEAR)
        .expect("the herd walks past a footprint from its home");
    let after = walk(
        &based(&globe, crossed.centre),
        (&life, &spec),
        herd.id,
        herd.centre,
    );
    assert!(!after.is_empty(), "the herd is gone once the base stands");
    let nearest = after
        .iter()
        .map(|h| herd_arc(h.centre, crossed.centre) * radius)
        .fold(f64::INFINITY, f64::min);
    assert!(
        nearest > FOOTPRINT,
        "the herd came {nearest} m from the middle of a base {FOOTPRINT} m round"
    );
}
