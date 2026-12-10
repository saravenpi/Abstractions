//! The places of the parts of a hotbar slot: the number in its top left corner, the count in its
//! bottom right corner, and the accent bar along its foot.

use bevy::prelude::*;

use super::{MARK, NUMBER};
use crate::ui::theme;

/// Returns the place of the number of a slot: in its top left corner, out of the way of the icon
/// centred under it.
pub(super) fn corner() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(NUMBER),
        top: px(NUMBER),
        ..default()
    }
}

/// Returns the place of the count of a slot, the rounds of a gun or the size of a stack: in its
/// bottom right corner, on the grid.
pub(super) fn count() -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: px(NUMBER),
        bottom: px(NUMBER),
        ..default()
    }
}

/// Returns the bar along the foot of a slot: the accent while `held`, else clear.
pub(super) fn accent(held: bool) -> impl Bundle {
    (
        Node {
            position_type: PositionType::Absolute,
            left: px(0),
            bottom: px(0),
            width: percent(100),
            height: px(MARK),
            ..default()
        },
        BackgroundColor([Color::NONE, theme::ACCENT][usize::from(held)]),
    )
}
