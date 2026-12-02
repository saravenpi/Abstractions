//! The controls of the gallery: the rows that hold a value, the choices and the text fields.

use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use crate::ui::{
    Icon, Slider, Stepper, TextField, choice, column, rows, search_field, section, slider, stepper,
    tabs, text_field, theme, toggle,
};

/// The names a named stepper walks.
const QUALITIES: [&str; 3] = ["Low", "Medium", "High"];

/// The faces of a choice and of a row of tabs: one with a picture, two without.
fn faces() -> Vec<(Option<Icon>, String)> {
    vec![
        (Some(Icon::Eye), "Graphics".to_string()),
        (None, "Controls".to_string()),
        (None, "Audio".to_string()),
    ]
}

/// The rows that hold a value: a switch on, off and disabled, a stepper of numbers and one of
/// names, and a slider.
pub(super) fn controls() -> impl Bundle {
    let degrees = Stepper::range(90, 60, 110).by(5, "");
    let off = (
        toggle(0, None, "A disabled switch", true),
        InteractionDisabled,
    );
    let all = children![
        toggle(0, Icon::Eye, "A switch that is on", true),
        toggle(0, None, "A switch that is off", false),
        off,
        stepper(0, Icon::Eye, "A stepper of numbers", degrees),
        stepper(0, None, "A stepper of names", Stepper::named(1, &QUALITIES)),
        slider(0, Icon::Volume, "A slider", Slider::at(0.4)),
    ];
    section(Icon::Settings, "Controls", (rows(), all))
}

/// The choices and the fields: a choice list, a row of tabs, a text field empty and filled, a
/// hidden one and a search field.
pub(super) fn fields() -> impl Bundle {
    let named = TextField::new("Name of the world", 24);
    let secret = TextField::new("Password", 24).holding("secret").hidden();
    let all = children![
        choice(0, 1, faces()),
        tabs(0, 0, faces()),
        text_field(0, named.clone()),
        text_field(0, named.holding("Aster")),
        text_field(0, secret),
        search_field(0, TextField::new("Search", 24).holding("moss")),
    ];
    let body = (column(percent(100), theme::S2), all);
    section(Icon::Keyboard, "Choices and fields", body)
}
