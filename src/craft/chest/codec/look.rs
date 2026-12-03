//! What a chest payload reads as outside a slot: a ground [`Thing`] to spill, or a 3D UI
//! [`ItemPreview`] thumbnail.

use abstractions_net::chest::{
    CHEST_ITEM_BYTES, ChestItem, ITEM_ARMOR, ITEM_GUN, ITEM_STACK, ITEM_TOOL, valid_item,
};

use super::read;
use crate::craft::armor::Armor;
use crate::craft::build::Recipe;
use crate::craft::ground::Thing;
use crate::craft::gun::legacy;
use crate::craft::matter::{Material, Stuff};
use crate::craft::pack::{Item, Stack};
use crate::craft::ui::models::ItemPreview;

/// Decodes `item` into a ground [`Thing`] suitable for spilling into [`crate::craft::ground::Shed`].
pub fn decode_to_thing(item: &ChestItem) -> Option<Thing> {
    if !valid_item(item) {
        return None;
    }
    match item.kind {
        ITEM_STACK => {
            let (stuff, material): (Stuff, Material) = read(&item.data)?;
            let mass = f32::from(item.count) * stuff.unit_mass();
            Some(Thing::Heap(Stack {
                stuff,
                material,
                mass,
            }))
        }
        ITEM_TOOL => {
            let (recipe, materials): (Recipe, Vec<Material>) = read(&item.data)?;
            Some(Thing::Tool(Item {
                id: 0,
                recipe,
                materials,
            }))
        }
        ITEM_GUN => {
            let mut gun = legacy::read(&item.data, CHEST_ITEM_BYTES)?;
            gun.id = 0;
            Some(Thing::Gun(gun))
        }
        _ => None,
    }
}

/// Decodes `item` into a 3D UI [`ItemPreview`] thumbnail descriptor.
pub fn preview(item: &ChestItem) -> Option<ItemPreview> {
    let item = Some(item).filter(|item| valid_item(item))?;
    match item.kind {
        ITEM_STACK => {
            let (stuff, _): (Stuff, Material) = read(&item.data)?;
            Some(ItemPreview::from_stuff(&stuff))
        }
        ITEM_TOOL => {
            let (recipe, materials): (Recipe, Vec<Material>) = read(&item.data)?;
            let tool = Item {
                id: 0,
                recipe,
                materials,
            };
            tool.shape().map(ItemPreview::Tool)
        }
        ITEM_GUN => {
            let gun = legacy::read(&item.data, CHEST_ITEM_BYTES)?;
            Some(ItemPreview::Gun(gun.kind, gun.barrel))
        }
        ITEM_ARMOR => {
            let armor: Armor = read(&item.data)?;
            Some(ItemPreview::Armor {
                slot: armor.slot,
                mineral: armor.mineral,
                shielded: armor.shielded,
            })
        }
        _ => None,
    }
}
