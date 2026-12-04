//! The test rig of the cursor grab: an app in the world with a window, the mouse and the chest
//! screen, and the hands that click, move, focus the window and open the chest.

use bevy::input::mouse::AccumulatedMouseMotion;
use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use super::cursor::FORWARD;
use crate::computer::Computer;
use crate::craft::chest::ChestScreen;
use crate::screens::Screen;

/// Returns an app in the world with a focused window, the mouse, the cursor systems and the
/// chest screen closed, after its first frame.
pub(super) fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(Screen::Gameplay)
        .init_state::<Computer>()
        .init_state::<ChestScreen>()
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<AccumulatedMouseMotion>()
        .add_plugins(super::cursor::plugin);
    app.world_mut().spawn((Window::default(), PrimaryWindow));
    app.update();
    app
}

/// Returns whether the cursor shows, and how it is grabbed.
pub(super) fn cursor(app: &mut App) -> (bool, CursorGrabMode) {
    let mut windows = app
        .world_mut()
        .query_filtered::<&CursorOptions, With<PrimaryWindow>>();
    let options = windows.single(app.world()).expect("one window");
    (options.visible, options.grab_mode)
}

/// Presses the left mouse button for one frame and returns whether the game still saw it held.
pub(super) fn click(app: &mut App) -> bool {
    click_with(app, FORWARD)
}

/// Presses `button` for one frame and returns whether the game still saw it held.
pub(super) fn click_with(app: &mut App, button: MouseButton) -> bool {
    app.world_mut()
        .resource_mut::<ButtonInput<MouseButton>>()
        .press(button);
    app.update();
    let mut buttons = app.world_mut().resource_mut::<ButtonInput<MouseButton>>();
    let seen = buttons.pressed(button);
    buttons.reset_all();
    seen
}

/// Gives the window the focus or takes it away, as the system does, and runs one frame.
pub(super) fn focus(app: &mut App, focused: bool) {
    let mut windows = app
        .world_mut()
        .query_filtered::<&mut Window, With<PrimaryWindow>>();
    windows
        .single_mut(app.world_mut())
        .expect("one window")
        .focused = focused;
    app.update();
}

/// Moves the mouse by `delta` for one frame and returns the movement the game saw.
pub(super) fn moved(app: &mut App, delta: Vec2) -> Vec2 {
    app.world_mut()
        .resource_mut::<AccumulatedMouseMotion>()
        .delta = delta;
    app.update();
    app.world().resource::<AccumulatedMouseMotion>().delta
}

/// Opens or closes the chest screen and runs the frames the change takes.
pub(super) fn chest(app: &mut App, wanted: ChestScreen) {
    let mut next = app.world_mut().resource_mut::<NextState<ChestScreen>>();
    next.set(wanted);
    app.update();
    app.update();
}
