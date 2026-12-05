//! The far look of a part: its plain shape, each flat face painted with the coat the near skin wears
//! at the middle of the face, with no jitter between faces, so an animal keeps its colours and its
//! marks when it trades one look for the other and does not read as a faceted toy.

use super::coat::{Coat, accent, tissue};
use super::{Look, facet};
use crate::life::Species;
use crate::life::body::paint::soup_toned;
use crate::life::body::shape::geometry;
use crate::life::body::{PartKind, Soup};

/// Returns the flat-shaded, painted triangles of part `index` of `species`, or nothing for a part
/// with no tissue. An eye keeps the paint of its tissue, and a crystal the tones of its facets.
pub fn far(species: &Species, index: usize) -> Option<Soup> {
    let part = species.body.parts.get(index)?;
    let tissue = tissue(species, part)?;
    let look = Look::of(species);
    match part.kind {
        PartKind::Crystal => return Some(facet::crystal(&look, part, tissue)),
        PartKind::Eye => return Some(soup_toned(part, tissue, accent(species, part))),
        _ => {}
    }
    let coat = Coat::of(&look, index, tissue);
    let mut soup = geometry(part);
    for face in &mut soup.faces {
        let centre = (face.corners[0] + face.corners[1] + face.corners[2]) / 3.0;
        face.colour = coat.tone(centre, face.normal);
    }
    Some(soup)
}
