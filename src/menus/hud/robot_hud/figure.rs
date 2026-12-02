//! The figure of the robot condition corner: ten tracks in the shape of the robot, one per
//! body part, each with a fill that grows from the bottom.

use bevy::ecs::spawn::SpawnIter;
use bevy::prelude::*;

use super::Piece;
use crate::condition::Part;
use crate::ui::theme;

/// Width and height of the figure, in pixels.
pub const FIGURE: Vec2 = Vec2::new(96.0, 92.0);

/// Returns `(left, top, width, height)` in pixels of `part` inside the figure, on the 4 pixel
/// grid.
pub fn part_rect(part: Part) -> (f32, f32, f32, f32) {
    match part {
        Part::Head => (36.0, 0.0, 24.0, 16.0),
        Part::WingL => (0.0, 20.0, 12.0, 28.0),
        Part::ArmL => (16.0, 20.0, 12.0, 32.0),
        Part::Torso => (32.0, 20.0, 32.0, 32.0),
        Part::ArmR => (68.0, 20.0, 12.0, 32.0),
        Part::WingR => (84.0, 20.0, 12.0, 28.0),
        Part::LegL => (32.0, 56.0, 12.0, 20.0),
        Part::LegR => (52.0, 56.0, 12.0, 20.0),
        Part::BootL => (28.0, 80.0, 16.0, 12.0),
        Part::BootR => (52.0, 80.0, 16.0, 12.0),
    }
}

/// The track of one body part with its fill, which grows from the bottom.
fn part_cell(part: Part) -> impl Bundle {
    let (left, top, width, height) = part_rect(part);
    let fill = Node {
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(left),
            top: px(top),
            width: px(width),
            height: px(height),
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        BackgroundColor(theme::SLOT_FULL),
        children![(Piece::Part(part), fill, BackgroundColor(theme::TEXT))],
    )
}

/// The figure: every body part at its place.
pub fn figure() -> impl Bundle {
    (
        Node {
            width: px(FIGURE.x),
            height: px(FIGURE.y),
            flex_shrink: 0.0,
            ..default()
        },
        Children::spawn(SpawnIter(Part::ALL.into_iter().map(part_cell))),
    )
}
