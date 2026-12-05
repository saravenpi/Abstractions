//! The joint weights of a hide: each point follows the part whose surface it lies nearest, and near
//! a joint shares itself with the part across that joint, so the skin bends there as one surface.
//!
//! A point weighs a part by how much farther that part's surface is than the nearest one, over the
//! blend radius of their joint. It shares with the part its nearest part hangs from, with the one
//! that part hangs from, and with those that hang from it likewise: a forearm folded against the
//! chest meets the trunk in one surface with no joint of its own between them, and a point there that
//! followed one part alone would tear from its neighbour as the leg swings. Across two joints the
//! share falls over two cells of the grid, so it reaches only where the two surfaces touch. It never
//! reaches across three joints, so a cannon never follows the trunk, and two limbs never share, so a
//! leg does not drag the leg it stands close to. A mass of muscle or fat belongs to its part.

use bevy::math::Vec3;

use super::field::Field;
use super::solid::Solid;
use super::tune::SPREAD;

/// Joint indices and weights of one point: four parts, heaviest first, weights summing to 1.
pub type Weight = ([u16; 4], [f32; 4]);

/// Returns the weight of every point of `points` on the parts of `field`.
pub fn weigh(field: &Field, points: &[Vec3]) -> Vec<Weight> {
    let mut near: Vec<f32> = Vec::with_capacity(field.solids.len());
    let mut picks: Vec<(u16, f32)> = Vec::with_capacity(field.solids.len());
    points
        .iter()
        .map(|&p| one(field, p, (&mut near, &mut picks)))
        .collect()
}

/// Returns the blend radius in metres over which solid `low` of `solids` shares a point with solid
/// `high`, when it hangs from it: the blend of their joint when `high` is its parent, none when
/// `high` is the parent of its parent. Nothing when it hangs from it further off or not at all.
fn under(solids: &[Solid], high: usize, low: usize) -> Option<f32> {
    let parent = solids[low].parent?;
    if parent == high {
        return Some(solids[low].blend);
    }
    (solids[parent].parent == Some(high)).then_some(0.0)
}

/// Fills `picks` with the parts a point shares itself among, and their unscaled weights: the part of
/// its nearest solid `first` of `field`, and the parts at most two joints up or down from it, by the
/// distances `near` from the point to every solid.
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
        let blend = under(solids, other, first).or_else(|| under(solids, first, other));
        if let Some(blend) = blend {
            picks.push((u16::from(solids[other].part), fall(other, blend)));
        }
    }
    picks.retain(|(_, w)| *w > 0.0);
    picks.sort_by(|a, b| b.1.total_cmp(&a.1));
    picks.truncate(4);
}

/// Returns the weight of the point `p` on the parts of `field`, with `near` and `picks` as scratch.
fn one(field: &Field, p: Vec3, (near, picks): (&mut Vec<f32>, &mut Vec<(u16, f32)>)) -> Weight {
    measure(field, p, near);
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
fn measure(field: &Field, p: Vec3, near: &mut Vec<f32>) {
    near.clear();
    near.extend(field.solids.iter().map(|s| s.distance(p)));
    for (s, solid) in field.solids.iter().enumerate() {
        if let (true, Some(owner)) = (solid.mass, solid.parent) {
            near[owner] = near[owner].min(near[s]);
            near[s] = f32::MAX;
        }
    }
}
