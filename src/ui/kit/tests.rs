//! Tests of the kit inside a small headless app: only the input, the focus, the looks of `ui`
//! and the kit itself. This file is the rig; the tests are in the modules below.

mod all;
mod controls;
mod dialogs;
mod fields;
mod listing;
mod pure;
mod rules;
mod tokens;

use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::input::{ButtonState, InputPlugin};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusPlugin};
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use crate::audio::AudioCue;
use crate::ui::style;
use crate::ui::{Answered, Edited};

/// What the controls told their screen, oldest first.
#[derive(Resource, Debug, Default)]
pub(super) struct Told {
    /// Every change of a value.
    pub edits: Vec<Edited>,
    /// Every answer of a dialog.
    pub answers: Vec<Answered>,
}

/// Keeps a change of a value.
fn keep_edit(event: On<Edited>, mut told: ResMut<Told>) {
    told.edits.push(event.event().clone());
}

/// Keeps an answer of a dialog.
fn keep_answer(event: On<Answered>, mut told: ResMut<Told>) {
    told.answers.push(*event.event());
}

/// Builds a headless app with the kit and the looks of the rows.
pub(super) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, InputPlugin, InputFocusPlugin))
        .add_message::<AudioCue>()
        .init_resource::<Told>()
        .add_observer(keep_edit)
        .add_observer(keep_answer)
        .add_plugins(super::plugin)
        .add_systems(
            Update,
            (
                style::focus_on_hover,
                style::update_looks,
                style::paint_texts,
            )
                .chain(),
        );
    app.update();
    app
}

/// Presses and releases one key, with the text it types, over two frames.
pub(super) fn press(app: &mut App, code: KeyCode, logical: Key, text: Option<&str>) {
    for state in [ButtonState::Pressed, ButtonState::Released] {
        app.world_mut().write_message(KeyboardInput {
            key_code: code,
            logical_key: logical.clone(),
            state,
            text: text
                .filter(|_| state == ButtonState::Pressed)
                .map(Into::into),
            repeat: false,
            window: Entity::PLACEHOLDER,
        });
        app.update();
    }
}

/// Presses and releases a key that types nothing.
pub(super) fn tap(app: &mut App, code: KeyCode) {
    let logical = match code {
        KeyCode::Enter => Key::Enter,
        KeyCode::Backspace => Key::Backspace,
        _ => Key::Unidentified(NativeKey::Unidentified),
    };
    press(app, code, logical, None);
}

/// Gives the focus to `entity` and runs a frame.
pub(super) fn focus(app: &mut App, entity: Entity) {
    app.world_mut()
        .resource_mut::<InputFocus>()
        .set(entity, FocusCause::Navigated);
    app.update();
}

/// Activates `entity`, as Enter or a click does, and runs a frame.
pub(super) fn activate(app: &mut App, entity: Entity) {
    app.world_mut().trigger(Activate { entity });
    app.update();
}

/// Returns `root` and everything under it, the root first.
pub(super) fn family(world: &World, root: Entity) -> Vec<Entity> {
    let mut found = vec![root];
    let mut at = 0;
    while at < found.len() {
        if let Some(children) = world.get::<Children>(found[at]) {
            found.extend(children.into_iter().copied());
        }
        at += 1;
    }
    found
}
