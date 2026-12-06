//! A grown hide cut for drawing: one skinned mesh per covering, each with its place in the pattern
//! of that covering, and the shells of its fur. A near hide takes the surface of the head and the
//! jaw with it and leaves their trim as rigid meshes (`heads`). Also the whole near hide of a
//! species grown at once, for a viewer that shows animals outside a planet, as the zoo of the probe
//! does.

use bevy::prelude::*;

use super::heads::{Trim, faces};
use super::lay::Lay;
use super::mesh::{binds, skin_mesh};
use super::tufts::tuft_mesh;
use crate::life::Species;
use crate::life::body::fine::Cover;
use crate::life::body::hide::{Grain, Hide, grow, split};

/// A hide cut for drawing.
#[derive(Debug, Clone, Default)]
pub struct Cut {
    /// The skinned meshes, each with the covering its hide material is made for.
    pub pieces: Vec<(Mesh, Cover)>,
    /// The shells of its fur, for the tuft material, when it has fur and was cut with shells.
    pub tufts: Option<Mesh>,
    /// The parts the hide draws, one bit per part index: on a near hide, the head and the jaw
    /// whose surface it took among them.
    pub parts: u64,
    /// The trim of the heads and the jaws a near hide took the surface of: for each the index of
    /// its part, a rigid mesh in the frame of that part, and the covering of the part, whose plain
    /// material draws it.
    pub trims: Vec<Trim>,
}

/// Returns `hide`, grown on the body of `species`, cut by covering. A near hide names in `near`
/// the parts it must leave as they are, one bit per part index: it wears the shells of its fur and
/// takes the surface of every other head and jaw, whose trim it returns. A far hide gives nothing.
pub fn cut(hide: &Hide, species: &Species, near: Option<u64>) -> Cut {
    let mut pieces = split(hide);
    let mut cut = Cut {
        parts: hide.parts,
        ..default()
    };
    if let Some(keep) = near {
        let (trims, drawn) = faces(species, keep | hide.parts, &mut pieces);
        cut.trims = trims;
        cut.parts |= drawn;
    }
    for (finish, piece) in pieces {
        let Some(cover) = Cover::ALL.get(usize::from(finish)).copied() else {
            continue;
        };
        let lay = Lay::of(&species.body, cover);
        if near.is_some() && cover == Cover::Fur {
            cut.tufts = tuft_mesh(&piece, &lay);
        }
        cut.pieces
            .extend(skin_mesh(piece, &lay).map(|mesh| (mesh, cover)));
    }
    cut
}

/// Returns the near hide of `species` cut for drawing, with the shells of its fur, the surface of
/// its head and its jaw and their trims, or nothing for a species that grows none.
pub fn hide_meshes(species: &Species) -> Option<Cut> {
    let hide = grow(species, Grain::Near, 0)?;
    Some(cut(&hide, species, Some(0)))
}

/// Returns the inverse bind pose of every part of `species`, in part order.
pub fn hide_binds(species: &Species) -> Vec<Mat4> {
    binds(&species.body.parts)
}
