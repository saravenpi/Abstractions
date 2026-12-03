//! The coat genes of a species: what its hide colour is, how its back, belly and points differ, which
//! one pattern flows over its whole body, what colour warns on its weapons and how worn it gets. They
//! follow from its physics and habits, with a seeded pick where nature leaves a choice.

use bevy::math::Vec3;

use super::super::Look;
use super::super::coat::{Cover, cover};
use super::super::math::{at_luma, ease, luma};
use super::motif::Motif;
use super::tune::{
    BOSS_WEAR, COUNTER, COUNTER_NIGHT, COUNTER_OPEN, COUNTER_PREY, COUNTER_RANGE, DARK_GROUND,
    MARK_DARK, MARK_PALE, PALE_POINTS, POINTS, POINTS_COLD, POINTS_SPAN, REVERSE_ODDS, REVERSED,
    SCARS_MOST, WARNINGS,
};
use super::wear::{Streak, streaks};
use crate::life::body::FeatureKind;
use crate::life::{Activity, Guild, Habitat, Pattern, Reaction, Species, Tissue, TissueKind};

/// The coat of one species, the same on every part of its body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genes {
    /// Linear RGB colour of its hide, the ground every hide region starts from.
    pub ground: [f32; 3],
    /// Colour of its pattern and of its crest.
    pub mark: [f32; 3],
    /// Warning colour of its weapons and crest when it is defended.
    pub warn: [f32; 3],
    /// Share of brightness its back loses and its belly gains; under 0 the belly is the dark side.
    pub counter: f32,
    /// Share of brightness its points lose; under 0 they are paler instead.
    pub points: f32,
    /// The one pattern over its whole body.
    pub motif: Motif,
    /// Its body length in metres, the scale of its pattern and its scars.
    pub length: f32,
    /// True when venom, acid, charge or spines defend it.
    pub defended: bool,
    /// How scarred it gets, against a fighter of mean age.
    pub wear: f32,
    /// Seed of its pattern and its scars.
    pub seed: u64,
    /// Every scar it can carry, laid over its trunk; an animal shows the first ones, more with age.
    pub scars: [Streak; SCARS_MOST],
}

impl Genes {
    /// Returns the coat genes of the species of `look`.
    pub fn of(look: &Look) -> Self {
        let species = look.species;
        let (toxic, spiny) = defence(species);
        let ground = hide(species);
        let colour = ground.map_or(GREY, |t| t.colour);
        let strong = toxic.is_some() && (spiny || look.roll(0x2EB) < REVERSE_ODDS);
        let spare = WARNINGS[(look.roll(0x3A2) * 4.0) as usize % 4];
        let trunk = species.body.parts.first();
        let trunk = trunk.map_or((Vec3::ZERO, Vec3::ONE), |t| (t.socket, t.size));
        let length = species.body.length.max(0.05);
        Self {
            ground: colour,
            mark: mark(species, ground, colour),
            warn: toxic.map_or(spare, |t| t.colour),
            counter: counter(species) * if strong { -REVERSED } else { 1.0 },
            points: points(look),
            motif: motif(look, ground),
            length,
            defended: toxic.is_some() || spiny,
            wear: wear(species),
            seed: look.seed,
            scars: streaks(look.seed, trunk, length),
        }
    }
}

/// Returns what defends `species`: its first toxic tissue, and whether it carries spines.
fn defence(species: &Species) -> (Option<&Tissue>, bool) {
    let toxic = species
        .tissues
        .iter()
        .find(|t| t.reaction != Reaction::Inert);
    let spiny = species
        .body
        .features
        .iter()
        .any(|f| f.kind == FeatureKind::Spike);
    (toxic, spiny)
}

/// Hide colour of a species with no tissue, linear RGB.
const GREY: [f32; 3] = [0.5; 3];

/// Returns the tissue whose colour is the hide of `species`: its first hide or fibre, or its main one.
fn hide(species: &Species) -> Option<&Tissue> {
    let skin = |t: &&Tissue| matches!(t.kind, TissueKind::Hide | TissueKind::Fibre);
    species
        .tissues
        .iter()
        .find(skin)
        .or(species.tissues.first())
}

/// Returns the colour of the marks of `species` on the `colour` of its hide tissue `ground`: the hue
/// of its first other tissue, dark on a pale ground and pale on a dark one, so a pattern always reads.
fn mark(species: &Species, ground: Option<&Tissue>, colour: [f32; 3]) -> [f32; 3] {
    let other = species
        .tissues
        .iter()
        .find(|t| ground.is_none_or(|g| !std::ptr::eq(*t, g)));
    let hue = other.map_or(colour, |t| t.colour);
    let base = luma(colour);
    match base.powf(1.0 / 2.2) < DARK_GROUND {
        true => at_luma(hue, base + (1.0 - base) * MARK_PALE),
        false => at_luma(hue, base * MARK_DARK),
    }
}

/// Returns the countershading of `species`: stronger on prey of open ground, swimmers and flyers,
/// weaker by night.
fn counter(species: &Species) -> f32 {
    let role = &species.role;
    let prey = matches!(
        role.guild,
        Guild::Grazer | Guild::Browser | Guild::Frugivore | Guild::Granivore | Guild::Nectar
    );
    let open = matches!(role.habitat, Habitat::Water | Habitat::Air);
    let ground = matches!(role.habitat, Habitat::Ground | Habitat::Shore);
    let night = role.activity == Activity::Night;
    let k = COUNTER
        + COUNTER_PREY * f32::from(u8::from(prey && ground))
        + COUNTER_OPEN * f32::from(u8::from(open))
        - COUNTER_NIGHT * f32::from(u8::from(night));
    k.clamp(COUNTER_RANGE.0, COUNTER_RANGE.1)
}

/// Returns the points of the species of `look`: faint on warm worlds, strong on cold ones, the pigment
/// held only where the body runs cool; pale on some species.
fn points(look: &Look) -> f32 {
    let (warm, cold) = POINTS_SPAN;
    let chill = ease((warm - look.species.tolerance.cold) / (warm - cold));
    let k = POINTS + POINTS_COLD * chill;
    match look.roll(0x9017) < PALE_POINTS {
        true => -k,
        false => k,
    }
}

/// Returns the one pattern of the species of `look`, from the pattern of its hide tissue `ground` and
/// its covering.
fn motif(look: &Look, ground: Option<&Tissue>) -> Motif {
    let Some(ground) = ground else {
        return Motif::Plain;
    };
    match (ground.pattern, cover(look.species, ground)) {
        (Pattern::Stripes, _) => Motif::Stripes,
        (Pattern::Bands, _) => Motif::Bands,
        (Pattern::Spots, Cover::Fur) if look.roll(0x2053) < 0.5 => Motif::Rosettes,
        (Pattern::Spots, _) => Motif::Spots,
        (_, Cover::Scales) => Motif::Saddles,
        (_, Cover::Skin) => Motif::Blotches,
        _ => Motif::Plain,
    }
}

/// Returns how scarred `species` gets at mean age: fighters most, the largest animal twice as much.
fn wear(species: &Species) -> f32 {
    let base = match species.role.guild {
        Guild::Hunter | Guild::Ambusher => 1.0,
        Guild::Scavenger => 0.8,
        _ => 0.5,
    };
    base * if species.boss { BOSS_WEAR } else { 1.0 }
}
