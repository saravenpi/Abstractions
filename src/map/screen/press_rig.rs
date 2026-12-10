//! The pointer of the map screen driven step by step: a press, a hold and a release, each step
//! running the aim system and then the press system once. Each run starts the aim system fresh,
//! so what it keeps between frames is not carried across steps. The pointer sits over the map
//! and its panel at the pixel asked for, so the hover, the drag and the click run the real code.

use bevy::ecs::system::RunSystemOnce;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::desk::Scope;
use super::diagram::pointer::{aim, press};
use super::diagram::spots::{pixel, under};
use super::frame::{Area, Field};

/// Pixels of the grid the rig searches for bare map, on each side of the map.
const GRID: u32 = 16;

/// Returns a pixel of the map that no body, belt or comet lies under, found on a grid by the
/// same hit test the pointer uses, so a click there selects nothing.
fn bare(scope: &Scope) -> Vec2 {
    let mut probe = Scope {
        over: true,
        dragged: false,
        ..scope.clone()
    };
    let cells = (0..GRID).flat_map(|x| (0..GRID).map(move |y| Vec2::new(x as f32, y as f32)));
    let mut pixels = cells.map(|cell| (cell + 0.5) * scope.side / GRID as f32);
    pixels
        .find(|&at| {
            probe.at = at;
            under(&probe) == (None, None)
        })
        .expect("the map has a bare pixel")
}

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
        row.map_or_else(
            || bare(scope),
            |row| pixel(scope.lens, scope.side, scope.spots[row]),
        )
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
