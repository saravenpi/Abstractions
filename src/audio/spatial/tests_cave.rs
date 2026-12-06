//! Tests of caves: the ground does not hide a sound in a cave from ears in the same cave, but it
//! hides the open air above.

use bevy::prelude::*;

use super::listen::hidden;

/// Ears and a source in a cave 20 metres under flat ground hear each other in the open, while a
/// source on the ground above is hidden from those ears, and ears on the ground still do not hear
/// a source deep in the rock unhidden.
#[test]
fn a_cave_is_open_inside_and_shut_to_the_sky() {
    let ground = |p: Vec3| p.y;
    let (ears, deep) = (Vec3::new(0.0, -20.0, 0.0), Vec3::new(30.0, -20.0, 0.0));
    let sky = Vec3::new(30.0, 1.0, 0.0);
    assert!(!hidden(ground, ears, deep));
    assert!(hidden(ground, ears, sky));
    assert!(hidden(ground, Vec3::new(0.0, 1.7, 0.0), deep));
}
