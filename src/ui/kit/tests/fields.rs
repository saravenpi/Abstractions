//! The text fields at work: typing goes to the field that has the focus, stops at its cap, and
//! the clear button of a search field empties it.

use bevy::input::keyboard::Key;
use bevy::prelude::*;

use super::controls::{last, parts};
use super::{Told, activate, app, focus, press, tap};
use crate::ui::{ClearField, Edited, FieldText, TextField, Value, search_field};

/// Types each of `letters` into whatever has the focus.
fn type_in(app: &mut App, letters: &[&str]) {
    for letter in letters {
        let logical = Key::Character((*letter).into());
        press(app, KeyCode::KeyA, logical, Some(letter));
    }
}

/// A field types only while it has the focus, stops at its cap, shows a caret, and tells a
/// finished change on Enter.
#[test]
fn a_field_types_while_focused() {
    let mut app = app();
    let field = TextField::new("Search", 3);
    let entity = app.world_mut().spawn(search_field(0, field)).id();
    type_in(&mut app, &["a"]);
    let held = |app: &App| {
        app.world()
            .get::<TextField>(entity)
            .map(|f| f.value.clone())
    };
    assert_eq!(held(&app), Some(String::new()));
    focus(&mut app, entity);
    type_in(&mut app, &["a", "b", "c", "d"]);
    assert_eq!(held(&app), Some("abc".to_string()));
    tap(&mut app, KeyCode::Backspace);
    let shown = parts::<FieldText>(&app, entity)[0];
    let printed = app.world().get::<Text>(shown).map(|text| text.0.clone());
    assert_eq!(printed, Some("ab_".to_string()));
    tap(&mut app, KeyCode::Enter);
    assert_eq!(last(&app), Edited::done(entity, Value::Words("ab".into())));
}

/// The clear button of a search field empties it and tells its screen.
#[test]
fn a_search_field_clears() {
    let mut app = app();
    let field = TextField::new("Search", 8).holding("moss");
    let entity = app.world_mut().spawn(search_field(0, field)).id();
    let clear = parts::<ClearField>(&app, entity)[0];
    activate(&mut app, clear);
    let empty = Edited::done(entity, Value::Words(String::new()));
    assert_eq!(last(&app), empty);
    activate(&mut app, clear);
    assert_eq!(app.world().resource::<Told>().edits.len(), 1);
}
