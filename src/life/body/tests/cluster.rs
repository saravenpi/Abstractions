//! Tests of the shape of a crystal: a core with a cluster of pointed prisms of many lengths, crowded on
//! one side of the core instead of spread evenly around it, the longest growing up and back, and a
//! druse sitting on a bed lower than it is wide and long.

use bevy::math::Vec3;

use super::every;
use crate::life::Plan;
use crate::life::body::{Body, PartKind, ShapeKind, frames};

/// Fewest prisms a crystal body grows.
const PRISMS: usize = 8;

/// Least length of the longest prism of a body over its shortest.
const RANGE: f32 = 1.8;

/// Least length of the mean of the unit directions of the prisms of a body: 0 for prisms spread evenly
/// all round, as on a pincushion, 1 for prisms that all point one way.
const CLUSTER: f32 = 0.45;

/// Least sum of the up and the back parts of the unit direction of the longest prism.
const RISE: f32 = 1.0;

/// Returns the unit direction in the body frame and the length to its tip of each prism of `body`: each
/// crystal shaft, with the point it carries.
fn prisms(body: &Body) -> Vec<(Vec3, f32)> {
    let at = frames(&body.parts);
    let shaft = |i: &usize| {
        let part = &body.parts[*i];
        (part.kind, part.shape) == (PartKind::Crystal, ShapeKind::Taper)
    };
    let prism = |i: usize| {
        let carried = body.parts.iter().filter(|p| p.parent == Some(i as u8));
        let point: f32 = carried.map(|p| p.size.y).sum();
        (
            (at[i].1 * Vec3::NEG_Y).normalize(),
            body.parts[i].size.y + point,
        )
    };
    (0..body.parts.len()).filter(shaft).map(prism).collect()
}

/// Checks the cluster of the crystal `body` of `form`.
fn clustered(body: &Body, form: (Plan, u8)) {
    let prisms = prisms(body);
    assert!(prisms.len() >= PRISMS, "{form:?}: {} prisms", prisms.len());
    let low = prisms.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let longest = |best: (Vec3, f32), p: &(Vec3, f32)| if p.1 > best.1 { *p } else { best };
    let (way, high) = prisms.iter().fold((Vec3::ZERO, 0.0), longest);
    assert!(high >= RANGE * low, "{form:?}: prisms {low} to {high} m");
    let mean = prisms.iter().map(|p| p.0).sum::<Vec3>() / prisms.len() as f32;
    assert!(mean.length() >= CLUSTER, "{form:?}: mean direction {mean}");
    assert!(way.y + way.z >= RISE, "{form:?}: longest points {way}");
}

/// Every crystal grows at least [`PRISMS`] prisms that differ in length by [`RANGE`] and crowd one side
/// by [`CLUSTER`], the longest up and back; a druse sits on a bed lower than it is wide and long.
#[test]
fn a_crystal_grows_a_cluster_of_prisms_on_one_side() {
    let mut checked = 0;
    every(|body, form, _| {
        if form.0 != Plan::Crystalline {
            return;
        }
        clustered(body, form);
        let bed = body.parts[0].size;
        if form.1 == 0 {
            assert!(bed.y < bed.x.min(bed.z), "{form:?}: bed {bed}");
        }
        checked += 1;
    });
    assert!(checked >= 400, "only {checked} crystals checked");
}
