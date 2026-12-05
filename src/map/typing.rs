//! The one run condition of the keys of the map: they stand down while a search or the name of
//! a pin is typed, so every key, a digit or a letter, goes into the field.

use bevy::prelude::*;

use crate::computer::Typing;

/// Run condition: nothing is typed, and no typing ended since the system last ran, so the key
/// that ends a search or a name (Enter, Escape) is not also a key of the map.
pub fn not_typing(typing: Res<Typing>) -> bool {
    typing.is_off() && !typing.is_changed()
}
