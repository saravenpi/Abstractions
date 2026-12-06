//! Tests of the toast that says the interface is hidden: it alone shows when the key hid the
//! interface, none when a probe hid it, its column is lifted over the game image, and showing the
//! interface again puts all back.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::hidden::{Column, hint, told};
use super::stack::Stack;
use crate::screens::{HIDE_KEY, HideHud, VEIL};
use crate::ui::{Icon, Toast};

/// Returns an app with the column of toasts, a stack holding one ordinary toast, and the
/// interface hidden or not, by the key or not.
fn app(hidden: bool, by_key: bool) -> App {
    let mut keys = ButtonInput::<KeyCode>::default();
    if by_key {
        keys.press(HIDE_KEY);
    }
    let mut stack = Stack::default();
    stack.push(Toast::note(Icon::Pack, "Flint +0.4 kg"));
    stack.tick(0.0, true);
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .insert_resource(stack)
        .insert_resource(keys)
        .insert_resource(HideHud(hidden));
    app.world_mut().spawn(Column);
    app.world_mut().run_system_once(told).unwrap();
    app
}

/// Returns the titles shown or waiting once the stack moves on, and the layer of the column.
fn seen(app: &mut App) -> (Vec<String>, Option<i32>) {
    let mut stack = app.world_mut().resource_mut::<Stack>();
    stack.tick(0.0, true);
    let titles = stack.shown().iter().map(|entry| entry.toast.title.clone());
    let titles = titles.collect();
    let world = app.world_mut();
    let mut columns = world.query_filtered::<Option<&GlobalZIndex>, With<Column>>();
    let layer = columns.single(world).unwrap().map(|layer| layer.0);
    (titles, layer)
}

/// Hiding the interface drops the toasts on screen, shows only the hint and lifts the column
/// just over the game image.
#[test]
fn hiding_shows_only_the_hint_over_the_game_image() {
    let mut app = app(true, true);
    let (titles, layer) = seen(&mut app);
    assert_eq!(titles, ["Interface hidden"]);
    assert_eq!(layer, Some(VEIL + 1));
}

/// Hiding the interface without the key, as the probe does for a clean picture, shows nothing.
#[test]
fn hiding_without_the_key_shows_nothing() {
    let mut app = app(true, false);
    let (titles, layer) = seen(&mut app);
    assert!(titles.is_empty());
    assert_eq!(layer, Some(VEIL + 1));
}

/// Showing the interface again drops the hint and puts the column back in the HUD.
#[test]
fn showing_again_drops_the_hint_and_lowers_the_column() {
    let mut app = app(true, true);
    app.insert_resource(HideHud(false));
    app.world_mut().run_system_once(told).unwrap();
    let (titles, layer) = seen(&mut app);
    assert!(titles.is_empty());
    assert_eq!(layer, None);
}

/// The hint names the key that shows the interface again.
#[test]
fn the_hint_names_its_key() {
    assert_eq!(hint().detail.as_deref(), Some("F1 to show"));
}
