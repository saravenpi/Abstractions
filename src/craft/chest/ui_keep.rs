//! Keeps the cells of the chest screen across a move: the grids are built once for a shape of the
//! pack, and a move only draws again, in place, the cells whose face changed. A cell keeps its
//! entity, its hover and its tint, so no slot flashes when an item moves.

use abstractions_net::chest::{CHEST_SLOTS, ChestItem, ITEM_STACK, PlacedProp};
use bevy::prelude::*;

use super::ui::ChestHolder;
use super::{ChestCursor, ChestWorld, OpenChest, codec};
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack};
use crate::craft::ui::drag::Spot;
use crate::craft::ui::grid::{Drawn, Face, OnChest, cell, face, redraw};
use crate::craft::ui::here::Here;
use crate::craft::ui::seen::tip;
use crate::ui::theme;

/// The slots of the pack the grids of the chest screen were built for. They are built again only
/// when this changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct Built(pub usize);

/// What the chest screen draws its cells from: the open chest, the pack, the place its tools are
/// worn at and the chosen slot.
pub(super) type Seen<'a> = (
    Option<&'a PlacedProp>,
    &'a Pack,
    &'a Place,
    Option<ChestCursor>,
);

/// Returns the words of the tooltip of the chest `item` used at `place`, as a slot of the pack
/// names the same item.
fn chest_tip(item: &ChestItem, place: &Place) -> String {
    let mut scratch = Pack::default();
    codec::decode_to_pack(item, &mut scratch)
        .map(|entry| tip(&scratch, &entry, place))
        .unwrap_or_default()
}

/// Returns what slot `idx` of `pack` shows at `place`: a hotbar slot shows its number key and,
/// held, the accent bar along its foot, as on the pack screen.
fn pack_face(pack: &Pack, idx: usize, place: &Place) -> Face {
    let bar = idx < BAR_SLOTS;
    Face {
        number: bar.then_some(idx),
        mark: bar && idx == pack.bar.held,
        ..face(pack, pack.grid.get(idx).and_then(Option::as_ref), place)
    }
}

/// Returns what slot `idx` of the chest `prop` shows at `place`: its picture, the count of a
/// stack and the tooltip that names it.
fn chest_face(prop: Option<&PlacedProp>, idx: usize, place: &Place) -> Face {
    let item = prop.and_then(|p| p.slots.get(idx)).and_then(Option::as_ref);
    let badge = item
        .filter(|i| i.kind == ITEM_STACK)
        .map(|i| (format!("{}", i.count), theme::TEXT));
    Face {
        preview: item.and_then(codec::preview),
        badge,
        tip: item.map(|i| chest_tip(i, place)).unwrap_or_default(),
        ..default()
    }
}

/// Returns what the cell at `spot` of the chest screen shows and whether it is chosen.
pub(super) fn drawn(spot: Spot, (prop, pack, place, selected): Seen<'_>) -> Drawn {
    let (face, at) = match spot {
        Spot::Chest(idx) => (chest_face(prop, idx, place), Some(ChestCursor::Chest(idx))),
        Spot::Pack(idx) => (pack_face(pack, idx, place), Some(ChestCursor::Pack(idx))),
        Spot::Armor(_) | Spot::Back => (Face::default(), None),
    };
    let chosen = at.is_some() && selected == at;
    Drawn { face, chosen }
}

/// Spawns the cells at `spots` into `grid`, drawn as [`drawn`] says.
pub(super) fn fill(
    grid: &mut ChildSpawnerCommands,
    spots: impl Iterator<Item = Spot>,
    seen: Seen<'_>,
) {
    for spot in spots {
        let Drawn { face, chosen } = drawn(spot, seen);
        grid.spawn((cell(spot, face, chosen), OnChest));
    }
}

/// Returns the rows of cells `holder` shows, for a pack of `capacity` slots: the slots of the
/// chest, the storage of the pack, or its hotbar. The details show no cell.
pub(super) fn rows(holder: ChestHolder, capacity: usize) -> Vec<Vec<Spot>> {
    match holder {
        ChestHolder::ChestGrid => vec![(0..CHEST_SLOTS).map(Spot::Chest).collect()],
        ChestHolder::PackGrid => vec![(BAR_SLOTS..capacity).map(Spot::Pack).collect()],
        ChestHolder::Hotbar => vec![(0..BAR_SLOTS).map(Spot::Pack).collect()],
        ChestHolder::Detail => Vec::new(),
    }
}

/// Run condition: the chest screen has something new to show, as the chests, the pack or the
/// chosen slot changed.
pub(super) fn dirty(world: Res<ChestWorld>, pack: Res<Pack>, open: Res<OpenChest>) -> bool {
    world.is_changed() || pack.is_changed() || open.is_changed()
}

/// Draws again, in place, every cell of the chest screen whose face changed.
pub(super) fn restyle(
    (world, pack, open): (Res<ChestWorld>, Res<Pack>, Res<OpenChest>),
    here: Here,
    mut cells: Query<(Entity, &Spot, &mut Drawn), With<OnChest>>,
    mut commands: Commands,
) {
    let prop = open.id.and_then(|id| world.chests.find(id));
    let place = here.place();
    for (entity, spot, mut shown) in &mut cells {
        let next = drawn(*spot, (prop, &pack, &place, open.selected));
        redraw(&mut commands, entity, &mut shown, next);
    }
}
