//! The mass a recipe takes and the share of it the work loses: sawdust, the gas of the kiln, slag
//! and swarf. What a recipe makes never weighs more than what it takes; for what it makes from
//! its inputs alone, see [`super::made`], it weighs what it takes less that waste.

use super::catalog::{Blueprint, BlueprintOutput, Ingredient, IngredientNeed};
use super::tune::{CAST, CHAR, FORGE, JOIN, MACHINE, MILL, SAW, SEW};
use crate::craft::matter::{ChargeKind, Class, Mineral, Stuff, UNIT_VOLUME, WoodKind};

/// Returns the share of the mass of its inputs the work of `bp` loses.
pub fn waste(bp: &Blueprint) -> f32 {
    match bp.output {
        BlueprintOutput::Stack { stuff, .. } => match stuff {
            Stuff::Wood(WoodKind::Charcoal) => CHAR,
            Stuff::Wood(_) => SAW,
            Stuff::Charge(_) => MILL,
            Stuff::Placeable(_) => JOIN,
            Stuff::Backpack(_) => SEW,
            Stuff::Fitting(_) => MACHINE,
            _ => CAST,
        },
        BlueprintOutput::ChosenBullet(_) => CAST,
        BlueprintOutput::Firearm(_) | BlueprintOutput::Melee(_) | BlueprintOutput::Armor { .. } => {
            FORGE
        }
    }
}

/// Returns the mass in kilograms of one unit of the lightest part of `classes`.
fn lightest(classes: &[Class]) -> f32 {
    let unit = |class: &Class| class.anchor().density * UNIT_VOLUME;
    classes.iter().map(unit).fold(f32::INFINITY, f32::min)
}

/// Returns the mass in kilograms of one unit of `need` with the ore `chosen`, each stuff weighing
/// what `unit` says: the chosen ore where it is allowed, else the lightest allowed one, and the
/// lighter powder.
fn each(need: &IngredientNeed, chosen: Mineral, unit: &dyn Fn(&Stuff) -> f32) -> f32 {
    let ore = |mineral: Mineral| unit(&Stuff::Mineral(mineral));
    match *need {
        IngredientNeed::Exact(stuff) => unit(&stuff),
        IngredientNeed::ChosenMineral => ore(chosen),
        IngredientNeed::AnyMineral { allowed, .. } if allowed.contains(&chosen) => ore(chosen),
        IngredientNeed::AnyMineral { allowed, .. } => allowed
            .iter()
            .map(|m| ore(*m))
            .fold(f32::INFINITY, f32::min),
        IngredientNeed::AnyCharge => {
            let powder = |kind| unit(&Stuff::Charge(kind));
            powder(ChargeKind::SparkPowder).min(powder(ChargeKind::BrimstonePowder))
        }
        IngredientNeed::AnyHide => lightest(&[Class::Hide]),
        IngredientNeed::AnyPart { classes, .. } => lightest(classes),
    }
}

/// Returns the mass in kilograms one batch of `bp` takes with the ore `chosen`, each stuff
/// weighing what `unit` says.
pub(super) fn taken(bp: &Blueprint, chosen: Mineral, unit: &dyn Fn(&Stuff) -> f32) -> f32 {
    let row = |input: &Ingredient| f32::from(input.count) * each(&input.need, chosen, unit);
    bp.inputs.iter().map(row).sum()
}

/// Returns the mass in kilograms one batch of `bp` takes with the ore `chosen`.
pub fn taken_mass(bp: &Blueprint, chosen: Mineral) -> f32 {
    taken(bp, chosen, &Stuff::unit_mass)
}
