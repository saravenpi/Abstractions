//! The hint under a missing ingredient, written for the planet underfoot. A stone says whether
//! it lies on the rocks here or from how deep its veins run here, and then the pick key does it, or
//! that it is not on this world and where it lies. A seam is told as veins to dig for, never as a
//! depth under the spot: most digs strike no vein. Of a choice of stones, the one easiest to get
//! here is named. An ingredient that is itself made names the recipe that makes it, which the
//! workshop links to.

use super::catalog::{Blueprint, BlueprintOutput, IngredientNeed, catalog, missing_hint};
use crate::craft::matter::{ChargeKind, Mineral, Stuff};
use crate::craft::pack::called;
use crate::universe::PlanetRecord;
use crate::world::rocks::Lode;

/// The hint of one missing ingredient.
#[derive(Debug, Clone, PartialEq)]
pub struct Hint {
    /// The words.
    pub words: String,
    /// True when the words end on the action of the pick key, which is shown beside them.
    pub pick: bool,
    /// The recipe that makes the ingredient, when it is made.
    pub maker: Option<&'static Blueprint>,
}

/// Returns where `stone` is found on the world of `record`, and whether the pick key does it.
fn stone_here(stone: Mineral, record: &PlanetRecord) -> (String, bool) {
    match stone.lode(record) {
        Lode::Rocks => ("Break it off the rocks here: aim at one and".into(), true),
        Lode::Seam(down) => (
            format!(
                "In veins from {down:.1} m down: dig to a coloured band the prompt names, with"
            ),
            true,
        ),
        Lode::Away => (format!("Not on this world. {}", stone.where_found()), false),
    }
}

/// Returns the stone of `allowed` easiest to get on the world of `record`: the first that lies
/// on its rocks, else the one of the shallowest seam, else nothing.
fn easiest(allowed: &[Mineral], record: &PlanetRecord) -> Option<Mineral> {
    let rocks = allowed.iter().find(|m| m.lode(record) == Lode::Rocks);
    let depth = |m: &&Mineral| match m.lode(record) {
        Lode::Seam(down) => Some(down),
        _ => None,
    };
    let seams = allowed.iter().filter(|m| depth(m).is_some());
    let shallow = seams.min_by(|a, b| {
        depth(a)
            .partial_cmp(&depth(b))
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    rocks.or(shallow).copied()
}

/// Returns the recipe that makes the stuff `need` asks for, or nothing for what is gathered.
pub fn maker(need: &IngredientNeed) -> Option<&'static Blueprint> {
    let makes = |bp: &&Blueprint| match (need, bp.output) {
        (IngredientNeed::Exact(Stuff::Bullet(_)), BlueprintOutput::ChosenBullet(_)) => true,
        (IngredientNeed::AnyCharge, BlueprintOutput::Stack { stuff, .. }) => {
            stuff == Stuff::Charge(ChargeKind::SparkPowder)
        }
        (IngredientNeed::Exact(wanted), BlueprintOutput::Stack { stuff, .. }) => *wanted == stuff,
        _ => false,
    };
    catalog().iter().find(makes)
}

/// Returns the hint of a stone of `allowed`, found as `fallback` says when none lies here.
fn any_stone(allowed: &[Mineral], fallback: &str, record: &PlanetRecord) -> (String, bool) {
    match easiest(allowed, record) {
        Some(stone) => {
            let (words, pick) = stone_here(stone, record);
            (
                format!(
                    "{}: {}",
                    called(&Stuff::Mineral(stone)),
                    words.to_lowercase()
                ),
                pick,
            )
        }
        None => (
            format!("None of these lie on this world. {fallback}"),
            false,
        ),
    }
}

/// Returns the hint of `need` on the world of `record`, with the ore `chosen`: written for this
/// world when it is known, as before when it is not, and naming the recipe that makes it when
/// it is made.
pub fn hint(need: &IngredientNeed, chosen: Mineral, record: Option<&PlanetRecord>) -> Hint {
    if let Some(bp) = maker(need) {
        let words = format!("Made by a recipe: {}", bp.name);
        return Hint {
            words,
            pick: false,
            maker: Some(bp),
        };
    }
    let here = record.and_then(|record| match *need {
        IngredientNeed::Exact(Stuff::Mineral(stone)) => Some(stone_here(stone, record)),
        IngredientNeed::ChosenMineral => Some(stone_here(chosen, record)),
        IngredientNeed::AnyMineral { allowed, hint, .. } => Some(any_stone(allowed, hint, record)),
        _ => None,
    });
    let (words, pick) = here.unwrap_or_else(|| (missing_hint(need, chosen), false));
    Hint {
        words,
        pick,
        maker: None,
    }
}
