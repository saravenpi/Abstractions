//! The legend of the map, written over it with its other words: north at the right end of the
//! top line and the scale at the right end of the bottom line, on every view of the map.

use bevy::prelude::*;

use crate::ui::{Icon, Role, picture, text, theme};

/// Marks the bar whose length stands for the distance written above it.
#[derive(Component)]
pub struct ScaleBar;

/// Marks the text that says which distance the scale bar stands for.
#[derive(Component)]
pub struct ScaleText;

/// Marks the arrow that points to north, which turns with the 3D view.
#[derive(Component)]
pub struct NorthArrow;

/// North: an arrow that points to it, up on a flat map, and the letter. It is centred in a band
/// as high as the path of the levels at the other end of its line, so the two read as one line.
pub(super) fn north() -> impl Bundle {
    let band = Node {
        height: px(theme::ROW_COMPACT),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::S1),
        ..default()
    };
    let arrow = (
        NorthArrow,
        UiTransform::default(),
        picture(Icon::Arrow, theme::TEXT_2, theme::ICON_SMALL),
    );
    (
        band,
        children![arrow, text("N", Role::Small, theme::TEXT_2)],
    )
}

/// The scale of the map: a distance over a bar of that length, both at the right end.
pub(super) fn scale() -> impl Bundle {
    let bar = Node {
        height: px(2),
        ..default()
    };
    let node = Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::FlexEnd,
        flex_shrink: 0.0,
        ..default()
    };
    (
        node,
        children![
            (ScaleText, text("", Role::Small, theme::TEXT_2)),
            (ScaleBar, bar, BackgroundColor(theme::TEXT)),
        ],
    )
}
