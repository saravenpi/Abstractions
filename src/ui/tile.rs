//! Pointer tiles: a card that can be chosen, and a tall row of two lines. Both are buttons with no
//! keyboard focus: the screen that holds them moves its own cursor and marks the chosen one with
//! [`Selected`], which tints it with `SELECT`. The pointer tints the one under it with `HOVER`.
//! Also the two ways words share one line: [`line`] centres words of one size and their marks,
//! [`words`] stands words of different sizes on one baseline.
//!
//! ```text
//! card      [ picture | words ............ | numbers ]   padding S3, blocks S3 apart
//! row_tall  [ [i] name ......................... mass ]   ROW_TALL high, padding INSET, any mark
//!           [     fact .................. value  bar  ]
//! ```

use bevy::prelude::*;

use super::item::frame;
use super::style::Selected;
use super::theme;

/// Marks a card.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct Tile;

/// Marks a tall row.
#[derive(Component, Debug, Clone, Copy, Default)]
pub struct TallRow;

/// A card the pointer can choose: blocks side by side, [`theme::S3`] apart and from its edge,
/// tinted while `chosen`. Its children are its blocks; on a narrow card the last ones wrap to a
/// line of their own, [`theme::S3`] under the others.
pub fn card(chosen: bool) -> impl Bundle {
    let node = Node {
        width: percent(100),
        flex_shrink: 0.0,
        flex_wrap: FlexWrap::Wrap,
        align_items: AlignItems::FlexStart,
        column_gap: px(theme::S3),
        row_gap: px(theme::S3),
        padding: UiRect::all(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_M)),
        ..default()
    };
    (Tile, frame(), Selected(chosen), node)
}

/// One line of words and marks inside a row or a card: left to right, [`theme::S2`] apart,
/// centred on the line. A child that sets `flex_grow` pushes the next ones to the right end.
pub fn line() -> Node {
    Node {
        width: percent(100),
        align_items: AlignItems::Center,
        column_gap: px(theme::S2),
        min_height: px(theme::LINE_SMALL),
        ..default()
    }
}

/// Words of different sizes side by side on one line, [`theme::S2`] apart, standing on one
/// baseline. Put only texts in it, and centre it in its row as one box, beside the icon and
/// the other boxes. A row that centres texts of different sizes centres their boxes, which
/// leaves the smaller text higher than the larger one: 2 pixels for small beside body text.
///
/// The layout knows no baseline of a text: it takes the bottom of its box. A text box is 1.2
/// sizes high and the font puts the baseline one size under its top, so the baseline is a
/// fifth of the size above the bottom, and two texts aligned here stand a fifth of the
/// difference of their sizes apart: under a pixel for small beside body text. A small text
/// beside a heading takes [`lifted`] as well.
pub fn words() -> Node {
    Node {
        align_items: AlignItems::Baseline,
        column_gap: px(theme::S2),
        ..default()
    }
}

/// The node of a small text that shares a line with a heading, in a row that aligns its
/// children on the baseline, as [`words`] does: [`theme::S1`] under the text lifts it by the
/// 3 pixels the bottoms of the two boxes are apart from their baselines.
pub fn lifted() -> Node {
    Node {
        padding: UiRect::bottom(px(theme::S1)),
        ..default()
    }
}

/// A row of two lines, [`theme::ROW_TALL`] high: `mark` on the icon line, an [`super::icon_slot`] or any
/// picture of the same [`theme::ICON`] size, then `top` over `under`, each built on a [`line`].
/// Tinted while `chosen`.
pub fn row_tall(
    mark: impl Bundle,
    chosen: bool,
    top: impl Bundle,
    under: impl Bundle,
) -> impl Bundle {
    let node = Node {
        width: percent(100),
        height: px(theme::ROW_TALL),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::INSET)),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    };
    let words = Node {
        flex_grow: 1.0,
        min_width: px(0),
        flex_direction: FlexDirection::Column,
        overflow: Overflow::clip(),
        ..default()
    };
    (
        TallRow,
        frame(),
        Selected(chosen),
        node,
        children![mark, (words, children![top, under])],
    )
}
