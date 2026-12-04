//! The whole near hide of a species, grown at once: for a viewer that shows animals outside a planet,
//! as the zoo of the probe does.

use bevy::prelude::*;

use super::mesh::{binds, skin_mesh};
use crate::life::Species;
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, grow, split};

/// Returns the near hide of `species` as one skinned mesh per covering, and the parts it draws, one
/// bit per part index, or nothing for a species that grows none.
pub fn hide_meshes(species: &Species) -> Option<(Vec<(Mesh, Cover)>, u64)> {
    let hide = grow(species, Grain::Near, 0)?;
    let pieces = split(&hide).into_iter().filter_map(|(finish, piece)| {
        let cover = Cover::ALL.get(usize::from(finish)).copied()?;
        skin_mesh(piece).map(|mesh| (mesh, cover))
    });
    Some((pieces.collect(), hide.parts))
}

/// Returns the inverse bind pose of every part of `species`, in part order.
pub fn hide_binds(species: &Species) -> Vec<Mat4> {
    binds(&species.body.parts)
}
