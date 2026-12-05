//! A list the player picks one thing from, as the list on the left of the map: rows as high as
//! a control under headings in spaced capitals, the selected row on the selection fill, a dot
//! on the rows that can be acted on now, and a search that narrows it.
//!
//! ```text
//! TOOLS
//! [ [#] Stone pickaxe ........ 2.1 kg ]   the selected row
//!   [#] Flint knife .......... 0.4 kg  *  a dot: can be acted on now
//! ```
//!
//! The rows are buttons: the screen puts its own marker on each and answers its `Activate`.

use bevy::prelude::*;

use crate::ui::item::frame;
use crate::ui::line::{Line, spacer};
use crate::ui::role::Role;
use crate::ui::style::Selected;
use crate::ui::text::label;
use crate::ui::theme;
use crate::ui::widgets::caps;

/// Width and height in pixels of the dot of a row that can be acted on now.
pub const DOT: f32 = theme::S2;

/// Returns the node of a row of a list: as wide as the list, one control high, rounded as a row.
fn row_node() -> Node {
    Node {
        width: percent(100),
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(theme::ICON_GAP),
        padding: UiRect::horizontal(px(theme::S2)),
        overflow: Overflow::clip(),
        border_radius: BorderRadius::all(px(theme::RADIUS_S)),
        ..default()
    }
}

/// Returns the dot at the end of a row, white when `on`, else nothing to see but its room.
fn dot(on: bool) -> impl Bundle {
    let node = Node {
        width: px(DOT),
        height: px(DOT),
        flex_shrink: 0.0,
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let fill = [Color::NONE, theme::TEXT][usize::from(on)];
    (node, BackgroundColor(fill), Pickable::IGNORE)
}

/// What a row of a list says.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PickRow {
    /// Its name, cut to the room of the row by the caller.
    pub title: String,
    /// The short fact at its right end, such as a mass or a count.
    pub fact: String,
    /// Whether it carries the selection fill.
    pub selected: bool,
    /// Whether it carries the dot: it can be acted on now.
    pub dot: bool,
}

/// A row of a list: `lead`, a picture or an icon as wide as an icon, then the name, the fact at
/// its right end and the dot. It is a button tinted under the pointer and on the selection fill
/// while it is the selected row.
pub fn pick_row(lead: impl Bundle, row: &PickRow) -> impl Bundle {
    let name = Node {
        flex_shrink: 1.0,
        min_width: px(0),
        overflow: Overflow::clip(),
        ..default()
    };
    let title = label(row.title.clone(), Role::Small, theme::TEXT);
    let fact = label(row.fact.clone(), Role::Small, theme::TEXT_2);
    (
        frame(),
        Selected(row.selected),
        Line(Role::Small),
        row_node(),
        children![lead, (name, children![title]), spacer(), fact, dot(row.dot)],
    )
}

/// The heading of a group of rows, in spaced capitals, a little apart from the group above.
pub fn list_head(title: &str) -> impl Bundle {
    let node = Node {
        margin: UiRect::top(px(theme::S2)),
        ..row_node()
    };
    (Line(Role::Small), node, children![caps(title)])
}

/// Returns how many characters of small text a row of a list `width` pixels wide has room for
/// in its name, with a lead as wide as an icon and a fact of `fact` characters at its end.
pub fn name_room(width: f32, fact: usize) -> usize {
    let glyph = Role::Small.glyph();
    let used = 2.0 * theme::S2 + theme::ICON + DOT + 4.0 * theme::ICON_GAP;
    let left = width - used - fact as f32 * glyph;
    (left / glyph + 0.01).max(0.0) as usize
}

/// Returns the item `by` places from `now` in `list`, held at its ends. With nothing selected,
/// a step down selects the first item and a step up the last. An empty list gives nothing.
pub fn pick_step<T: PartialEq + Copy>(list: &[T], now: Option<T>, by: isize) -> Option<T> {
    let last = list.len().checked_sub(1)?;
    let at = now.and_then(|now| list.iter().position(|item| *item == now));
    let next = match at {
        Some(at) => at.saturating_add_signed(by).min(last),
        None if by < 0 => last,
        None => 0,
    };
    list.get(next).copied()
}

/// A tab of a row of tabs: a pill with `words`, on the selection fill while it is the `open` one.
/// The screen puts its own marker on it and answers its `Activate`.
pub fn tab_pill(words: impl Into<String>, open: bool) -> impl Bundle {
    let node = Node {
        height: px(theme::ROW_HEIGHT),
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        padding: UiRect::horizontal(px(theme::S3)),
        border_radius: BorderRadius::all(px(theme::RADIUS_PILL)),
        ..default()
    };
    let name = label(words, Role::Small, theme::TEXT);
    (frame(), Selected(open), node, children![name])
}
