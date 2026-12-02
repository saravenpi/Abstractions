//! The kit: the reusable components every screen is built from, on top of the rows, sections
//! and pages of `ui`. Buttons are pills, containers are rounded, nothing has a border, and
//! every colour is a token of the theme. `handoff/specs/ui-system.md` says when to use each.
//!
//! A control keeps its own value in its component, shows it, and tells its screen with
//! [`Edited`]. A dialog answers with [`Answered`].

pub mod button;
pub mod choice;
pub mod dialog;
mod dim;
pub mod edit;
pub mod field;
pub mod field_keys;
pub mod progress;
pub mod shape;
pub mod skin;
pub mod slider;
pub mod steer;
pub mod stepper;
pub mod surface;
#[cfg(test)]
mod tests;
pub mod toggle;
mod values;

use bevy::ecs::schedule::common_conditions::any_component_removed;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::ui::style;

/// Registers what answers an activated control.
fn observers(app: &mut App) {
    app.add_observer(toggle::flip)
        .add_observer(values::press)
        .add_observer(choice::pick)
        .add_observer(field_keys::clear)
        .add_observer(dialog::answer);
}

/// Registers the keys of the controls: typing in a field, Left and Right, and the dialog.
fn keys(app: &mut App) {
    app.add_systems(
        Update,
        (
            field_keys::type_keys.run_if(any_with_component::<field::TextField>),
            field_keys::leave
                .run_if(field_keys::field_focused)
                .run_if(not(dialog::dialog_open)),
            (steer::step, steer::along)
                .run_if(steer::asked)
                .run_if(not(field_keys::field_focused))
                .run_if(not(dialog::dialog_open)),
            dialog::keys.run_if(dialog::dialog_open),
            values::drag.run_if(any_with_component::<slider::Slider>),
        ),
    );
}

/// Registers the painting of the pills and of what each control shows.
fn shows(app: &mut App) {
    app.add_systems(
        Update,
        (
            (skin::faces, skin::inks)
                .chain()
                .run_if(any_with_component::<skin::Skin>)
                .after(style::focus_on_hover),
            toggle::show.run_if(any_with_component::<toggle::Toggle>),
            values::show.run_if(any_with_component::<slider::Slider>),
            values::print.run_if(any_with_component::<stepper::Readout>),
            choice::show.run_if(any_with_component::<choice::Choice>),
            progress::show.run_if(any_with_component::<progress::Progress>),
            progress::sweep.run_if(any_with_component::<progress::Busy>),
            field_keys::show.run_if(field_keys::stale),
            dim::dim
                .run_if(any_with_component::<InteractionDisabled>)
                .after(style::paint_texts),
            dim::undim.run_if(any_component_removed::<InteractionDisabled>),
        ),
    );
}

/// Registers the kit: its observers, its keys and what paints it.
pub(super) fn plugin(app: &mut App) {
    observers(app);
    keys(app);
    shows(app);
}
