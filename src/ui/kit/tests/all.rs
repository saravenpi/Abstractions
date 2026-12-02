//! Every component of the kit under one root, for the tests that walk them all.

use bevy::prelude::*;

use super::family;
use crate::ui::{
    BadgeTone, Icon, Question, Skin, Slider, Stepper, TextField, badge, busy, button, button_large,
    choice, dialog, glass_card, icon_button, key_button, list_row, progress, search_field, slider,
    stat_card, stepper, tabs, text_field, toggle,
};

/// Spawns the buttons and the controls under `parent`.
fn controls(parent: &mut ChildSpawner) {
    let faces = || vec![(Some(Icon::Sun), "One".to_string()), (None, "Two".into())];
    for skin in [Skin::Primary, Skin::Glass, Skin::Ghost, Skin::Danger] {
        parent.spawn(button(0, Icon::Play, "Do", skin));
        parent.spawn(key_button(Icon::Play, "Do", "Enter", skin));
        parent.spawn(icon_button(Icon::Close, "Close", skin));
    }
    parent.spawn(button_large(0, None, "Play", Skin::Primary));
    parent.spawn(toggle(0, Icon::Eye, "Show", true));
    parent.spawn(stepper(0, None, "Quality", Stepper::range(2, 0, 4)));
    parent.spawn(slider(0, Icon::Volume, "Volume", Slider::at(0.4)));
    parent.spawn(choice(0, 1, faces()));
    parent.spawn(tabs(0, 0, faces()));
    parent.spawn(text_field(0, TextField::new("Name", 16)));
    parent.spawn(search_field(0, TextField::new("Search", 16)));
}

/// Spawns every component of the kit under one root and returns it with everything under it.
pub(super) fn everything(app: &mut App) -> Vec<Entity> {
    let question = Question {
        title: "Delete?",
        reason: "It is lost.",
        confirm: "Delete",
        danger: true,
    };
    let root = app
        .world_mut()
        .spawn(Node::default())
        .with_children(|parent| {
            controls(parent);
            parent.spawn(list_row(0, Icon::Planet, ("World", "2 hours"), "Play"));
            parent.spawn(glass_card());
            parent.spawn(stat_card("Worlds", "12", "3 this week"));
            parent.spawn(progress(0.5));
            parent.spawn(busy());
            for tone in [BadgeTone::Neutral, BadgeTone::Accent, BadgeTone::Warn] {
                parent.spawn(badge("New", tone));
            }
            parent.spawn(badge("Lost", BadgeTone::Danger));
            parent.spawn(dialog(question, None));
        })
        .id();
    app.update();
    family(app.world(), root)
}
