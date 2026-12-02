//! Left and Right on the control that has the focus: they step a stepper, move a slider and
//! walk along a row of tabs. A and D do the same, as in the settings.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::choice::{ChoiceOption, TabRow};
use super::edit::{Edited, Value};
use super::slider::Slider;
use super::stepper::Stepper;
use crate::audio::AudioCue;

/// Returns the way Left and Right ask to go this frame: -1, 1, or 0 for neither or both.
pub fn sideways(keys: &ButtonInput<KeyCode>) -> i32 {
    i32::from(keys.any_just_pressed([KeyCode::ArrowRight, KeyCode::KeyD]))
        - i32::from(keys.any_just_pressed([KeyCode::ArrowLeft, KeyCode::KeyA]))
}

/// Run condition: Left or Right was pressed.
pub(in crate::ui) fn asked(keys: Res<ButtonInput<KeyCode>>) -> bool {
    sideways(&keys) != 0
}

/// The controls Left and Right change, when they can be used.
type Stepped<'w, 's> = (
    Query<'w, 's, &'static mut Stepper, Without<InteractionDisabled>>,
    Query<'w, 's, &'static mut Slider, Without<InteractionDisabled>>,
);

/// Steps the stepper or the slider that has the focus, tells its screen and sounds a move.
pub(in crate::ui) fn step(
    keys: Res<ButtonInput<KeyCode>>,
    focus: Res<InputFocus>,
    (mut steppers, mut sliders): Stepped,
    mut commands: Commands,
    mut cues: MessageWriter<AudioCue>,
) {
    let (dir, Some(source)) = (sideways(&keys), focus.get()) else {
        return;
    };
    let mut changed = None;
    if let Ok(mut stepper) = steppers.get_mut(source) {
        let wanted = stepper.moved(dir);
        if wanted != stepper.value {
            stepper.value = wanted;
            changed = Some(Value::Whole(wanted));
        }
    }
    if let Ok(mut slider) = sliders.get_mut(source) {
        let wanted = slider.moved(dir);
        if wanted != slider.value {
            slider.value = wanted;
            changed = Some(Value::Share(wanted));
        }
    }
    if let Some(value) = changed {
        commands.trigger(Edited::done(source, value));
        cues.write(AudioCue::UiMove);
    }
}

/// Moves the focus to the next or the previous tab of the row whose tab has the focus, stopping
/// at both ends.
pub(in crate::ui) fn along(
    keys: Res<ButtonInput<KeyCode>>,
    mut focus: ResMut<InputFocus>,
    tabs: Query<(Entity, &ChoiceOption, &ChildOf)>,
    rows: Query<(), With<TabRow>>,
) {
    let Some((_, at, parent)) = focus.get().and_then(|entity| tabs.get(entity).ok()) else {
        return;
    };
    if !rows.contains(parent.parent()) {
        return;
    }
    let wanted = at.0 as i32 + sideways(&keys);
    let next = tabs
        .iter()
        .find(|(_, tab, of)| of.parent() == parent.parent() && tab.0 as i32 == wanted);
    if let Some((entity, ..)) = next {
        focus.set(entity, FocusCause::Navigated);
    }
}
