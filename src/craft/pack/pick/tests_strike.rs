//! Tests of what a blow on the ground strikes: a face deep in a tunnel is as deep as it lies under
//! the ground, bare stone is read where it is struck and soil where the dig reaches, and the prompt
//! names a vein laid bare and nothing through soil or on ground nobody dug.

use bevy::math::DVec3;

use super::dig::dug_mineral;
use super::strike::{Struck, struck, told, under};
use super::tune::SOIL_DEPTH;
use crate::craft::matter::Mineral;
use crate::universe::BodyId;
use crate::world::Globe;
use crate::world::digs::Digs;
use crate::world::globe::Grain;

/// Returns a face `deep` metres down, dug or not, of a copper vein or of host stone.
fn face(deep: f32, opened: bool, vein: bool) -> Struck {
    Struck {
        deep,
        opened,
        mineral: Mineral::Copper,
        vein,
    }
}

/// A face three metres under ground no crater marks is three metres deep and dug, and its stone is
/// the one at the face itself; the ground above it is not dug.
#[test]
fn a_tunnel_face_is_as_deep_as_it_lies_under_the_ground() {
    let globe = Globe::new(9, 6000.0, 22.0);
    let (digs, body) = (Digs::default(), BodyId::default());
    let dir = DVec3::new(0.02, 1.0, 0.03).normalize();
    let ground = globe.radius() + f64::from(globe.height_seen(dir, Grain::Fine));
    let wall = dir * (ground - 3.0);
    let hit = struck(&globe, &digs, (body, wall), 0.85);
    assert!((hit.deep - 3.0).abs() < 0.01, "deep {}", hit.deep);
    assert!(hit.opened);
    let there = dug_mineral(globe.record(), globe.seed(), wall, hit.deep);
    assert_eq!(hit.mineral, there);
    let top = struck(&globe, &digs, (body, dir * (ground + 0.001)), 0.85);
    assert!(top.deep < 0.01 && !top.opened);
}

/// Soil is read where the dig reaches under it, bare stone at the face.
#[test]
fn soil_is_read_under_it_and_stone_at_the_face() {
    assert_eq!(under(0.0, 0.85), 0.85);
    assert_eq!(under(SOIL_DEPTH - 0.01, 0.48), 0.48);
    assert_eq!(under(SOIL_DEPTH, 0.85), 0.0);
    assert_eq!(under(4.0, 0.85), 0.0);
}

/// The prompt names a vein laid bare with its depth, host stone and soil as ground, and ground
/// nobody dug as ground of no depth.
#[test]
fn the_prompt_names_a_bare_vein_only() {
    assert_eq!(told(&face(1.2, true, true)), ("copper", 120));
    assert_eq!(told(&face(1.2, true, false)), ("ground", 120));
    assert_eq!(told(&face(0.3, true, true)), ("ground", 30));
    assert_eq!(told(&face(0.3, false, true)), ("ground", 0));
}
