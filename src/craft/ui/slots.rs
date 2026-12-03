//! The hotbar on the pack screen, under both tabs: its six slots as cells of the same size and
//! glass as the grid of the pack, so it reads as one more row of slots. Each slot shows its number
//! key in its top left corner, the held slot is marked by the accent bar along its foot, and an
//! empty slot is an empty square. Each slot is a [`Spot`] of the pack, so the mouse picks up,
//! puts down and drags to and from it as on the grid.

use bevy::prelude::*;

use super::bench::Bench;
use super::drag::Spot;
use super::grid::{cell, face};
use super::seen::left;
use crate::craft::build::Place;
use crate::craft::pack::{Pack, SLOTS};
use crate::craft::wield::KEYS;
use crate::ui::{key_cap, theme};

/// Returns the number key of hotbar slot `at`, in the top left corner of its cell.
fn number(at: usize) -> impl Bundle {
    let corner = Node {
        position_type: PositionType::Absolute,
        left: px(theme::S1),
        top: px(0),
        ..default()
    };
    (corner, key_cap(KEYS[at]))
}

/// Returns the accent bar along the foot of the held slot, kept clear of its rounded corners.
fn mark() -> impl Bundle {
    let foot = Node {
        position_type: PositionType::Absolute,
        left: px(theme::RADIUS_S),
        right: px(theme::RADIUS_S),
        bottom: px(0),
        height: px(theme::S1),
        ..default()
    };
    (foot, BackgroundColor(theme::ACCENT))
}

/// Spawns the six hotbar slots under `parent` from the first six slots of `pack`, each showing
/// what is left in it while the pointer holds part of it, the chosen one tinted.
pub fn slots_from_pack(
    parent: &mut ChildSpawnerCommands,
    pack: &Pack,
    bench: &Bench,
    place: &Place,
) {
    for at in 0..SLOTS {
        let shown = face(pack, left(pack, at, bench.held).as_ref(), place);
        let chosen = bench.selected_slot == Some(at);
        let held = at == pack.bar.held;
        parent
            .spawn(cell(Spot::Pack(at), shown, chosen))
            .with_children(|slot| {
                slot.spawn(number(at));
                if held {
                    slot.spawn(mark());
                }
            });
    }
}
