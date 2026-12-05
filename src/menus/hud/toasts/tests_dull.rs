//! Tests of the toast of a dull edge: an edge that goes dull is told once, with where to dress it,
//! and an edge that was dull already is no news.

use bevy::prelude::*;

use super::feed::Heard;
use super::feed_world::dulled;
use crate::craft::Pack;
use crate::craft::arms::form_of;
use crate::craft::build::Figure;
use crate::craft::matter::Mineral;
use crate::ui::{Toast, Weight};

/// Returns the toasts written since the last call.
fn told(app: &mut App) -> Vec<Toast> {
    let mut toasts = app.world_mut().resource_mut::<Messages<Toast>>();
    let all: Vec<Toast> = toasts.drain().collect();
    all
}

/// Sets the blows every joint of the first tool of the pack of `app` took to `blows`.
fn worn(app: &mut App, blows: u16) {
    app.world_mut().resource_mut::<Pack>().items[0]
        .recipe
        .wear
        .0 = [blows; 4];
}

/// A fresh basalt sword says nothing. At its 64th blow one warning says "Edge dull" and where to
/// dress it, in a title of one line. The blows after it say nothing more, and neither does the
/// sword once dressed; when it dulls again it is told again.
#[test]
fn an_edge_that_goes_dull_is_told_once() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Heard>()
        .add_message::<Toast>()
        .add_systems(Update, dulled);
    let mut pack = Pack::default();
    let (recipe, materials) = form_of(Figure::Blade)
        .expect("a weapon of the catalogue")
        .made(Mineral::Basalt);
    pack.keep(recipe, materials);
    app.insert_resource(pack);
    let mut after = |blows: u16| {
        worn(&mut app, blows);
        app.update();
        told(&mut app)
    };
    assert!(after(63).is_empty());
    let said = after(64);
    assert_eq!(said.len(), 1);
    assert_eq!(
        (said[0].title.as_str(), said[0].weight),
        ("Edge dull", Weight::Warn)
    );
    assert_eq!(said[0].detail.as_deref(), Some("Dress it at a workbench"));
    assert!(said[0].title.chars().count() < 30);
    assert!(after(65).is_empty() && after(0).is_empty());
    assert_eq!(after(64).len(), 1);
}
