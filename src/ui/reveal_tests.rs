//! Tests of bringing a node into view: a node the layout has not placed yet moves nothing and
//! keeps its mark, and once placed below the view it scrolls the view down to it and loses it.

use bevy::ecs::system::RunSystemOnce;
use bevy::ui::{ComputedNode, UiGlobalTransform};

use super::*;

/// Returns a node of `height` pixels whose middle is `middle` pixels down the screen.
fn placed(height: f32, middle: f32) -> (ComputedNode, UiGlobalTransform) {
    let node = ComputedNode {
        size: Vec2::new(100.0, height),
        inverse_scale_factor: 1.0,
        ..default()
    };
    (node, UiGlobalTransform::from_xy(0.0, middle))
}

/// A row spawned this frame has no size and no place yet: the column stays where it is and the
/// row keeps its mark. Laid out under the bottom of the view, it scrolls the column down by the
/// least move and loses the mark.
#[test]
fn a_row_not_laid_out_yet_moves_nothing() {
    let mut world = World::new();
    let start = ScrollPosition(Vec2::new(0.0, 40.0));
    let view = world.spawn((Scroller, start, placed(200.0, 200.0))).id();
    let row = (
        Reveal,
        ComputedNode::default(),
        UiGlobalTransform::default(),
    );
    let row = world.spawn((row, ChildOf(view))).id();
    world.run_system_once(keep_in_view).expect("runs");
    assert_eq!(world.get::<ScrollPosition>(view).unwrap().y, 40.0);
    assert!(world.get::<Reveal>(row).is_some());
    world.entity_mut(row).insert(placed(40.0, 320.0));
    world.run_system_once(keep_in_view).expect("runs");
    assert_eq!(world.get::<ScrollPosition>(view).unwrap().y, 80.0);
    assert!(world.get::<Reveal>(row).is_none());
}
