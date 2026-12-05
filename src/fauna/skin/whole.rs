//! A grown hide cut for drawing: one skinned mesh per covering, each with its place in the pattern
//! of that covering, and the shells of its fur. Also the whole near hide of a species grown at
//! once, for a viewer that shows animals outside a planet, as the zoo of the probe does.

use bevy::prelude::*;

use super::lay::Lay;
use super::mesh::{binds, skin_mesh};
use super::tufts::tuft_mesh;
use crate::life::Species;
use crate::life::body::Body;
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, Hide, grow, split};

/// A hide cut for drawing.
#[derive(Debug, Clone, Default)]
pub struct Cut {
    /// The skinned meshes, each with the covering its hide material is made for.
    pub pieces: Vec<(Mesh, Cover)>,
    /// The shells of its fur, for the tuft material, when it has fur and was cut with shells.
    pub tufts: Option<Mesh>,
    /// The parts the hide draws, one bit per part index.
    pub parts: u64,
}

/// Returns `hide`, grown on `body`, cut by covering, with the shells of its fur when `shells`
/// says so.
pub fn cut(hide: &Hide, body: &Body, shells: bool) -> Cut {
    let mut cut = Cut {
        parts: hide.parts,
        ..default()
    };
    for (finish, piece) in split(hide) {
        let Some(cover) = Cover::ALL.get(usize::from(finish)).copied() else {
            continue;
        };
        let lay = Lay::of(body, cover);
        if shells && cover == Cover::Fur {
            cut.tufts = tuft_mesh(&piece, &lay);
        }
        cut.pieces
            .extend(skin_mesh(piece, &lay).map(|mesh| (mesh, cover)));
    }
    cut
}

/// Returns the near hide of `species` cut for drawing, with the shells of its fur, or nothing for
/// a species that grows none.
pub fn hide_meshes(species: &Species) -> Option<Cut> {
    let hide = grow(species, Grain::Near, 0)?;
    Some(cut(&hide, &species.body, true))
}

/// Returns the inverse bind pose of every part of `species`, in part order.
pub fn hide_binds(species: &Species) -> Vec<Mat4> {
    binds(&species.body.parts)
}
