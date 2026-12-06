//! Crystalline archetypes: the druse and the geode. Each is a living mineral cluster, a core of crystal
//! with a fan of pointed prisms of many lengths grown out of it, crowded on its back and top and
//! longest there, as quartz grows out of a bed of rock. Both move as rigid bodies.

mod prism;
mod tune;

use bevy::math::Vec3;

use self::prism::{Slot, grow};
use super::make::Make;
use super::piece::piece;
use super::{PartKind, ShapeKind};

/// Number of crystalline archetypes.
pub const COUNT: u8 = 2;

/// Builds crystalline archetype `archetype`: 0 druse, 1 geode.
pub fn build(m: &mut Make, archetype: u8) {
    match archetype % COUNT {
        0 => druse(m),
        _ => geode(m),
    }
}

/// Builds a druse: a low, broad bed of crystal rounded like a worn stone, that sits on the ground,
/// with a cluster of prisms on the back half of its top and a pair of eyes at its front. A boxy bed
/// read as a crate under its smooth hide.
fn druse(m: &mut Make) {
    let s = m.t.size;
    let extent = tune::BED * Vec3::new(s * m.t.round, s, s);
    let bed = piece(PartKind::Crystal, ShapeKind::Ball, extent).at(Vec3::Y * 0.5 * extent.y);
    let body = m.kit.add(None, bed);
    cluster(m, (body, extent), &tune::DRUSE);
    let radius = (m.t.eye * extent.y * 0.5).min(0.15 * extent.x);
    let eye = piece(PartKind::Eye, ShapeKind::Ball, Vec3::splat(2.0 * radius)).at(Vec3::new(
        0.3 * extent.x,
        0.15 * extent.y,
        -0.5 * extent.z,
    ));
    m.kit.pair([body; 2], eye.of(2, 1.0));
}

/// Builds a geode: a faceted crystal ball split open on its back, where a cluster of prisms bursts
/// out in a fan from its top down past its rump.
fn geode(m: &mut Make) {
    let s = m.t.size;
    let extent = tune::GEODE * Vec3::new(s * m.t.round, s, s);
    let ball = piece(PartKind::Crystal, ShapeKind::Ball, extent).at(Vec3::Y * 0.5 * extent.y);
    let body = m.kit.add(None, ball);
    cluster(m, (body, extent), &tune::GEODE_PRISMS);
}

/// Grows a prism at each of `slots` on `core`, the part index and the extent of the core.
fn cluster(m: &mut Make, core: (u8, Vec3), slots: &[Slot]) {
    let s = m.t.size;
    for slot in slots {
        grow(m, core, slot, s);
    }
}
