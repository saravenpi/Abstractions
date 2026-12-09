//! Comet body tests: jets leave the sunlit side and reach only while their comet is awake, and
//! the nucleus has bright and dark patches.

use std::f64::consts::TAU;

use bevy::mesh::VertexAttributeValues;
use bevy::prelude::*;

use super::jets::jets;
use super::nucleus;
use super::rocks::shape;
use super::tune::{JET_START, JET_TILT, JETS, NUCLEUS_PATCH};
use crate::universe::{Comet, Universe};

/// Returns the comets of the home systems of a few seeds.
fn comets() -> Vec<Comet> {
    let home = |seed: u64| {
        let u = Universe::new(seed);
        u.comets(u.home().star)
    };
    (1..6).flat_map(home).collect()
}

/// Returns the time in seconds of the perihelion of `comet`, where it is most active.
fn perihelion(comet: &Comet) -> f64 {
    let o = comet.orbit;
    (TAU - o.anomaly) / o.motion
}

/// Every jet leaves the nucleus on the sunlit side, [`JET_TILT`] away from the star.
#[test]
fn jets_leave_the_sunlit_side() {
    for comet in comets() {
        let time = perihelion(&comet);
        let sunward = -comet.orbit.position(time).normalize().as_vec3();
        let tracks = jets(&comet, time);
        assert_eq!(tracks.len(), JETS as usize);
        for track in &tracks {
            let tip = track.last().expect("a jet has knots").at.normalize();
            assert!(
                (tip.dot(sunward) - JET_TILT.cos() as f32).abs() < 1e-4,
                "{comet:?}"
            );
        }
    }
}

/// A jet reaches out past its start while its comet is awake, and stays at its start while the
/// comet sleeps.
#[test]
fn jets_reach_only_while_awake() {
    for comet in comets() {
        let peak = perihelion(&comet);
        let far = peak + 0.5 * comet.orbit.period();
        let start = (comet.radius * JET_START) as f32;
        let reach = |time: f64| {
            jets(&comet, time)
                .iter()
                .map(|track| track.last().expect("a jet has knots").at.length())
                .fold(0.0, f32::max)
        };
        assert!(reach(peak) > start, "{comet:?}");
        if comet.activity(far) == 0.0 {
            assert!((reach(far) - start).abs() < 1e-3 * start, "{comet:?}");
        }
    }
}

/// The nucleus colour is the rock's own shading times a patch within [`NUCLEUS_PATCH`] of the
/// mean, and the patches differ from one another.
#[test]
fn nucleus_albedo_is_mottled() {
    let plain = shape::nucleus();
    let patched = nucleus::mesh();
    let (
        Some(VertexAttributeValues::Float32x4(before)),
        Some(VertexAttributeValues::Float32x4(after)),
    ) = (
        plain.attribute(Mesh::ATTRIBUTE_COLOR),
        patched.attribute(Mesh::ATTRIBUTE_COLOR),
    )
    else {
        panic!("a nucleus has vertex colours");
    };
    let ratios = before.iter().zip(after).map(|(b, a)| a[0] / b[0]);
    let (low, high) = ratios.fold((f32::MAX, f32::MIN), |(lo, hi), r| (lo.min(r), hi.max(r)));
    assert!(low >= 1.0 - NUCLEUS_PATCH - 1e-4 && high <= 1.0 + NUCLEUS_PATCH + 1e-4);
    assert!(high > 1.2 && low < 0.8, "{low} {high}");
}
