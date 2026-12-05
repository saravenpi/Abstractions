//! One prism of a crystal cluster: a six-sided shaft that barely narrows, closed by a pointed
//! termination of the second tissue, as a quartz point is. A prism off the centre line grows with its
//! mirror image on the other side.

use bevy::math::Vec3;

use super::super::frame::aim;
use super::super::make::Make;
use super::super::piece::piece;
use super::super::{FeatureKind, PartKind, ShapeKind};
use super::tune::{GIRTH, POINT, SPREAD, TAPER};

/// Where a prism of a cluster roots, which way it grows and how long it is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Slot {
    /// Its root as a share of the extent of the core, in the frame of the core. A root and a direction
    /// with no x stand on the centre line.
    pub at: Vec3,
    /// The way it grows in the frame of the core, not unit.
    pub dir: Vec3,
    /// Its length from root to tip over the body length scale, before the dice.
    pub length: f32,
}

impl Slot {
    /// Returns a slot rooted at `at`, growing along `dir`, `length` body length scales long.
    pub const fn new(at: Vec3, dir: Vec3, length: f32) -> Self {
        Self { at, dir, length }
    }
}

/// Grows the prism of `slot` on `core`, the part index and the extent of the core, `scale` metres to
/// one unit of its length, and lists it as a spike. A shaft is made of the first tissue, so its point
/// can hang on it.
pub fn grow(m: &mut Make, (core, extent): (u8, Vec3), slot: &Slot, scale: f32) {
    let length = slot.length * scale * m.vary(SPREAD);
    let width = GIRTH * length;
    let tip = POINT * width;
    let shaft = piece(
        PartKind::Crystal,
        ShapeKind::Taper,
        Vec3::new(width, length - tip, width),
    )
    .at(slot.at * extent)
    .turned(aim(slot.dir))
    .of(0, TAPER);
    let point = piece(
        PartKind::Crystal,
        ShapeKind::Spike,
        Vec3::new(TAPER * width, tip, TAPER * width),
    )
    .at(Vec3::NEG_Y * (length - tip))
    .of(1, 1.0);
    match slot.at.x == 0.0 && slot.dir.x == 0.0 {
        true => {
            let shaft = m.kit.add(Some(core), shaft);
            m.kit.add(Some(shaft), point);
        }
        false => {
            let shafts = m.kit.pair([core; 2], shaft);
            m.kit.pair(shafts, point);
        }
    }
    m.kit.feature(FeatureKind::Spike, length, 1);
}
