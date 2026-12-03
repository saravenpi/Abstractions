//! The colours of a producer group: leaves from the pigment of the planet, flowers only for a pollinator,
//! fruit only for a seed carrier, and the turn of the year.

use super::light::{star, tinted, under};
use super::{Form, Kind, Stage};
use crate::life::{Life, Relation, Solvent, Species, Structure};

#[cfg(test)]
mod tests;

/// Linear RGB barks a group of water life without tissues draws from, round the dark brown of home: near
/// black, dark, red and grey browns, beech grey and birch silver. Sorted by value, each is at least 10
/// percent brighter than the one before, so two species of one forest read apart.
const BARKS: [[f32; 3]; 6] = [
    [0.035, 0.028, 0.022],
    [0.06, 0.035, 0.018],
    [0.1, 0.045, 0.025],
    [0.085, 0.06, 0.04],
    [0.13, 0.12, 0.1],
    [0.2, 0.19, 0.17],
];

/// Linear RGB the waxy skin of dry places pales leaves towards.
const BLOOM: [f32; 3] = [0.32, 0.36, 0.34];

/// Linear RGB petal colours a pollinated group draws from, bright enough to read against any leaf.
const PETALS: [[f32; 3]; 10] = [
    [0.85, 0.05, 0.25],
    [0.95, 0.7, 0.05],
    [0.4, 0.1, 0.9],
    [0.95, 0.95, 0.92],
    [0.95, 0.3, 0.02],
    [0.1, 0.55, 0.95],
    [0.92, 0.08, 0.72],
    [0.06, 0.86, 0.78],
    [0.98, 0.52, 0.36],
    [0.65, 0.22, 0.96],
];

/// Linear RGB fruit colours a group with a seed carrier draws from.
const FRUIT: [[f32; 3]; 7] = [
    [0.7, 0.03, 0.03],
    [0.9, 0.4, 0.02],
    [0.25, 0.02, 0.45],
    [0.9, 0.8, 0.1],
    [0.05, 0.72, 0.58],
    [0.85, 0.12, 0.52],
    [0.92, 0.88, 0.65],
];

/// The colours of a producer group at one stage of its year, linear RGB.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paint {
    /// Leaves, or none while a deciduous group stands bare.
    pub leaves: Option<[f32; 3]>,
    /// The red the sunlit leaves of a deciduous group turn to in autumn, first and most where the light is
    /// strongest, or none out of autumn.
    pub blush: Option<[f32; 3]>,
    /// Stems, trunks and bodies.
    pub stem: [f32; 3],
    /// Flowers, only where a pollinator lives and in its season.
    pub flowers: Option<[f32; 3]>,
    /// Fruit, only where a seed carrier lives and in its season.
    pub fruit: Option<[f32; 3]>,
}

/// Returns a well stirred copy of `x`, the finaliser of SplitMix64: `universe::hash` is private to the universe.
fn mix(x: u64) -> u64 {
    let x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

/// Returns the colour `a` moved a share `t` of the way to `b`.
fn lerp(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t)
}

/// Returns the leaf colour of a species of `form` and `kind` under a `pigment`: darker as needles, paler
/// under wax, shifted by the tint of the species, then set by the light of the star the pigment came from.
fn leaf(pigment: [f32; 3], form: &Form, kind: &Kind) -> [f32; 3] {
    let tone = if form.needles { 0.7 } else { 1.0 };
    let base = tinted(pigment.map(|c| c * tone), kind.tint);
    let waxed = if form.wax {
        lerp(base, BLOOM, 0.3)
    } else {
        base
    };
    under(waxed, star(pigment))
}

/// Returns the turned colours of a leaf of colour `c` in autumn: the gold of its carotenoids, which show in
/// every leaf once its chlorophyll fades, and the red of the anthocyanins a leaf in bright light makes.
fn autumn(c: [f32; 3]) -> ([f32; 3], [f32; 3]) {
    let peak = c[0].max(c[1]).max(c[2]);
    let gold = lerp(c, [peak * 1.2, peak * 0.5, c[2] * 0.3], 0.8);
    (gold, [peak * 1.1, peak * 0.14, c[2] * 0.2])
}

/// Returns the colour of `set` that `seed` picks, passing over those too close to `leaf` to read against it.
fn pick(seed: u64, leaf: [f32; 3], set: &[[f32; 3]]) -> [f32; 3] {
    let far = |c: &[f32; 3]| (0..3).map(|i| (c[i] - leaf[i]).abs()).sum::<f32>() > 0.4;
    let start = (seed % set.len() as u64) as usize;
    let turn = (0..set.len()).map(|k| set[(start + k) % set.len()]);
    turn.clone().find(far).unwrap_or(set[start])
}

/// Returns true when `relation` ties producer `plant` to an animal: pollination for `flowers`, or sowing.
fn tied(relation: &Relation, plant: u16, flowers: bool) -> bool {
    match *relation {
        Relation::Pollinates { plant: p, .. } => flowers && p == plant,
        Relation::Sows { plant: p, .. } => !flowers && p == plant,
        _ => false,
    }
}

/// Returns the stem colour of `species` under `life`'s chemistry: water and carbon keep a bark of
/// [`BARKS`] that `seed` picks, while alien solvents and silica or metal tissues shift the stalk tone.
fn stem(life: &Life, species: &Species, (tint, seed): (f32, u64)) -> [f32; 3] {
    let base = match species.tissues.first() {
        Some(t) => t.colour,
        None => match life.chemistry.solvent {
            Solvent::Water => BARKS[(seed >> 33) as usize % BARKS.len()],
            Solvent::Ammonia => [0.16, 0.18, 0.22],
            Solvent::Hydrocarbon => [0.09, 0.045, 0.025],
            Solvent::Silicate => [0.08, 0.065, 0.06],
        },
    };
    let shifted = match life.chemistry.structure {
        Structure::Carbon => base,
        Structure::Silica => lerp(base, [0.36, 0.38, 0.42], 0.35),
        Structure::Metal => lerp(base, [0.22, 0.24, 0.28], 0.35),
    };
    tinted(shifted, tint * 0.5)
}

/// Returns the colours of species `kind` of producer `species` of `life`, of `form`, at `stage` of its year.
pub fn paint(life: &Life, species: &Species, (form, kind): (&Form, &Kind), stage: Stage) -> Paint {
    let index = species.id.index;
    let seed = mix(species.id.planet ^ u64::from(index).wrapping_mul(0x9E37_79B9_7F4A_7C15));
    let seed = seed ^ u64::from(kind.rank).wrapping_mul(0xA24B_AED4_963E_E407);
    let has = |flowers: bool| life.relations.iter().any(|r| tied(r, index, flowers));
    let green = leaf(life.chemistry.pigment, form, kind);
    let (leaves, blush) = match stage {
        Stage::Dormant if form.deciduous => (None, None),
        Stage::Fruit if form.deciduous => {
            let (gold, red) = autumn(green);
            (Some(gold), Some(red))
        }
        _ => (Some(green), None),
    };
    let bloom = matches!(stage, Stage::Ever | Stage::Bloom) && has(true);
    let ripe = matches!(stage, Stage::Ever | Stage::Fruit) && has(false);
    Paint {
        leaves,
        blush,
        stem: stem(life, species, (kind.tint, seed)),
        flowers: bloom.then(|| pick(seed, green, &PETALS)),
        fruit: ripe.then(|| pick(seed >> 17, green, &FRUIT)),
    }
}
