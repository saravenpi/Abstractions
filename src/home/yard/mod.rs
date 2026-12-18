//! The yard: what stands outside around the habitat and the pad. Each thing is a real object with a
//! job: the mast that carries the beacon and the dish of the link, the solar panels that power the
//! base, the tanks that hold water and fuel, the lamps along the path and the crates of supplies.

mod mast;
mod props;
mod solar;
mod tanks;

use bevy::prelude::*;

use super::draft::Draft;
use super::lot::Lot;
use super::paint::Paint;
use super::tune::Spot;

/// Height in metres of a plinth above the highest ground under it, and its depth below the lowest.
const SET: (f32, f32) = (0.04, 0.15);

/// Stands a level plinth of half size `half` at `spot`, its top just clear of the highest ground under
/// its corners and its foot in the lowest, and moves the drawing frame onto the middle of its top.
pub fn plinth(draft: &mut Draft, spot: Spot, half: Vec2, rgb: Paint) {
    let corners =
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(x, z)| Vec2::new(x, z) * half);
    draft.stand(spot, &corners, SET.0);
    let low = draft.lowest(&corners) - SET.1;
    draft.deck(
        Vec3::new(-half.x, low, -half.y),
        Vec3::new(half.x, 0.0, half.y),
        rgb,
    );
}

/// Returns the base-frame position of the top of the comms mast on `lot`.
pub fn mast_top(lot: &Lot) -> Vec3 {
    mast::top(lot)
}

/// Draws everything that stands in the yard.
pub fn build(draft: &mut Draft) {
    mast::build(draft);
    solar::build(draft);
    tanks::build(draft);
    props::build(draft);
}
