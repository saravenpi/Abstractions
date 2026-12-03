//! Tests of the buttons of the hands: the left button swings, the right one held guards with a
//! tool or draws a spear made to be thrown back, as a trident in Minecraft, and a right press that
//! used what the robot aims at does neither. A dig under the crosshair takes the left button.

use bevy::prelude::*;

use super::super::act::Ask;
use super::super::dir::Dir;
use super::{Claims, PRIMARY, SECONDARY, asked};

/// Returns the buttons with `held` down this frame, pressed on this frame.
fn pressed(held: &[MouseButton]) -> ButtonInput<MouseButton> {
    let mut buttons = ButtonInput::default();
    held.iter().for_each(|button| buttons.press(*button));
    buttons
}

/// Returns what `buttons` ask of free hands whose right button is the hand's when `secondary`,
/// holding a tool made to be thrown when `thrown`, the left button free to swing.
fn ask(buttons: &ButtonInput<MouseButton>, secondary: bool, thrown: bool) -> Ask {
    let claims = Claims {
        primary: true,
        secondary,
        thrown,
    };
    asked(buttons, claims, true, Dir::default())
}

/// Aimed at a rock, the ground or a chest that the left button breaks, a click or a hold swings
/// nothing: the dig takes the button. With a weapon drawn nothing is offered to break, and it swings.
#[test]
fn a_dig_takes_the_left_button() {
    let buttons = pressed(&[PRIMARY]);
    let claims = Claims {
        primary: false,
        secondary: true,
        thrown: false,
    };
    let dig = asked(&buttons, claims, true, Dir::default());
    assert!(!dig.strike && !dig.charge);
}

/// The left button swings and, held, charges; it never guards or throws.
#[test]
fn the_left_button_swings() {
    let left = ask(&pressed(&[PRIMARY]), true, false);
    assert!(left.strike && left.charge);
    assert!(!left.guard && !left.throw && !left.holding);
}

/// With a tool not made to be thrown, the right button held guards.
#[test]
fn the_right_button_guards_with_a_tool() {
    let right = ask(&pressed(&[SECONDARY]), true, false);
    assert!(right.guard);
    assert!(!right.throw && !right.holding && !right.strike);
}

/// With a spear made to be thrown, the right button draws it back on its press and holds the draw
/// while it stays down; it never guards. Let go, the draw is no longer held, which throws it.
#[test]
fn the_right_button_draws_a_spear_and_its_release_throws() {
    let mut buttons = pressed(&[SECONDARY]);
    let press = ask(&buttons, true, true);
    assert!(press.throw && press.holding && !press.guard);
    buttons.clear();
    let held = ask(&buttons, true, true);
    assert!(!held.throw && held.holding);
    buttons.release(SECONDARY);
    let let_go = ask(&buttons, true, true);
    assert!(!let_go.holding && !let_go.throw);
}

/// A right press that used a door, a chest or a carcass neither guards nor draws, whatever is held.
#[test]
fn a_right_press_that_used_something_leaves_the_hands_alone() {
    let buttons = pressed(&[SECONDARY]);
    for thrown in [false, true] {
        let used = ask(&buttons, false, thrown);
        assert!(!used.guard && !used.throw && !used.holding, "{thrown}");
    }
}
