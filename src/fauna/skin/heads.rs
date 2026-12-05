//! The heads of a near hide. Near the camera the hide leaves the head and the jaw as rigid pieces,
//! for their teeth, their lids and their mouth. Their skin is cut in two here: what is fur, scales
//! or bare skin joins the hide of that covering, following its one part whole, so it takes the
//! same place in the pattern, the same feature size, the same material and the same shells of fur
//! as the neck behind it; the trim, which is teeth, gums, a tongue, a nose pad, nostrils and lids,
//! stays a rigid mesh on the part, in the plain material of its covering.

use bevy::math::{Quat, Vec3};
use bevy::prelude::Mesh;

use crate::fauna::mesh::skin_mesh as part_mesh;
use crate::life::Species;
use crate::life::body::fine::{Cover, PLAIN, Skin, bare, wear};
use crate::life::body::hide::Hide;
use crate::life::body::{Part, PartKind, ShapeKind, frames};

/// The trim of one part: the index of the part, its mesh in the frame of the part, and the
/// covering of the part, whose plain material it is drawn with.
pub type Trim = (usize, Mesh, Cover);

/// Returns true when `part` is a head or a jaw of a solid shape: what the far hide draws and the
/// near hide leaves rigid. A beak is a spike and stays as it is.
fn solid(part: &Part) -> bool {
    let shaped = matches!(
        part.shape,
        ShapeKind::Block | ShapeKind::Ball | ShapeKind::Taper
    );
    shaped && matches!(part.kind, PartKind::Head | PartKind::Jaw)
}

/// Returns the covering whose surface part `index` of `species` wears with the hide: fur, scales or
/// bare skin on a head or a jaw. Nothing for any other part, an eye, a horn, a shell or a beak
/// among them, which keeps its own look.
pub fn surfaced(species: &Species, index: usize) -> Option<Cover> {
    let part = species.body.parts.get(index)?;
    let cover = wear(species, index)?;
    let hide = matches!(cover, Cover::Fur | Cover::Scales | Cover::Skin);
    (hide && solid(part)).then_some(cover)
}

/// Adds `skin`, in the frame of part `index` that sits at `at` turned by `turn` in the body at
/// rest, to `hide`: each corner in the body frame, following that one part whole, so it lies in no
/// crease and moves as the rigid part does.
pub fn graft(hide: &mut Hide, skin: &Skin, (index, (at, turn)): (usize, (Vec3, Quat))) {
    let (base, count) = (hide.points.len(), skin.points.len());
    let finish = hide.finishes.first().copied().unwrap_or(0);
    hide.colours.resize(base, [0.5; 3]);
    hide.finishes.resize(base, finish);
    hide.points
        .extend(skin.points.iter().map(|p| at + turn * *p));
    hide.normals.extend(skin.normals.iter().map(|n| turn * *n));
    hide.colours.extend(&skin.colours);
    hide.colours.resize(base + count, [0.5; 3]);
    hide.joints
        .extend(std::iter::repeat_n([index as u16, 0, 0, 0], count));
    hide.weights
        .extend(std::iter::repeat_n([1.0, 0.0, 0.0, 0.0], count));
    hide.finishes.resize(base + count, finish);
    hide.corners
        .extend(skin.corners.iter().map(|c| c + base as u32));
    hide.parts |= 1 << index.min(63);
}

/// Returns the mesh of the trim `skin` of a part in `cover`, or nothing for a part with no trim.
/// On a furred part it reads the plain row of the fur texture, as what is not fur does.
fn trim(mut skin: Skin, cover: Cover) -> Option<Mesh> {
    if skin.corners.is_empty() {
        return None;
    }
    if cover == Cover::Fur {
        skin.uvs.fill([0.0, PLAIN]);
    }
    Some(part_mesh(skin))
}

/// Adds the heads and the jaws of `species` to `pieces`, the pieces of its near hide with the
/// number of their covering, but for the parts of `taken`, one bit per part index: each joins the
/// piece of its own covering, made when the hide has none. Returns their trims and the parts added,
/// one bit per part index.
pub fn faces(species: &Species, taken: u64, pieces: &mut Vec<(u8, Hide)>) -> (Vec<Trim>, u64) {
    let rest = frames(&species.body.parts);
    let (mut trims, mut drawn) = (Vec::new(), 0u64);
    for index in (0..rest.len().min(64)).filter(|i| taken >> i & 1 == 0) {
        let Some(cover) = surfaced(species, index) else {
            continue;
        };
        let Some(skin) = bare(species, index) else {
            continue;
        };
        let (hide, rest_of) = skin.parted();
        let finish = cover as u8;
        let found = pieces.iter().position(|(f, _)| *f == finish);
        let at = found.unwrap_or_else(|| {
            pieces.push((finish, Hide::default()));
            pieces.len() - 1
        });
        graft(&mut pieces[at].1, &hide, (index, rest[index]));
        trims.extend(trim(rest_of, cover).map(|mesh| (index, mesh, cover)));
        drawn |= 1 << index;
    }
    (trims, drawn)
}
