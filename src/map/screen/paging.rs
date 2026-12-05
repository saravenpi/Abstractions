//! The pages of the facts of the detail panel. The facts are rows of different heights, so
//! the panel never shows part of one: Page Down brings the first row cut at the bottom to the
//! top, Page Up brings back the rows above that fill the view, and a row not whole in view, as
//! after the wheel or on the last page, is hidden until it is. The line under the facts names
//! the page keys only while a row waits below the view.

use bevy::prelude::*;
use bevy::ui::{ComputedNode, UiGlobalTransform};

use super::frame::FactsBody;
use super::keys::{Facts, PageHint};
use crate::computer::Typing;

/// A row of the facts: its top and its bottom under the top of the facts, in logical pixels.
pub type Span = (f32, f32);

/// The rounding, in logical pixels, that does not make a row cut.
const SLACK: f32 = 0.5;

/// The keys that turn the page of the facts, each with true when it turns it down.
pub const PAGES: [(KeyCode, bool); 2] = [(KeyCode::PageUp, false), (KeyCode::PageDown, true)];

/// Returns true when `row` is whole in a view `view` pixels tall scrolled by `offset` pixels.
pub fn whole(row: Span, offset: f32, view: f32) -> bool {
    row.0 >= offset - SLACK && row.1 <= offset + view + SLACK
}

/// Returns true when a row of `rows` ends under the bottom of the view: there is more below.
pub fn below(rows: &[Span], offset: f32, view: f32) -> bool {
    rows.iter().any(|row| row.1 > offset + view + SLACK)
}

/// Returns the offset of the next page of `rows` in a view `view` pixels tall scrolled by
/// `offset` pixels: down, the top of the first row cut at the bottom; up, the top of the
/// first row from which the rows above the view fill it. Both stay on the top of a row.
pub fn page(rows: &[Span], offset: f32, view: f32, down: bool) -> f32 {
    if down {
        let cut = rows
            .iter()
            .find(|row| row.1 > offset + view + SLACK && row.0 > offset + SLACK);
        return cut.map_or(offset, |row| row.0);
    }
    let mut tops = rows.iter().map(|row| row.0);
    let first = tops.find(|top| *top >= offset - view - SLACK);
    first.map_or(0.0, |top| top.min(offset))
}

/// The column of the facts and every node in it, as the layout placed them.
type Laid<'w, 's> = (
    Query<
        'w,
        's,
        (
            &'static ComputedNode,
            &'static UiGlobalTransform,
            &'static Children,
        ),
        With<FactsBody>,
    >,
    Query<'w, 's, (&'static ComputedNode, &'static UiGlobalTransform)>,
);

/// Returns the top of `node` placed at `at`, in physical pixels.
fn top(node: &ComputedNode, at: &UiGlobalTransform) -> f32 {
    at.translation.y - node.size().y * 0.5
}

/// Writes into `spans` the rows of the facts, in their order, under the top of their column,
/// and returns the rows. A row not placed yet counts as empty at the top.
fn measure<'a>((bodies, rows): &'a Laid, spans: &mut Vec<Span>) -> Option<&'a Children> {
    spans.clear();
    let (body, at, children) = bodies.iter().next()?;
    let (start, scale) = (top(body, at), body.inverse_scale_factor);
    let span = |(node, place): (&ComputedNode, &UiGlobalTransform)| {
        let from = (top(node, place) - start) * scale;
        (from, from + node.size().y * scale)
    };
    let placed = children
        .into_iter()
        .map(|row| rows.get(*row).map_or((0.0, 0.0), span));
    spans.extend(placed);
    Some(children)
}

/// Turns the page of the facts on Page Up and Page Down, unless a search or a name is typed
/// or was just ended, to the top of a row and inside what the facts can scroll.
pub(super) fn turn(
    keys: Res<ButtonInput<KeyCode>>,
    typing: Res<Typing>,
    mut views: Query<(&ComputedNode, &mut ScrollPosition), With<Facts>>,
    laid: Laid,
    mut spans: Local<Vec<Span>>,
) {
    let pressed = PAGES.iter().find(|(key, _)| keys.just_pressed(*key));
    let (Some((_, down)), Ok((view, mut scroll))) = (pressed, views.single_mut()) else {
        return;
    };
    if !typing.is_off() || typing.is_changed() {
        return;
    }
    measure(&laid, &mut spans);
    let scale = view.inverse_scale_factor;
    let (offset, height) = (view.scroll_position.y * scale, view.size().y * scale);
    let room = (view.content_size.y * scale - height).max(0.0);
    let wanted = page(&spans, offset, height, *down).clamp(0.0, room);
    if (scroll.0.y - wanted).abs() > SLACK {
        scroll.0.y = wanted;
    }
}

/// Hides every row of the facts that is not whole in view, after the layout of this frame and
/// before the visibility is passed down, so no frame shows part of a row. Shows the line that
/// names the page keys while a row waits below the view.
pub(super) fn clip(
    views: Query<&ComputedNode, With<Facts>>,
    laid: Laid,
    mut seen: Query<&mut Visibility>,
    mut hints: Query<&mut Node, With<PageHint>>,
    mut spans: Local<Vec<Span>>,
) {
    let Ok(view) = views.single() else {
        return;
    };
    let Some(children) = measure(&laid, &mut spans) else {
        return;
    };
    let scale = view.inverse_scale_factor;
    let (offset, height) = (view.scroll_position.y * scale, view.size().y * scale);
    for (row, span) in children.into_iter().zip(spans.iter()) {
        let wanted =
            [Visibility::Hidden, Visibility::Inherited][usize::from(whole(*span, offset, height))];
        if let Ok(mut shown) = seen.get_mut(*row) {
            shown.set_if_neq(wanted);
        }
    }
    let display = [Display::None, Display::Flex][usize::from(below(&spans, offset, height))];
    for mut node in hints.iter_mut().filter(|node| node.display != display) {
        node.display = display;
    }
}

#[cfg(test)]
#[path = "paging_tests.rs"]
mod tests;
