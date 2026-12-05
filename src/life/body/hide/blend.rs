//! How two solids of a hide meet: the blend radius of their joint and the smooth minimum that
//! fills it.

use super::tune::{BLEND, LIMB_BLEND, ROOT_BLEND, SOFT_BLEND};
use crate::life::body::PartKind;

/// Returns the share of the smaller radius at the joint of a part of `kind` hung on a part of
/// `parent` that the joint blends over: small at a limb, large where a neck or a tail leaves the trunk,
/// largest between two lobes of a slime.
pub fn share(kind: PartKind, parent: PartKind) -> f32 {
    match (kind, parent) {
        (PartKind::Blob, PartKind::Blob) => SOFT_BLEND,
        (PartKind::Thigh | PartKind::Shin | PartKind::Foot, _) => LIMB_BLEND,
        (PartKind::Neck | PartKind::Tail, PartKind::Torso | PartKind::Pelvis) => ROOT_BLEND,
        _ => BLEND,
    }
}

/// Returns the smooth minimum of `a` and `b` over the blend radius `k`: the plain minimum beyond it,
/// a fillet as thick as `k` where both are close (Inigo Quilez, the quadratic form).
pub fn smooth(a: f32, b: f32, k: f32) -> f32 {
    if k <= 0.0 {
        return a.min(b);
    }
    let h = (k - (a - b).abs()).max(0.0) / k;
    a.min(b) - h * h * k * 0.25
}
