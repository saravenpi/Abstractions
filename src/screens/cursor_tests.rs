//! Tests of the cursor grab: the pointer is locked only while the window has the focus, the
//! player walks and has clicked into the game, and free while a screen that takes the mouse is
//! open, the chest included, or while another window is in front.

use bevy::prelude::*;
use bevy::window::CursorGrabMode;

use super::cursor::{grabbed, taken};
use super::cursor_rig::{app, chest, click, cursor, focus, moved};
use crate::craft::chest::ChestScreen;

/// The cursor shown and free.
const FREE: (bool, CursorGrabMode) = (true, CursorGrabMode::None);

/// The cursor hidden and locked.
const LOCKED: (bool, CursorGrabMode) = (false, CursorGrabMode::Locked);

/// Nothing grabs the cursor on its own: the first click in the game does, and that click is
/// swallowed, so it does not also strike.
#[test]
fn the_first_click_captures_the_cursor_and_is_swallowed() {
    let mut app = app();
    assert_eq!(cursor(&mut app), FREE);
    assert!(!click(&mut app), "the capture click reached the game");
    assert_eq!(cursor(&mut app), LOCKED);
    assert!(click(&mut app), "a click while captured is a normal click");
}

/// Walking, the cursor is hidden and locked. With a chest open it shows and moves freely, so
/// both grids take the mouse, and it is locked again once the chest closes.
#[test]
fn the_chest_screen_leaves_the_cursor_visible() {
    let mut app = app();
    click(&mut app);
    assert_eq!(cursor(&mut app), LOCKED);
    chest(&mut app, ChestScreen::Open);
    assert_eq!(cursor(&mut app), FREE);
    chest(&mut app, ChestScreen::Closed);
    assert_eq!(cursor(&mut app), LOCKED);
}

/// Losing the focus frees the cursor in the same frame. Getting it back does not grab: the
/// next click does.
#[test]
fn losing_focus_frees_the_cursor_until_a_click() {
    let mut app = app();
    click(&mut app);
    focus(&mut app, false);
    assert_eq!(cursor(&mut app), FREE);
    click(&mut app);
    assert_eq!(cursor(&mut app), FREE, "an unfocused window grabbed");
    focus(&mut app, true);
    app.update();
    assert_eq!(cursor(&mut app), FREE, "the focus alone grabbed");
    assert!(!click(&mut app));
    assert_eq!(cursor(&mut app), LOCKED);
}

/// A screen closed while the window is in the back does not grab the cursor.
#[test]
fn closing_a_screen_unfocused_does_not_grab() {
    let mut app = app();
    click(&mut app);
    chest(&mut app, ChestScreen::Open);
    focus(&mut app, false);
    chest(&mut app, ChestScreen::Closed);
    assert_eq!(cursor(&mut app), FREE);
}

/// A click on an open screen reaches the screen, and the cursor is grabbed once it closes.
#[test]
fn a_click_on_a_screen_is_kept() {
    let mut app = app();
    chest(&mut app, ChestScreen::Open);
    assert!(click(&mut app), "a click on the chest was swallowed");
    assert_eq!(cursor(&mut app), FREE);
    chest(&mut app, ChestScreen::Closed);
    assert_eq!(cursor(&mut app), LOCKED);
}

/// While the cursor is free the mouse turns nothing; once captured it turns the view.
#[test]
fn the_mouse_turns_only_while_grabbed() {
    let mut app = app();
    let delta = Vec2::new(12.0, -4.0);
    assert_eq!(moved(&mut app, delta), Vec2::ZERO);
    click(&mut app);
    assert_eq!(moved(&mut app, delta), delta);
    focus(&mut app, false);
    assert_eq!(moved(&mut app, delta), Vec2::ZERO);
}

/// The rule itself: all three must hold to grab, and only the focus keeps a capture.
#[test]
fn the_rule_needs_focus_control_and_a_capture() {
    assert!(grabbed(true, true, true));
    assert!(!grabbed(false, true, true));
    assert!(!grabbed(true, false, true));
    assert!(!grabbed(true, true, false));
    assert!(taken(true, false, true));
    assert!(taken(true, true, false));
    assert!(!taken(false, true, true));
}
