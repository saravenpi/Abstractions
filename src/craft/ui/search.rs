//! The search over the list of the pack. A click on the field gives it the focus; the letters
//! typed narrow the list as they come. While the field has the focus the keys of the screen stand
//! down, so a letter is a letter and not a shortcut, and Escape leaves the field before it closes
//! the screen.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;

use super::bench::Bench;
use super::view::Finder;
use crate::ui::{Edited, TextField, Value};

/// Run condition: a text field has the focus, so the keys type instead of acting.
pub fn typing(focus: Option<Res<InputFocus>>, fields: Query<(), With<TextField>>) -> bool {
    let focused = focus.and_then(|focus| focus.get());
    focused.is_some_and(|entity| fields.contains(entity))
}

/// Narrows the list of the pack to what the search field holds, as it is typed.
pub(super) fn typed(event: On<Edited>, finders: Query<(), With<Finder>>, mut bench: ResMut<Bench>) {
    let Value::Words(words) = &event.event().value else {
        return;
    };
    if finders.contains(event.event().source) && bench.pack_search != *words {
        bench.pack_search.clone_from(words);
    }
}

/// Takes the focus from the search field on Escape, so the next Escape closes the screen.
pub(super) fn leave(keys: Res<ButtonInput<KeyCode>>, mut focus: ResMut<InputFocus>) {
    if keys.just_pressed(KeyCode::Escape) {
        focus.clear();
    }
}

#[cfg(test)]
#[path = "tests_search.rs"]
mod tests;
