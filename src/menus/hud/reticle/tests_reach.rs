//! Tests of the two late states of the reticle: dimmer ticks for an animal out of reach, and the
//! larger hit mark of a kill.

use bevy::prelude::*;

use super::Felled;
use super::tests::{app, piece};
use crate::avatar::strike::Sight;
use crate::settings::CrosshairColour;
use crate::ui::crosshair::{Part, at, tone};

/// An animal under the crosshair but out of reach dims the ticks to half their rest; in reach
/// they are lit, and with nothing under the crosshair they rest as before.
#[test]
fn an_animal_out_of_reach_dims_the_ticks() {
    let mut app = app("out", false);
    let rest = piece(&mut app, Part::Tick(0)).1;
    assert_eq!(rest, tone(CrosshairColour::Soft, false));
    let animal = app.world_mut().spawn_empty().id();
    app.insert_resource(Sight {
        target: Some((animal, animal)),
        reach: false,
        point: None,
    });
    app.update();
    let out = piece(&mut app, Part::Tick(0)).1;
    assert!((out.alpha() - rest.alpha() * 0.5).abs() < 1e-6, "{out:?}");
}

/// A kill draws the hit mark whole and twice as large, then lets it fade back to the mark of the
/// last blow.
#[test]
fn a_kill_marks_twice_as_large() {
    let mut app = app("kill", true);
    let blow = piece(&mut app, Part::Corner(0)).0;
    assert_eq!(blow, at([-14.0, -14.0, 4.0, 4.0]));
    app.insert_resource(Felled { age: 0.0 });
    app.update();
    let (node, fill, _) = piece(&mut app, Part::Corner(0));
    assert_eq!(node, at([-28.0, -28.0, 8.0, 8.0]));
    assert_eq!(fill, tone(CrosshairColour::Soft, true));
    app.insert_resource(Felled { age: 10.0 });
    app.update();
    assert_eq!(piece(&mut app, Part::Corner(0)).0, blow);
}
