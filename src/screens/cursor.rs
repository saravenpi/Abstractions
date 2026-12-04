//! The one owner of the cursor grab. The cursor is locked and hidden only while the window has the
//! focus, the player drives the robot or the ship with no screen open ([`in_control`]), and the
//! player has captured the pointer with a click in the window.
//!
//! Losing the focus drops the capture at once, so the game never holds the mouse while another
//! window is in front: on macOS a locked cursor is detached from the mouse for the whole system,
//! not for this window alone. Getting the focus back does not grab: the next click in the game
//! does, with either button. Only the left click that brings the window forward, in the frames
//! the focus comes back, is swallowed, so it never strikes. A click into a window that has had
//! the focus a while, as after switching windows from the keyboard, captures and acts at once.
//!
//! No other file writes `CursorOptions`: `cursor_source_tests.rs` reads the sources.

use bevy::input::InputSystems;
use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use super::in_control;

/// The mouse buttons whose press captures the pointer: the left one, and the right one that uses.
pub(super) const CAPTURE: [MouseButton; 2] = [MouseButton::Left, MouseButton::Right];

/// The mouse button whose press is swallowed when it only brings the window forward.
pub(super) const FORWARD: MouseButton = MouseButton::Left;

/// Frames from the one the window gets the focus back in which a click is the click that brought
/// it forward.
pub(super) const FRESH: u8 = 2;

/// How the focus of the window went: whether it lacked it last frame, and the frames left in which
/// a click only brings it forward. The window starts focused, so the first frames are not fresh.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(super) struct Focus {
    /// The window lacked the focus last frame.
    lost: bool,
    /// Frames left, this one included, in which a click only brings the window forward.
    left: u8,
}

impl Focus {
    /// Follows the focus of the window, `focused` this frame, and returns true while a click is
    /// only one that brings the window forward: without the focus, or within [`FRESH`] frames of
    /// getting it back.
    pub(super) fn fresh(&mut self, focused: bool) -> bool {
        if self.lost && focused {
            self.left = FRESH;
        }
        self.lost = !focused;
        let fresh = !focused || self.left > 0;
        self.left = self.left.saturating_sub(1);
        fresh
    }
}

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

/// Returns whether a left click, `forward`, is swallowed: the player is in `control`, the pointer
/// was not captured (`was`), and the click is `fresh`, one that only brings the window forward.
pub(super) fn swallowed(control: bool, fresh: bool, was: bool, forward: bool) -> bool {
    control && fresh && !was && forward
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

/// Follows the focus and the clicks into [`Captured`], right after the input is read. A left
/// click that only brings the window forward while the player is in `control` is swallowed, so it
/// neither strikes, fires nor steers; any other click that captures the pointer also acts. While
/// the cursor is not grabbed the mouse turns nothing.
fn follow(
    In(control): In<bool>,
    window: Single<&Window, With<PrimaryWindow>>,
    (mut buttons, mut motion): Mouse,
    mut captured: ResMut<Captured>,
    mut focus: Local<Focus>,
) {
    let fresh = focus.fresh(window.focused);
    let now = taken(
        window.focused,
        captured.0,
        buttons.any_just_pressed(CAPTURE),
    );
    if swallowed(control, fresh, captured.0, buttons.just_pressed(FORWARD)) {
        buttons.reset(FORWARD);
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
