//! Tests of the backpack recipes: hide of any animal sews a satchel, which grows tier by tier.

use super::catalog::{Blueprint, IngredientNeed, catalog, missing_hint};
use super::catalog_craft::{craft_blueprint, ingredient_have, ingredient_sample, max_craftable};
use crate::craft::matter::{Bag, Class, Mineral, Stuff, UNIT_VOLUME, WoodKind};
use crate::craft::pack::{COLUMNS, Pack, TOTAL_SLOTS};
use crate::craft::stage::tissue;

/// Returns the recipe named `id`.
fn recipe(id: &str) -> &'static Blueprint {
    catalog().iter().find(|b| b.id == id).expect("the recipe")
}

/// Returns a pack with ten hides of one animal, eight of another, bone and four sticks.
fn hunter() -> Pack {
    let mut pack = Pack::default();
    let hide_unit = Class::Hide.anchor().density * UNIT_VOLUME;
    pack.stow(tissue(Class::Hide, 2, 10.0 * hide_unit), f32::INFINITY);
    pack.stow(tissue(Class::Hide, 4, 8.0 * hide_unit), f32::INFINITY);
    pack.stow(tissue(Class::Bone, 0, 1.0), f32::INFINITY);
    pack.add_stack(Stuff::Wood(WoodKind::Stick), WoodKind::Stick.material(), 4);
    pack
}

/// Hide of any animal counts for a backpack, bone does not, and the three recipes turn eighteen
/// hides and four sticks into a satchel, then a rucksack, then an expedition pack, each taking the
/// smaller one. The result is worn and adds three rows.
#[test]
fn hides_sew_a_backpack_tier_by_tier() {
    let mut pack = hunter();
    let hide = IngredientNeed::AnyHide;
    let held = |pack: &Pack| ingredient_have(pack, &hide, Mineral::Basalt);
    let count = |pack: &Pack, bag: Bag| pack.count_of(&Stuff::Backpack(bag));
    assert_eq!(held(&pack), 18);
    craft_blueprint(recipe("bag_satchel"), &mut pack, Mineral::Basalt, 1).expect("satchel");
    assert_eq!((held(&pack), count(&pack, Bag::Satchel)), (14, 1));
    craft_blueprint(recipe("bag_rucksack"), &mut pack, Mineral::Basalt, 1).expect("rucksack");
    let bags = (count(&pack, Bag::Satchel), count(&pack, Bag::Rucksack));
    assert_eq!((held(&pack), bags), (8, (0, 1)));
    craft_blueprint(recipe("bag_expedition"), &mut pack, Mineral::Basalt, 1).expect("expedition");
    assert_eq!((held(&pack), count(&pack, Bag::Expedition)), (0, 1));
    assert_eq!(pack.count_of(&Stuff::Wood(WoodKind::Stick)), 0);
    assert_eq!(pack.stacks.iter().filter(|s| s.mass > 0.0).count(), 2);
    let at = pack
        .grid
        .iter()
        .position(|slot| {
            matches!(slot, Some(crate::craft::pack::SlotEntry::Stack { stuff, .. })
                if *stuff == Stuff::Backpack(Bag::Expedition))
        })
        .expect("the pack");
    assert_eq!(pack.wear_backpack(at), Ok(Bag::Expedition));
    assert_eq!(pack.capacity(), TOTAL_SLOTS + 3 * COLUMNS);
}

/// With no hide a backpack cannot be made, the checklist still names the ingredient, and the
/// hint says where hide comes from.
#[test]
fn a_backpack_needs_hide() {
    let mut pack = Pack::default();
    let satchel = recipe("bag_satchel");
    assert_eq!(max_craftable(satchel, &pack, Mineral::Basalt), 0);
    assert!(craft_blueprint(satchel, &mut pack, Mineral::Basalt, 1).is_err());
    let (label, sample) = ingredient_sample(&IngredientNeed::AnyHide, &pack, Mineral::Basalt);
    let hide = matches!(
        sample,
        Stuff::Tissue {
            class: Class::Hide,
            ..
        }
    );
    assert!(hide && label.contains("hide"));
    assert!(missing_hint(&IngredientNeed::AnyHide, Mineral::Basalt).contains("Skin"));
    assert_eq!(pack, Pack::default());
}
