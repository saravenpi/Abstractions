//! The brood of a planet: the colour and the size of each habit of its small life, taken from its
//! own small animals, so a world's swarms wear the shells and glows its generator gave it.

use bevy::prelude::*;

use super::habit::Habit;
use crate::life::{Guild, Life, Plan, Species};
use crate::universe::hash::{Rng, child};

/// Salt of the picks of the brood, apart from the other uses of the planet seed.
const SALT: u64 = 0xB800D;

/// Body length in metres of a small animal whose brood is drawn at the size of its habit.
const PLAIN: f32 = 0.05;

/// How one habit of small life looks on a planet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Look {
    /// Linear RGB colour.
    pub colour: [f32; 3],
    /// Factor on the size of the habit, unitless.
    pub scale: f32,
}

impl Default for Look {
    /// A dark grey speck of the plain size.
    fn default() -> Self {
        Self {
            colour: [0.15; 3],
            scale: 1.0,
        }
    }
}

/// The looks of the small life of the planet last read, one per habit in the order of
/// [`Habit::ALL`].
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Brood {
    /// Seed of the planet the looks are of, 0 before any.
    pub seed: u64,
    /// One look per habit.
    pub looks: [Look; 7],
}

/// Returns true for an animal of the small kind the brood is taken from: a shell, a swarm, or any
/// body under 50 grams.
fn small(s: &Species) -> bool {
    let shelled = matches!(s.plan, Plan::Segmented | Plan::Colonial);
    s.role.guild != Guild::Producer && (shelled || s.history.mass < 0.05)
}

/// Returns the species of `life` the look of `habit` is taken from, picked by the planet `seed`:
/// one of its small animals, or any animal where none is small.
fn source(life: &Life, seed: u64, habit: Habit) -> Option<&Species> {
    let animals = || {
        life.species
            .iter()
            .filter(|s| s.role.guild != Guild::Producer)
    };
    let smalls = animals().filter(|s| small(s)).count();
    let pool = if smalls > 0 {
        smalls
    } else {
        animals().count()
    };
    let at = Rng::new(child(seed ^ SALT, habit as u64)).below(pool.max(1) as u32) as usize;
    match smalls > 0 {
        true => animals().filter(|s| small(s)).nth(at),
        false => animals().nth(at),
    }
}

/// Returns `rgb` scaled by `gain`, each channel kept under 1.
fn shade(rgb: [f32; 3], gain: f32) -> [f32; 3] {
    rgb.map(|c| (c * gain).clamp(0.0, 1.0))
}

/// Returns the look of `habit` from species `s` of `life`: flutterers wear its brightest tissue,
/// pollinators its accent, glows the glow of the planet, and the rest its main tissue, darkened.
fn look(life: &Life, s: &Species, habit: Habit) -> Look {
    let luma = |c: &[f32; 3]| 0.2 * c[0] + 0.7 * c[1] + 0.1 * c[2];
    let tissues = s.tissues.iter().map(|t| t.colour);
    let main = s.tissues.first().map_or([0.2; 3], |t| t.colour);
    let colour = match habit {
        Habit::Flutter => {
            let bright = tissues
                .max_by(|a, b| luma(a).total_cmp(&luma(b)))
                .unwrap_or(main);
            shade(bright, 0.9 / bright.into_iter().fold(0.1, f32::max))
        }
        Habit::Hover => s.tissues.last().map_or(main, |t| shade(t.colour, 1.2)),
        Habit::Glow => life.chemistry.glow,
        Habit::Cloud | Habit::Crawl | Habit::Skate => shade(main, 0.5),
        Habit::Carrion => shade(main, 0.35),
    };
    Look {
        colour,
        scale: (s.body.length / PLAIN).sqrt().clamp(0.7, 1.6),
    }
}

/// Returns the looks of the small life of `life` on the planet of `seed`, one per habit.
pub fn brood(life: &Life, seed: u64) -> [Look; 7] {
    Habit::ALL
        .map(|habit| source(life, seed, habit).map_or(Look::default(), |s| look(life, s, habit)))
}
