//! The spires of a mineral node: where each leans and how wide its foot is, read by the mesh and by the
//! seat that sets the node on the rock.

use std::f32::consts::TAU;

use bevy::prelude::*;

use crate::universe::hash::Rng;
use crate::world::caves::props::crystal;
use crate::world::rocks::Mineral;

/// One spire of a node: the turn it leans toward, how far it leans, its height and the radius of its
/// foot, at unit scale.
pub(super) type Spire = (f32, f32, f32, f32);

/// Returns the five corners of the foot of `spire`, on the plane the node grows from.
pub(super) fn foot_of((ang, _, _, r): Spire) -> [Vec3; 5] {
    std::array::from_fn(|k| {
        let a = TAU * k as f32 / 5.0;
        Vec3::new(
            a.cos() * r + ang.cos() * 0.18,
            0.0,
            a.sin() * r + ang.sin() * 0.18,
        )
    })
}

/// Returns the five spires of the node of `mineral` drawn from `seed`: tall crystal spires, or squat
/// lumps of ore spread wide.
pub(super) fn spires(mineral: Mineral, seed: u64) -> [Spire; 5] {
    let mut rng = Rng::new(seed);
    let (tall, wide, lean) = if crystal(mineral) {
        (1.0, 1.0, 0.38)
    } else {
        (0.42, 1.45, 0.9)
    };
    std::array::from_fn(|spire| {
        let ang = TAU * spire as f32 / 5.0 + rng.unit() as f32 * 0.6;
        let (h, r) = if spire == 0 {
            (1.2, 0.36)
        } else {
            (0.6 + rng.unit() as f32 * 0.4, 0.24)
        };
        (
            ang,
            if spire == 0 { 0.06 } else { lean },
            h * tall,
            r * wide,
        )
    })
}

/// Returns every corner of the feet of the node of `mineral` drawn from `seed`, at unit scale, on the
/// plane it grows from: what must lie in the rock for the node not to float.
pub(crate) fn node_foot(mineral: Mineral, seed: u64) -> Vec<Vec3> {
    spires(mineral, seed)
        .into_iter()
        .flat_map(foot_of)
        .collect()
}
