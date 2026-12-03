//! Counts the blows the player lands by holding the left mouse button, a dig, a chop, a break or a
//! knock, until the prompt has named the hold [`TAUGHT`] times, and saves the count with the
//! settings so a learnt hold stays unnamed after a restart.

use bevy::prelude::*;

use super::cue::TAUGHT;
use crate::craft::pack::{Foraged, Knocked};
use crate::settings::{Persistent, Settings};

/// Returns the count of held blows after `landed` more land on `held`, never past [`TAUGHT`].
pub fn learnt(held: u8, landed: usize) -> u8 {
    let landed = u8::try_from(landed).unwrap_or(u8::MAX);
    held.saturating_add(landed).min(TAUGHT)
}

/// Adds the blows landed this frame to the count of the settings, and saves it while it still
/// grows: at most [`TAUGHT`] writes in the life of the settings file.
pub fn count(
    mut foraged: MessageReader<Foraged>,
    mut knocked: MessageReader<Knocked>,
    mut settings: ResMut<Persistent<Settings>>,
) {
    let landed = foraged.read().count() + knocked.read().count();
    let held = settings.gameplay.held_blows;
    let next = learnt(held, landed);
    if next == held {
        return;
    }
    if let Err(error) = settings.update(|s| s.gameplay.held_blows = next) {
        warn!("could not save the settings: {error}");
    }
}
