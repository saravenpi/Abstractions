//! The places on the rock of a cave where a mineral node may grow: the vertices of the rings of its
//! tubes, away from the mouth, the middle of a floor and the windows of its alcoves.

use bevy::prelude::*;

use super::FLOOR_SIDE;
use crate::world::caves::buf::ShellBuf;
use crate::world::caves::ore::Ores;
use crate::world::caves::ring::RING_SIDES;
use crate::world::caves::station::SUB;
use crate::world::caves::tube::{Tube, inward};

/// Returns true when vertex `s` of ring `k` of the main tube touches a quad that `open` leaves out
/// for the window of an alcove: no rock holds a node there.
fn bare(open: &dyn Fn(usize, usize) -> bool, k: usize, s: usize) -> bool {
    let before = (s + RING_SIDES - 1) % RING_SIDES;
    let rings = [k.checked_sub(1), Some(k)].into_iter().flatten();
    rings
        .flat_map(|i| [(i, before), (i, s)])
        .any(|(i, s)| open(i, s))
}

/// Returns every vertex of the rings of `tubes` a node may grow at, with the way into the cave there
/// and how near it lies to a vein: not by the mouth of the first tube, not in the middle of a floor,
/// and not by a window of the main tube that `open` leaves out for an alcove.
pub(super) fn candidates(
    buf: &ShellBuf,
    tubes: &[&Tube],
    (ores, open): (&Ores, &dyn Fn(usize, usize) -> bool),
) -> Vec<(f32, Vec3, Vec3)> {
    let mut out = Vec::new();
    for (t, tube) in tubes.iter().enumerate() {
        let rings = tube.rings.iter().zip(&tube.stations).enumerate();
        for (k, (ring, station)) in rings.filter(|(k, _)| t > 0 || *k >= 2 * SUB) {
            let walls = ring
                .iter()
                .enumerate()
                .filter(|(s, _)| !(FLOOR_SIDE - 1..=FLOOR_SIDE + 1).contains(s))
                .filter(|(s, _)| t > 0 || !bare(open, k, *s));
            out.extend(walls.map(|(s, &i)| {
                let p = buf.position(i);
                (ores.closeness(p), p, inward(buf, ring, s, station.node.pos))
            }));
        }
    }
    out
}
