//! Map tests: the wheel carries the map out of a planet once it shows the whole of it, and the
//! 3D view of the system then opens beside that planet instead of framing the whole system.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;

use super::orbit::{Orbit, frame};
use crate::computer::{Board, Tab, Target};
use crate::map::glance::leaving;
use crate::map::level::{GROUND, WHOLE};
use crate::map::nav::Place;
use crate::map::sight::Sight;
use crate::map::space::tune::BACK;
use crate::map::surface::Surface;
use crate::universe::{BodyId, Universe};

/// The wheel leaves a planet only when it zooms out from the whole planet: zooming in, or out
/// from closer, stays on the planet.
#[test]
fn the_wheel_leaves_a_planet_shown_whole() {
    let at = |zoom: f32| Surface {
        goal: Sight { zoom, ..default() },
        ..default()
    };
    assert!(leaving(&at(WHOLE), -1.0));
    assert!(!leaving(&at(WHOLE), 1.0));
    assert!(!leaving(&at(GROUND), -1.0));
}

/// Returns the chart of the system of home, the rows of the rig standing for its star and
/// home, and home.
fn home_system() -> (Board, BodyId) {
    let universe = Universe::new(3);
    let body = universe.home();
    let mut lines = super::rig::system();
    lines[0].target = Target::Star(body.star);
    lines[1].target = Target::Body(body);
    let board = Board {
        tab: Tab::System,
        inside: Some(Target::Star(body.star)),
        worlds: vec![None, Some(universe.planet(body)), None],
        lines,
        ..default()
    };
    (board, body)
}

/// Out of a planet, the 3D view of its system looks at that planet from a few of its radii,
/// at once, and follows it. The system shown again later is framed as usual.
#[test]
fn zooming_out_of_a_planet_frames_the_system_on_it() {
    let (board, body) = home_system();
    let spec = board.worlds[1].clone().unwrap();
    let planet = board.lines[1].at;
    let mut app = App::new();
    app.init_resource::<Orbit>().insert_resource(board);
    app.insert_resource(Surface {
        left: Some(body),
        ..default()
    });
    app.world_mut().run_system_once(frame).unwrap();
    let orbit = *app.world().resource::<Orbit>();
    assert_eq!(orbit.goal.focus, planet);
    assert_eq!(orbit.goal.dist, BACK * spec.radius);
    assert_eq!(orbit.eye, orbit.goal);
    assert_eq!(orbit.led, Some(Target::Body(body)));
    assert_eq!(orbit.shown, Some(Place::System(body.star)));
    assert_eq!(app.world().resource::<Surface>().left, None);
    app.world_mut().resource_mut::<Orbit>().goal.dist *= 3.0;
    app.world_mut().run_system_once(frame).unwrap();
    assert_eq!(
        app.world().resource::<Orbit>().goal.dist,
        3.0 * BACK * spec.radius
    );
}
