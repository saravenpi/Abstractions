//! Keycap tests: a keycap is a light rounded box with the name of the key in ink, padded on the
//! spacing scale and with no HUD shadow; it turns dark on a primary action and hides with a
//! marker; and a key bound to an action shows the key bound now, a rebind included.

use bevy::prelude::*;
use bevy_persistent::StorageFormat;

use super::{CAP_PAD, KeyName, cap_colours, key_face, spell};
use crate::settings::{Persistent, Settings};
use crate::ui::keys::{key_cap, stale, write};
use crate::ui::shade::Unshaded;
use crate::ui::{KeyLine, bound, theme};

/// Returns default settings stored in a scratch file of their own.
fn settings() -> Persistent<Settings> {
    let dir = format!("abstractions-keycap-test-{}", std::process::id());
    Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(std::env::temp_dir().join(dir).join("settings.toml"))
        .default(Settings::default())
        .build()
        .unwrap()
}

/// Returns the names in the keycaps under `row`, in order.
fn names(world: &World, row: Entity) -> Vec<String> {
    let kids = world.get::<Children>(row).map(|kids| kids.to_vec());
    kids.unwrap_or_default()
        .into_iter()
        .filter(|kid| world.get::<KeyName>(*kid).is_some())
        .map(|kid| world.get::<Text>(kid).unwrap().0.clone())
        .collect()
}

/// A keycap holds the name of its key in ink on the light keycap fill, padded on each side so a
/// letter is about square, rounded by the row radius token, with no border and no HUD shadow.
#[test]
fn a_keycap_is_a_light_rounded_box_with_ink() {
    let mut world = World::new();
    let cap = world.spawn(key_face("H")).id();
    assert_eq!(world.get::<Text>(cap).unwrap().0, "H");
    assert_eq!(world.get::<TextColor>(cap).unwrap().0, theme::INK);
    assert_eq!(world.get::<BackgroundColor>(cap).unwrap().0, theme::KEYCAP);
    let node = world.get::<Node>(cap).unwrap();
    assert_eq!(
        (node.padding.left, node.padding.right),
        (px(CAP_PAD), px(CAP_PAD))
    );
    assert_eq!(node.border_radius, BorderRadius::all(px(theme::RADIUS_S)));
    assert_eq!(node.border, UiRect::DEFAULT);
    assert!(world.get::<Unshaded>(cap).is_some());
    let glyph = crate::ui::Role::Small.glyph();
    let wide = glyph + 2.0 * CAP_PAD;
    let high = theme::LINE_SMALL;
    assert!((wide - high).abs() <= theme::S1, "{wide} by {high}");
}

/// On the white fill of the primary action a keycap is dark with white text, a hidden marker
/// shows nothing, and anywhere else it is light with ink.
#[test]
fn a_keycap_turns_dark_on_the_primary_action() {
    assert_eq!(cap_colours(false, false), (theme::INK, theme::KEYCAP));
    assert_eq!(cap_colours(false, true), (theme::TEXT, theme::KEYCAP_INK));
    for primary in [false, true] {
        assert_eq!(cap_colours(true, primary), (Color::NONE, Color::NONE));
    }
}

/// A key bound to an action shows the key bound now: the journey key shows P, and once the
/// player binds it to Y the keycap shows Y.
#[test]
fn a_keycap_follows_its_binding() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins).insert_resource(settings());
    app.add_systems(Update, (write.run_if(stale), spell).chain());
    let line = KeyLine::new("{}", [bound(|keys| keys.journey)]);
    let row = app.world_mut().spawn(key_cap(line)).id();
    app.update();
    assert_eq!(names(app.world(), row), ["P"]);
    let mut settings = app.world_mut().resource_mut::<Persistent<Settings>>();
    settings.controls.keys.journey = KeyCode::KeyY;
    app.update();
    assert_eq!(names(app.world(), row), ["Y"]);
}
