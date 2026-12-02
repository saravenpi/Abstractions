//! The coat of a part: which covering its tissue grows, fur, scales, bare skin, shell or horn, and the
//! colour of every point of it, with the pattern of the tissue drawn smoothly across the body.

use std::f32::consts::PI;

use bevy::math::Vec3;

use super::Look;
use super::math::{ease, mix, noise, shade};
use crate::life::body::{Part, PartKind};
use crate::life::{Habitat, Pattern, Species, Tissue, TissueKind};

/// Coldest temperature in kelvin a species stands under which its hide grows fur.
const FROST: f32 = 268.0;

/// Mass in kilograms over which a land animal of a mild world has bare, thick skin.
const BARE_MASS: f32 = 900.0;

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
}

impl Cover {
    /// Every covering, in the order of their numbers.
    pub const ALL: [Cover; 7] = [
        Cover::Fur,
        Cover::Scales,
        Cover::Skin,
        Cover::Shell,
        Cover::Horn,
        Cover::Slick,
        Cover::Eye,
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

/// Returns what covers a part of `species` made of `tissue`.
pub fn cover(species: &Species, tissue: &Tissue) -> Cover {
    match tissue.kind {
        TissueKind::Bone => Cover::Horn,
        TissueKind::Shell => Cover::Shell,
        TissueKind::Fibre => Cover::Fur,
        TissueKind::Hide => hide(species),
        TissueKind::Gel | TissueKind::Crystal | TissueKind::Resin | TissueKind::Gland => {
            Cover::Slick
        }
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

/// The colours of one part: its tissue, the tone its pattern blends to, and the tone of its belly.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Coat {
    /// Linear RGB colour of the tissue.
    colour: [f32; 3],
    /// Colour of its stripes, bands or spots.
    mark: [f32; 3],
    /// Colour of the underside of a countershaded body.
    belly: [f32; 3],
    /// Pattern of the tissue.
    pattern: Pattern,
    /// Largest extent of the part in metres, the scale of the pattern.
    extent: f32,
    /// Seed of the pattern.
    seed: u64,
}

impl Coat {
    /// Returns the coat of `part` made of `tissue`.
    pub fn of(look: &Look, part: &Part, tissue: &Tissue) -> Self {
        let other = accent(look.species, part).map(|a| a.colour);
        let blend = |darken: f32, share: f32| match other {
            Some(other) => mix(tissue.colour, other, share),
            None => shade(tissue.colour, darken),
        };
        let darken = match tissue.pattern {
            Pattern::Stripes => 0.68,
            Pattern::Bands => 0.72,
            _ => 0.54,
        };
        Self {
            colour: tissue.colour,
            mark: blend(darken, 0.85),
            belly: blend(1.18, 0.65),
            pattern: tissue.pattern,
            extent: part.size.max_element().max(1e-3),
            seed: look.seed,
        }
    }

    /// Returns the colour of the coat at `p` in the frame of the part, where the surface faces
    /// `normal`. The two sides of a body are painted alike.
    pub fn tone(&self, p: Vec3, normal: Vec3) -> [f32; 3] {
        let q = Vec3::new(p.x.abs(), p.y, p.z) / self.extent;
        let wave = |x: f32| ease((0.2 - 0.5 * (PI * x).sin()) / 0.4);
        let wobble = 0.4 * (noise(self.seed, q * 5.0) - 0.5);
        let spot = noise(self.seed ^ 0x5207, q * 9.0);
        let base = match self.pattern {
            Pattern::Plain => self.colour,
            Pattern::Stripes => mix(self.colour, self.mark, wave((q.y + q.z) / 0.28 + wobble)),
            Pattern::Bands => mix(self.colour, self.mark, wave(q.x / 0.16 + wobble)),
            Pattern::Spots => mix(self.colour, self.mark, ease((spot - 0.6) / 0.08)),
            Pattern::Countershade => {
                let back = shade(self.colour, 0.74);
                mix(self.belly, back, ease((normal.y + 0.35) / 0.7))
            }
        };
        let mottle = 0.94 + 0.12 * noise(self.seed ^ 0x51DE, q * 14.0);
        shade(base, mottle * (0.97 + 0.05 * normal.y))
    }
}
