//! Collision layers: which colliders a spatial query of the game meets.

use avian3d::prelude::{Collider, CollisionLayers, LayerMask};

/// The layer of the bodies of the drawn animals near the player. The body of the player and the ship
/// meet them; blows, thrown tools and the camera pass them by, as blows reach the parts of an animal
/// by their own aim.
pub const ANIMALS: LayerMask = LayerMask(1 << 1);

/// Every layer but the one of the animals: what a query that must not stop at an animal meets.
pub const NOT_ANIMALS: LayerMask = LayerMask(!(1 << 1));

/// The layer of the ground itself: the colliders of the terrain chunks. A body walks on it rather
/// than into it.
pub const GROUND: LayerMask = LayerMask(1 << 2);

/// Returns whether a collider of shape `collider` on `layers` is ground an animal walks over and
/// never sweeps into: a mesh of the ground layer, as the terrain and the cave shells are. A rock or
/// a log laid as a mesh on any other layer is a solid that blocks it.
pub fn is_ground(collider: &Collider, layers: Option<&CollisionLayers>) -> bool {
    let laid = layers.is_some_and(|l| l.memberships.has_all(GROUND));
    laid && collider.shape().as_trimesh().is_some()
}
