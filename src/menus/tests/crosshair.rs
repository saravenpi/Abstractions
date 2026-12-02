//! The crosshair section of the settings inside the app: its preview opens on the crosshair of
//! the settings, follows every size and every colour the frame they change, and its two rows
//! step them.

use bevy::prelude::*;

use super::flow::open;
use super::{activate, app};
use crate::menus::Menu;
use crate::menus::options::{Field, GROUNDS, HEIGHT, SettingsAction};
use crate::settings::{Crosshair, CrosshairColour, Persistent, Settings};
use crate::ui::crosshair::{Painted, Part, drawn, reach};

/// One piece of the preview as drawn: which it is, its node, its fill and its edge.
type Piece = (Part, Node, BackgroundColor, Outline);

/// Sets the crosshair options and runs two frames.
fn choose(app: &mut App, look: Crosshair) {
    let mut settings = app.world_mut().resource_mut::<Persistent<Settings>>();
    let saved = settings.update(|s| s.gameplay.crosshair = look);
    saved.expect("the settings save");
    app.update();
    app.update();
}

/// Returns every piece of the preview.
fn pieces(app: &mut App) -> Vec<Piece> {
    let mut found = app
        .world_mut()
        .query_filtered::<(&Part, &Node, &BackgroundColor, &Outline), With<Painted>>();
    found
        .iter(app.world())
        .map(|(part, node, fill, line)| (*part, node.clone(), *fill, *line))
        .collect()
}

/// Asserts that the preview shows the dot and the four ticks on each of its three grounds, each
/// as the game draws it for `look`.
fn assert_shows(app: &mut App, look: Crosshair) {
    let shown = pieces(app);
    assert_eq!(shown.len(), 5 * GROUNDS.len(), "{look:?}");
    for (part, node, fill, line) in shown {
        let wanted = drawn(part, look, false);
        assert_eq!((node, fill, line), wanted, "{look:?} {part:?}");
    }
}

/// The preview opens on the crosshair of the settings, on a bright, a wet and a dark ground,
/// and the crosshair at its largest fits it.
#[test]
fn the_preview_opens_on_the_crosshair_of_the_settings() {
    let mut app = app("crosshair-open");
    let look = Crosshair {
        size: 200,
        colour: CrosshairColour::Yellow,
    };
    choose(&mut app, look);
    open(&mut app, Menu::Settings);
    assert_shows(&mut app, look);
    let mut grounds = app
        .world_mut()
        .query_filtered::<&BackgroundColor, (With<Painted>, Without<Part>)>();
    let fills: Vec<Color> = grounds.iter(app.world()).map(|fill| fill.0).collect();
    assert_eq!(fills.len(), GROUNDS.len());
    assert!(GROUNDS.iter().all(|ground| fills.contains(ground)));
    assert!(2.0 * reach(3.0) < HEIGHT);
    assert_eq!(HEIGHT % 4.0, 0.0);
}

/// Every size and every colour reaches the preview while the settings are open.
#[test]
fn the_preview_follows_every_size_and_colour() {
    let mut app = app("crosshair-live");
    open(&mut app, Menu::Settings);
    assert_shows(&mut app, Crosshair::default());
    for size in Crosshair::SIZES {
        for colour in CrosshairColour::ALL {
            let look = Crosshair { size, colour };
            choose(&mut app, look);
            assert_shows(&mut app, look);
        }
    }
}

/// The step buttons of the two rows change the options, save them and move the preview.
#[test]
fn the_rows_step_the_crosshair() {
    let mut app = app("crosshair-rows");
    let look = Crosshair {
        size: 300,
        colour: CrosshairColour::Magenta,
    };
    choose(&mut app, look);
    open(&mut app, Menu::Settings);
    activate(&mut app, SettingsAction::Adjust(Field::CrosshairSize, -1));
    activate(&mut app, SettingsAction::Adjust(Field::CrosshairColour, -1));
    let stepped = Crosshair {
        size: 250,
        colour: CrosshairColour::Cyan,
    };
    let saved = app.world().resource::<Persistent<Settings>>();
    assert_eq!(saved.gameplay.crosshair, stepped);
    assert_shows(&mut app, stepped);
}
