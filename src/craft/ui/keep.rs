//! Keeps the cells of the pack screen across a change of the pack: the grid, the hotbar row and
//! the worn slots are built once for a shape of the pack, and a move only draws again, in place,
//! the cells whose face changed. A cell keeps its entity, its hover and its tint, so no slot
//! flashes when an item moves.

use bevy::prelude::*;

use super::bench::Bench;
use super::drag::Spot;
use super::figure::worn_face;
use super::grid::{CELL, COLS, Drawn, GAP, OnChest, cell, face, redraw};
use super::here::Here;
use super::seen::left;
use super::view::Holder;
use crate::craft::build::Place;
use crate::craft::pack::{BAR_SLOTS, Pack, SLOTS};
use crate::ui::{Icon, empty_state, theme};

/// The shape a holder of cells was built for: the slots the pack has and whether it is empty.
/// The holder is built again only when this changes.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Built(usize, bool);

/// Returns the shape `holder` is built for from `pack`, or nothing for a holder that is not made
/// of cells and is built again on every change.
pub fn shape(holder: Holder, pack: &Pack) -> Option<Built> {
    let empty = pack.grid.iter().all(Option::is_none) && pack.armors.is_empty();
    match holder {
        Holder::List => Some(Built(pack.capacity(), empty)),
        Holder::Slots | Holder::Worn => Some(Built(0, false)),
        _ => None,
    }
}

/// Returns what the cell at `spot` of the pack screen shows and whether it is chosen: a slot of
/// the pack shows what is left in it while the pointer holds part of it, a hotbar slot its number
/// key and the mark of the held one, a worn slot its piece or its body part.
pub fn drawn(spot: Spot, pack: &Pack, bench: &Bench, place: &Place) -> Drawn {
    let lifted = bench.held.is_some_and(|held| held.from == spot);
    let face = match spot {
        Spot::Pack(at) => super::grid::Face {
            number: (at < SLOTS).then_some(at),
            mark: at < SLOTS && at == pack.bar.held,
            ..face(pack, left(pack, at, bench.held).as_ref(), place)
        },
        Spot::Armor(slot) => worn_face(pack, slot, lifted),
        Spot::Back if lifted => super::bag::back_face(&Pack::default()),
        Spot::Back => super::bag::back_face(pack),
        Spot::Chest(_) => default(),
    };
    let chosen = matches!(spot, Spot::Pack(at) if bench.selected_slot == Some(at));
    Drawn { face, chosen }
}

/// Spawns the cell of slot `at` of the pack under `parent`, drawn as [`drawn`] says.
pub fn pack_cell(parent: &mut ChildSpawnerCommands, at: usize, seen: (&Pack, &Bench, &Place)) {
    let (pack, bench, place) = seen;
    let Drawn { face, chosen } = drawn(Spot::Pack(at), pack, bench, place);
    parent.spawn(cell(Spot::Pack(at), face, chosen));
}

/// Spawns the grid of the pack under `parent`: one cell per storage slot, empty ones as empty
/// squares and the slot the pointer holds from showing what is left in it, then why the pack is
/// empty when it is, with the key that gathers. The legend of the footer says what the mouse does.
pub fn pack_grid(parent: &mut ChildSpawnerCommands, pack: &Pack, bench: &Bench, place: &Place) {
    let grid = Node {
        display: Display::Grid,
        grid_template_columns: RepeatedGridTrack::px(COLS as u16, CELL),
        column_gap: px(GAP),
        row_gap: px(GAP),
        margin: UiRect::bottom(px(theme::S2)),
        ..default()
    };
    parent.spawn(grid).with_children(|grid| {
        for at in BAR_SLOTS..pack.capacity() {
            pack_cell(grid, at, (pack, bench, place));
        }
    });
    if shape(Holder::List, pack).is_some_and(|Built(_, empty)| empty) {
        parent.spawn(empty_state(
            Icon::Pack,
            "The pack is empty",
            "Break rocks, chop trees or dig the ground to gather minerals and wood.",
        ));
        parent.spawn(super::legend::gather());
    }
}

/// Draws again, in place, every cell of the pack screen whose face changed.
pub(super) fn restyle(
    (pack, bench): (Res<Pack>, Res<Bench>),
    here: Here,
    mut cells: Query<(Entity, &Spot, &mut Drawn), Without<OnChest>>,
    mut commands: Commands,
) {
    let place = here.place();
    for (entity, spot, mut shown) in &mut cells {
        let next = drawn(*spot, &pack, &bench, &place);
        redraw(&mut commands, entity, &mut shown, next);
    }
}
