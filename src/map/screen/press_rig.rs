//! The pointer of the map screen driven as a frame drives it: a press, a hold and a release,
//! each step read by the aim system and then the press system. The pointer sits over the map
//! and its panel at the pixel asked for, so the hover, the drag and the click run the real code.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::desk::Scope;
use super::diagram::pointer::{aim, press};
use super::diagram::spots::pixel;
use super::frame::{Area, Field};

/// The pixel of bare map, away from every body: the top left corner of the map.
const BARE: Vec2 = Vec2::splat(1.0);

/// Moves the pointer to `at` on the map, as the panel and the map read it: over both, at the
/// share of the map that `at` is, which the pointer system turns back into `at`.
fn point(world: &mut World, at: Vec2) {
    let (chart, side) = {
        let scope = world.resource::<Scope>();
        (scope.chart(), scope.side)
    };
    let pointed = RelativeCursorPosition {
        cursor_over: true,
        normalized: Some((at - 0.5 * side) / chart),
    };
    let mut cursors =
        world.query_filtered::<&mut RelativeCursorPosition, Or<(With<Field>, With<Area>)>>();
    for mut cursor in cursors.iter_mut(world) {
        *cursor = pointed;
    }
}

/// Puts the pointer on the map over the row `row`, or over bare map, presses the left button,
/// moves the pointer `by` pixels with it held and lets it go. Each step runs the pointer
/// systems in the order the frame does: the pointer is read, then the button.
pub(crate) fn click_at(app: &mut App, row: Option<usize>, by: f32) {
    let from = {
        let scope = app.world().resource::<Scope>();
        row.map_or(BARE, |row| pixel(scope.lens, scope.side, scope.spots[row]))
    };
    let world = app.world_mut();
    let steps: [fn(&mut ButtonInput<MouseButton>); 3] = [
        |buttons: &mut ButtonInput<MouseButton>| buttons.press(MouseButton::Left),
        |buttons: &mut ButtonInput<MouseButton>| buttons.clear(),
        |buttons: &mut ButtonInput<MouseButton>| buttons.release(MouseButton::Left),
    ];
    for (step, act) in steps.into_iter().enumerate() {
        point(world, from + Vec2::X * by * step.min(1) as f32);
        world.run_system_once(aim).expect("the pointer aims");
        act(&mut world.resource_mut::<ButtonInput<MouseButton>>());
        world.run_system_once(press).expect("the pointer runs");
    }
    world.resource_mut::<ButtonInput<MouseButton>>().clear();
}
