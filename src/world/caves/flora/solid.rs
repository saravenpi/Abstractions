//! The collider of the flora of a cave: each crystal spire is solid, as the robot cannot walk through it
//! in life, while the vines stay soft. It is built from the same growths as the drawn mesh, when the cave
//! is put in the world. A cluster of giant fungi carries a collider of its own, so it goes when picked.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::feet::crystal_foot;
use super::grow::{Growth, growths};
use crate::world::NOT_ANIMALS;
use crate::world::caves::{CaveBiome, CavePlan, Cavern};

/// Marks the collider of the crystals of a cave, a child of its root.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Solid;

/// Returns the corners of the convex parts of `growth` in the collider of the flora: the spire of a
/// crystal, and none for a vine or a fungus, which is solid on its own, see [`super::shroom::Fungus`].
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
        Growth::Fungus { .. } => Vec::new(),
    }
}

/// Returns one collider holding every crystal of the cave of `plan`, in the cave frame, or none for a cave
/// whose flora holds no crystal.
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

/// Gives each cave just put in the world the collider of its crystals, under its root.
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

/// Registers the system that makes the crystals of a cave solid.
pub fn plugin(app: &mut App) {
    app.add_systems(Update, grow_solids.run_if(any_with_component::<Cavern>));
}
