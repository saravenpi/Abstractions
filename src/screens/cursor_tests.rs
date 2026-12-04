//! Tests of the cursor grab: the pointer is locked only while the window has the focus, the
//! player walks and has clicked into the game with either button, and free while a screen that
//! takes the mouse is open, the chest included, or while another window is in front. Only the
//! left click that brings the window forward is swallowed.

use bevy::prelude::*;
use bevy::window::CursorGrabMode;

use super::cursor::{Focus, grabbed, swallowed, taken};
use super::cursor_rig::{app, chest, click, click_with, cursor, focus, moved};
use crate::craft::chest::ChestScreen;

/// The cursor shown and free.
const FREE: (bool, CursorGrabMode) = (true, CursorGrabMode::None);

/// The cursor hidden and locked.
const LOCKED: (bool, CursorGrabMode) = (false, CursorGrabMode::Locked);

/// Nothing grabs the cursor on its own: the first click in a window that has the focus does, and
/// that click also reaches the game, so a first left click breaks or strikes as any other.
#[test]
fn the_first_click_captures_the_cursor_and_acts() {
    let mut app = app();
    assert_eq!(cursor(&mut app), FREE);
    assert!(click(&mut app), "the capture click was swallowed");
    assert_eq!(cursor(&mut app), LOCKED);
    assert!(click(&mut app), "a click while captured is a normal click");
}

/// The right mouse button captures the pointer too, and its click always reaches the game: a
/// door used by a right click leaves the mouse turning the view.
#[test]
fn a_right_click_captures_the_cursor_and_acts() {
    let mut app = app();
    assert!(
        click_with(&mut app, MouseButton::Right),
        "the use was swallowed"
    );
    assert_eq!(cursor(&mut app), LOCKED);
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
/// next click does. A left click in the frames the focus comes back is the click that brought the
/// window forward, and is swallowed; one a few frames later acts, as after switching windows
/// from the keyboard.
#[test]
fn losing_focus_frees_the_cursor_until_a_click() {
    let mut app = app();
    click(&mut app);
    focus(&mut app, false);
    assert_eq!(cursor(&mut app), FREE);
    assert!(
        !click(&mut app),
        "a click on a window in the back reached the game"
    );
    assert_eq!(cursor(&mut app), FREE, "an unfocused window grabbed");
    focus(&mut app, true);
    assert_eq!(cursor(&mut app), FREE, "the focus alone grabbed");
    assert!(
        !click(&mut app),
        "the click that brought the window forward struck"
    );
    assert_eq!(cursor(&mut app), LOCKED);
    focus(&mut app, false);
    focus(&mut app, true);
    app.update();
    app.update();
    assert!(
        click(&mut app),
        "a click into a window focused a while ago was swallowed"
    );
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

/// The rule itself: all three must hold to grab, and only the focus keeps a capture. A left click
/// is swallowed only in control, uncaptured, and fresh: without the focus or in the two frames it
/// comes back.
#[test]
fn the_rule_needs_focus_control_and_a_capture() {
    assert!(grabbed(true, true, true));
    assert!(!grabbed(false, true, true));
    assert!(!grabbed(true, false, true));
    assert!(!grabbed(true, true, false));
    assert!(taken(true, false, true));
    assert!(taken(true, true, false));
    assert!(!taken(false, true, true));
    assert!(swallowed(true, true, false, true));
    assert!(!swallowed(false, true, false, true));
    assert!(!swallowed(true, false, false, true));
    assert!(!swallowed(true, true, true, true));
    let mut focus = Focus::default();
    assert!(!focus.fresh(true), "a window that starts focused is fresh");
    assert!(focus.fresh(false));
    assert!(focus.fresh(true) && focus.fresh(true) && !focus.fresh(true));
}
