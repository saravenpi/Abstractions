//! Tests of a living region kept up with its log: a cut taken back and a new cut added before it is
//! mended leave the log as long as before, and the region is still built again.

use super::rig::{dug, globe, hole, middle};
use crate::universe::BodyId;
use crate::world::digs::Digs;

/// The cut the bricks hold is taken back and another added in its place: the log is as long as the
/// bricks were built from, yet the region asks to be warmed again.
#[test]
fn a_cut_taken_back_and_replaced_warms_again() {
    let globe = globe();
    let (vox, mut live) = dug(&globe, &Digs::default());
    let (body, key) = (BodyId::default(), middle(&globe));
    let feet = vox.feet(body, key);
    let mut region = vox
        .region(body, key)
        .expect("the dig opened the region")
        .clone();
    region.ops.pop();
    region.ops.push(hole(&globe, key, (40, 64), (2, 4)));
    region.taken += 1;
    assert_eq!(region.ops.len(), live.applied);
    assert!(live.catch_up((&region, feet)).is_none());
}

/// A new cut after the bricks, with nothing taken back, is applied in place.
#[test]
fn a_new_cut_is_applied_in_place() {
    let globe = globe();
    let (vox, mut live) = dug(&globe, &Digs::default());
    let (body, key) = (BodyId::default(), middle(&globe));
    let feet = vox.feet(body, key);
    let mut region = vox
        .region(body, key)
        .expect("the dig opened the region")
        .clone();
    region.ops.push(hole(&globe, key, (64, 64), (2, 4)));
    assert!(live.catch_up((&region, feet)).is_some());
    assert_eq!(live.applied, region.ops.len());
}
