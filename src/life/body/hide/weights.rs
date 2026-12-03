//! The joint weights of a hide: each point follows the part whose surface it lies nearest, and near
//! a joint shares itself with the part across that joint, so the skin bends there as one surface.
//!
//! A point weighs a part by how much farther that part's surface is than the nearest one, over the
//! blend radius of their joint. It only shares with the parent and the children of its nearest part,
//! so a leg never drags the belly it stands close to. A mass of muscle or fat belongs to its part.

use bevy::math::Vec3;

use super::field::Field;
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

/// Returns the weight of the point `p` on the parts of `field`, with `near` and `picks` as scratch.
fn one(field: &Field, p: Vec3, (near, picks): (&mut Vec<f32>, &mut Vec<(u16, f32)>)) -> Weight {
    measure(field, p, near);
    let first = (0..near.len()).fold(0, |b, i| if near[i] < near[b] { i } else { b });
    let floor = 2.0 * field.grid.cell;
    let fall = |other: usize, blend: f32| {
        let t = (near[other] - near[first]) / (blend * SPREAD).max(floor);
        (1.0 - t).clamp(0.0, 1.0).powi(2)
    };
    let solids = &field.solids;
    picks.clear();
    picks.push((u16::from(solids[first].part), 1.0));
    if let Some(up) = solids[first].parent {
        picks.push((u16::from(solids[up].part), fall(up, solids[first].blend)));
    }
    let children =
        (0..solids.len()).filter(|&c| solids[c].parent == Some(first) && !solids[c].mass);
    picks.extend(children.map(|c| (u16::from(solids[c].part), fall(c, solids[c].blend))));
    picks.retain(|(_, w)| *w > 0.0);
    picks.sort_by(|a, b| b.1.total_cmp(&a.1));
    picks.truncate(4);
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
