//! The coat of a part: which covering its tissue grows, fur, scales, bare skin, shell, horn or a thin
//! membrane, and the colour of every point of it, painted by body region in the frame of the body.

use bevy::math::Vec3;

use super::tune::FUR_TILE;
use super::zone::{self, Bone, Genes, MEAN_AGE};
use super::{Look, clad};
use crate::life::body::{Part, PartKind};
use crate::life::{Habitat, Plan, Species, Tissue, TissueKind};

/// Coldest temperature in kelvin a species stands under which its hide grows fur.
pub(super) const FROST: f32 = 268.0;

/// Mass in kilograms over which a land animal of a mild world has bare, thick skin.
const BARE_MASS: f32 = 900.0;

/// Mass in kilograms from which the soft tissue of a land animal is covered as a hide and not left
/// wet: the largest land slugs and amphibians weigh a few kilograms.
const SLICK_MASS: f32 = 5.0;

/// Driest moisture a species stands under which its hide grows scales.
const ARID: f32 = 0.2;

/// What covers a part, which picks the detail its surface is drawn with.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Cover {
    /// Fur or down: fine strands that run along the body.
    Fur,
    /// Overlapping scales.
    Scales,
    /// Bare skin, creased.
    Skin,
    /// Shell or carapace, with growth ridges.
    Shell,
    /// Horn and bone, with fibres along its length.
    Horn,
    /// Wet, smooth tissue: gel, gland, resin and crystal.
    Slick,
    /// The wet surface of an eye.
    Eye,
    /// A thin sheet of skin that light shines through: a bare wing, a fin or a frill.
    Membrane,
}

impl Cover {
    /// Every covering, in the order of their numbers.
    pub const ALL: [Cover; 8] = [
        Cover::Fur,
        Cover::Scales,
        Cover::Skin,
        Cover::Shell,
        Cover::Horn,
        Cover::Slick,
        Cover::Eye,
        Cover::Membrane,
    ];
}

/// Returns the tissue `part` of `species` is made of. An eye whose tissue the species does not have
/// takes its last one, so every species that has eyes shows them.
pub fn tissue<'a>(species: &'a Species, part: &Part) -> Option<&'a Tissue> {
    let own = species.tissues.get(usize::from(part.tissue));
    match part.kind {
        PartKind::Eye => own.or(species.tissues.last()),
        _ => own,
    }
}

/// Returns the tissue the two-tone patterns of `part` of `species` blend towards: its first tissue
/// that `part` is not made of.
pub fn accent<'a>(species: &'a Species, part: &Part) -> Option<&'a Tissue> {
    let last = species.tissues.len().saturating_sub(1);
    let own = match part.kind {
        PartKind::Eye => usize::from(part.tissue).min(last),
        _ => usize::from(part.tissue),
    };
    let mut others = species.tissues.iter().enumerate();
    others.find(|(index, _)| *index != own).map(|(_, t)| t)
}

/// Returns what covers a part of `species` made of `tissue`: soft tissue stays wet and glossy only in
/// water or on a land animal under [`SLICK_MASS`]; on a heavier one it is covered as its hide is, since a
/// big wet hide shines like a balloon. Crystal follows the same rule on a body that is not a crystal:
/// the largest animal of a planet is rebuilt on a skeleton and keeps the tissues of its old plan.
/// A body with no head and no tail, a slime or a radial animal, grows no fur: it is bare skin.
pub fn cover(species: &Species, tissue: &Tissue) -> Cover {
    let wet = species.role.habitat == Habitat::Water || species.history.mass < SLICK_MASS;
    let gem = species.plan == Plan::Crystalline;
    let grown = match tissue.kind {
        TissueKind::Bone => Cover::Horn,
        TissueKind::Shell => Cover::Shell,
        TissueKind::Fibre => Cover::Fur,
        TissueKind::Hide => hide(species),
        TissueKind::Crystal | TissueKind::Gel | TissueKind::Resin | TissueKind::Gland => {
            match wet || (gem && tissue.kind == TissueKind::Crystal) {
                true => Cover::Slick,
                false => hide(species),
            }
        }
    };
    match (grown, species.plan) {
        (Cover::Fur, Plan::Amorphous | Plan::Radial) => Cover::Skin,
        (cover, _) => cover,
    }
}

/// Returns what the hide of `species` grows: scales or smooth skin in water, down in the air, fur in
/// the cold, bare skin on the heaviest, scales in dry country, and a seeded pick elsewhere.
fn hide(species: &Species) -> Cover {
    let dice = Look::of(species).roll(0xC0A7);
    let cold = species.tolerance.cold < FROST;
    match species.role.habitat {
        Habitat::Water if dice < 0.6 => Cover::Scales,
        Habitat::Water => Cover::Skin,
        Habitat::Air => Cover::Fur,
        _ if cold => Cover::Fur,
        _ if species.history.mass > BARE_MASS => Cover::Skin,
        _ if species.tolerance.dry < ARID || dice < 0.35 => Cover::Scales,
        _ if dice < 0.85 => Cover::Fur,
        _ => Cover::Skin,
    }
}

/// The paint of one part: the coat genes of its species, where the part lies, its own colour and
/// its covering.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    /// The coat genes of the species.
    pub(super) genes: Genes,
    /// The part, as the paint reads it.
    bone: Bone,
    /// Number of the part in its body.
    index: u8,
    /// Linear RGB colour of the tissue of the part.
    own: [f32; 3],
    /// What covers the part.
    pub(super) cover: Cover,
    /// The up of the body in the frame of the part, at rest.
    pub(super) up: Vec3,
    /// True when a coat of fur grows its shells: false for a body drawn without them.
    pub(super) shells: bool,
}

impl Coat {
    /// Returns the coat of part `index` of the species of `look`, made of `tissue`.
    pub fn of(look: &Look, index: usize, tissue: &Tissue) -> Self {
        let body = &look.species.body;
        let bone = Bone::of(body, index);
        Self {
            genes: Genes::of(look),
            bone,
            index: index as u8,
            own: tissue.colour,
            cover: clad(look.species, &body.parts[index], tissue),
            up: bone.rest.1.inverse() * Vec3::Y,
            shells: true,
        }
    }

    /// Returns true when the coat is fur that grows its shells.
    pub fn furred(&self) -> bool {
        self.shells && self.cover == Cover::Fur
    }

    /// Returns the metres of one repeat of the detail of the coat on the species of `look`: fur
    /// reads a texture of clumps, wider than the detail of a bare hide.
    pub fn tile(&self, look: &Look) -> f32 {
        match self.furred() {
            true => FUR_TILE * look.tile,
            false => look.tile,
        }
    }

    /// Returns the colour of the coat at `p` in the frame of the part, where the surface faces
    /// `normal`: the paint of its body region at that place on the body at rest, so a pattern runs
    /// on across the joints.
    pub fn tone(&self, p: Vec3, normal: Vec3) -> [f32; 3] {
        let spot = self.bone.spot(self.index, p, normal);
        zone::colour(
            &self.genes,
            &self.bone,
            &spot,
            (self.own, self.cover),
            MEAN_AGE,
        )
    }
}
