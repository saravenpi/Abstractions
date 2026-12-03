//! What the mouse does on the cells of the pack screen, the grid, the hotbar, the doll and the
//! back alike: a click runs [`Deed::point`], which picks up, puts down or sends across, and a
//! drop runs [`Deed::drop_on`]. While the pointer holds an item, a drop puts it down where the
//! button went up, as a click there would. The spots of a chest belong to the chest screen.

use bevy::prelude::*;

use super::deeds::Deed;
use super::drag::{Pointed, Spot};
use crate::audio::AudioCue;

/// Runs what the mouse did to the cells of the pack screen, with the sound of an action.
pub(super) fn pointed(
    mut events: MessageReader<Pointed>,
    mut deed: Deed,
    mut cues: MessageWriter<AudioCue>,
) {
    for event in events.read() {
        let holding = deed.bench.held.is_some();
        match *event {
            Pointed::Click {
                at: Spot::Chest(_), ..
            } => continue,
            Pointed::Click { at, right } => deed.point(at, right),
            Pointed::Drop { to, half, .. } if holding => deed.point(to, half),
            Pointed::Drop { from, to, half } => deed.drop_on(from, to, half),
        }
        cues.write(AudioCue::UiConfirm);
    }
}
