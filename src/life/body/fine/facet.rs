//! The facets of a crystal: a mineral body keeps its flat faces, and each face takes a tone of its
//! own from the way it points, as the faces of a cut stone do. Faces that look up keep the colour of
//! the mineral, faces that look level or down are deeper, every face steps a little lighter or darker
//! than its neighbours, and a few carry the second tissue of the species as an inclusion.
//!
//! A face is read in the frame of its part, and a face and its mirror image on the other side of the
//! body take the same tone. The same faces are drawn near and from afar, so a crystal keeps its look
//! when it trades one for the other.

use bevy::math::{IVec3, Vec3};

use super::Look;
use super::coat::accent;
use super::math::{mix, toward};
use super::tune::{FACET_GRID, FACET_SKY, FACET_STEP, FACET_VEIN, FACET_VEINED};
use crate::life::Tissue;
use crate::life::body::paint::soup_toned;
use crate::life::body::{Part, Soup};
use crate::universe::hash::{cell, child};

/// Salt of the tone step of a facet.
const STEP: u64 = 0xFACE;

/// Salt of the inclusion of a facet.
const VEIN: u64 = 0x7E19;

/// Returns a number from 0 to 1 drawn for the way `normal` points, the same for every face that
/// points that way within a step of [`FACET_GRID`] and for its mirror image.
fn roll(seed: u64, normal: Vec3) -> f32 {
    let way = (normal * FACET_GRID).round().as_ivec3();
    let at = IVec3::new(way.x.abs(), way.y, way.z);
    (cell(seed, at) >> 40) as f32 / (1u64 << 24) as f32
}

/// Returns the flat-shaded, painted triangles of the crystal `part` of the species of `look`, made of
/// `tissue`, each face toned by the way it points.
pub fn crystal(look: &Look, part: &Part, tissue: &Tissue) -> Soup {
    let other = accent(look.species, part);
    let mut soup = soup_toned(part, tissue, other);
    for face in &mut soup.faces {
        let step = 2.0 * roll(child(look.seed, STEP), face.normal) - 1.0;
        let veined = roll(child(look.seed, VEIN), face.normal) < FACET_VEINED;
        let base = match other.filter(|_| veined) {
            Some(vein) => mix(face.colour, vein.colour, FACET_VEIN),
            None => face.colour,
        };
        let shade = FACET_SKY * (1.0 - face.normal.y.max(0.0));
        face.colour = toward(base, 1.0 - shade + FACET_STEP * step);
    }
    soup
}
