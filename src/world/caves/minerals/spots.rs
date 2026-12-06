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

/// Returns every vertex of the rings of `tubes` a node may grow at, with how near it lies to a vein,
/// the way into the cave there and whether it touches a window of the main tube that `open` leaves
/// out for an alcove, where no rock holds a node: not by the mouth of the first tube, not in the
/// middle of a floor. A vertex by a window stays in the list, so the nodes keep the numbers they had
/// before windows were left out, and a save names the same nodes.
pub(super) fn candidates(
    buf: &ShellBuf,
    tubes: &[&Tube],
    (ores, open): (&Ores, &dyn Fn(usize, usize) -> bool),
) -> Vec<(f32, Vec3, Vec3, bool)> {
    let mut out = Vec::new();
    for (t, tube) in tubes.iter().enumerate() {
        let rings = tube.rings.iter().zip(&tube.stations).enumerate();
        for (k, (ring, station)) in rings.filter(|(k, _)| t > 0 || *k >= 2 * SUB) {
            let walls = ring
                .iter()
                .enumerate()
                .filter(|(s, _)| !(FLOOR_SIDE - 1..=FLOOR_SIDE + 1).contains(s));
            out.extend(walls.map(|(s, &i)| {
                let p = buf.position(i);
                let window = t == 0 && bare(open, k, s);
                (
                    ores.closeness(p),
                    p,
                    inward(buf, ring, s, station.node.pos),
                    window,
                )
            }));
        }
    }
    out
}
