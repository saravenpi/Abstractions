//! Wire codec between local [`SlotEntry`] items and [`ChestItem`] payloads. What a payload reads
//! as on the ground and in the interface is in `look`, what it weighs and fits in `weigh`.

mod kind;
mod look;
mod weigh;

pub use kind::{from_net_kind, to_net_kind};
pub use look::{decode_to_thing, preview};
pub use weigh::{fitting, mass};

use abstractions_net::chest::{
    CHEST_ITEM_BYTES, ChestItem, ITEM_ARMOR, ITEM_GUN, ITEM_STACK, ITEM_TOOL, valid_item,
};
use abstractions_net::wire::{decode, encode};
use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::craft::armor::Armor;
use crate::craft::build::Recipe;
use crate::craft::gun::legacy;
use crate::craft::matter::{Material, Stuff};
use crate::craft::pack::{Item, Pack, SlotEntry};

/// Serializes `value` into a wire byte vector bounded by [`CHEST_ITEM_BYTES`].
fn write<T: Serialize>(value: &T) -> Option<Vec<u8>> {
    encode(value).ok().filter(|b| b.len() <= CHEST_ITEM_BYTES)
}

/// Returns the bytes a chest slot holds a stack of `stuff` made of `material` by: two stacks with
/// the same bytes merge.
pub fn stack_data(stuff: Stuff, material: Material) -> Option<Vec<u8>> {
    write(&(stuff, material))
}

/// Deserializes `bytes` from a chest item payload.
pub(super) fn read<T: DeserializeOwned>(bytes: &[u8]) -> Option<T> {
    decode(bytes, CHEST_ITEM_BYTES)
        .ok()?
        .map(|(value, _)| value)
}

/// Returns a chest item of one `kind` that holds `data`.
fn single(kind: u8, data: Vec<u8>) -> ChestItem {
    ChestItem {
        kind,
        count: 1,
        data,
    }
}

/// Returns the next id of `pack` and moves it on.
fn mint(pack: &mut Pack) -> u32 {
    let id = pack.next;
    pack.next = pack.next.wrapping_add(1);
    id
}

/// Encodes `entry` from `pack` into a validated opaque [`ChestItem`].
pub fn encode_slot(entry: &SlotEntry, pack: &Pack) -> Option<ChestItem> {
    let item = match *entry {
        SlotEntry::Stack {
            stuff,
            material,
            count,
        } => ChestItem {
            kind: ITEM_STACK,
            count: count.clamp(1, stuff.stack()),
            data: write(&(stuff, material))?,
        },
        SlotEntry::Tool(id) => {
            let tool = pack.item(id)?;
            single(ITEM_TOOL, write(&(&tool.recipe, &tool.materials))?)
        }
        SlotEntry::Gun(id) => single(ITEM_GUN, write(pack.gun(id)?)?),
        SlotEntry::Armor(id) => single(ITEM_ARMOR, write(pack.armor(id)?)?),
    };
    valid_item(&item).then_some(item)
}

/// Decodes the tool, firearm or armour piece `item` into a [`SlotEntry`], registering it inside
/// `pack` under a fresh id.
fn enlist(item: &ChestItem, pack: &mut Pack) -> Option<SlotEntry> {
    match item.kind {
        ITEM_TOOL => {
            let (recipe, materials): (Recipe, Vec<Material>) = read(&item.data)?;
            let id = mint(pack);
            pack.items.push(Item {
                id,
                recipe,
                materials,
            });
            Some(SlotEntry::Tool(id))
        }
        ITEM_GUN => {
            let mut gun = legacy::read(&item.data, CHEST_ITEM_BYTES)?;
            gun.id = mint(pack);
            let id = gun.id;
            pack.guns.push(gun);
            Some(SlotEntry::Gun(id))
        }
        ITEM_ARMOR => {
            let mut armor: Armor = read(&item.data)?;
            armor.id = mint(pack);
            let id = armor.id;
            pack.armors.push(armor);
            Some(SlotEntry::Armor(id))
        }
        _ => None,
    }
}

/// Decodes `item` into a [`SlotEntry`], registering any tool or firearm inside `pack`.
pub fn decode_to_pack(item: &ChestItem, pack: &mut Pack) -> Option<SlotEntry> {
    if !valid_item(item) {
        return None;
    }
    match item.kind {
        ITEM_STACK => {
            let (stuff, material): (Stuff, Material) = read(&item.data)?;
            let count = item.count.clamp(1, stuff.stack());
            Some(SlotEntry::Stack {
                stuff,
                material,
                count,
            })
        }
        _ => enlist(item, pack),
    }
}
