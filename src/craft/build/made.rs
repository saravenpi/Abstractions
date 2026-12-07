//! The mass of what the workshop makes, from what it takes: a plank weighs its share of the log
//! less the sawdust, a chest its planks and copper less the offcuts, a bullet its ore and powder
//! less the sprue, a gun or a plate of armour its ore less the slag. No made thing has a mass of
//! its own: each follows its recipe, so it never weighs more than went into it.
//!
//! What is found and not made weighs what nature gives: a unit of loose matter is
//! [`UNIT_VOLUME`] of its material, a log as chopped, and a fitting of the ship what its spec says.

use std::sync::LazyLock;

use super::catalog::{BlueprintOutput, catalog, output_material};
use super::conserve::{taken, waste};
use crate::craft::armor::ArmorSlot;
use crate::craft::gun::GunKind;
use crate::craft::matter::{Mineral, Stuff, UNIT_VOLUME, WoodKind};

/// The mass in kilograms of one unit of every stuff made from its inputs alone, in the order of
/// the catalogue, which makes the inputs of a recipe before the recipe.
static MADE: LazyLock<Vec<(Stuff, f32)>> = LazyLock::new(table);

/// Returns true when `stuff` is made from its recipe and weighs what that takes less its waste.
fn derived(stuff: &Stuff) -> bool {
    matches!(
        stuff,
        Stuff::Wood(WoodKind::Plank | WoodKind::Stick | WoodKind::Charcoal)
            | Stuff::Charge(_)
            | Stuff::Placeable(_)
            | Stuff::Backpack(_)
            | Stuff::Bullet(_)
    )
}

/// Returns the mass in kilograms of one unit of `stuff` as found, never through [`MADE`]: a unit
/// of something made that no recipe makes is [`UNIT_VOLUME`] of its material.
fn raw(stuff: &Stuff) -> f32 {
    match stuff {
        Stuff::Mineral(_)
        | Stuff::Tissue { .. }
        | Stuff::Glowcap
        | Stuff::Fitting(_)
        | Stuff::Wood(WoodKind::Log) => stuff.unit_mass(),
        _ => output_material(stuff).density * UNIT_VOLUME,
    }
}

/// Returns the mass of one unit of `stuff` as `made` holds it, else as found.
fn known(made: &[(Stuff, f32)], stuff: &Stuff) -> f32 {
    let found = made.iter().find(|(kind, _)| kind == stuff);
    found.map_or_else(|| raw(stuff), |(_, mass)| *mass)
}

/// Builds [`MADE`]: each recipe of a stuff made from its inputs alone, in the order of the
/// catalogue, and the bullets of every ore.
fn table() -> Vec<(Stuff, f32)> {
    let mut made: Vec<(Stuff, f32)> = Vec::new();
    for bp in catalog() {
        let unit = |stuff: &Stuff| known(&made, stuff);
        let batch = |chosen| taken(bp, chosen, &unit) * (1.0 - waste(bp));
        let new: Vec<(Stuff, f32)> = match bp.output {
            BlueprintOutput::Stack { stuff, count } if derived(&stuff) => {
                vec![(stuff, batch(Mineral::Basalt) / f32::from(count.max(1)))]
            }
            BlueprintOutput::ChosenBullet(count) => Mineral::ALL
                .iter()
                .map(|m| (Stuff::Bullet(*m), batch(*m) / f32::from(count.max(1))))
                .collect(),
            _ => Vec::new(),
        };
        made.extend(new);
    }
    made
}

/// Returns the mass in kilograms of one unit of `stuff`, made from its recipe.
pub fn made_mass(stuff: &Stuff) -> f32 {
    known(&MADE, stuff)
}

/// Returns the mass in kilograms of what the recipe that makes `output` makes with the ore
/// `chosen`: what it takes less its waste.
fn forged(output: BlueprintOutput, chosen: Mineral) -> Option<f32> {
    let bp = catalog().iter().find(|bp| bp.output == output)?;
    Some(taken(bp, chosen, &Stuff::unit_mass) * (1.0 - waste(bp)))
}

/// Returns the mass in kilograms of a gun of `kind` whose barrel is `barrel`.
pub fn gun_mass(kind: GunKind, barrel: Mineral) -> Option<f32> {
    forged(BlueprintOutput::Firearm(kind), barrel)
}

/// Returns the mass in kilograms of a piece of armour for `slot` plated with `mineral`, shielded
/// or not.
pub fn armor_mass(slot: ArmorSlot, shielded: bool, mineral: Mineral) -> Option<f32> {
    forged(BlueprintOutput::Armor { slot, shielded }, mineral)
}
