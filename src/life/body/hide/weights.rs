//! The joint weights of a hide: each point follows the part whose surface it lies nearest, and near
//! a joint shares itself with the part across that joint, so the skin bends there as one surface.
//!
//! A point weighs a part by how much farther that part's surface is than the nearest one, over the
//! blend radius of their joint. It shares with the part its nearest part hangs from, with the one
//! that part hangs from, with those that hang from it likewise, and with the parts that hang from the
//! same part as it does: a forearm folded against the chest, or the two thighs of a small animal that
//! touch under its belly, meet in one surface with no joint of their own between them, and a point
//! there that followed one part alone would tear from its neighbour as the legs swing. Without a
//! joint between them the share falls over two cells of the grid, so it reaches only where the two
//! surfaces touch. The last bone of a limb shares only across its own joint, and nothing reaches
//! across three joints, so the end of a leg never follows the trunk. A mass of muscle or fat belongs
//! to its part.

use bevy::math::Vec3;

use super::field::Field;
use super::solid::Solid;
use super::tune::{FAINT, SPREAD};

/// Joint indices and weights of one point: four parts, heaviest first, weights summing to 1.
pub type Weight = ([u16; 4], [f32; 4]);

/// The lowest and highest corners of the box a solid fills in the body frame.
type Bounds = (Vec3, Vec3);

/// The boxes of the solids of a field, and the longest distance in metres past the nearest solid at
/// which a solid still holds a share of a point.
type Far<'a> = (&'a [Bounds], f32);

/// Returns the weight of every point of `points` on the parts of `field`.
pub fn weigh(field: &Field, points: &[Vec3]) -> Vec<Weight> {
    let mut near: Vec<f32> = Vec::with_capacity(field.solids.len());
    let mut picks: Vec<(u16, f32)> = Vec::with_capacity(field.solids.len());
    let floor = 2.0 * field.grid.cell;
    let boxes: Vec<Bounds> = field.solids.iter().map(Solid::bounds).collect();
    let falls = field.solids.iter().map(|s| s.blend * SPREAD);
    let far = (&boxes[..], falls.fold(floor, f32::max));
    points
        .iter()
        .map(|&p| one(field, far, p, (&mut near, &mut picks)))
        .collect()
}

/// Returns the blend radius in metres over which solid `low` of `solids` shares a point with solid
/// `high`, when it hangs from it: the blend of their joint when `high` is its parent, none when
/// `high` is the parent of its parent and `low` carries a part of its own. Nothing when it hangs
/// from it further off or not at all, or when it is the last bone of its limb two joints down.
fn under(solids: &[Solid], high: usize, low: usize) -> Option<f32> {
    let parent = solids[low].parent?;
    if parent == high {
        return Some(solids[low].blend);
    }
    let carries = || solids.iter().any(|s| !s.mass && s.parent == Some(low));
    (solids[parent].parent == Some(high) && carries()).then_some(0.0)
}

/// Returns the blend radius in metres over which solids `a` and `b` of `solids` share a point: across
/// the joints between them when one hangs from the other, none when both hang from one part, and
/// nothing otherwise.
fn link(solids: &[Solid], a: usize, b: usize) -> Option<f32> {
    let twins = solids[a].parent.is_some() && solids[a].parent == solids[b].parent;
    under(solids, a, b)
        .or_else(|| under(solids, b, a))
        .or(twins.then_some(0.0))
}

/// Fills `picks` with the parts a point shares itself among, and their unscaled weights: the part of
/// its nearest solid `first` of `field`, and the parts it is linked to (see [`link`]), by the
/// distances `near` from the point to every solid. A part that would hold under [`FAINT`] of the
/// point is left out.
fn shares(field: &Field, first: usize, near: &[f32], picks: &mut Vec<(u16, f32)>) {
    let solids = &field.solids;
    let floor = 2.0 * field.grid.cell;
    let fall = |other: usize, blend: f32| {
        let t = (near[other] - near[first]) / (blend * SPREAD).max(floor);
        (1.0 - t).clamp(0.0, 1.0).powi(2)
    };
    picks.clear();
    picks.push((u16::from(solids[first].part), 1.0));
    for other in (0..solids.len()).filter(|&s| s != first && !solids[s].mass) {
        if let Some(blend) = link(solids, other, first) {
            picks.push((u16::from(solids[other].part), fall(other, blend)));
        }
    }
    picks.retain(|(_, w)| *w > 0.0);
    picks.sort_by(|a, b| b.1.total_cmp(&a.1));
    picks.truncate(4);
    let total: f32 = picks.iter().map(|(_, w)| w).sum();
    picks.retain(|(_, w)| *w >= FAINT * total);
}

/// Returns the weight of the point `p` on the parts of `field`, whose solids lie in the boxes of
/// `far`, with `near` and `picks` as scratch.
fn one(
    field: &Field,
    far: Far,
    p: Vec3,
    (near, picks): (&mut Vec<f32>, &mut Vec<(u16, f32)>),
) -> Weight {
    measure(field, far, p, near);
    let first = (0..near.len()).fold(0, |b, i| if near[i] < near[b] { i } else { b });
    shares(field, first, near, picks);
    let total: f32 = picks.iter().map(|(_, w)| w).sum();
    let mut weight = ([0u16; 4], [0.0f32; 4]);
    for (slot, (joint, w)) in picks.iter().enumerate() {
        weight.0[slot] = *joint;
        weight.1[slot] = w / total;
    }
    weight
}

/// Fills `near` with the distance from `p` to each solid of `field`. A mass of muscle or fat counts
/// for the part it sits on and for nothing alone.
///
/// A solid whose box lies further from `p` than the nearest solid found so far, by more than the
/// longest fall of a share (`far`), holds no share of the point, so its distance is not worked out
/// and reads as out of reach. The box of a solid holds all of it, so the solid is no nearer than its
/// box.
fn measure(field: &Field, (boxes, fall): Far, p: Vec3, near: &mut Vec<f32>) {
    near.clear();
    let mut best = f32::MAX;
    for (solid, &(low, high)) in field.solids.iter().zip(boxes) {
        let out = (low - p).max(p - high).max(Vec3::ZERO).length();
        let d = if out > best + fall {
            f32::MAX
        } else {
            solid.distance(p)
        };
        best = best.min(d);
        near.push(d);
    }
    for (s, solid) in field.solids.iter().enumerate() {
        if let (true, Some(owner)) = (solid.mass, solid.parent) {
            near[owner] = near[owner].min(near[s]);
            near[s] = f32::MAX;
        }
    }
}
