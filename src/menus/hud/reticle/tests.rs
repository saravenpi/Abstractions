//! Tests of the reticle over the world: with the default options it is the old one to the
//! pixel, and every size and every colour of the crosshair options reaches its ticks and the
//! corners of its hit mark.

use bevy::prelude::*;
use bevy_persistent::StorageFormat;

use super::{aim, layer, marked, strike};
use crate::avatar::strike::{Mark, Outcome, Sight};
use crate::player::Squared;
use crate::settings::{Crosshair, CrosshairColour, Persistent, Settings};
use crate::ui::crosshair::{EDGE, Part, at, tone};
use crate::ui::theme;

/// Returns default settings kept in a scratch file of this test run.
fn settings(tag: &str) -> Persistent<Settings> {
    let name = format!("abstractions-reticle-{tag}-{}", std::process::id());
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

/// Returns an app with the reticle, a tool drawn, an animal in `reach` or not, and a clean blow
/// just landed.
pub(super) fn app(tag: &str, reach: bool) -> App {
    let mut app = App::new();
    let sight = Sight { reach, ..default() };
    let mark = Mark {
        outcome: Some(Outcome::Clean),
        ..default()
    };
    let squared = Squared {
        drawn: true,
        striking: false,
    };
    app.add_plugins(MinimalPlugins)
        .insert_resource(settings(tag))
        .insert_resource(sight)
        .insert_resource(mark)
        .insert_resource(squared)
        .add_systems(Update, (aim, strike));
    app.world_mut().spawn(layer());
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

/// Returns the node, the fill and the edge of piece `part` as drawn, which must be shown.
pub(super) fn piece(app: &mut App, part: Part) -> (Node, Color, Color) {
    let mut pieces = app
        .world_mut()
        .query::<(&Part, &Node, &BackgroundColor, &Outline)>();
    let (_, node, fill, line) = pieces
        .iter(app.world())
        .find(|(found, ..)| **found == part)
        .expect("the piece is drawn");
    assert_eq!(node.display, Display::Flex, "{part:?} is hidden");
    (node.clone(), fill.0, line.color)
}

/// With the default options the ticks are 2 by 8 in the secondary text colour at 16 pixels, the
/// primary one at 8 with an animal in reach, and the hit mark 4 square at 12: as before.
#[test]
fn the_default_reticle_is_the_old_one() {
    let mut far = app("far", false);
    let up = piece(&mut far, Part::Tick(0));
    assert_eq!(
        up,
        (at([-1.0, -24.0, 2.0, 8.0]), theme::TEXT_2, Color::NONE)
    );
    let right = piece(&mut far, Part::Tick(1));
    assert_eq!(right.0, at([16.0, -1.0, 8.0, 2.0]));
    let mut near = app("near", true);
    let up = piece(&mut near, Part::Tick(0));
    assert_eq!(up, (at([-1.0, -16.0, 2.0, 8.0]), theme::TEXT, Color::NONE));
    let corner = piece(&mut near, Part::Corner(0));
    assert_eq!(
        corner,
        (at([-14.0, -14.0, 4.0, 4.0]), theme::TEXT, Color::NONE)
    );
}

/// Every size reaches the ticks and the hit mark: each measure is the default one times the
/// size, to the largest, three times as large.
#[test]
fn every_size_reaches_the_reticle() {
    let mut app = app("sizes", false);
    for size in Crosshair::SIZES {
        let look = Crosshair { size, ..default() };
        choose(&mut app, look);
        let scale = size as f32 / 100.0;
        for k in 0..4 {
            let (tick, corner) = (Part::Tick(k), Part::Corner(k));
            let wanted = at(tick.place(1.0, false).map(|v| v * scale));
            assert_eq!(piece(&mut app, tick).0, wanted, "{size} {tick:?}");
            let wanted = at(corner.place(1.0, false).map(|v| v * scale));
            assert_eq!(piece(&mut app, corner).0, wanted, "{size} {corner:?}");
        }
    }
    let up = piece(&mut app, Part::Tick(0)).0;
    assert_eq!(up, at([-3.0, -72.0, 6.0, 24.0]));
    let corner = piece(&mut app, Part::Corner(2)).0;
    assert_eq!(corner, at([30.0, 30.0, 12.0, 12.0]));
}

/// Every colour reaches the ticks and the hit mark, at rest and lit, and only the edged white
/// gives them a black edge.
#[test]
fn every_colour_reaches_the_reticle() {
    for (tag, reach) in [("rest", false), ("lit", true)] {
        let mut app = app(tag, reach);
        for colour in CrosshairColour::ALL {
            let look = Crosshair {
                colour,
                ..default()
            };
            choose(&mut app, look);
            let edge = match colour {
                CrosshairColour::Edged => EDGE,
                _ => Color::NONE,
            };
            let tick = piece(&mut app, Part::Tick(3));
            let wanted = tone(colour, reach);
            assert_eq!(tick.1, wanted, "{colour:?}");
            assert_eq!(tick.2, edge.with_alpha(edge.alpha() * wanted.alpha()));
            let corner = piece(&mut app, Part::Corner(1));
            assert_eq!((corner.1, corner.2), (tone(colour, true), edge));
        }
    }
}

/// The hit mark is whole for a clean blow, at rest for one that glanced off, nothing for a
/// miss, and fades in the colour chosen.
#[test]
fn the_hit_mark_fades_in_the_colour_chosen() {
    for colour in CrosshairColour::ALL {
        let whole = tone(colour, true);
        assert_eq!(marked(colour, Outcome::Clean, 1.0), whole);
        assert_eq!(marked(colour, Outcome::Stopped, 2.0), whole);
        assert_eq!(marked(colour, Outcome::Clean, 0.5), whole.with_alpha(0.5));
        let glance = marked(colour, Outcome::Deflected, 1.0);
        assert_eq!(glance, tone(colour, false));
        assert_eq!(marked(colour, Outcome::Miss, 1.0), Color::NONE);
    }
    let soft = CrosshairColour::Soft;
    assert_eq!(marked(soft, Outcome::Clean, 1.0), theme::TEXT);
    assert_eq!(marked(soft, Outcome::Deflected, 1.0), theme::TEXT_2);
}
