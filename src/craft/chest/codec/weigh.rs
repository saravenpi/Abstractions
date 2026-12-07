//! What a chest payload weighs, and the ship fitting it holds, if any: the hold of a ship reads
//! both to know its mass and what is fitted on its mounts.

use abstractions_net::chest::{
    CHEST_ITEM_BYTES, ChestItem, ITEM_ARMOR, ITEM_GUN, ITEM_STACK, ITEM_TOOL, valid_item,
};

use super::read;
use crate::craft::armor::Armor;
use crate::craft::build::Recipe;
use crate::craft::fit::Fitting;
use crate::craft::gun::legacy;
use crate::craft::matter::{Material, Stuff};
use crate::craft::pack::Item;

/// Returns the mass in kilograms of what `item` holds: a stack its count times the mass of one,
/// a tool, a firearm or an armour piece its own. Bytes that do not read weigh nothing.
pub fn mass(item: &ChestItem) -> f32 {
    if !valid_item(item) {
        return 0.0;
    }
    match item.kind {
        ITEM_STACK => read::<(Stuff, Material)>(&item.data)
            .map_or(0.0, |(stuff, _)| f32::from(item.count) * stuff.unit_mass()),
        ITEM_TOOL => {
            read::<(Recipe, Vec<Material>)>(&item.data).map_or(0.0, |(recipe, materials)| {
                Item {
                    id: 0,
                    recipe,
                    materials,
                }
                .mass()
            })
        }
        ITEM_GUN => legacy::read(&item.data, CHEST_ITEM_BYTES).map_or(0.0, |gun| gun.mass()),
        ITEM_ARMOR => read::<Armor>(&item.data).map_or(0.0, |armor| armor.slot.mass_kg()),
        _ => 0.0,
    }
}

/// Returns the ship fitting `item` holds, or nothing for anything else.
pub fn fitting(item: &ChestItem) -> Option<Fitting> {
    if item.kind != ITEM_STACK || !valid_item(item) {
        return None;
    }
    match read::<(Stuff, Material)>(&item.data)? {
        (Stuff::Fitting(fitting), _) => Some(fitting),
        _ => None,
    }
}
