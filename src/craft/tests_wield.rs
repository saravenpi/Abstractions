//! Tests of picking the hotbar slot: the wheel steps one slot a notch, up to the slot before and
//! down to the slot after, round the bar, keeps a part notch of a device that scrolls by pixels,
//! and a number key wins over the wheel.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;

use super::pack::{Pack, SLOTS};
use super::wield::{choose, scrolled};

/// One notch down goes to the next slot, one up to the slot before, round the ends of the bar.
#[test]
fn the_wheel_steps_round_the_bar() {
    assert_eq!(scrolled(2, -1.0), (3, 0.0));
    assert_eq!(scrolled(2, 1.0), (1, 0.0));
    assert_eq!(scrolled(0, 1.0), (SLOTS - 1, 0.0));
    assert_eq!(scrolled(SLOTS - 1, -1.0), (0, 0.0));
    assert_eq!(scrolled(2, 0.0), (2, 0.0));
    let (slot, left) = scrolled(2, -0.5);
    assert_eq!(slot, 2);
    assert!((left + 0.5).abs() < 1e-6);
}

/// Returns an app that picks the slot, with the wheel turned `notches` lines this frame.
fn app(notches: f32) -> App {
    let mut app = App::new();
    let wheel = AccumulatedMouseScroll {
        unit: MouseScrollUnit::Line,
        delta: Vec2::new(0.0, notches),
    };
    app.init_resource::<Pack>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(wheel)
        .add_systems(Update, choose);
    app
}

/// A notch down holds the next slot; a number key pressed in the same frame wins.
#[test]
fn the_wheel_holds_the_next_slot() {
    let mut app = app(-1.0);
    app.update();
    assert_eq!(app.world().resource::<Pack>().bar.held, 1);
    let mut app = app_with_key(-1.0, KeyCode::Digit5);
    app.update();
    assert_eq!(app.world().resource::<Pack>().bar.held, 4);
}

/// Returns the app of [`app`] with `key` pressed this frame.
fn app_with_key(notches: f32, key: KeyCode) -> App {
    let mut app = app(notches);
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(key);
    app
}
