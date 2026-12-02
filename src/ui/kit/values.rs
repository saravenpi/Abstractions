//! The values of steppers and sliders at work: a button or the pointer changes them, and their
//! row shows the new one.

use bevy::prelude::*;
use bevy::ui::{InteractionDisabled, Pressed, RelativeCursorPosition};
use bevy::ui_widgets::Activate;

use super::edit::{Edited, Value};
use super::slider::{Slider, SliderFill, SliderKnob, SliderTrack};
use super::stepper::{Readout, Step, Stepper};

/// The steppers that can be stepped.
type Live<'w, 's> = Query<'w, 's, &'static mut Stepper, Without<InteractionDisabled>>;

/// Steps a stepper when one of its buttons or its row is activated, and tells its screen.
pub(in crate::ui) fn press(
    event: On<Activate>,
    steps: Query<&Step>,
    parents: Query<&ChildOf>,
    mut steppers: Live,
    mut commands: Commands,
) {
    let (row, wanted) = match steps.get(event.entity) {
        Ok(step) => {
            let mut above = parents.iter_ancestors(event.entity);
            let Some(row) = above.find(|entity| steppers.contains(*entity)) else {
                return;
            };
            (row, steppers.get(row).map(|stepper| stepper.moved(step.0)))
        }
        Err(_) => (event.entity, steppers.get(event.entity).map(Stepper::next)),
    };
    let (Ok(wanted), Ok(mut stepper)) = (wanted, steppers.get_mut(row)) else {
        return;
    };
    if stepper.value != wanted {
        stepper.value = wanted;
        commands.trigger(Edited::done(row, Value::Whole(wanted)));
    }
}

/// The rows that can be dragged: held down and usable.
type Held<'w, 's> =
    Query<'w, 's, &'static mut Slider, (With<Pressed>, Without<InteractionDisabled>)>;

/// Follows the pointer while it holds a slider that it pressed on the track: the share goes
/// where the pointer is along the track, also once it has left the track.
pub(in crate::ui) fn drag(
    mouse: Res<ButtonInput<MouseButton>>,
    tracks: Query<(Entity, &RelativeCursorPosition), With<SliderTrack>>,
    parents: Query<&ChildOf>,
    mut sliders: Held,
    (mut grabbed, mut commands): (Local<Option<Entity>>, Commands),
) {
    if !mouse.pressed(MouseButton::Left) {
        *grabbed = None;
        return;
    }
    for (track, pointer) in &tracks {
        let mut above = parents.iter_ancestors(track);
        let Some(row) = above.find(|entity| sliders.contains(*entity)) else {
            continue;
        };
        if grabbed.is_none() && pointer.cursor_over() {
            *grabbed = Some(track);
        }
        let (Some(at), Ok(mut slider)) = (pointer.normalized, sliders.get_mut(row)) else {
            continue;
        };
        let wanted = slider.pointed(at.x);
        if *grabbed == Some(track) && wanted != slider.value {
            slider.value = wanted;
            let value = Value::Share(wanted);
            commands.trigger(Edited {
                source: row,
                value,
                last: false,
            });
        }
    }
}

/// The filled part and the knob of a track, and whether it is the knob.
type Parts<'w, 's> =
    Query<'w, 's, (&'static mut Node, Has<SliderKnob>), Or<(With<SliderFill>, With<SliderKnob>)>>;

/// Moves the knob and sizes the filled part of every slider that changed.
pub(in crate::ui) fn show(
    sliders: Query<(Entity, &Slider), Changed<Slider>>,
    kids: Query<&Children>,
    mut parts: Parts,
) {
    for (entity, slider) in &sliders {
        let share = percent(slider.value * 100.0);
        for child in kids.iter_descendants(entity) {
            match parts.get_mut(child) {
                Ok((mut node, true)) => node.left = share,
                Ok((mut node, false)) => node.width = share,
                Err(_) => {}
            }
        }
    }
}

/// The steppers and the sliders whose value changed.
type Moved<'w, 's> = (
    Query<'w, 's, (Entity, &'static Stepper), Changed<Stepper>>,
    Query<'w, 's, (Entity, &'static Slider), Changed<Slider>>,
);

/// Prints the value of every stepper and of every slider that changed.
pub(in crate::ui) fn print(
    (steppers, sliders): Moved,
    kids: Query<&Children>,
    mut readouts: Query<&mut Text, With<Readout>>,
) {
    let stepped = steppers.iter().map(|(row, stepper)| (row, stepper.shown()));
    let slid = sliders.iter().map(|(row, slider)| (row, slider.shown()));
    for (row, words) in stepped.chain(slid) {
        for child in kids.iter_descendants(row) {
            if let Ok(mut text) = readouts.get_mut(child) {
                text.set_if_neq(Text(words.clone()));
            }
        }
    }
}
