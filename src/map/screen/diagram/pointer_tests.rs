//! Tests of the view of the diagram: the wheel zooms around the pointer and stops at the
//! whole diagram, a swipe and the pan keys pan and never zoom, and the reset shows it whole.
//! They replace the tests of the wheel, the swipe and the reset key of the old chart. One
//! click on a body selects and opens it.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{Moves, click, moved};
use crate::computer::tests_rig::{game, run, tap};
use crate::computer::{Board, Lens, SIZE, Target, ZOOM_STEP};
use crate::map::level::Level;
use crate::map::screen::actions::Doer;
use crate::map::screen::desk::{Desk, Pick};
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

/// Puts the pointer on the body of row `row` and clicks once.
fn click_row(In(row): In<usize>, mut doer: Doer) {
    doer.nav.desk.hover = Some(row);
    click(&mut doer);
}

/// Returns the row of `target` on the chart shown.
fn row_of(app: &App, target: Target) -> usize {
    let lines = &app.world().resource::<Board>().lines;
    let row = lines.iter().position(|line| line.target == target);
    row.expect("the chart lists the target")
}

/// One click on a planet opens its surface map at once, with no second click, and Back comes
/// out with its row selected. One click on the star of the system shown selects its row in
/// the list and stays on the chart, which already shows it.
#[test]
fn one_click_focuses_and_selects_a_body() {
    let mut app = game("diagram-click");
    tap(&mut app, KeyCode::KeyM, None);
    run(&mut app, 5);
    let home = app.world().resource::<Universe>().home();
    let planet = row_of(&app, Target::Body(home));
    let world = app.world_mut();
    world
        .run_system_once_with(click_row, planet)
        .expect("the click runs");
    assert_eq!(*app.world().resource::<Level>(), Level::Planet(home));
    tap(&mut app, KeyCode::Backspace, None);
    run(&mut app, 3);
    let board = app.world().resource::<Board>();
    assert_eq!(board.lines[board.cursor].target, Target::Body(home));
    let star = row_of(&app, Target::Star(home.star));
    let world = app.world_mut();
    world
        .run_system_once_with(click_row, star)
        .expect("the click runs");
    run(&mut app, 3);
    assert_eq!(*app.world().resource::<Level>(), Level::Chart);
    assert_eq!(app.world().resource::<Desk>().pick, Pick::Row);
    let board = app.world().resource::<Board>();
    assert_eq!(board.lines[board.cursor].target, Target::Star(home.star));
}
