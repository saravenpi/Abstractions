//! Tests of the world cap as a server counts it: a region that holds craters alone and draws nothing
//! never reaches the server, so it does not count, and a cut the server kept is never taken back for it.

use abstractions_net::wire::{REGION_OPS_MAX, WORLD_OPS_MAX};

use super::key::RegionKey;
use super::op::Op;
use super::store::Vox;
use crate::universe::BodyId;

/// Returns the key of region `x` on the first row of face 0.
fn key(x: u32) -> RegionKey {
    RegionKey { face: 0, x, y: 0 }
}

/// Returns a small sphere cut.
fn cut() -> Op {
    Op::Sphere {
        centre_q4: [64, 64, 64],
        r_q4: 8,
    }
}

/// Returns a world whose regions hold exactly [`WORLD_OPS_MAX`] cuts and regions as a server counts
/// them, beside one more region that holds a crater alone and draws nothing.
fn full() -> Vox {
    let body = BodyId::default();
    let mut vox = Vox::default();
    let regions = WORLD_OPS_MAX / REGION_OPS_MAX;
    for x in 0..regions as u32 {
        vox.push((body, key(x)), vec![cut(); REGION_OPS_MAX - 1], 1);
    }
    let crater = Op::Crater {
        dir: [0.0, 1.0, 0.0],
        radius: 1.2,
        depth: 0.6,
    };
    vox.push((body, key(regions as u32)), [crater], 0);
    vox
}

/// A world full to the cap the server counts, the last cut kept by the server: a region of craters
/// alone does not make the world look over its cap, so the cut stays.
#[test]
fn a_crater_region_takes_no_kept_cut_back() {
    let body = BodyId::default();
    let mut vox = full();
    assert!(!vox.take_back((body, key(0)), cut()));
    let region = vox.region(body, key(0)).expect("the region was dug");
    assert_eq!(region.ops.len(), REGION_OPS_MAX - 1);
}

/// One region more that draws a footprint does reach the server, so the world is over its cap and the
/// newest cut is taken back.
#[test]
fn a_drawn_region_counts_toward_the_cap() {
    let body = BodyId::default();
    let mut vox = full();
    let regions = (WORLD_OPS_MAX / REGION_OPS_MAX) as u32;
    vox.push((body, key(regions + 1)), Vec::<Op>::new(), 1);
    assert!(vox.take_back((body, key(0)), cut()));
    let region = vox.region(body, key(0)).expect("the region was dug");
    assert_eq!(region.ops.len(), REGION_OPS_MAX - 2);
    assert_eq!(region.taken, 1);
}

/// A world one cut under the cap, then a new region whose only cut draws nothing: the server counts
/// that region and its cut and keeps the cut, so the game does not take it back. Without the cut the
/// region counts for nothing, so the world counts two less, not one.
#[test]
fn a_lone_cut_in_a_new_region_is_kept_under_the_cap() {
    let body = BodyId::default();
    let regions = (WORLD_OPS_MAX / REGION_OPS_MAX) as u32;
    let mut vox = Vox::default();
    for x in 0..regions {
        let cuts = REGION_OPS_MAX - 1 - usize::from(x == 0);
        vox.push((body, key(x)), vec![cut(); cuts], 1);
    }
    vox.push((body, key(regions + 1)), [cut()], 0);
    assert!(!vox.take_back((body, key(regions + 1)), cut()));
    let region = vox
        .region(body, key(regions + 1))
        .expect("the region was dug");
    assert_eq!(region.ops.len(), 1);
}
