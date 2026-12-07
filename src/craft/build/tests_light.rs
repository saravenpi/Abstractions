//! Tests of the recipes of light: the flashlight and its lead cells are made from stones the home
//! island world gives and charcoal, and copper teaches the flashlight.

use super::book::Book;
use super::catalog::{Blueprint, IngredientNeed, catalog};
use super::catalog_craft::craft_blueprint;
use super::learn::{fresh, key};
use crate::craft::matter::{Device, Mineral, Stuff, WoodKind};
use crate::craft::pack::Pack;
use crate::universe::PlanetRecord;

/// Returns the recipe called `id`.
fn recipe(id: &str) -> &'static Blueprint {
    catalog().iter().find(|bp| bp.id == id).expect(id)
}

/// Returns a pack holding `count` of each stone of `stones` and of charcoal.
fn holding(stones: &[Mineral], count: u16) -> Pack {
    let mut pack = Pack::default();
    for stone in stones {
        pack.add_stack(Stuff::Mineral(*stone), stone.material(), count);
    }
    let charcoal = WoodKind::Charcoal;
    pack.add_stack(Stuff::Wood(charcoal), charcoal.material(), count);
    pack
}

/// Every stone the flashlight and the cells take is dug within reach of a stone pick on the
/// home island world, and the rest is charcoal.
#[test]
fn the_light_is_made_of_what_the_home_world_gives() {
    let home = PlanetRecord::TEMPERATE;
    for id in ["flashlight", "lead_cells"] {
        for input in recipe(id).inputs {
            let fits = match input.need {
                IngredientNeed::Exact(Stuff::Mineral(stone)) => stone.mined_on(&home, 2.5),
                IngredientNeed::AnyMineral { allowed, .. } => {
                    allowed.iter().any(|stone| stone.mined_on(&home, 2.5))
                }
                IngredientNeed::Exact(Stuff::Wood(WoodKind::Charcoal)) => true,
                _ => false,
            };
            assert!(fits, "{id} needs {:?}", input.need);
        }
    }
}

/// Copper, quartz, charcoal and galena make one flashlight and two cells, and the pack holds
/// them after.
#[test]
fn the_flashlight_and_its_cells_are_crafted() {
    let stones = [Mineral::Copper, Mineral::Quartz, Mineral::Galena];
    let mut pack = holding(&stones, 2);
    craft_blueprint(recipe("flashlight"), &mut pack, Mineral::Basalt, 1).expect("flashlight");
    craft_blueprint(recipe("lead_cells"), &mut pack, Mineral::Basalt, 1).expect("cells");
    assert_eq!(pack.count_of(&Stuff::Device(Device::Flashlight)), 1);
    assert_eq!(pack.count_of(&Stuff::Device(Device::Cell)), 2);
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Copper)), 0);
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Quartz)), 0);
    assert_eq!(pack.count_of(&Stuff::Mineral(Mineral::Galena)), 0);
}

/// Carrying copper teaches the flashlight, and carrying galena the cells.
#[test]
fn copper_teaches_the_flashlight_and_galena_the_cells() {
    let flashlight = key(recipe("flashlight")).expect("a key");
    assert_eq!(
        flashlight.need,
        IngredientNeed::Exact(Stuff::Mineral(Mineral::Copper))
    );
    let learnt = |stone: Mineral| -> Vec<&str> {
        let pack = holding(&[stone], 1);
        fresh(&Book::default(), &pack)
            .iter()
            .map(|bp| bp.id)
            .collect()
    };
    assert!(learnt(Mineral::Copper).contains(&"flashlight"));
    assert!(learnt(Mineral::Galena).contains(&"lead_cells"));
}
