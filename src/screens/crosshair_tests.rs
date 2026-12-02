//! Tests of the crosshair dot of the gameplay screen: with the default options it is the old
//! dot, and every size and every colour of the crosshair options reaches it at once.

use bevy::prelude::*;
use bevy::state::app::StatesPlugin;
use bevy_persistent::StorageFormat;

use super::{Screen, WarmUp};
use crate::menus::Menu;
use crate::settings::{Crosshair, CrosshairColour, Persistent, Settings};
use crate::ui::crosshair::{EDGE, Part, at, base};
use crate::ui::theme;

/// Returns default settings kept in a scratch file of this test run.
fn settings(tag: &str) -> Persistent<Settings> {
    let name = format!("abstractions-dot-{tag}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    let _ = std::fs::remove_dir_all(&dir);
    Persistent::<Settings>::builder()
        .name("settings")
        .format(StorageFormat::Toml)
        .path(dir.join("settings.toml"))
        .default(Settings::default())
        .build()
        .expect("settings in a scratch directory")
}

/// Returns a headless app in the world, with settings that open on `look`.
fn app(tag: &str, look: Crosshair) -> App {
    let mut saved = settings(tag);
    let kept = saved.update(|s| s.gameplay.crosshair = look);
    kept.expect("the settings save");
    let mut app = App::new();
    app.add_plugins((MinimalPlugins, StatesPlugin))
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(saved)
        .init_state::<Screen>()
        .init_state::<WarmUp>()
        .init_state::<Menu>()
        .add_plugins(super::gameplay::plugin);
    let mut next = app.world_mut().resource_mut::<NextState<Screen>>();
    next.set(Screen::Gameplay);
    app.update();
    app.update();
    app
}

/// Sets the crosshair options and runs a frame.
fn choose(app: &mut App, look: Crosshair) {
    let mut settings = app.world_mut().resource_mut::<Persistent<Settings>>();
    let saved = settings.update(|s| s.gameplay.crosshair = look);
    saved.expect("the settings save");
    app.update();
}

/// Returns the node, the fill and the edge of the only dot.
fn dot(app: &mut App) -> (Node, Color, Color) {
    let mut dots = app
        .world_mut()
        .query::<(&Part, &Node, &BackgroundColor, &Outline)>();
    let (part, node, fill, line) = dots.single(app.world()).expect("one dot");
    assert_eq!(*part, Part::Dot);
    (node.clone(), fill.0, line.color)
}

/// With the default options the dot is 2 pixels square, centred, white at 80 percent, with no
/// edge: the dot before the options existed.
#[test]
fn the_default_dot_is_the_old_one() {
    let mut app = app("default", Crosshair::default());
    let wanted = at([-1.0, -1.0, 2.0, 2.0]);
    assert_eq!(dot(&mut app), (wanted, theme::CROSSHAIR, Color::NONE));
    assert_eq!(theme::CROSSHAIR, Color::srgba(1.0, 1.0, 1.0, 0.8));
}

/// A world entered with options already chosen opens with its dot drawn so.
#[test]
fn the_dot_opens_as_chosen() {
    let look = Crosshair {
        size: 300,
        colour: CrosshairColour::Edged,
    };
    let mut app = app("chosen", look);
    let wanted = at([-3.0, -3.0, 6.0, 6.0]);
    assert_eq!(dot(&mut app), (wanted, theme::TEXT, EDGE));
}

/// Every size and every colour reaches the dot the frame the settings change.
#[test]
fn every_size_and_colour_reaches_the_dot() {
    let mut app = app("steps", Crosshair::default());
    for size in Crosshair::SIZES {
        for colour in CrosshairColour::ALL {
            choose(&mut app, Crosshair { size, colour });
            let side = 2.0 * size as f32 / 100.0;
            let (node, fill, edge) = dot(&mut app);
            assert_eq!(node, at([-side / 2.0, -side / 2.0, side, side]), "{size}");
            let soft = colour == CrosshairColour::Soft;
            let wanted = [base(colour), theme::CROSSHAIR][usize::from(soft)];
            assert_eq!(fill, wanted, "{size} {colour:?}");
            let edged = colour == CrosshairColour::Edged;
            assert_eq!(edge, [Color::NONE, EDGE][usize::from(edged)], "{colour:?}");
        }
    }
}
