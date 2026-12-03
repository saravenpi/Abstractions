//! Tests of the turn of the doll by hand: a drag across its picture turns it about its height by
//! the share of the picture it crossed, and never tilts it; let go, it turns on from where it was
//! left; a press on a cell never grabs it.

use std::f32::consts::TAU;
use std::time::Duration;

use bevy::math::DVec2;
use bevy::prelude::*;
use bevy::time::TimeUpdateStrategy;
use bevy::window::PrimaryWindow;

use super::doll::{DollView, Pivot};
use super::drag::{Over, Spot};
use super::spin::{Spin, grab, turn};
use super::tune::DOLL_TURN;

/// Width of the picture of the doll in the tests, in pixels.
const WIDE: f32 = 144.0;

/// Left edge of the picture of the doll in the tests, in pixels.
const LEFT: f32 = 400.0;

/// Seconds a frame of the tests lasts.
const FRAME: f32 = 0.1;

/// Returns an app with a window, the picture of the doll at [`LEFT`], a doll facing the camera
/// and the systems that turn it, after a first frame.
fn app() -> App {
    let mut app = App::new();
    let frame = Duration::from_secs_f32(FRAME);
    app.add_plugins(MinimalPlugins)
        .insert_resource(TimeUpdateStrategy::ManualDuration(frame))
        .init_resource::<ButtonInput<MouseButton>>()
        .init_resource::<Over>()
        .add_systems(Update, (grab, turn).chain());
    let node = ComputedNode {
        size: Vec2::new(WIDE, 256.0),
        ..ComputedNode::DEFAULT
    };
    let place = UiGlobalTransform::from_xy(LEFT + WIDE / 2.0, 300.0);
    let world = app.world_mut();
    world.spawn((Window::default(), PrimaryWindow));
    world.spawn((DollView, node, place));
    world.spawn((Pivot, Spin::default(), Transform::default()));
    app.update();
    app
}

/// Runs a frame with the pointer at `x` pixels and the left button as `press` leaves it: pressed
/// this frame, still held, or let go.
fn frame(app: &mut App, x: f32, press: Option<bool>) {
    let world = app.world_mut();
    let mut windows = world.query_filtered::<&mut Window, With<PrimaryWindow>>();
    let mut window = windows.single_mut(world).expect("a window");
    window.set_physical_cursor_position(Some(DVec2::new(f64::from(x), 300.0)));
    let mut buttons = world.resource_mut::<ButtonInput<MouseButton>>();
    buttons.clear();
    match press {
        Some(true) => buttons.press(MouseButton::Left),
        Some(false) => {}
        None => buttons.release(MouseButton::Left),
    }
    app.update();
}

/// Returns the turn of the doll as its pivot stands: about its height, then its tilts forward
/// and sideways.
fn stands(app: &mut App) -> (f32, f32, f32) {
    let world = app.world_mut();
    let mut pivots = world.query_filtered::<&Transform, With<Pivot>>();
    let pivot = pivots.single(world).expect("a pivot");
    pivot.rotation.to_euler(EulerRot::YXZ)
}

/// A drag across a quarter of the picture turns the doll a quarter turn, with no tilt, and the
/// slow turn waits while the button is held.
#[test]
fn a_drag_turns_the_doll_about_its_height() {
    let mut app = app();
    let start = stands(&mut app).0;
    frame(&mut app, LEFT + 20.0, Some(true));
    frame(&mut app, LEFT + 20.0 + WIDE / 4.0, Some(false));
    frame(&mut app, LEFT + 20.0 + WIDE / 4.0, Some(false));
    let (yaw, pitch, roll) = stands(&mut app);
    let turned = (yaw - start).rem_euclid(TAU);
    assert!((turned - TAU / 4.0).abs() < 1e-3, "turned {turned}");
    assert!(
        pitch.abs() < 1e-5 && roll.abs() < 1e-5,
        "tilted {pitch} {roll}"
    );
}

/// Let go, the doll turns on from the angle the drag left it at, easing back into its slow turn.
#[test]
fn the_slow_turn_resumes_from_the_dragged_angle() {
    let mut app = app();
    frame(&mut app, LEFT + 20.0, Some(true));
    frame(&mut app, LEFT + 20.0 + WIDE / 4.0, Some(false));
    frame(&mut app, LEFT + 20.0 + WIDE / 4.0, Some(false));
    let left = stands(&mut app).0;
    frame(&mut app, LEFT + 20.0 + WIDE / 4.0, None);
    let moved = (stands(&mut app).0 - left).rem_euclid(TAU);
    assert!(moved > 0.0 && moved < DOLL_TURN * FRAME, "moved {moved}");
    for _ in 0..100 {
        frame(&mut app, LEFT, None);
    }
    let spin = *app
        .world_mut()
        .query::<&Spin>()
        .single(app.world())
        .expect("a doll");
    assert!((spin.rate - DOLL_TURN).abs() < 1e-3 && !spin.held);
}

/// A press on a cell over the picture never grabs the doll: it keeps its slow turn.
#[test]
fn a_press_on_a_cell_never_grabs_the_doll() {
    let mut app = app();
    app.world_mut().resource_mut::<Over>().0 = Some(Spot::Back);
    frame(&mut app, LEFT + 20.0, Some(true));
    frame(&mut app, LEFT + 20.0 + WIDE / 2.0, Some(false));
    let spin = *app
        .world_mut()
        .query::<&Spin>()
        .single(app.world())
        .expect("a doll");
    assert!(!spin.held && (spin.rate - DOLL_TURN).abs() < 1e-6);
}
