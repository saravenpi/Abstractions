//! Map tests: the 3D view draws each row and the ship where the camera sees them, hides what it
//! does not see, and draws a planet seen close in a faint tone.

use std::f32::consts::FRAC_PI_2;

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{Spots, balls};
use crate::computer::{Board, MapView, spot};
use crate::map::level::Level;
use crate::map::pins::PinLayer;
use crate::map::space::eye::Eye;
use crate::map::space::layer::{Ball, Mark, SpaceLayer, show, space_layer};
use crate::map::space::marks::{Marked, marks};
use crate::map::space::names::names;
use crate::map::space::orbit::Orbit;
use crate::map::space::rig::system;
use crate::map::space::tune::{BALLS, TRUE_SIZE};
use crate::menus::Markers;
use crate::universe::Universe;

/// Returns the 3D view looking at the origin from straight above, north up.
fn above() -> Orbit {
    let eye = Eye {
        focus: default(),
        yaw: 0.0,
        pitch: FRAC_PI_2,
        dist: 1.0e12,
    };
    Orbit {
        eye,
        goal: eye,
        ..default()
    }
}

/// Builds an app that draws the small system of the rig from straight above its star, with
/// the ship fifty million kilometres east of it.
fn rig() -> App {
    let lines = system();
    let ship = lines[0].at + DVec3::X * 5.0e10;
    let board = Board {
        lines,
        ship,
        ..default()
    };
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<Level>()
        .init_resource::<MapView>()
        .init_resource::<Spots>()
        .init_resource::<Markers>()
        .init_resource::<Marked>()
        .insert_resource(above())
        .insert_resource(board)
        .add_systems(Update, (balls, marks, names, show).chain());
    app.world_mut().spawn(space_layer());
    app.world_mut().spawn((PinLayer, Node::default()));
    app.update();
    app
}

/// Returns the node of the part `wanted` of the pool, by its index.
fn node<P: Component>(app: &mut App, wanted: impl Fn(&P) -> bool) -> Node {
    let world = app.world_mut();
    let mut parts = world.query::<(&P, &Node)>();
    let found = parts.iter(world).find(|(part, _)| wanted(part));
    found.unwrap().1.clone()
}

/// The star is drawn in the middle of the map and the planet where the camera sees it, the
/// rows the chart does not have stay hidden, and the ship is drawn where the chart has it.
#[test]
fn the_rows_and_the_ship_are_drawn_where_the_camera_sees_them() {
    let mut app = rig();
    let star = node::<Ball>(&mut app, |ball| ball.0 == 0);
    assert_eq!(
        (star.display, star.left, star.top),
        (Display::Flex, percent(50), percent(50))
    );
    let orbit = *app.world().resource::<Orbit>();
    let board = app.world().resource::<Board>().clone();
    let (point, _) = orbit.eye.project(board.lines[1].at).unwrap();
    let planet = node::<Ball>(&mut app, |ball| ball.0 == 1);
    assert_eq!(planet.left, spot(point, Vec2::ZERO, Vec2::ZERO).left);
    assert!(point.x > 0.0);
    let spare = node::<Ball>(&mut app, |ball| ball.0 == BALLS - 1);
    assert_eq!(spare.display, Display::None);
    let (at, _) = orbit.eye.project(board.ship).unwrap();
    let ship = node::<Mark>(&mut app, |mark| mark.0 == 0);
    assert_eq!(
        (ship.display, ship.left),
        (Display::Flex, spot(at, Vec2::ZERO, Vec2::ZERO).left)
    );
    assert!(at.x > 0.0 && at.x < point.x);
    assert_eq!(app.world().resource::<Spots>().0.len(), 3);
}

/// What the camera has behind it is hidden.
#[test]
fn rows_behind_the_camera_are_hidden() {
    let mut app = rig();
    let star = app.world().resource::<Board>().lines[0].at;
    let mut orbit = app.world_mut().resource_mut::<Orbit>();
    orbit.eye.focus = star + DVec3::NEG_Y * 5.0e12;
    app.update();
    let ball = node::<Ball>(&mut app, |ball| ball.0 == 0);
    assert_eq!(ball.display, Display::None);
    assert!(app.world().resource::<Spots>().0.is_empty());
}

/// Returns whether the one node marked `M` is shown.
fn flex<M: Component>(app: &mut App) -> bool {
    let world = app.world_mut();
    let mut nodes = world.query_filtered::<&Node, With<M>>();
    nodes.single(world).unwrap().display == Display::Flex
}

/// The layer of the 3D view shows in place of the markers of the flat chart, and hides when
/// the view is switched off or the map shows a planet.
#[test]
fn the_layer_shows_only_in_space() {
    let mut app = rig();
    let shown = |app: &mut App| {
        app.update();
        (flex::<SpaceLayer>(app), flex::<PinLayer>(app))
    };
    assert_eq!(shown(&mut app), (true, false));
    app.world_mut().resource_mut::<Orbit>().on = false;
    assert_eq!(shown(&mut app), (false, true));
    app.world_mut().resource_mut::<Orbit>().on = true;
    *app.world_mut().resource_mut::<Level>() = Level::Planet(Default::default());
    assert_eq!(shown(&mut app), (false, true));
}

/// A planet seen close is drawn at its true size in a faint tone, not as a white square over
/// the map, while a row seen from afar keeps the full tone of its mark.
#[test]
fn a_planet_seen_close_is_faint() {
    let mut app = rig();
    let fill = |app: &mut App, row: usize| {
        let world = app.world_mut();
        let mut balls = world.query::<(&Ball, &Node, &BackgroundColor)>();
        let found = balls.iter(world).find(|(ball, ..)| ball.0 == row);
        found
            .map(|(_, node, fill)| (node.width, fill.0.alpha()))
            .unwrap()
    };
    assert!(fill(&mut app, 0).1 > 0.5);
    let universe = Universe::new(3);
    let world = universe.planet(universe.home());
    let close = 3.0 * world.radius;
    let planet = {
        let mut board = app.world_mut().resource_mut::<Board>();
        board.worlds = vec![None, Some(world), None];
        board.lines[1].at
    };
    let eye = above().eye;
    app.world_mut().resource_mut::<Orbit>().eye = Eye {
        focus: planet,
        dist: close,
        ..eye
    };
    app.update();
    let (width, alpha) = fill(&mut app, 1);
    assert!(matches!(width, Val::Px(side) if side > 100.0), "{width:?}");
    assert!(alpha <= TRUE_SIZE + 1e-6, "{alpha}");
}
