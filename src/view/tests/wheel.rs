//! Tests of the wheel and the view keys: on foot the wheel picks the hotbar slot and leaves the
//! zoom alone, in the air and in the ship it zooms, and F5 switches the view as the view key does.

use bevy::input::ButtonState;
use bevy::input::keyboard::{Key, KeyboardInput, NativeKey};
use bevy::prelude::*;

use super::super::keys::zooms;
use super::super::tune::VIEW_KEY;
use super::app::{game, play};
use crate::view::{Enabled, Kind, ViewMode, ViewPrefs};

/// The wheel zooms in the air and in the ship, and not on foot.
#[test]
fn the_wheel_zooms_off_the_ground_only() {
    assert_eq!(zooms(Kind::OnFoot, 2.0), 0.0);
    assert_eq!(zooms(Kind::Flying, 2.0), 2.0);
    assert_eq!(zooms(Kind::Ship, -1.0), -1.0);
}

/// Returns the press or the release of F5 as the window sends it.
fn f5(state: ButtonState) -> KeyboardInput {
    KeyboardInput {
        key_code: VIEW_KEY,
        logical_key: Key::Unidentified(NativeKey::Unidentified),
        state,
        text: None,
        repeat: false,
        window: Entity::PLACEHOLDER,
    }
}

/// F5 switches the view on foot from third person to first, and back.
#[test]
fn f5_switches_the_view() {
    let (mut app, _) = game();
    app.insert_resource(Enabled(true));
    play(&mut app, 2);
    assert_eq!(app.world().resource::<ViewPrefs>().on_foot, ViewMode::Third);
    for wanted in [ViewMode::First, ViewMode::Third] {
        app.world_mut().write_message(f5(ButtonState::Pressed));
        app.update();
        assert_eq!(app.world().resource::<ViewPrefs>().on_foot, wanted);
        app.world_mut().write_message(f5(ButtonState::Released));
        app.update();
    }
}
