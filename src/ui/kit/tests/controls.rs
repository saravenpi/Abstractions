//! The controls at work: each one changes with the keyboard and with a click, shows its new
//! value, tells its screen, shows the focus, and does nothing while disabled.

use bevy::input::keyboard::Key;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::{Told, activate, app, family, focus, press, tap};
use crate::ui::{
    Choice, ChoiceOption, ClearField, Edited, Face, FieldText, Icon, Look, Readout, Selected, Skin,
    Slider, Step, Stepper, SwitchTrack, TextField, Toggle, Value, button, choice, search_field,
    slider, stepper, tabs, theme, toggle,
};

/// Returns the entities under `root` that carry `C`, in the order they were spawned.
fn parts<C: Component>(app: &App, root: Entity) -> Vec<Entity> {
    let world = app.world();
    family(world, root)
        .into_iter()
        .filter(|entity| world.get::<C>(*entity).is_some())
        .collect()
}

/// Returns the last change a control told its screen.
fn last(app: &App) -> Edited {
    let told = app.world().resource::<Told>();
    told.edits.last().cloned().expect("a control told a change")
}

/// A toggle flips on activation, tells its screen, and moves its knob to the other end. A
/// disabled one stays as it is.
#[test]
fn a_toggle_flips_and_shows_it() {
    let mut app = app();
    let row = app
        .world_mut()
        .spawn(toggle(0, Icon::Eye, "Show", false))
        .id();
    activate(&mut app, row);
    assert_eq!(app.world().get::<Toggle>(row), Some(&Toggle(true)));
    assert_eq!(last(&app), Edited::done(row, Value::Flag(true)));
    let track = parts::<SwitchTrack>(&app, row)[0];
    let node = app.world().get::<Node>(track).expect("a track");
    assert_eq!(node.justify_content, JustifyContent::FlexEnd);
    let fill = app.world().get::<BackgroundColor>(track).expect("a fill");
    assert_eq!(fill.0, theme::ACCENT);
    app.world_mut().entity_mut(row).insert(InteractionDisabled);
    activate(&mut app, row);
    assert_eq!(app.world().get::<Toggle>(row), Some(&Toggle(true)));
}

/// A stepper steps with Left and Right while it has the focus, with its two buttons, and wraps
/// on Enter. Its readout follows.
#[test]
fn a_stepper_steps_by_keys_and_by_its_buttons() {
    let mut app = app();
    let names = &["Low", "Medium", "High"];
    let row = app
        .world_mut()
        .spawn(stepper(0, None, "Quality", Stepper::named(1, names)))
        .id();
    focus(&mut app, row);
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(last(&app), Edited::done(row, Value::Whole(2)));
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(app.world().get::<Stepper>(row).map(|s| s.value), Some(2));
    let down = parts::<Step>(&app, row)[0];
    activate(&mut app, down);
    activate(&mut app, down);
    assert_eq!(last(&app), Edited::done(row, Value::Whole(0)));
    let readout = parts::<Readout>(&app, row)[0];
    assert_eq!(
        app.world().get::<Text>(readout).map(|t| t.0.as_str()),
        Some("Low")
    );
    tap(&mut app, KeyCode::ArrowRight);
    tap(&mut app, KeyCode::ArrowRight);
    activate(&mut app, row);
    assert_eq!(last(&app), Edited::done(row, Value::Whole(0)));
}

/// A slider moves by a step with Left and Right while it has the focus, and prints its value.
/// Without the focus the keys leave it alone.
#[test]
fn a_slider_moves_by_keys() {
    let mut app = app();
    let row = app
        .world_mut()
        .spawn(slider(0, Icon::Volume, "Volume", Slider::at(0.5)))
        .id();
    tap(&mut app, KeyCode::ArrowLeft);
    assert_eq!(app.world().get::<Slider>(row).map(|s| s.value), Some(0.5));
    focus(&mut app, row);
    tap(&mut app, KeyCode::ArrowLeft);
    let value = app.world().get::<Slider>(row).expect("a slider").value;
    assert!((value - 0.4).abs() < 1e-5, "{value}");
    let readout = parts::<Readout>(&app, row)[0];
    assert_eq!(
        app.world().get::<Text>(readout).map(|t| t.0.as_str()),
        Some("40%")
    );
    assert!(matches!(last(&app).value, Value::Share(_)));
}

/// Activating an option of a choice list chooses it alone, and Left and Right walk the focus
/// along a row of tabs without choosing.
#[test]
fn a_choice_picks_one_and_tabs_walk() {
    let mut app = app();
    let faces = || vec![(None, "One".to_string()), (None, "Two".to_string())];
    let list = app.world_mut().spawn(choice(0, 0, faces())).id();
    let options = parts::<ChoiceOption>(&app, list);
    activate(&mut app, options[1]);
    assert_eq!(app.world().get::<Choice>(list), Some(&Choice(1)));
    assert_eq!(last(&app), Edited::done(list, Value::Index(1)));
    let chosen = |app: &App, at: usize| app.world().get::<Selected>(options[at]).map(|s| s.0);
    assert_eq!(
        (chosen(&app, 0), chosen(&app, 1)),
        (Some(false), Some(true))
    );
    let row = app.world_mut().spawn(tabs(0, 0, faces())).id();
    let pills = parts::<ChoiceOption>(&app, row);
    focus(&mut app, pills[0]);
    tap(&mut app, KeyCode::ArrowRight);
    let focused = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get();
    assert_eq!(focused, Some(pills[1]));
    assert_eq!(app.world().get::<Choice>(row), Some(&Choice(0)));
    tap(&mut app, KeyCode::ArrowRight);
    let focused = app
        .world()
        .resource::<bevy::input_focus::InputFocus>()
        .get();
    assert_eq!(focused, Some(pills[1]), "the row stops at its end");
}

/// A field types only while it has the focus, shows a caret then, tells every change and a
/// finished one on Enter, and its clear button empties it.
#[test]
fn a_field_types_while_focused() {
    let mut app = app();
    let field = TextField::new("Search", 3);
    let entity = app.world_mut().spawn(search_field(0, field)).id();
    press(
        &mut app,
        KeyCode::KeyA,
        Key::Character("a".into()),
        Some("a"),
    );
    assert_eq!(
        app.world().get::<TextField>(entity).map(|f| f.value.len()),
        Some(0)
    );
    focus(&mut app, entity);
    for letter in ["a", "b", "c", "d"] {
        press(
            &mut app,
            KeyCode::KeyA,
            Key::Character(letter.into()),
            Some(letter),
        );
    }
    tap(&mut app, KeyCode::Backspace);
    let shown = parts::<FieldText>(&app, entity)[0];
    assert_eq!(
        app.world().get::<Text>(shown).map(|t| t.0.as_str()),
        Some("ab_")
    );
    tap(&mut app, KeyCode::Enter);
    let done = Edited::done(entity, Value::Words("ab".into()));
    assert_eq!(last(&app), done);
    let clear = parts::<ClearField>(&app, entity)[0];
    activate(&mut app, clear);
    assert_eq!(
        last(&app),
        Edited::done(entity, Value::Words(String::new()))
    );
}

/// The focus shows on every kind of control by its fill: a pill and a row both change their
/// look and their fill when they get it, and lose both when it goes.
#[test]
fn the_focus_shows_on_pills_and_rows() {
    let mut app = app();
    let pill = app
        .world_mut()
        .spawn(button(0, None, "Do", Skin::Glass))
        .id();
    let row = app.world_mut().spawn(toggle(0, None, "Show", true)).id();
    app.update();
    let fill = |app: &App, entity| app.world().get::<BackgroundColor>(entity).map(|f| f.0);
    assert_eq!(fill(&app, pill), Some(theme::GLASS));
    assert_eq!(fill(&app, row), Some(Color::NONE));
    focus(&mut app, pill);
    assert_eq!(fill(&app, pill), Some(theme::GLASS_RAISED));
    assert_eq!(
        app.world().get::<Face>(pill).map(|f| f.look),
        Some(Look::Active)
    );
    focus(&mut app, row);
    assert_eq!(fill(&app, pill), Some(theme::GLASS));
    assert_eq!(fill(&app, row), Some(theme::HOVER));
    assert_eq!(app.world().get::<Look>(row), Some(&Look::Active));
}
