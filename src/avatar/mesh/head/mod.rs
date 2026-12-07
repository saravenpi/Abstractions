//! The head: a contoured sci-fi pressure helmet with an asymmetric cranial shell, overhanging
//! V-brow hood, forward-raked mandible guard, beveled collar seal, dorsal vent spine and right
//! temple lamp pod.

mod shell;
mod trim;

use crate::skin::{Detail, Soup, discs, smooth};

pub(super) use shell::surface;
#[cfg(test)]
pub use trim::LENS_TRIANGLES;

/// Crease threshold cosine for smooth helmet normals (42 degrees).
const CREASE_COS: f32 = 0.743_144_8;

/// Builds the head at the level `detail` with crease-angle smoothed normals.
pub fn head(detail: Detail) -> Soup {
    let mut soup = Soup::default();
    shell::shell(&mut soup, detail);
    trim::trim(&mut soup, detail);
    smooth(&mut soup, CREASE_COS);
    soup
}

/// Builds the lens of the helmet lamp, white, in the frame of the head.
pub fn lens() -> Soup {
    let mut soup = Soup::default();
    discs(&mut soup, &[trim::LENS], Detail::Near);
    soup
}
