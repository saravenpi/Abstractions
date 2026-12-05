//! Crater stamps read by the dug ground: those that reach a leaf chunk, and how deep a set of them digs.

use bevy::math::DVec3;

use super::DigStamp;
use super::map::{Digs, sample_stamps, stamp_near_chunk};
use crate::universe::BodyId;

impl Digs {
    /// Returns the stamps of `planet` near enough to touch the chunk whose middle lies in unit
    /// direction `center`, on a planet of sea level `globe_radius`.
    pub fn near(&self, planet: BodyId, center: DVec3, globe_radius: f64) -> Vec<DigStamp> {
        let near = |s: &&DigStamp| s.planet == planet && stamp_near_chunk(center, s, globe_radius);
        self.all().iter().filter(near).copied().collect()
    }
}

/// Returns how deep `stamps` dig in unit direction `dir`, in metres, on a planet of sea level
/// `globe_radius`: the depth a chunk takes out of its grid there.
pub fn crater_depth(stamps: &[DigStamp], dir: DVec3, globe_radius: f64) -> f32 {
    sample_stamps(stamps, dir, globe_radius)
}
