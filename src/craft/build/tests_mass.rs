//! Mass is kept in every recipe: what a batch takes weighs at least what it makes, with every ore
//! it may be made of, and the share it loses to waste lies between 0 and 1. A thing made from its
//! inputs alone weighs what they weigh less that waste.

use super::catalog::{Blueprint, BlueprintOutput, IngredientNeed, catalog};
use super::catalog_ore::material_input;
use super::{armor_mass, gun_mass, taken_mass, waste};
use crate::craft::arms::make;
use crate::craft::matter::{Mineral, PlaceableKind, Stuff, WoodKind};
use crate::craft::pack::Pack;

/// Returns the ores `bp` may be made of: those its material input allows, every ore for bullets,
/// and basalt alone, which stands for none, when no ore is chosen.
fn ores(bp: &Blueprint) -> Vec<Mineral> {
    let need = material_input(bp).and_then(|at| bp.inputs.get(at));
    match (need.map(|input| input.need), bp.output) {
        (Some(IngredientNeed::AnyMineral { allowed, .. }), _) => allowed.to_vec(),
        (_, BlueprintOutput::ChosenBullet(_)) => Mineral::ALL.to_vec(),
        _ => vec![Mineral::Basalt],
    }
}

/// Returns the mass in kilograms one batch of `bp` makes with the ore `chosen`.
fn product(bp: &Blueprint, chosen: Mineral) -> f32 {
    let many = |count: u16, stuff: Stuff| f32::from(count) * stuff.unit_mass();
    match bp.output {
        BlueprintOutput::Stack { stuff, count } => many(count, stuff),
        BlueprintOutput::ChosenBullet(count) => many(count, Stuff::Bullet(chosen)),
        BlueprintOutput::Firearm(kind) => gun_mass(kind, chosen).unwrap_or(f32::INFINITY),
        BlueprintOutput::Armor { slot, shielded } => {
            armor_mass(slot, shielded, chosen).unwrap_or(f32::INFINITY)
        }
        BlueprintOutput::Melee(figure) => {
            let mut pack = Pack::default();
            let made = make(&mut pack, figure, chosen, 1);
            made.map_or(f32::INFINITY, |()| {
                pack.items.iter().map(|i| i.mass()).sum()
            })
        }
    }
}

/// Every recipe takes at least the mass it makes, with each ore it may be made of.
#[test]
fn every_recipe_takes_at_least_what_it_makes() {
    for bp in catalog() {
        assert!((0.0..1.0).contains(&waste(bp)), "{}", bp.id);
        for chosen in ores(bp) {
            let (took, made) = (taken_mass(bp, chosen), product(bp, chosen));
            let id = bp.id;
            assert!(
                took >= made * 0.999,
                "{id} {chosen:?}: {took} kg in, {made} kg out"
            );
        }
    }
}

/// A plank is half its share of a log, a chest its planks and copper less a tenth, and a 1.2 t
/// cargo bay takes more than 1.2 t of ore.
#[test]
fn made_things_weigh_what_they_take_less_the_waste() {
    let log = Stuff::Wood(WoodKind::Log).unit_mass();
    let plank = Stuff::Wood(WoodKind::Plank).unit_mass();
    assert!((plank - log * 0.5 / 4.0).abs() < 1e-6, "{log} {plank}");
    let copper = Stuff::Mineral(Mineral::Copper).unit_mass();
    let chest = Stuff::Placeable(PlaceableKind::Chest).unit_mass();
    assert!(
        (chest - (8.0 * plank + 2.0 * copper) * 0.9).abs() < 1e-5,
        "{chest}"
    );
    let bay = catalog()
        .iter()
        .find(|bp| bp.id == "fit_cargo_bay")
        .unwrap();
    assert!(taken_mass(bay, Mineral::Basalt) * 0.9 >= 1_200.0);
}
