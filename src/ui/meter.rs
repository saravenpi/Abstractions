//! Bars that show a share: a thin meter, and a stat row that names a number, draws its share and
//! prints its value. A number the player compares is read faster as a bar than as a float.
//!
//! ```text
//! Reach    [######----]  0.82 m
//! label    meter         value
//! ```

use bevy::prelude::*;

use super::role::Role;
use super::text::label;
use super::theme;

/// Height in pixels of a meter.
pub const METER: f32 = theme::S1;

/// Width in pixels of the label column of a stat row: six glyphs of small text. A row whose
/// labels are longer takes a column of its own width through [`stat_in`].
pub const STAT_LABEL: f32 = 64.0;

/// Width in pixels of the meter of a stat row.
pub const STAT_METER: f32 = 64.0;

/// Marks a stat row.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Stat;

/// A meter `width` pixels wide filled to `share`, 0 to 1: the filled part in `TEXT` over the rest
/// in `HAIRLINE`, the track of every bar.
pub fn meter(width: f32, share: f32) -> impl Bundle {
    meter_tinted(width, share, theme::TEXT)
}

/// A meter like [`meter`] whose filled part is `fill`: `WARN` where the share means a warning.
pub fn meter_tinted(width: f32, share: f32, fill: Color) -> impl Bundle {
    let node = Node {
        width: px(width),
        height: px(METER),
        flex_shrink: 0.0,
        ..default()
    };
    let filled = Node {
        width: percent(share.clamp(0.0, 1.0) * 100.0),
        height: percent(100),
        ..default()
    };
    (
        node,
        BackgroundColor(theme::HAIRLINE),
        children![(filled, BackgroundColor(fill))],
    )
}

/// A stat row: `name` in secondary text, a meter filled to `share` and `value` in primary text,
/// on one small line, its label column [`STAT_LABEL`] wide.
pub fn stat(name: &str, share: f32, value: impl Into<String>) -> impl Bundle {
    stat_in(STAT_LABEL, name, share, value)
}

/// A stat row whose label column is `column` pixels wide: wide enough for the longest label of
/// its group, so the meters of the group line up and never start inside a label.
pub fn stat_in(column: f32, name: &str, share: f32, value: impl Into<String>) -> impl Bundle {
    let node = Node {
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        min_height: px(theme::LINE_SMALL),
        flex_shrink: 0.0,
        ..default()
    };
    let column = Node {
        width: px(column),
        flex_shrink: 0.0,
        ..default()
    };
    (
        Stat,
        node,
        children![
            (label(name, Role::Small, theme::TEXT_2), column),
            meter(STAT_METER, share),
            label(value, Role::Small, theme::TEXT),
        ],
    )
}
