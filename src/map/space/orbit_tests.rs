//! Map tests: the 3D view frames a chart, follows the selection and swaps with the flat chart.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::{Orbit, follow, framed};
use crate::computer::{Board, MapView, Target};
use crate::map::level::Level;
use crate::map::space::eye::Eye;
use crate::map::space::mode::{FLAT_KEY, flat_chart, in_space, keys};
use crate::map::space::rig::{body, system};
use crate::map::space::tune::{ALONE, FRAME, INSIDE};

/// Returns a board that charts the small system of the rig.
fn board() -> Board {
    Board {
        lines: system(),
        ..default()
    }
}

/// A system is framed on its star from far enough to hold its widest orbit, never closer than
/// the least distance of a system chart, and never from past the edge of the level.
#[test]
fn a_chart_is_framed_whole() {
    let mut board = board();
    let eye = framed(&board, Eye::default(), None);
    assert_eq!(eye.focus, board.lines[0].at);
    assert_eq!(eye.dist, ALONE[0]);
    board.lines[1].at = board.lines[0].at + bevy::math::DVec3::X * 1.0e13;
    let wide = framed(&board, Eye::default(), None);
    assert!((wide.dist - FRAME * 1.0e13).abs() < 1.0);
    assert_eq!(framed(&board, eye, Some(1.0e13)).dist, INSIDE * 1.0e13);
    assert_eq!(
        (wide.yaw, wide.pitch),
        (Eye::default().yaw, Eye::default().pitch)
    );
}

/// Builds an app that holds the 3D view over the small system, with nothing selected.
fn rig() -> App {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Level>()
        .init_resource::<MapView>()
        .init_resource::<Orbit>()
        .init_resource::<ButtonInput<KeyCode>>()
        .insert_resource(board());
    app
}

/// Selecting a row brings the focus onto it, and the focus then follows the row as it moves.
/// A view moved by hand stays where it was put until another row is selected.
#[test]
fn the_focus_follows_the_selection() {
    let mut app = rig();
    let pick = |app: &mut App, row: usize| {
        app.world_mut().resource_mut::<Board>().cursor = row;
        app.world_mut().resource_mut::<MapView>().picked = true;
        app.world_mut().run_system_once(follow).unwrap();
        app.world().resource::<Orbit>().goal.focus
    };
    let at = |app: &App, row: usize| app.world().resource::<Board>().lines[row].at;
    assert_eq!(pick(&mut app, 1), at(&app, 1));
    let moved = at(&app, 1) + bevy::math::DVec3::Z * 5.0e7;
    app.world_mut().resource_mut::<Board>().lines[1].at = moved;
    assert_eq!(pick(&mut app, 1), moved);
    let star = at(&app, 0);
    let mut orbit = app.world_mut().resource_mut::<Orbit>();
    (orbit.led, orbit.goal.focus) = (None, star);
    assert_eq!(pick(&mut app, 1), at(&app, 0));
    assert_eq!(pick(&mut app, 2), at(&app, 2));
    let led = app.world().resource::<Orbit>().led;
    assert_eq!(led, Some(Target::Body(body(1, 1))));
}

/// The map opens in 3D, its key swaps the 3D view and the flat chart, and neither shows while
/// the map is on a planet.
#[test]
fn one_key_swaps_the_views() {
    let mut app = rig();
    let both = |app: &mut App| {
        let space = app.world_mut().run_system_once(in_space).unwrap();
        (space, app.world_mut().run_system_once(flat_chart).unwrap())
    };
    assert_eq!(both(&mut app), (true, false));
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(FLAT_KEY);
    app.world_mut().run_system_once(keys).unwrap();
    assert_eq!(both(&mut app), (false, true));
    *app.world_mut().resource_mut::<Level>() = Level::Planet(body(1, 0));
    assert_eq!(both(&mut app), (false, false));
}
