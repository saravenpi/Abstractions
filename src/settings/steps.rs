//! The named steps of the render distance, and how a saved number moves onto them.

use serde::Deserialize;

use crate::world::RENDER_STEPS;

/// Returns the index in [`RENDER_STEPS`] of the step nearest to a detail radius of `rings` chunks; a
/// radius halfway between two steps takes the lower one.
pub fn render_step(rings: u32) -> usize {
    let gap = |(_, step): &(&str, u32)| step.abs_diff(rings);
    (0..RENDER_STEPS.len())
        .min_by_key(|&i| gap(&RENDER_STEPS[i]))
        .unwrap_or(0)
}

/// Reads a render distance and moves it to the nearest named step, so that files written before
/// the steps existed still load.
pub(super) fn nearest_step<'de, D: serde::Deserializer<'de>>(reader: D) -> Result<u32, D::Error> {
    let rings = u32::deserialize(reader)?;
    Ok(RENDER_STEPS[render_step(rings)].1)
}
