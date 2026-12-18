//! The finished plan of the base: its meshes and everything the spawner and the tests need.

use bevy::math::Affine3A;
use bevy::prelude::*;

use super::block::{Block, pruned};
use super::door::{Hinge, LEAF};
use super::draft::Draft;
use super::fixture::Fitting;
use super::glow::{GLOWS, Glow};
use super::lot::Lot;
use super::paint::{DARK, HATCH, HAZARD};
use super::soup::Soup;
use super::{habitat, hull, models, pad, path, station, yard};

/// The base, built once for a world: all in the frame of the base.
pub struct Plan {
    /// Mesh of the shell of the habitat and of everything outside, lit by the sun and the lamps.
    pub lit: Mesh,
    /// Mesh of the furniture of the rooms, drawn only near the habitat.
    pub inside: Mesh,
    /// Mesh of the panes of the windows.
    pub glass: Mesh,
    /// Mesh of the leaf of the door, around its own centre.
    pub leaf: Mesh,
    /// Meshes of the glowing parts, one per [`Glow`].
    pub glows: [Mesh; GLOWS],
    /// Boxes nothing passes through.
    pub blocks: Vec<Block>,
    /// Where each light that is cast sits.
    pub lamps: Vec<(Glow, Vec3)>,
    /// Where the leaf of the door hangs.
    pub hinge: Hinge,
    /// The fixtures drawn in the furniture, in the frame of the habitat.
    pub fittings: [Fitting; 2],
    /// Pose of the habitat in the frame of the base.
    pub habitat: Affine3A,
    /// Base-frame transforms for optional glTF props matching [`models::PROPS`].
    pub props: Vec<Transform>,
    /// The colour and the strength of the dust of the ground on the base, see [`hull::dust`].
    pub dust: Vec4,
}

/// Returns the leaf of the door as drawn, around its own centre: a pale panel with a dark band, a
/// hazard stripe at the foot and a handle plate on both faces, its foot as high above the ground as the
/// floor of the habitat stands at the least.
fn leaf() -> Soup {
    let (half, mut soup) = (LEAF * 0.5, Soup::default());
    soup.slab(-half, half, HATCH);
    for face in [-1.0, 1.0] {
        let z = (half.z, half.z + 0.012);
        let plate = |lo: Vec2, hi: Vec2| (lo.extend(face * z.0), hi.extend(face * z.1));
        let band = plate(Vec2::new(-half.x, 0.25), Vec2::new(half.x, 0.4));
        let foot = plate(
            Vec2::new(-half.x, -half.y),
            Vec2::new(half.x, 0.12 - half.y),
        );
        let grip = plate(
            Vec2::new(-half.x + 0.08, -0.15),
            Vec2::new(-half.x + 0.2, 0.15),
        );
        soup.slab(band.0, band.1, DARK);
        soup.slab(foot.0, foot.1, HAZARD);
        soup.slab(grip.0, grip.1, DARK);
    }
    soup.rest(Affine3A::IDENTITY, |p| p.y + half.y + habitat::CLEAR);
    soup
}

/// Draws every piece of the base on `lot`.
pub fn draw(lot: &Lot) -> Draft<'_> {
    let mut draft = Draft::new(lot);
    habitat::build(&mut draft);
    yard::build(&mut draft);
    station::build(&mut draft);
    pad::build(&mut draft);
    path::build(&mut draft);
    draft
}

/// Draws the whole base on `lot` and turns it into meshes. Heavy enough to stay off the main
/// thread.
pub fn plan(lot: &Lot) -> Plan {
    let (draft, pose) = (draw(lot), habitat::pose(lot));
    Plan {
        lit: draft.lit.into_mesh(),
        inside: draft.inside.into_mesh(),
        glass: draft.glass.into_mesh(),
        leaf: leaf().into_mesh(),
        glows: draft.glows.map(|soup| soup.into_mesh()),
        blocks: pruned(draft.blocks),
        lamps: draft.lamps,
        hinge: Hinge::on(pose),
        fittings: habitat::fittings(),
        habitat: pose,
        props: models::resolve_poses(pose, lot, yard::mast_top(lot)),
        dust: hull::dust(lot),
    }
}
