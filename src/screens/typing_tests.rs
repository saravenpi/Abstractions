//! A text entry takes the keys from the game: while a field has the focus or the map types into
//! its search, [`in_control`](super::in_control) is false, so no key of the player, the ship or
//! the gear fires.

use bevy::input_focus::InputFocus;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;

use super::{Screen, in_control};
use crate::ui::{TextField, Typing};

/// Returns an app in the world with no screen over it.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(Screen::Gameplay);
    app.update();
    app
}

/// Returns whether the keys drive the player now.
fn held(app: &mut App) -> bool {
    app.world_mut()
        .run_system_cached(in_control)
        .expect("in_control runs")
}

/// The keys are the player's in the world, and not while the map types into its search.
#[test]
fn the_map_search_takes_the_keys() {
    let mut app = app();
    assert!(held(&mut app), "the world alone");
    app.insert_resource(Typing::Search);
    assert!(!held(&mut app), "the map search types");
    app.insert_resource(Typing::Off);
    assert!(held(&mut app), "the map search let go");
}

/// A focused text field takes the keys; a focus on anything else leaves them to the player.
#[test]
fn a_focused_field_takes_the_keys() {
    let mut app = app();
    let field = app.world_mut().spawn(TextField::new("Name", 12)).id();
    let other = app.world_mut().spawn_empty().id();
    app.insert_resource(InputFocus::from_entity(other));
    assert!(held(&mut app), "focus on no field");
    app.insert_resource(InputFocus::from_entity(field));
    assert!(!held(&mut app), "focus on a field");
}
