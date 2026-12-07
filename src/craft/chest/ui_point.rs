//! The mouse on the cells of the chest screen: what a click, a right click and a drop do, run
//! through the guard that keeps a hold in order.

use bevy::prelude::*;

use super::{ChestCursor, ChestWorld, OpenChest, ui_drag, ui_guard, ui_ops};
use crate::audio::AudioCue;
use crate::craft::pack::Pack;
use crate::craft::ui::drag::{Pointed, Spot};

/// Returns the slot of the chest screen that `spot` is, or nothing for a worn slot.
fn cursor(spot: Spot) -> Option<ChestCursor> {
    match spot {
        Spot::Chest(at) => Some(ChestCursor::Chest(at)),
        Spot::Pack(at) => Some(ChestCursor::Pack(at)),
        Spot::Armor(_) | Spot::Back => None,
    }
}

/// Runs one gesture of the mouse on the cells of the chest screen, `shift` held or not. Returns
/// false when it fell on no slot of the chest or the pack.
fn act(
    world: &mut ChestWorld,
    pack: &mut Pack,
    open: &mut OpenChest,
    event: Pointed,
    shift: bool,
) -> bool {
    match event {
        Pointed::Click { at, right } => {
            let Some(at) = cursor(at) else {
                return false;
            };
            match right {
                true => ui_ops::split_slot(world, pack, open, at),
                false => ui_ops::click_slot(world, pack, open, at, shift),
            };
        }
        Pointed::Drop { from, to, half } => {
            let (Some(from), Some(to)) = (cursor(from), cursor(to)) else {
                return false;
            };
            ui_drag::drop_slot(world, pack, open, (from, to), half);
        }
    }
    true
}

/// Runs what the mouse did to the cells of the chest screen: a click selects then moves, or
/// sends across with Shift, a right click splits a stack, and a drop moves what was dragged. A
/// move that would leave a hold out of order is undone, with the sound of a refusal.
pub(super) fn pointed(
    mut events: MessageReader<Pointed>,
    keys: Res<ButtonInput<KeyCode>>,
    (mut world, mut pack, mut open): (ResMut<ChestWorld>, ResMut<Pack>, ResMut<OpenChest>),
    mut cues: MessageWriter<AudioCue>,
) {
    let shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    for event in events.read() {
        let (world, pack, open) = (&mut *world, &mut *pack, &mut *open);
        let id = open.id;
        let done = ui_guard::kept(world, pack, id, |world, pack| {
            act(world, pack, open, *event, shift)
        });
        match done {
            Some(false) => {}
            Some(true) => {
                cues.write(AudioCue::UiConfirm);
            }
            None => {
                open.selected = None;
                cues.write(AudioCue::UiCancel);
            }
        }
    }
}
