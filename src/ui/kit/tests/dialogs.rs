//! The dialog at work: the focus lands on Cancel, the keys go from one answer to the other,
//! Escape cancels, an answer closes it and gives the focus back, and a disabled row is dimmed.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::ui::InteractionDisabled;

use super::{Told, activate, app, family, focus, tap};
use crate::ui::{
    Answer, Answered, Cancels, Dialog, Question, Skin, Tone, button, dialog, theme, toggle,
};

/// The question the tests ask.
const QUESTION: Question = Question {
    title: "Delete this world?",
    reason: "Its 12 hours of play are lost.",
    confirm: "Delete",
    danger: true,
};

/// Returns the answer of the dialog `root` that confirms, or the one that cancels.
fn answer(app: &App, root: Entity, confirms: bool) -> Entity {
    let world = app.world();
    family(world, root)
        .into_iter()
        .find(|entity| world.get::<Answer>(*entity) == Some(&Answer(confirms)))
        .expect("a dialog has both answers")
}

/// Returns what has the focus.
fn focused(app: &App) -> Option<Entity> {
    app.world().resource::<InputFocus>().get()
}

/// A dialog opens with the focus on Cancel, which sounds like a cancel, and its confirming
/// answer is a danger pill. The arrows and Tab go to the other answer and back.
#[test]
fn a_dialog_opens_on_cancel_and_the_keys_switch() {
    let mut app = app();
    let root = app.world_mut().spawn(dialog(QUESTION, None)).id();
    app.update();
    let (cancel, confirm) = (answer(&app, root, false), answer(&app, root, true));
    assert_eq!(focused(&app), Some(cancel));
    assert!(app.world().get::<Cancels>(cancel).is_some());
    assert_eq!(app.world().get::<Skin>(confirm), Some(&Skin::Danger));
    tap(&mut app, KeyCode::ArrowRight);
    assert_eq!(focused(&app), Some(confirm));
    tap(&mut app, KeyCode::Tab);
    assert_eq!(focused(&app), Some(cancel));
}

/// Escape cancels: the screen is told, the dialog is gone and the focus is back on what
/// opened it.
#[test]
fn escape_cancels_a_dialog() {
    let mut app = app();
    let opener = app
        .world_mut()
        .spawn(button(0, None, "Delete", Skin::Danger))
        .id();
    focus(&mut app, opener);
    let root = app.world_mut().spawn(dialog(QUESTION, Some(opener))).id();
    app.update();
    assert_ne!(focused(&app), Some(opener));
    tap(&mut app, KeyCode::Escape);
    let told = app.world().resource::<Told>();
    let wanted = Answered {
        dialog: root,
        confirmed: false,
    };
    assert_eq!(told.answers, vec![wanted]);
    assert!(app.world().get_entity(root).is_err());
    assert_eq!(focused(&app), Some(opener));
}

/// Activating the confirming answer tells the screen so, once, and closes the dialog.
#[test]
fn confirming_answers_a_dialog() {
    let mut app = app();
    let root = app.world_mut().spawn(dialog(QUESTION, None)).id();
    app.update();
    let confirm = answer(&app, root, true);
    activate(&mut app, confirm);
    let told = app.world().resource::<Told>();
    assert_eq!(told.answers.len(), 1);
    assert!(told.answers[0].confirmed);
    let mut open = app.world_mut().query::<&Dialog>();
    assert_eq!(open.iter(app.world()).count(), 0);
    assert_eq!(focused(&app), None);
}

/// A disabled row prints its texts in the disabled colour, and in their own again once it can
/// be used.
#[test]
fn a_disabled_row_is_dimmed() {
    let mut app = app();
    let row = app.world_mut().spawn(toggle(0, None, "Show", true)).id();
    app.world_mut().entity_mut(row).insert(InteractionDisabled);
    app.update();
    let texts = |app: &App| -> Vec<Color> {
        let world = app.world();
        family(world, row)
            .into_iter()
            .filter(|entity| world.get::<Tone>(*entity).is_some())
            .filter_map(|entity| world.get::<TextColor>(entity).map(|colour| colour.0))
            .collect()
    };
    assert!(!texts(&app).is_empty());
    assert!(texts(&app).iter().all(|colour| *colour == theme::TEXT_OFF));
    app.world_mut()
        .entity_mut(row)
        .remove::<InteractionDisabled>();
    app.update();
    app.update();
    assert!(texts(&app).iter().all(|colour| *colour == theme::TEXT_2));
}
