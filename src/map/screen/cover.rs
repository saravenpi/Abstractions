//! The flat map of a planet over its whole panel. On a planet the map leaves the square of the
//! charts and covers its panel edge to edge, and its words, the caption, the place under the
//! pointer, the scale and the keys that move the map, lie over its bottom edge on a box of the
//! panel tint, so they read on any ground. A chart keeps its square and its words under it.

use bevy::prelude::*;

use super::desk::Scope;
use super::frame::Field;
use super::reset::reset_button;
use crate::map::level::Level;
use crate::map::ruler::scale;
use crate::map::{caption, coords};
use crate::ui::{Unshaded, spacer, theme};

/// Marks the box of the words of the map: what is under the pointer, the scale and the keys.
#[derive(Component)]
pub struct Info;

/// Returns the node of the map: the full inner area `chart` pixels wide and tall in the flow of
/// its panel, or on a planet the whole panel, `view` pixels, from its top left corner.
pub fn field_node(planet: bool, chart: Vec2, view: Vec2) -> Node {
    let inner = Node {
        width: px(chart.x),
        height: px(chart.y),
        flex_shrink: 0.0,
        overflow: Overflow::clip(),
        ..default()
    };
    match planet {
        false => inner,
        true => Node {
            position_type: PositionType::Absolute,
            left: px(0),
            top: px(0),
            width: px(view.x),
            height: px(view.y),
            ..inner
        },
    }
}

/// Returns the node of the box of the words: under the square of a chart, or on a planet over
/// the bottom edge of the map, set in from the edges of the panel and padded.
pub fn info_node(planet: bool) -> Node {
    let under = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_direction: FlexDirection::Column,
        row_gap: px(theme::S2),
        ..default()
    };
    match planet {
        false => under,
        true => Node {
            position_type: PositionType::Absolute,
            width: auto(),
            left: px(theme::S4),
            right: px(theme::S4),
            bottom: px(theme::S4),
            padding: UiRect::axes(px(theme::S3), px(theme::S2)),
            border_radius: BorderRadius::all(px(theme::RADIUS_M)),
            ..under
        },
    }
}

/// The box of the words of the map: one line that says what is under the pointer and the
/// scale. Nothing in it casts a shadow on the picture.
pub fn info() -> impl Bundle {
    let line = Node {
        width: percent(100),
        height: px(theme::ROW_HEIGHT),
        column_gap: px(theme::S3),
        overflow: Overflow::clip(),
        ..default()
    };
    let status = (
        line,
        children![caption(), coords(), spacer(), reset_button(), scale()],
    );
    (
        Info,
        Unshaded,
        info_node(false),
        BackgroundColor(Color::NONE),
        children![status],
    )
}

/// The nodes the level lays out: the map and the box of its words.
type Laid<'w, 's> = (
    Query<'w, 's, &'static mut Node, (With<Field>, Without<Info>)>,
    Query<'w, 's, (&'static mut Node, &'static mut BackgroundColor), (With<Info>, Without<Field>)>,
);

/// Lays the map and the box of its words for the level shown and the size of the panel, when
/// either changed or the screen was just spawned: a planet covers the panel under its words on
/// the panel tint, a chart keeps its square over its words.
pub(super) fn lay(
    (level, scope): (Res<Level>, Res<Scope>),
    fresh: Query<(), Added<Info>>,
    (mut fields, mut infos): Laid,
    mut last: Local<Option<(bool, Vec2, Vec2)>>,
) {
    let planet = matches!(*level, Level::Planet(_));
    let chart = scope.chart();
    let now = (planet, chart, scope.view);
    if *last == Some(now) && fresh.is_empty() {
        return;
    }
    *last = Some(now);
    let field = field_node(planet, chart, scope.view);
    for mut node in &mut fields {
        *node = field.clone();
    }
    let fill = BackgroundColor([Color::NONE, theme::PANEL][usize::from(planet)]);
    for (mut node, mut back) in &mut infos {
        *node = info_node(planet);
        back.set_if_neq(fill);
    }
}

#[cfg(test)]
#[path = "cover_tests.rs"]
mod tests;
