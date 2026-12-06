//! The regions of a body as its surface reads them: how the features of each covering stretch
//! along the bone of a part and how fine they are there, and how long its fur grows.

use super::tune::{FUR_WARP, HORN_WARP, PILES, SCALE_WARP, SKIN_WARP};
use crate::life::body::PartKind;
use crate::life::body::fine::Cover;

/// Number of regions.
pub const REGIONS: usize = 6;

/// A region of a body, in the order of the tables of the tuning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Region {
    /// The torso, the hips and whatever else carries the body.
    Trunk,
    /// The head and the jaw.
    Head,
    /// The neck.
    Neck,
    /// The tail, and a tentacle.
    Tail,
    /// The upper leg.
    Limb,
    /// The lower leg and the foot.
    Foot,
}

/// Returns the region a part of kind `kind` belongs to.
fn region(kind: PartKind) -> Region {
    match kind {
        PartKind::Head | PartKind::Jaw => Region::Head,
        PartKind::Neck => Region::Neck,
        PartKind::Tail | PartKind::Tentacle => Region::Tail,
        PartKind::Thigh => Region::Limb,
        PartKind::Shin | PartKind::Foot => Region::Foot,
        _ => Region::Trunk,
    }
}

/// Returns how the features of `cover` lie on a part of kind `kind`: how many times longer along
/// its bone than across, and how many times finer than on the trunk.
pub fn warp(cover: Cover, kind: PartKind) -> (f32, f32) {
    let at = region(kind) as usize;
    match cover {
        Cover::Fur => FUR_WARP[at],
        Cover::Scales => SCALE_WARP[at],
        Cover::Skin => SKIN_WARP[at],
        Cover::Horn => HORN_WARP,
        _ => (1.0, 1.0),
    }
}

/// Returns the length of the fur of a part of kind `kind`, as a share of the fur of the trunk.
pub fn pile(kind: PartKind) -> f32 {
    PILES[region(kind) as usize]
}
