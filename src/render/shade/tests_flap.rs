//! Tests that the ambient occlusion pass does not go on and off while the camera flies level over hills.

use super::occluding;

/// Returns how many times the pass goes on or off along a flight `high` metres over the mean of hills
/// that rise and fall `hills` metres, sampled every metre over 2 km.
fn switches(high: f32, hills: f32) -> usize {
    let mut has = false;
    let mut count = 0;
    for step in 0..2000 {
        let clearance = high + hills * (step as f32 * 0.02).sin();
        let now = occluding(true, clearance, has);
        count += usize::from(now != has);
        has = now;
    }
    count
}

/// A camera flying level 95 m over hills 25 m high takes the pass on once and keeps it, where the old
/// 10 m margin switched it on every hill.
#[test]
fn hills_under_the_ceiling_switch_the_pass_once() {
    assert_eq!(switches(95.0, 25.0), 1);
    assert_eq!(switches(400.0, 25.0), 0);
}
