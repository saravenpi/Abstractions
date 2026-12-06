//! Tests that a camera high over ground that has not streamed in yet keeps the ambient occlusion pass
//! off: the clearance the pass reads comes from the height of the planet, never from loaded chunks.

use bevy::math::DVec3;

use super::occluding;
use crate::render::murk::clearance;
use crate::world::Globe;

/// Metres over the ground the camera is held at: the top of the fast dive.
const HIGH: f32 = 3000.0;

/// Returns `count` unit directions spread evenly over the sphere, on a golden-angle spiral.
fn directions(count: usize) -> impl Iterator<Item = DVec3> {
    (0..count).map(move |k| {
        let z = 1.0 - 2.0 * (k as f64 + 0.5) / count as f64;
        let ring = (1.0 - z * z).sqrt();
        let turn = k as f64 * 2.399_963_229_728_653;
        DVec3::new(ring * turn.cos(), z, ring * turn.sin())
    })
}

#[test]
fn a_camera_three_kilometres_over_unloaded_ground_keeps_the_passes_off() {
    let globe = Globe::new(7, 6.0e6, 9.8);
    for dir in directions(500) {
        let ground = globe.height(dir).max(globe.sea_level());
        let aloft = clearance(&globe, dir, ground + HIGH);
        assert!((aloft - HIGH).abs() < 1.0, "clearance {aloft} m at {dir}");
        assert!(!occluding(true, aloft, false), "the pass went on at {dir}");
        assert!(!occluding(true, aloft, true), "the pass stayed on at {dir}");
    }
}
