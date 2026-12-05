//! The near look of a body: every part as a smooth, finely divided skin, with real eyeballs under
//! lids, curved ridged horns, antlers grown by a rule, jaws with teeth and beaks. A head is a skull with a
//! muzzle, a mouth line, ears and a face of its own (`skull`, `head`, `face`). The plain shapes of
//! `shape` stay what is drawn from afar; a near skin stays inside the reach of the plain shape of its
//! part, so what reports the size of a part holds for both.

mod antler;
mod coat;
mod eye;
mod face;
mod far;
mod forms;
mod fur;
mod head;
mod horn;
pub(super) mod math;
mod mouth;
mod pipe;
mod ridge;
mod rows;
mod sheet;
mod skin;
pub(super) mod skull;
mod snout;
mod socket;
mod teeth;
mod trim;
mod tune;
pub mod zone;

pub use coat::{Cover, accent, cover, tissue};
pub use far::far;
pub use fur::{PLAIN, layer, strand};
pub use sheet::Skin;

use bevy::math::Vec3;

use super::paint::soup_toned;
use super::{Part, PartKind, ShapeKind};
use crate::life::{Species, Tissue};
use crate::universe::hash::child;

/// Salt of the dice of the near look of a species, apart from the other uses of its seed.
const SALT: u64 = 0xF14E;

/// Metres of one repeat of the hide detail on a body one metre long. It grows with the square root of
/// the body length, so a giant has larger scales than a lizard without having planks.
const TILE: f32 = 0.06;

/// What every near shape is built from: the species, its dice and the size of its hide detail.
#[derive(Debug, Clone, Copy)]
pub struct Look<'a> {
    /// The species drawn.
    pub species: &'a Species,
    /// Seed of the dice of its near look.
    pub seed: u64,
    /// Metres of one repeat of the hide detail.
    pub tile: f32,
}

impl<'a> Look<'a> {
    /// Returns the near look of `species`.
    pub fn of(species: &'a Species) -> Self {
        let own = child(species.id.planet, u64::from(species.id.index));
        Self {
            species,
            seed: child(own, SALT),
            tile: TILE * species.body.length.max(0.05).sqrt(),
        }
    }

    /// Returns a number from 0 to 1 drawn for `salt`, the same for every part of the species.
    pub fn roll(&self, salt: u64) -> f32 {
        (child(self.seed, salt) >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// Returns the near skin of part `index` of `species` in the frame of the part, or nothing for a part
/// with no tissue. The part that eyes sit on carries their lids, and a furred part its shells of fur.
pub fn skin(species: &Species, index: usize) -> Option<Skin> {
    dress(species, index, true)
}

/// Returns the near skin of part `index` of `species` without shells of fur, for a body drawn with a
/// material that cannot cut them into clumps.
pub fn bare(species: &Species, index: usize) -> Option<Skin> {
    dress(species, index, false)
}

/// Returns the near skin of part `index` of `species`, with the shells of its fur when `shells` says
/// so. On a furred part, what is not fur reads the plain row of the fur texture.
fn dress(species: &Species, index: usize, shells: bool) -> Option<Skin> {
    let part = species.body.parts.get(index)?;
    let tissue = tissue(species, part)?;
    let look = Look::of(species);
    let mut coat = coat::Coat::of(&look, index, tissue);
    coat.shells = shells;
    let mut skin = match (part.kind, part.shape) {
        (PartKind::Crystal, _) => Skin::facets(&soup_toned(part, tissue, accent(species, part))),
        (PartKind::Eye, _) => eye::ball(&look, index),
        (PartKind::Head, ShapeKind::Ball | ShapeKind::Block) => head::head(&look, index, &coat),
        (PartKind::Horn, ShapeKind::Spike) => horn::grow(&look, index, &coat),
        (PartKind::Horn, ShapeKind::Fan) => ridge::near(&look, part, &coat),
        (PartKind::Jaw, ShapeKind::Taper) => mouth::jaw(&look, index, &coat),
        (PartKind::Jaw, ShapeKind::Spike) => mouth::beak(&look, part, &coat),
        _ => forms::plain(&look, part, &coat),
    };
    let mask = (part.kind == PartKind::Head).then(|| face::Mask::of(&look, index, &coat));
    let tone = |p: Vec3, n: Vec3| mask.map_or_else(|| coat.tone(p, n), |m| m.tone(p, n));
    socket::lids(&look, index, tone, &mut skin);
    if coat.furred() {
        let plain = skin.furred.min(skin.uvs.len());
        skin.uvs[plain..].fill([0.0, PLAIN]);
    }
    Some(skin)
}

/// Returns what covers part `index` of `species`: the wet surface of an eye, or the covering of its
/// tissue. Nothing for a part with no tissue.
pub fn wear(species: &Species, index: usize) -> Option<Cover> {
    let part = species.body.parts.get(index)?;
    let tissue = tissue(species, part)?;
    Some(match part.kind {
        PartKind::Eye => Cover::Eye,
        _ => clad(species, part, tissue),
    })
}

/// Returns what covers `part` of `species` made of `tissue`: a bare or scaled fan is a membrane, but
/// not the blades of a dorsal ridge.
pub fn clad(species: &Species, part: &Part, tissue: &Tissue) -> Cover {
    match (cover(species, tissue), part.shape) {
        (Cover::Skin | Cover::Scales, ShapeKind::Fan) if part.kind != PartKind::Horn => {
            Cover::Membrane
        }
        (cover, _) => cover,
    }
}
