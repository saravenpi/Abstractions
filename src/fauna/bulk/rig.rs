//! The giant of the bulk tests: the largest animal of the test planet and the points of its drawn
//! body, part by part, gathered as the game gathers them for its colliders.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::hull::{hull, rigid, skinned};
use crate::fauna::mesh::{fine_mesh, hide_binds, hide_meshes};
use crate::fauna::rig::SEED;
use crate::life::body::{PartKind, frames};
use crate::life::{self, Species};
use crate::universe::Universe;

/// Returns the largest animal of the home planet of the fauna rig.
pub fn giant() -> Species {
    let universe = Universe::new(SEED);
    let body = universe.home();
    let star = universe.system(body.star).star;
    let life = life::of(&universe.planet(body), &star).expect("the test planet is alive");
    let boss = life.species.into_iter().find(|species| species.boss);
    boss.expect("the test planet has a largest animal")
}

/// Returns the points of the drawn body of each part of `species` in the frame of that part, and
/// the parts its hide draws, one bit per part index: the near hide, each point with the part it
/// follows most, and the near mesh of each part the hide leaves to draw itself.
pub fn drawn(species: &Species) -> (Vec<Vec<Vec3>>, u64) {
    let mut points = vec![Vec::new(); species.body.parts.len()];
    let cut = hide_meshes(species).unwrap_or_default();
    let binds = hide_binds(species);
    for (mesh, _) in &cut.pieces {
        skinned(&mut points, mesh, &binds);
    }
    for (index, kept) in points.iter_mut().enumerate() {
        let own = (cut.parts >> index.min(63) & 1 == 0).then(|| fine_mesh(species, index));
        if let Some(mesh) = own.flatten() {
            rigid(kept, &mesh);
        }
    }
    (points, cut.parts)
}

/// Returns the index of the torso of `species`.
pub fn torso(species: &Species) -> usize {
    let parts = &species.body.parts;
    parts
        .iter()
        .position(|part| part.kind == PartKind::Torso)
        .unwrap_or(0)
}

/// Returns the collider of the torso of `species`, shaped as it is drawn, and where the torso sits
/// in the frame of its body at rest.
pub fn back(species: &Species) -> (Collider, Transform) {
    let index = torso(species);
    let shape = hull(&drawn(species).0[index]).expect("the torso is drawn");
    let (at, turn) = frames(&species.body.parts)[index];
    (shape, Transform::from_translation(at).with_rotation(turn))
}
