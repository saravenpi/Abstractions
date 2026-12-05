//! Tests of the search over the list of the pack: what is typed in its field narrows the list,
//! another field does not, and while a field has the focus the keys of the screen stand down.

use bevy::input_focus::{FocusCause, InputFocus};
use bevy::prelude::*;

use super::super::bench::Bench;
use super::super::view::Finder;
use super::{typed, typing};
use crate::ui::{Edited, TextField, Value};

/// Returns an app that answers a change of a field with [`typed`], with a search field and
/// another field, and the two entities.
fn app() -> (App, Entity, Entity) {
    let mut app = App::new();
    app.init_resource::<Bench>()
        .init_resource::<InputFocus>()
        .add_observer(typed);
    let finder = app
        .world_mut()
        .spawn((Finder, TextField::new("Search", 24)))
        .id();
    let other = app.world_mut().spawn(TextField::new("Name", 24)).id();
    (app, finder, other)
}

/// Sends that the field `source` now holds `words`.
fn type_in(app: &mut App, source: Entity, words: &str) {
    let value = Value::Words(words.to_string());
    app.world_mut().trigger(Edited {
        source,
        value,
        last: false,
    });
}

/// The words typed in the search field become the search of the list; another field leaves it.
#[test]
fn typing_in_the_search_narrows_the_list() {
    let (mut app, finder, other) = app();
    type_in(&mut app, finder, "pick");
    assert_eq!(app.world().resource::<Bench>().pack_search, "pick");
    type_in(&mut app, other, "robot");
    assert_eq!(app.world().resource::<Bench>().pack_search, "pick");
    type_in(&mut app, finder, "");
    assert_eq!(app.world().resource::<Bench>().pack_search, "");
}

/// The keys of the screen stand down while a field has the focus, and act again once it has not.
#[test]
fn the_keys_stand_down_while_a_field_is_focused() {
    let (mut app, finder, _) = app();
    let world = app.world_mut();
    let asked = |world: &mut World| world.run_system_cached(typing).unwrap_or(false);
    assert!(!asked(world));
    world
        .resource_mut::<InputFocus>()
        .set(finder, FocusCause::Pressed);
    assert!(asked(world));
    world.resource_mut::<InputFocus>().clear();
    assert!(!asked(world));
}
