//! What the mouse does on the cells of the pack screen: a click selects, picks up or equips as
//! before, a click on the worn backpack takes it off, a right click splits a stack, and a drop
//! runs [`Deed::drop_on`]. The spots of a chest
//! belong to the chest screen.

use bevy::prelude::*;

use super::click::Press;
use super::deeds::Deed;
use super::drag::{Pointed, Spot};
use crate::audio::AudioCue;
use crate::craft::pack::BAR_SLOTS;

/// Runs what the mouse did to the cells of the pack screen, with the sound of an action.
pub(super) fn pointed(
    mut events: MessageReader<Pointed>,
    mut deed: Deed,
    mut cues: MessageWriter<AudioCue>,
) {
    for event in events.read() {
        match *event {
            Pointed::Click {
                at: Spot::Pack(at),
                right: true,
            } => deed.split_grid_slot(at),
            Pointed::Click {
                at: Spot::Pack(at), ..
            } if at < BAR_SLOTS => deed.press(Press::Slot(at)),
            Pointed::Click {
                at: Spot::Pack(at), ..
            } => deed.click_grid_slot(at),
            Pointed::Click {
                at: Spot::Armor(slot),
                ..
            } => deed.click_armor_slot(slot),
            Pointed::Click { at: Spot::Back, .. } => deed.take_off_backpack(),
            Pointed::Drop { from, to, half } => deed.drop_on(from, to, half),
            Pointed::Click {
                at: Spot::Chest(_), ..
            } => continue,
        }
        cues.write(AudioCue::UiConfirm);
    }
}
