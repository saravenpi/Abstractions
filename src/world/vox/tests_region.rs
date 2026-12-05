//! Tests of the regions: a region takes in the crater stamps of its leaf once, however often it grows.

use super::key::dir;
use super::op::Op;
use super::region::Region;
use super::rig::{globe, hole, middle};
use super::store::Vox;
use crate::universe::BodyId;
use crate::world::digs::{DigStamp, Digs};

/// Returns a crater stamp of `body` at `(x, z)` cells of the middle region of the rig planet.
fn stamp(body: BodyId, (x, z): (f64, f64)) -> DigStamp {
    let globe = globe();
    DigStamp {
        planet: body,
        dir: dir(middle(&globe), globe.leaf_level(), x, z).to_array(),
        radius: 1.2,
        depth: 0.6,
    }
}

/// A region takes in each stamp once: a stamp given twice, or given again, adds no crater.
#[test]
fn absorbs_stamps_once() {
    let body = BodyId::default();
    let (one, two) = (stamp(body, (60.0, 60.0)), stamp(body, (70.0, 66.0)));
    let mut region = Region::default();
    assert_eq!(region.absorb(&[one, two, one]), 2);
    assert_eq!(region.absorb(&[two, one]), 0);
    assert_eq!(region.craters(body), vec![one, two]);
    let globe = globe();
    let key = middle(&globe);
    let mut digs = Digs::default();
    digs.push(one);
    let mut vox = Vox::default();
    let first = hole(&globe, key, (64, 64), (2, 4));
    let wider = hole(&globe, key, (40, 64), (2, 4));
    for op in [first, first, wider] {
        vox.carve(&globe, (body, key), op, &digs)
            .expect("far from every edge");
    }
    let region = vox.region(body, key).expect("the region opened");
    let craters = region
        .ops
        .iter()
        .filter(|op| matches!(op, Op::Crater { .. }))
        .count();
    assert_eq!(craters, 1);
    assert_eq!(region.ops.iter().filter(|op| **op == first).count(), 2);
}

/// A mesh of a brick made from an older log never replaces the one drawn from a newer log: a
/// brick meshed off the main thread can land after the stroke that meshed it again at once.
#[test]
fn an_older_mesh_never_replaces_a_newer_one() {
    let mut shown = super::lit::Shown::default();
    let brick = bevy::math::IVec3::new(1, -1, 2);
    assert!(shown.newer(brick, 3));
    assert!(shown.newer(brick, 4));
    assert!(!shown.newer(brick, 3));
    assert!(shown.newer(brick, 4));
}
