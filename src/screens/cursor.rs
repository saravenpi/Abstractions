//! The one owner of the cursor grab. The cursor is locked and hidden only while the window has the
//! focus, the player drives the robot or the ship with no screen open ([`in_control`]), and the
//! player has captured the pointer with a click in the window.
//!
//! Losing the focus drops the capture at once, so the game never holds the mouse while another
//! window is in front: on macOS a locked cursor is detached from the mouse for the whole system,
//! not for this window alone. Getting the focus back does not grab: the next click in the game
//! does, and that click is swallowed, so clicking the window to bring it forward never strikes.
//!
//! No other file writes `CursorOptions`: `cursor_source_tests.rs` reads the sources.

use bevy::input::InputSystems;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use super::in_control;

/// The mouse button whose press captures the pointer.
pub(super) const CAPTURE: MouseButton = MouseButton::Left;

/// Whether the player captured the pointer with a click while the window had the focus. Losing
/// the focus clears it; opening or closing a screen does not.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Captured(pub bool);

/// Returns whether the cursor is grabbed: the window is `focused`, the player is in `control`
/// and has `captured` the pointer.
pub(super) fn grabbed(focused: bool, control: bool, captured: bool) -> bool {
    focused && control && captured
}

/// Returns whether the pointer is captured after this frame: the window has the focus, and the
/// pointer `was` captured or is `clicked` now.
pub(super) fn taken(focused: bool, was: bool, clicked: bool) -> bool {
    focused && (was || clicked)
}

/// Locks and hides the cursor, or frees and shows it. It writes only on a change, so the window
/// is told once and not every frame.
///
/// `Locked` is the mode winit supports on macOS and Wayland. Windows and X11 only confine the
/// cursor, and Bevy falls back to `Confined` there. Mouse look reads raw motion, so a confined
/// cursor at the edge of the window still turns the view.
fn set_cursor(cursor: &mut Mut<CursorOptions>, grabbed: bool) {
    let mode = match grabbed {
        true => CursorGrabMode::Locked,
        false => CursorGrabMode::None,
    };
    if cursor.grab_mode != mode || cursor.visible == grabbed {
        cursor.grab_mode = mode;
        cursor.visible = !grabbed;
    }
}

/// The mouse buttons and the mouse movement of this frame.
type Mouse<'w> = (
    ResMut<'w, ButtonInput<MouseButton>>,
    ResMut<'w, AccumulatedMouseMotion>,
);

/// Follows the focus and the clicks into [`Captured`], right after the input is read. The click
/// that captures the pointer while the player is in `control` is swallowed, so it neither
/// strikes, fires nor steers. While the cursor is not grabbed the mouse turns nothing.
fn follow(
    In(control): In<bool>,
    window: Single<&Window, With<PrimaryWindow>>,
    (mut buttons, mut motion): Mouse,
    mut captured: ResMut<Captured>,
) {
    let now = taken(window.focused, captured.0, buttons.just_pressed(CAPTURE));
    if control && now && !captured.0 {
        buttons.reset(CAPTURE);
    }
    if !grabbed(window.focused, control, now) && motion.delta != Vec2::ZERO {
        motion.delta = Vec2::ZERO;
    }
    captured.set_if_neq(Captured(now));
}

/// Grabs or frees the cursor of the main window by [`grabbed`]. It is the only system that
/// writes `CursorOptions`, and it runs after every screen opened or closed this frame.
fn apply(
    In(control): In<bool>,
    window: Single<(&Window, &mut CursorOptions), With<PrimaryWindow>>,
    captured: Res<Captured>,
) {
    let (window, mut cursor) = window.into_inner();
    set_cursor(&mut cursor, grabbed(window.focused, control, captured.0));
}

/// Registers the capture and the grab. They run only with a main window: a headless app has no
/// cursor.
pub(super) fn plugin(app: &mut App) {
    let window = any_with_component::<PrimaryWindow>;
    app.init_resource::<Captured>()
        .add_systems(
            PreUpdate,
            in_control.pipe(follow).after(InputSystems).run_if(window),
        )
        .add_systems(PostUpdate, in_control.pipe(apply).run_if(window));
}
