//! Tests of the trim of a near skin: a head is cut into its hide and its trim without losing a
//! triangle, the teeth of a hunter are trim, and a part with no trim stays whole.

use super::fine::quadruped;
use crate::life::Guild;
use crate::life::body::PartKind;
use crate::life::body::fine::{Skin, bare};

/// Linear RGB colour of a tooth, as `teeth` paints it.
const IVORY: [f32; 3] = [0.86, 0.8, 0.66];

/// Returns the number of triangles of `skin` with at least two corners marked as trim.
fn trimmed(skin: &Skin) -> usize {
    let marked = |corner: u32| skin.trim.get(corner as usize).copied().unwrap_or(false);
    let triangles = skin.corners.as_chunks::<3>().0.iter();
    triangles
        .filter(|t| t.iter().filter(|&&c| marked(c)).count() >= 2)
        .count()
}

/// Returns the near skin, without shells of fur, of the first part of `kind` of a quadruped that
/// eats as `guild`.
fn skin_of(guild: Guild, kind: PartKind) -> Skin {
    let species = quadruped(guild);
    let index = species.body.parts.iter().position(|p| p.kind == kind);
    let index = index.expect("the quadruped has the part");
    bare(&species, index).expect("the part has a tissue")
}

#[test]
fn a_head_is_cut_into_its_hide_and_its_trim() {
    for guild in [Guild::Hunter, Guild::Grazer] {
        let skin = skin_of(guild, PartKind::Head);
        let (hide, trim) = skin.parted();
        assert_eq!(hide.triangles() + trim.triangles(), skin.triangles());
        assert!(hide.triangles() > 0, "{guild:?}: a head has a skull");
        assert!(
            trim.triangles() > 0,
            "{guild:?}: a head has lids or nostrils"
        );
        assert_eq!(trimmed(&hide), 0, "{guild:?}");
        assert_eq!(trimmed(&trim), trim.triangles(), "{guild:?}");
        for piece in [&hide, &trim] {
            let corners = piece.points.len();
            let lists = [
                piece.normals.len(),
                piece.tangents.len(),
                piece.uvs.len(),
                piece.colours.len(),
            ];
            assert_eq!(lists, [corners; 4], "{guild:?}");
            assert!(piece.corners.iter().all(|c| (*c as usize) < corners));
        }
    }
}

#[test]
fn teeth_are_trim_and_never_hide() {
    for kind in [PartKind::Head, PartKind::Jaw] {
        let species = quadruped(Guild::Hunter);
        let parts = species.body.parts.iter();
        for (index, _) in parts.enumerate().filter(|(_, p)| p.kind == kind) {
            let skin = bare(&species, index).expect("the part has a tissue");
            let (hide, _) = skin.parted();
            assert!(!hide.colours.contains(&IVORY), "{kind:?} {index}");
        }
    }
}

#[test]
fn a_part_with_no_trim_stays_whole() {
    let skin = skin_of(Guild::Grazer, PartKind::Torso);
    let (hide, trim) = skin.parted();
    assert_eq!(hide.triangles(), skin.triangles());
    assert_eq!(trim.triangles(), 0);
    assert!(hide.points.len() <= skin.points.len());
}
