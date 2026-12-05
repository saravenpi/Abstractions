//! Deeds read from what the robot carries, wears and holds. They are read from the pack as it
//! is, so a world saved before the journey is credited with what its pack already proves.

use bevy::prelude::*;

use super::note;
use crate::craft::matter::{Mineral, Stuff, WoodKind};
use crate::craft::pack::{Item, SlotEntry, tier};
use crate::craft::{Held, Hold, Pack};
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;

/// Tools the starter kit gives. A pack proves a tool of the player's own make once it holds,
/// or has thrown, more tools than that.
pub const KIT: usize = 2;

/// Returns the stuff of every stack of `pack`.
fn stuffs(pack: &Pack) -> impl Iterator<Item = Stuff> + '_ {
    pack.grid.iter().flatten().filter_map(|entry| match entry {
        SlotEntry::Stack { stuff, .. } => Some(*stuff),
        _ => None,
    })
}

/// Returns the stone of `stuff`, if it is one.
fn stone(stuff: Stuff) -> Option<Mineral> {
    match stuff {
        Stuff::Mineral(mineral) => Some(mineral),
        _ => None,
    }
}

/// Returns how many kinds of stone `pack` holds: each kind counts at its first stack.
fn stones(pack: &Pack) -> u32 {
    let kinds = || stuffs(pack).filter_map(stone);
    let first = |(at, kind): &(usize, Mineral)| !kinds().take(*at).any(|other| other == *kind);
    kinds().enumerate().filter(first).count() as u32
}

/// Returns the best mining tier of a pickaxe `pack` carries, or 0 with none: a hammer, a maul or
/// a club is no pickaxe.
fn picks(pack: &Pack) -> u32 {
    let hand = |item: &Item| {
        let build = item.build()?;
        let intent = item.intent();
        Some(Held(Some(Hold {
            id: item.id,
            intent,
            build,
        })))
    };
    let pick = |held: &Held| tier::breaker(held) == tier::Breaker::Pick;
    let tiers = pack.items.iter().filter_map(hand).filter(pick);
    tiers
        .map(|held| u32::from(tier::tool_tier(&held)))
        .max()
        .unwrap_or(0)
}

/// Returns the tier of the pick the hardest stone `pack` holds would make as a head, or 0 with
/// no stone: copper makes 2.
fn ores(pack: &Pack) -> u32 {
    let tiers = stuffs(pack)
        .filter_map(stone)
        .map(|kind| (tier::mineral_tier(kind) + 1).min(5));
    tiers.map(u32::from).max().unwrap_or(0)
}

/// Returns the level `pack` proves for each deed read from it.
pub fn carried(pack: &Pack) -> [(Deed, u32); 10] {
    let has = |wanted: Stuff| u32::from(stuffs(pack).any(|stuff| stuff == wanted));
    let made = (pack.items.len() + pack.out.len()).saturating_sub(KIT);
    let worn = pack.equipped.iter().flatten().count();
    [
        (Deed::Stone, stones(pack)),
        (Deed::Log, has(Stuff::Wood(WoodKind::Log))),
        (Deed::Plank, has(Stuff::Wood(WoodKind::Plank))),
        (Deed::Tool, made as u32),
        (Deed::Armor, worn as u32),
        (Deed::Bag, u32::from(pack.backpack.is_some())),
        (Deed::Gun, u32::from(!pack.guns.is_empty())),
        (Deed::Thrown, u32::from(!pack.out.is_empty())),
        (Deed::Pick, picks(pack)),
        (Deed::Ore, ores(pack)),
    ]
}

/// Raises the deeds the pack proves.
pub(super) fn pack(pack: Option<Res<Pack>>, mut progress: ResMut<Progress>) {
    let Some(pack) = pack else {
        return;
    };
    for (deed, level) in carried(&pack) {
        note(&mut progress, deed, level);
    }
}

/// Marks that the robot holds a tool.
pub(super) fn held(held: Res<Held>, mut progress: ResMut<Progress>) {
    if held.0.is_some() {
        note(&mut progress, Deed::Held, 1);
    }
}
