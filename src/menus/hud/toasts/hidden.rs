//! The toast that says the interface is hidden and which key shows it again. Once hidden there
//! is nothing on screen to find that key by, so this is the one hint the hidden view shows, and
//! only when the player pressed the key: a probe that hides the interface for a clean picture
//! gets no hint. The column of toasts is lifted over the game image that covers the hidden
//! interface; every other toast is dropped while it is hidden, so the view is clean again once
//! the hint has left.

use bevy::prelude::*;

use super::stack::Stack;
use crate::screens::{HIDE_KEY, HideHud, VEIL};
use crate::settings::KeyLabels;
use crate::ui::{Icon, Toast};

/// Marks the column of toasts, the one part of the HUD that shows over the hidden interface.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Column;

/// Returns the toast that says the interface is hidden and that its key shows it again.
pub fn hint() -> Toast {
    let key = KeyLabels::default().label(HIDE_KEY);
    Toast::note(Icon::EyeOff, "Interface hidden").with_detail(format!("{key} to show"))
}

/// Empties the stack when the interface is hidden or shown again. While it is hidden the column
/// sits just over the game image and shows only the hint, when the key hid it; shown, the column
/// is back in the HUD.
pub(super) fn told(
    hidden: Res<HideHud>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    mut stack: ResMut<Stack>,
    columns: Query<Entity, With<Column>>,
    mut commands: Commands,
) {
    stack.drop_all();
    for column in &columns {
        match hidden.0 {
            true => commands.entity(column).insert(GlobalZIndex(VEIL + 1)),
            false => commands.entity(column).remove::<GlobalZIndex>(),
        };
    }
    if hidden.0 && keys.is_some_and(|keys| keys.just_pressed(HIDE_KEY)) {
        stack.push(hint());
    }
}
