//! The far look of a part: its plain shape, each flat face painted with the coat the near skin wears,
//! so an animal keeps its colours and its marks when it trades one look for the other.

use super::Look;
use super::coat::{Coat, accent, tissue};
use super::math::shade;
use crate::life::Species;
use crate::life::body::paint::{jitter, soup_toned};
use crate::life::body::shape::geometry;
use crate::life::body::{PartKind, Soup};

/// Returns the flat-shaded, painted triangles of part `index` of `species`, or nothing for a part
/// with no tissue. A crystal and an eye keep the paint of their tissue.
pub fn far(species: &Species, index: usize) -> Option<Soup> {
    let part = species.body.parts.get(index)?;
    let tissue = tissue(species, part)?;
    if matches!(part.kind, PartKind::Crystal | PartKind::Eye) {
        return Some(soup_toned(part, tissue, accent(species, part)));
    }
    let coat = Coat::of(&Look::of(species), index, tissue);
    let mut soup = geometry(part);
    for face in &mut soup.faces {
        let centre = (face.corners[0] + face.corners[1] + face.corners[2]) / 3.0;
        face.colour = shade(coat.tone(centre, face.normal), jitter(face));
    }
    Some(soup)
}
