//! The coat genes of a species: what its hide colour is, how its back, belly and points differ, which
//! one pattern flows over its whole body, what its one accent is and how worn it gets. They
//! follow from its physics and habits, with a seeded pick where nature leaves a choice.

use bevy::math::Vec3;

use super::super::Look;
use super::super::coat::{Cover, cover};
use super::super::math::ease;
use super::earth::{natural, vivid};
use super::family::band;
use super::motif::Motif;
use super::palette::{accent, mark};
use super::tune::{
    BOSS_WEAR, COUNTER, COUNTER_NIGHT, COUNTER_OPEN, COUNTER_PREY, COUNTER_RANGE, POINTS,
    POINTS_COLD, POINTS_SPAN, REVERSE_ODDS, REVERSED, SCARS_MOST,
};
use super::wear::{Streak, streaks};
use crate::life::body::FeatureKind;
use crate::life::{Activity, Guild, Habitat, Pattern, Reaction, Species, Tissue, TissueKind};

/// The coat of one species, the same on every part of its body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Genes {
    /// Linear RGB colour of its hide, the ground every hide region starts from: the colour of its
    /// hide tissue as an earth tone, in the band of hues of its planet.
    pub ground: [f32; 3],
    /// Colour of its pattern, of the stripe along its spine and of its mane.
    pub mark: [f32; 3],
    /// Its one accent, on a sail, a fan or a crest, and along the spine when it is defended: the
    /// warning colour of its venom, the accent of its planet, or its mark colour for none.
    pub accent: [f32; 3],
    /// How bold its colours may be, from 0 for the dullest earth tones to 1.
    pub vivid: f32,
    /// Hue in degrees at which the band of hide hues of its planet starts, and its own dice from 0
    /// to 1 for how dark or pale it is among the species of its planet.
    pub family: (f32, f32),
    /// Share of brightness its back loses and its belly gains; under 0 the belly is the dark side.
    pub counter: f32,
    /// Share of brightness its points lose: its face, its lower legs and its tail tip are the
    /// colour of its body, a little darker.
    pub points: f32,
    /// The one pattern over its whole body.
    pub motif: Motif,
    /// Its body length in metres, the scale of its scars and its mottle.
    pub length: f32,
    /// Metres of one repeat of its pattern.
    pub grain: f32,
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
        let hide = hide(species);
        let vivid = hide.map_or(0.0, |t| vivid(species, cover(species, t)));
        let family = (band(species.id.planet), look.roll(0x5AD3));
        let ground = natural(hide.map_or(GREY, |t| t.colour), vivid, Some(family));
        let strong = toxic.is_some() && (spiny || look.roll(0x2EB) < REVERSE_ODDS);
        let trunk = species.body.parts.first();
        let trunk = trunk.map_or((Vec3::ZERO, Vec3::ONE), |t| (t.socket, t.size));
        let length = species.body.length.max(0.05);
        let motif = motif(look, hide).sized(species.history.mass, length);
        let mark = mark(species, hide, ground);
        Self {
            ground,
            mark,
            accent: accent(look, toxic, (hide, mark)),
            vivid,
            family,
            counter: counter(species) * if strong { -REVERSED } else { 1.0 },
            points: points(look),
            motif,
            length,
            grain: motif.grain(length),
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

/// Returns the points of the species of `look`: faint on warm worlds, stronger on cold ones, the
/// pigment held where the body runs cool. Points are dark: a pale lower leg reads as a sock.
fn points(look: &Look) -> f32 {
    let (warm, cold) = POINTS_SPAN;
    let chill = ease((warm - look.species.tolerance.cold) / (warm - cold));
    POINTS + POINTS_COLD * chill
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
