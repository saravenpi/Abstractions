//! The radius under the ground and the sea that the horizon hides beyond.

use super::Chunks;
use crate::world::Terrain;

/// Returns the radius under every ground and every sea that `chunks` draws: the lowest point of
/// every node on the draw cut, and the sea level on a planet with a sea, whose flat sea every
/// node draws. The hidden parents do not count: they draw nothing.
pub(super) fn floor(chunks: &Chunks, terrain: &Terrain) -> f64 {
    let globe = terrain.globe();
    let drawn = chunks.nodes.live.values().filter(|node| node.visible);
    let lowest = drawn.map(|node| node.bounds.radii.0);
    let low = lowest.fold(f64::INFINITY, f64::min);
    match globe.has_sea() {
        true => low.max(globe.radius() + f64::from(globe.sea_level())),
        false => low.min(globe.radius()),
    }
}
