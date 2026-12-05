//! Where the flora of a cave stands: on a vertex low on a wall of its main tube, laid from the same
//! stations and grain as the shell, so a crystal or a cap grows out of the rock instead of hanging in
//! the air beside it. Where an alcove opens the wall, the flora takes the other wall.

use bevy::prelude::*;

use super::branch::Window;
use super::plan::CavePlan;
use super::ring::{Grain, RING_SIDES, ring};
use super::station::{SUB, Station};

/// Side of a ring low on its right wall, between its middle and its floor, where flora stands.
pub const LOW_RIGHT: usize = RING_SIDES * 29 / 32;

/// Side of a ring low on its left wall, between its middle and its floor, where flora stands.
pub const LOW_LEFT: usize = RING_SIDES * 19 / 32;

/// A place on the wall of a cave where flora stands.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Perch {
    /// The vertex of the wall.
    pub at: Vec3,
    /// The way into the cave from it, square to the wall along the ring.
    pub inward: Vec3,
    /// The way the tube runs there.
    pub along: Vec3,
}

impl Perch {
    /// Returns the foot of a spire `sink` metres into the rock behind the perch, so no gap shows
    /// under it.
    pub fn sunk(&self, sink: f32) -> Vec3 {
        self.at - self.inward * sink
    }

    /// Returns the way a spire grows from the perch: up, leaning `lean` into the cave and `drift`
    /// along it.
    pub fn grow(&self, lean: f32, drift: f32) -> Vec3 {
        (Vec3::Y + self.inward * lean + self.along * drift).normalize_or(Vec3::Y)
    }
}

/// Returns true when the vertex on ring `k` and side `s` of the main tube borders a quad left out
/// for one of `windows`.
fn opened(windows: &[Window], k: usize, s: usize) -> bool {
    let before = (s + RING_SIDES - 1) % RING_SIDES;
    let rings = [Some(k), k.checked_sub(1)].into_iter().flatten();
    rings
        .flat_map(|i| [(i, s), (i, before)])
        .any(|(i, side)| windows.iter().any(|w| w.holds(i, side)))
}

/// Returns where the flora of node `i` of the main spine of `plan` stands, on the right wall when
/// `right` and else on the left; on the other wall when an alcove opens that one, and nowhere when
/// both are open. `swept` holds the stations and the grain the main tube was swept with.
pub fn perch(plan: &CavePlan, swept: (&[Station], &Grain), i: usize, right: bool) -> Option<Perch> {
    let (stations, grain) = swept;
    let k = i * SUB;
    let station = stations.get(k)?;
    let windows: Vec<Window> = plan.alcoves.iter().map(Window::of).collect();
    let sides = if right {
        [LOW_RIGHT, LOW_LEFT]
    } else {
        [LOW_LEFT, LOW_RIGHT]
    };
    let s = sides.into_iter().find(|&s| !opened(&windows, k, s))?;
    let points = ring(station, grain);
    let at = points[s];
    let round = (points[(s + 1) % RING_SIDES] - points[(s + RING_SIDES - 1) % RING_SIDES])
        .normalize_or_zero();
    let to = station.node.pos - at;
    let inward = (to - round * to.dot(round)).normalize_or(Vec3::Y);
    Some(Perch {
        at,
        inward,
        along: station.along,
    })
}
