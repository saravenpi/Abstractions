//! The feet of a prop: how far from its axis its lowest points reach and how high over its origin they lie,
//! read once from its mesh, so the scatter can stand it on the lowest ground under them.

use std::sync::OnceLock;

use bevy::prelude::*;

use super::grown;
use super::merge::{Soup, base};
use super::{BIG, VARIANTS};

/// Metres over the lowest point of a mesh, at unit scale, that its feet reach.
const FOOT: f32 = 0.02;

impl Soup {
    /// Returns how far from the axis the lowest points of the mesh reach, and how high over the origin the
    /// lowest of them lies, never under it, at unit scale.
    pub(super) fn foot(&self) -> Vec2 {
        let low = self.positions.iter().map(|p| p[1]).fold(f32::MAX, f32::min);
        let feet = self.positions.iter().filter(|p| p[1] <= low + FOOT);
        let reach = feet
            .map(|p| Vec2::new(p[0], p[2]).length())
            .fold(0.0, f32::max);
        Vec2::new(reach, low.max(0.0))
    }
}

/// Returns the feet of big plant `kind` in look `variant` at unit scale, as [`Soup::foot`] reads them: from
/// the grown look the variant names, else from the shared mesh of the plant. Nothing reaches for a plant
/// that is not big.
pub fn foot(kind: usize, variant: u16) -> Vec2 {
    static FEET: OnceLock<Vec<Vec2>> = OnceLock::new();
    if let Some(feet) = grown::foot(variant) {
        return feet;
    }
    let all = FEET.get_or_init(|| {
        let each = |k: usize| (0..VARIANTS).map(move |v| base(k, v).foot());
        (0..BIG).flat_map(each).collect()
    });
    let at = kind * VARIANTS + usize::from(variant) % VARIANTS;
    all.get(at).copied().unwrap_or(Vec2::ZERO)
}
