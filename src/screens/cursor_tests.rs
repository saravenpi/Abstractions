//! Tests of the cursor grab: the pointer is locked while the player walks, and free while a
//! screen that takes the mouse is open, the chest included.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::computer::Computer;
use crate::craft::chest::ChestScreen;
use crate::screens::Screen;

/// Returns an app in the world with a window, the cursor systems and the chest screen closed.
fn app() -> App {
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .insert_state(Screen::Gameplay)
        .init_state::<Computer>()
        .init_state::<ChestScreen>()
        .add_plugins(super::cursor::plugin);
    app.world_mut().spawn((Window::default(), PrimaryWindow));
    app.update();
    app
}

/// Returns whether the cursor shows, and how it is grabbed.
fn cursor(app: &mut App) -> (bool, CursorGrabMode) {
    let mut windows = app
        .world_mut()
        .query_filtered::<&CursorOptions, With<PrimaryWindow>>();
    let options = windows.single(app.world()).expect("one window");
    (options.visible, options.grab_mode)
}

/// Opens or closes the chest screen and runs the frames the change takes.
fn set(app: &mut App, wanted: ChestScreen) {
    let mut next = app.world_mut().resource_mut::<NextState<ChestScreen>>();
    next.set(wanted);
    app.update();
    app.update();
}

/// Walking, the cursor is hidden and locked. With a chest open it shows and moves freely, so
/// both grids take the mouse, and it is locked again once the chest closes.
#[test]
fn the_chest_screen_leaves_the_cursor_visible() {
    let mut app = app();
    assert_eq!(cursor(&mut app), (false, CursorGrabMode::Locked));
    set(&mut app, ChestScreen::Open);
    assert_eq!(cursor(&mut app), (true, CursorGrabMode::None));
    set(&mut app, ChestScreen::Closed);
    assert_eq!(cursor(&mut app), (false, CursorGrabMode::Locked));
}
