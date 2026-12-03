//! Map tests: the legend names the keys the hands read on each view, under the bindings and the
//! layout of the player, and shows the hints of the view shown only.

use bevy::prelude::*;

use super::{CONTROLS, Mode, Shown, keys, legend, show};
use crate::computer::RESET_KEY;
use crate::map::level::Level;
use crate::map::nav::BACK_KEY;
use crate::map::space::{FLAT_KEY, Orbit, TOP_KEY};
use crate::settings::{KeyLabels, Keymap, Layout};

/// Returns the hints of `mode` as their words and their keys, under `map` and `labels`.
fn hints(mode: Mode, map: &Keymap, labels: &KeyLabels) -> Vec<(&'static str, String)> {
    let shown = CONTROLS.iter().filter(|control| control.3.contains(&mode));
    shown
        .map(|control| (control.0, keys(control).words(map, labels)))
        .collect()
}

/// Returns the key of the hint `words` of `mode`.
fn key(mode: Mode, words: &str, map: &Keymap, labels: &KeyLabels) -> Option<String> {
    let found = hints(mode, map, labels)
        .into_iter()
        .find(|(said, _)| *said == words);
    found.map(|(_, key)| key)
}

/// Each view names the keys its systems read: the reset, top, flat and back keys, and the pin
/// key as bound. A view shows no hint of another: no turn off the 3D view, no right click off
/// a planet, Flat in 3D and 3D on the flat chart.
#[test]
fn the_legend_names_the_keys_of_each_view() {
    let (map, us) = (Keymap::default(), KeyLabels::default());
    let label = |code: KeyCode| us.label(code);
    for mode in [Mode::Space, Mode::Flat, Mode::Planet] {
        assert_eq!(key(mode, "Centre", &map, &us), Some(label(RESET_KEY)));
        assert_eq!(key(mode, "Up", &map, &us), Some(label(BACK_KEY)));
        assert_eq!(key(mode, "Pin", &map, &us), Some(label(map.waypoint)));
        let pan = key(mode, "Pan", &map, &us);
        assert_eq!(pan.as_deref(), Some("Drag or W A S D"));
        assert_eq!(key(mode, "Close", &map, &us).as_deref(), Some("Esc"));
    }
    assert_eq!(key(Mode::Space, "Top", &map, &us), Some(label(TOP_KEY)));
    assert_eq!(key(Mode::Space, "Flat", &map, &us), Some(label(FLAT_KEY)));
    assert_eq!(key(Mode::Flat, "3D", &map, &us), Some(label(FLAT_KEY)));
    assert_eq!(
        key(Mode::Space, "Turn", &map, &us).as_deref(),
        Some("R-drag")
    );
    assert_eq!(key(Mode::Flat, "Turn", &map, &us), None);
    assert_eq!(
        key(Mode::Planet, "Pin there", &map, &us).as_deref(),
        Some("R-click")
    );
    assert_eq!(key(Mode::Space, "Pin there", &map, &us), None);
    assert_eq!(key(Mode::Planet, "Flat", &map, &us), None);
    assert_eq!(
        key(Mode::Planet, "Focus", &map, &us).as_deref(),
        Some("Dbl-click")
    );
    assert_eq!(key(Mode::Planet, "Go in", &map, &us), None);
}

/// A rebound pin key and another layout change what the legend says.
#[test]
fn the_legend_follows_the_bindings_and_the_layout() {
    let map = Keymap {
        waypoint: KeyCode::KeyN,
        ..Keymap::default()
    };
    let azerty = KeyLabels::of(Layout::Azerty);
    assert_eq!(key(Mode::Space, "Pin", &map, &azerty).as_deref(), Some("N"));
    assert_eq!(
        key(Mode::Flat, "Pan", &map, &azerty).as_deref(),
        Some("Drag or Z Q S D")
    );
    assert_eq!(
        key(Mode::Planet, "Up", &map, &azerty).as_deref(),
        Some("Backspace")
    );
}

/// Returns the words of the hints shown.
fn shown(app: &mut App) -> Vec<&'static str> {
    let world = app.world_mut();
    let mut hints = world.query::<(&Shown, &Node)>();
    let on = hints
        .iter(world)
        .filter(|(_, node)| node.display != Display::None);
    on.map(|(Shown(at), _)| CONTROLS[*at].0).collect()
}

/// The legend shows the hints of the view shown, and changes with it.
#[test]
fn the_legend_shows_the_hints_of_the_view_shown() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Level>()
        .init_resource::<Orbit>()
        .add_systems(Update, show);
    app.world_mut().spawn(legend());
    app.update();
    let space = shown(&mut app);
    assert!(space.contains(&"Turn") && !space.contains(&"Pin there"));
    app.world_mut().resource_mut::<Orbit>().on = false;
    app.update();
    let flat = shown(&mut app);
    assert!(flat.contains(&"3D") && !flat.contains(&"Turn"));
    *app.world_mut().resource_mut::<Level>() = Level::Planet(Default::default());
    app.update();
    let planet = shown(&mut app);
    assert!(planet.contains(&"Pin there") && !planet.contains(&"3D"));
}
