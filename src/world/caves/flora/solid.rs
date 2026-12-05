//! The colliders of the flora of a cave: each crystal spire and each giant fungus is solid, as the
//! robot cannot walk through them in life, while the vines stay soft. They are built from the same
//! growths as the drawn mesh, when the cave is put in the world.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::feet::{crystal_foot, fungus_foot, hexagon};
use super::grow::{Growth, growths};
use crate::world::NOT_ANIMALS;
use crate::world::caves::{CaveBiome, CavePlan, Cavern};

/// Marks the collider of the crystals and fungi of a cave, a child of its root.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Solid;

/// Returns the corners of the convex parts of `growth`: the spire of a crystal, the stem and the cap of
/// a fungus, and none for a vine.
pub fn parts(growth: &Growth) -> Vec<Vec<Vec3>> {
    match *growth {
        Growth::Vine { .. } => Vec::new(),
        Growth::Crystal {
            base, axis, size, ..
        } => {
            let tip = base + axis * size.1;
            vec![
                crystal_foot(base, axis, size.0)
                    .into_iter()
                    .chain([tip])
                    .collect(),
            ]
        }
        Growth::Fungus {
            base,
            size: (height, cap),
        } => {
            let top = base + Vec3::Y * height;
            let stem = fungus_foot(base, cap).into_iter().chain([top]);
            let hat = hexagon(top, cap).into_iter();
            let hat = hat.chain([top + Vec3::Y * (cap * 0.48), top - Vec3::Y * 0.08]);
            vec![stem.collect(), hat.collect()]
        }
    }
}

/// Returns one collider holding every crystal and fungus of the cave of `plan`, in the cave frame, or
/// none for a cave whose flora is only vines.
pub fn collider(plan: &CavePlan) -> Option<Collider> {
    if plan.biome == CaveBiome::BioluminescentGrotto {
        return None;
    }
    let hulls = growths(plan).iter().flat_map(parts).collect::<Vec<_>>();
    let shapes: Vec<_> = hulls
        .iter()
        .filter_map(|points| Collider::convex_hull(points))
        .map(|hull| (Vec3::ZERO, Quat::IDENTITY, hull))
        .collect();
    (!shapes.is_empty()).then(|| Collider::compound(shapes))
}

/// Gives each cave just put in the world the collider of its crystals and fungi, under its root.
fn grow_solids(mut commands: Commands, caves: Query<(Entity, &Cavern), Added<Cavern>>) {
    for (root, cave) in &caves {
        let Some(collider) = collider(&cave.0) else {
            continue;
        };
        let layers = CollisionLayers::new(NOT_ANIMALS, LayerMask::ALL);
        let body = (Solid, RigidBody::Static, collider, layers);
        commands.spawn((body, Transform::default(), ChildOf(root)));
    }
}

/// Registers the system that makes the flora of a cave solid.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, grow_solids.run_if(any_with_component::<Cavern>));
}
