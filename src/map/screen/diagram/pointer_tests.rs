//! Tests of the view of the diagram: the wheel zooms around the pointer and stops at the
//! whole diagram, a swipe and the pan keys pan and never zoom, and the reset shows it whole.
//! They replace the tests of the wheel, the swipe and the reset key of the old chart, and
//! they also hold what is under the pointer: a press that is not dragged keeps its hover, so
//! the release still picks the body. What a click on a body does is tested in
//! `screen/focus_tests.rs`, and a click on a belt or a comet at the end of this file.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{Moves, moved};
use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Lens, SIZE, ZOOM_STEP};
use crate::map::level::Level;
use crate::map::screen::actions::Doer;
use crate::map::screen::desk::{Desk, Pick, Scope};
use crate::map::screen::diagram::lanes::system_lanes;
use crate::map::screen::diagram::spots::under;
use crate::map::screen::focus::lane_framing;
use crate::universe::Universe;

/// The wheel zooms one step a notch and keeps the chart point under the pointer under it.
#[test]
fn the_wheel_zooms_around_the_pointer() {
    let at = Vec2::new(60.0, 60.0);
    let wheel = Moves {
        wheel: 2.0,
        at,
        ..default()
    };
    let held = Lens::default().to_chart(at);
    let closer = moved(Lens::default(), wheel);
    assert!((closer.zoom - ZOOM_STEP * ZOOM_STEP).abs() < 1e-4);
    assert!(closer.to_map(held).distance(at) < 1e-2);
}

/// The wheel never zooms out past the whole diagram: it stays on its level, centred.
#[test]
fn the_wheel_stops_at_the_whole_diagram() {
    let out = Moves {
        wheel: -40.0,
        at: Vec2::new(10.0, 200.0),
        ..default()
    };
    let close = Lens {
        zoom: 4.0,
        centre: Vec2::new(0.3, -0.2),
    };
    assert_eq!(moved(close, out), Lens::default());
}

/// A swipe and the pan keys pan the diagram and never zoom it, and the diagram never shows
/// past its edge. With nothing asked the lens is left exactly as it is.
#[test]
fn a_swipe_pans_and_never_zooms() {
    let close = Lens::default().zoomed(Vec2::splat(0.5 * SIZE), 4.0);
    let swipe = Moves {
        pan: Vec2::new(0.0, -4.0),
        ..default()
    };
    let mut lens = close;
    for _ in 0..10 {
        lens = moved(lens, swipe);
    }
    assert_eq!(lens.zoom, close.zoom);
    assert!(lens.centre != close.centre);
    assert_eq!(moved(Lens::default(), swipe), Lens::default());
    assert_eq!(moved(close, Moves::default()), close);
}

/// The reset key shows the whole diagram again, whatever else is asked.
#[test]
fn the_reset_shows_the_whole_diagram() {
    let close = Lens {
        zoom: 8.0,
        centre: Vec2::new(0.5, 0.5),
    };
    let reset = Moves {
        reset: true,
        wheel: 3.0,
        ..default()
    };
    assert_eq!(moved(close, reset), Lens::default());
}

/// A map of one row at its centre, with the pointer on it and the left button held from it
/// but not dragged: the row is still under the pointer, so the release can pick it.
#[test]
fn a_press_that_is_not_dragged_keeps_its_row() {
    let centre = Vec2::splat(120.0);
    let scope = Scope {
        spots: vec![Vec2::ZERO],
        widths: vec![20.0],
        side: 240.0,
        over: true,
        at: centre,
        held: Some(centre),
        ..default()
    };
    assert_eq!(under(&scope), (Some(0), None));
}

/// A press dragged past the slop picks nothing on release, and the map off its edge picks
/// nothing either.
#[test]
fn a_drag_or_the_edge_picks_nothing() {
    let centre = Vec2::splat(120.0);
    let dragged = Scope {
        spots: vec![Vec2::ZERO],
        widths: vec![20.0],
        side: 240.0,
        over: true,
        at: centre,
        dragged: true,
        ..default()
    };
    assert_eq!(under(&dragged), (None, None));
    let off = Scope {
        over: false,
        ..dragged.clone()
    };
    assert_eq!(under(&off), (None, None));
}

/// A click on a belt or a comet picks it and frames it: a belt as its band, with the outer edge
/// in view, and a comet on itself. Each one is selected on the same level.
#[test]
fn a_click_on_a_lane_picks_and_frames_it() {
    let mut app = game("pointer-lane");
    tap(&mut app, KeyCode::KeyM, None);
    run(&mut app, 5);
    let home = app.world().resource::<Universe>().home();
    let lanes = system_lanes(&app.world().resource::<Universe>().system(home.star), 0.0);
    app.world_mut().resource_mut::<Scope>().lanes = lanes.clone();
    for (index, lane) in lanes.iter().enumerate() {
        let frame = lane_framing(lane);
        let click = move |mut doer: Doer| {
            doer.pick_lane(index);
            doer.focus();
        };
        app.world_mut()
            .run_system_once(click)
            .expect("the doer runs");
        assert_eq!(app.world().resource::<Desk>().pick, Pick::Lane(index));
        assert_eq!(app.world().resource::<Scope>().goal, Some(frame));
        let outer = Vec2::X * lane.radii.1;
        assert!(lane.swarm.is_none() || frame.to_map(outer).x <= SIZE);
    }
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
}
