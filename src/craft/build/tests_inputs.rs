//! Tests of the inputs of the workshop recipes: an input that allows several minerals sets what the
//! item is made of, or is a fungible source of a powder; every mineral has a use; and the workshop
//! makes the item its preview shows.

use super::catalog::{Blueprint, BlueprintOutput, IngredientNeed, catalog, output_material};
use super::catalog_craft::craft_blueprint;
use super::catalog_ore::{made_of, material_input};
use crate::craft::arms::HEADS;
use crate::craft::gun::{Ammo, LOADS};
use crate::craft::matter::{ChargeKind, Mineral, Stuff};
use crate::craft::pack::Pack;

/// Returns the minerals `need` takes: the one it asks for, or every one it allows.
fn minerals(need: &IngredientNeed) -> Vec<Mineral> {
    match *need {
        IngredientNeed::Exact(Stuff::Mineral(mineral)) => vec![mineral],
        IngredientNeed::AnyMineral { allowed, .. } => allowed.to_vec(),
        _ => Vec::new(),
    }
}

/// Returns a pack that holds every input of `bp`, with `ores` for each any-mineral input, or
/// nothing for a recipe that takes a part of an animal.
fn stocked(bp: &Blueprint, ores: &[Mineral]) -> Option<Pack> {
    let mut pack = Pack::default();
    let mut add = |stuff: Stuff, count: u16| {
        pack.add_stack(stuff, output_material(&stuff), count);
    };
    for input in bp.inputs {
        match input.need {
            IngredientNeed::Exact(stuff) => add(stuff, input.count),
            IngredientNeed::AnyMineral { .. } => {
                ores.iter()
                    .for_each(|ore| add(Stuff::Mineral(*ore), input.count));
            }
            IngredientNeed::AnyCharge => add(Stuff::Charge(ChargeKind::SparkPowder), input.count),
            _ => return None,
        }
    }
    Some(pack)
}

/// Returns the mineral of the last item of `bp` made into `pack`: the plate of an armor piece, the
/// barrel of a gun, the head of a hand weapon or a pickaxe.
fn made(bp: &Blueprint, pack: &Pack) -> Option<Mineral> {
    match bp.output {
        BlueprintOutput::Armor { .. } => pack.armors.last().map(|armor| armor.mineral),
        BlueprintOutput::Firearm(_) => pack.guns.last().map(|gun| gun.barrel),
        BlueprintOutput::Melee(_) => {
            let head = pack.items.last()?.build()?.head.material;
            Mineral::ALL.into_iter().find(|m| m.material() == head)
        }
        _ => None,
    }
}

/// An input that allows several minerals is the one the item is made of, or the source of a powder,
/// where any of them gives the same powder: no input is spent for nothing.
#[test]
fn every_choice_of_mineral_shapes_the_item() {
    for bp in catalog() {
        let powder = matches!(
            bp.output,
            BlueprintOutput::Stack {
                stuff: Stuff::Charge(_),
                ..
            }
        );
        for (at, input) in bp.inputs.iter().enumerate() {
            let choice = minerals(&input.need).len() > 1;
            assert!(
                !choice || powder || material_input(bp) == Some(at),
                "{} input {at}",
                bp.id
            );
        }
    }
}

/// Every mineral of the ground goes into a recipe, a weapon head, a cell or the core of a special
/// round. Ice goes into nothing but the slug of a mineral bullet, which takes any stone. The
/// minerals of asteroids wait for the recipes of the ship's hold and are left out.
#[test]
fn every_mineral_has_a_use() {
    let recipes = catalog()
        .iter()
        .flat_map(|bp| bp.inputs.iter().flat_map(|input| minerals(&input.need)));
    let used: Vec<Mineral> = recipes
        .chain(HEADS)
        .chain(Ammo::Cell.minerals().iter().copied())
        .chain([Mineral::Ice])
        .chain(LOADS.into_iter().filter_map(|load| load.core()))
        .collect();
    for mineral in Mineral::ALL.into_iter().filter(|m| !m.from_space()) {
        assert!(used.contains(&mineral), "{mineral:?} has no use");
    }
}

/// The workshop makes the item it previews: of the chosen ore when the pack holds it, else of the
/// most common allowed ore the pack holds, and never of a rarer one by itself.
#[test]
fn the_workshop_makes_the_item_it_shows() {
    for bp in catalog() {
        let Some(at) = material_input(bp) else {
            continue;
        };
        let IngredientNeed::AnyMineral { allowed, .. } = bp.inputs[at].need else {
            continue;
        };
        let (common, rare) = (allowed[0], allowed[1]);
        let cases = [
            ([common, rare], rare, rare),
            ([common, rare], Mineral::Ice, common),
            ([rare, rare], common, rare),
        ];
        for (ores, chosen, want) in cases {
            let Some(mut pack) = stocked(bp, &ores) else {
                continue;
            };
            assert_eq!(made_of(bp, &pack, chosen), want, "{} preview", bp.id);
            craft_blueprint(bp, &mut pack, chosen, 1).expect(bp.id);
            assert_eq!(made(bp, &pack), Some(want), "{} craft", bp.id);
        }
    }
}

/// Every recipe of a special round asks for the stone of its core, so the round weighs and strikes
/// as the stone it is made of.
#[test]
fn every_special_round_holds_the_stone_it_asks_for() {
    for bp in catalog() {
        let BlueprintOutput::Stack {
            stuff: Stuff::Round(_, load),
            ..
        } = bp.output
        else {
            continue;
        };
        let core = load.core().expect("a special round has a core");
        let asks = bp
            .inputs
            .iter()
            .any(|input| input.need == IngredientNeed::Exact(Stuff::Mineral(core)));
        assert!(asks, "{} has no {core:?}", bp.id);
    }
}
