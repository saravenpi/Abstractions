//! Checks which corners of a near plant sway in the wind, and by how much.

use bevy::prelude::*;

use super::home::of_home;
use super::pipe::{Card, card};
use super::sheet::Sheet;
use super::{Fine, grow};
use crate::world::propmesh::Plant;
use crate::world::propmesh::cover::Leaf;

/// Wood never sways. A leaf card stands still at its foot and swings most at its tip, by no more than its
/// length, and every corner of a card shares one phase from 0 to 1.
#[test]
fn leaves_sway_and_wood_stands_still() {
    let Fine { wood, leaf } = grow(of_home(Plant::Oak, 1).expect("the oak has a near look"));
    assert!(wood.sways.iter().all(|mark| *mark == [0.0; 2]));
    assert!(leaf.sways.iter().any(|mark| mark[0] > 0.1));
    assert!(
        leaf.sways
            .iter()
            .all(|m| (0.0..3.0).contains(&m[0]) && (0.0..1.0).contains(&m[1]))
    );
    let mut sheet = Sheet::default();
    let strip = Card {
        from: Vec3::new(1.0, 2.0, 3.0),
        along: Vec3::X * 0.5,
        side: Vec3::Z * 0.1,
        bend: Vec3::ZERO,
        leaf: Leaf::Spray,
        colour: [1.0; 3],
        puff: Vec3::ZERO,
        rows: 2,
    };
    card(&mut sheet, &strip);
    let swings: Vec<f32> = sheet.sways.iter().map(|mark| mark[0]).collect();
    assert_eq!(swings, [0.0, 0.0, 0.125, 0.125, 0.5, 0.5]);
    assert!(sheet.sways.iter().all(|mark| mark[1] == sheet.sways[0][1]));
    assert!(sheet.into_mesh().attribute(Mesh::ATTRIBUTE_UV_1).is_some());
    assert!(wood.into_mesh().attribute(Mesh::ATTRIBUTE_UV_1).is_none());
}
