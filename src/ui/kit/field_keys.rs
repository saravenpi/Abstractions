//! Typing in a text field: the keys go to the field that has the focus, its box shows what it
//! holds, and Up, Down and Tab leave it for the next control.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::edit::{Edited, Value};
use super::field::{ClearField, FieldText, TextField};
use crate::ui::focus::{Stops, walk};
use crate::ui::theme;

/// Appends the printable characters of `typed` to `value`, after removing one when `backspace`
/// is set, and keeps it to at most `cap` characters.
pub fn edit_text(value: &mut String, backspace: bool, typed: &str, cap: usize) {
    if backspace {
        value.pop();
    }
    for c in typed.chars().filter(|c| !c.is_control()) {
        if value.chars().count() < cap {
            value.push(c);
        }
    }
}

/// Run condition: a text field has the focus, so letters are text and not shortcuts.
pub fn field_focused(focus: Res<InputFocus>, fields: Query<(), With<TextField>>) -> bool {
    focus.get().is_some_and(|entity| fields.contains(entity))
}

/// Types into the field that has the focus and tells its screen: every change as it goes, and a
/// finished one on Enter.
pub(in crate::ui) fn type_keys(
    mut typed: MessageReader<KeyboardInput>,
    focus: Res<InputFocus>,
    mut fields: Query<&mut TextField>,
    mut commands: Commands,
) {
    let source = focus.get().unwrap_or(Entity::PLACEHOLDER);
    let Ok(mut field) = fields.get_mut(source) else {
        typed.clear();
        return;
    };
    for key in typed.read().filter(|key| key.state == ButtonState::Pressed) {
        let before = field.value.clone();
        let backspace = key.logical_key == Key::Backspace;
        let cap = field.cap;
        edit_text(
            &mut field.value,
            backspace,
            key.text.as_deref().unwrap_or(""),
            cap,
        );
        let last = key.logical_key == Key::Enter;
        if last || field.value != before {
            let value = Value::Words(field.value.clone());
            commands.trigger(Edited {
                source,
                value,
                last,
            });
        }
    }
}

/// Leaves the field that has the focus for the control under it on Down or Tab, and for the
/// one above it on Up.
pub(in crate::ui) fn leave(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<InputFocus>,
    stops: Stops,
) {
    let down = keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::Tab]);
    let up = keys.just_pressed(KeyCode::ArrowUp);
    if down != up {
        walk(if down { 1 } else { -1 }, &mut focus, &stops);
    }
}

/// Empties the field an activated clear button is in, and tells its screen.
pub(in crate::ui) fn clear(
    event: On<Activate>,
    buttons: Query<&ChildOf, With<ClearField>>,
    mut fields: Query<&mut TextField>,
    mut commands: Commands,
) {
    let Ok(parent) = buttons.get(event.entity) else {
        return;
    };
    if let Ok(mut field) = fields.get_mut(parent.parent())
        && !field.value.is_empty()
    {
        field.value.clear();
        let value = Value::Words(String::new());
        commands.trigger(Edited::done(parent.parent(), value));
    }
}

/// Run condition: the focus moved, or a field changed.
pub(in crate::ui) fn stale(focus: Res<InputFocus>, fields: Query<(), Changed<TextField>>) -> bool {
    focus.is_changed() || !fields.is_empty()
}

/// Writes what every field holds into its box: with a caret in the one that has the focus,
/// the dimmed hint in an empty idle one.
pub(in crate::ui) fn show(
    focus: Res<InputFocus>,
    fields: Query<(Entity, &TextField, &Children)>,
    mut texts: Query<(&mut Text, &mut TextColor), With<FieldText>>,
) {
    for (entity, field, children) in &fields {
        let (shown, dim) = field.shown(focus.get() == Some(entity));
        let colour = [theme::TEXT, theme::TEXT_2][usize::from(dim)];
        for child in children {
            if let Ok((mut text, mut tint)) = texts.get_mut(*child) {
                text.set_if_neq(Text(shown.clone()));
                tint.set_if_neq(TextColor(colour));
            }
        }
    }
}
