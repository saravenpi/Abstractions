//! The gallery of the kit inside the app, in a dev build: it builds, shows every component over
//! a dark and a bright scene, and its dialog opens and closes without leaving the page.

use bevy::input_focus::InputFocus;
use bevy::input_focus::tab_navigation::TabIndex;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::flow::open;
use super::{app, tap};
use crate::menus::Menu;
use crate::menus::gallery::Pane;
use crate::ui::{Dialog, Progress, TextField, Toggle};

/// Returns how many entities carry `C`.
fn count<C: Component>(app: &mut App) -> usize {
    let mut found = app.world_mut().query_filtered::<(), With<C>>();
    found.iter(app.world()).count()
}

/// The gallery builds: one pane over a dark scene and one over a bright one, each with the
/// same components, and the keyboard has somewhere to stand.
#[test]
fn the_gallery_builds_over_both_scenes() {
    let mut app = app("gallery");
    open(&mut app, Menu::Gallery);
    let mut panes = app.world_mut().query::<&Pane>();
    let mut bright: Vec<bool> = panes.iter(app.world()).map(|pane| pane.bright).collect();
    bright.sort_unstable();
    assert_eq!(bright, [false, true]);
    assert_eq!(count::<Toggle>(&mut app), 6, "three switches a pane");
    assert_eq!(count::<TextField>(&mut app), 8, "four fields a pane");
    assert_eq!(count::<Progress>(&mut app), 6, "three bars a pane");
    assert!(
        count::<TabIndex>(&mut app) >= 34,
        "two panes of at least 17 stops"
    );
    assert!(app.world().resource::<InputFocus>().get().is_some());
}

/// The button that has the focus when the gallery opens asks a question; Escape answers no,
/// closes the dialog and leaves the gallery open.
#[test]
fn the_gallery_opens_its_dialog() {
    let mut app = app("gallery-dialog");
    open(&mut app, Menu::Gallery);
    let asks = app.world().resource::<InputFocus>().get();
    let entity = asks.expect("the gallery gives the focus to its first button");
    app.world_mut().trigger(Activate { entity });
    app.update();
    app.update();
    assert_eq!(count::<Dialog>(&mut app), 1);
    tap(&mut app, KeyCode::Escape);
    app.update();
    assert_eq!(count::<Dialog>(&mut app), 0);
    assert_eq!(*app.world().resource::<State<Menu>>().get(), Menu::Gallery);
}
