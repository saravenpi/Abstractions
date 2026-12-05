//! Tests of the pages of the facts: a row cut by the bottom of the view is hidden, Page Down
//! brings it whole to the top, and nothing is skipped.

use super::{SLACK, Span, page, whole};
use crate::computer::Row;
use crate::computer::tests_fit::planets;
use crate::map::screen::measure::{INNER, REFERENCE, measure};
use crate::ui::{Role, theme};
use crate::universe::Universe;

/// The room the facts have at the reference window: the columns less the padding of the
/// panel, its title, the line under it, one line of buttons, a sentence of two lines and the
/// four gaps between those five parts.
fn room() -> f32 {
    let parts = Role::Heading.line() + 3.0 * Role::Small.line() + theme::ROW_HEIGHT;
    measure(REFERENCE).height - 2.0 * theme::S4 - parts - 4.0 * theme::S3
}

/// Returns true when a row of `rows` ends under the bottom of the view: there is more below.
fn below(rows: &[Span], offset: f32, view: f32) -> bool {
    rows.iter().any(|row| row.1 > offset + view + SLACK)
}

/// Returns the height of `row` as the panel lays it out, and the margin over it.
fn tall(row: &Row) -> (f32, f32) {
    let lines = |words: &str| {
        (words.chars().count() as f32 * Role::Small.glyph() / INNER)
            .ceil()
            .max(1.0)
    };
    match row {
        Row::Heading(..) => (Role::Small.line(), theme::S3),
        Row::Stat { .. } => (Role::Body.line(), 0.0),
        Row::Meaning(words) => (lines(words) * Role::Small.line(), 0.0),
        Row::Note(words) => (lines(words) * Role::Small.line(), 0.0),
    }
}

/// Returns the rows of the longest card of a planet, placed in a column `S2` apart.
fn long_card() -> Vec<Span> {
    let cards = planets(&Universe::new(7));
    let card = cards
        .into_iter()
        .max_by_key(|card| card.rows.len())
        .unwrap();
    let mut at = 0.0;
    let mut spans = Vec::new();
    for row in &card.rows {
        let (height, margin) = tall(row);
        at += margin;
        spans.push((at, at + height));
        at += height + theme::S2;
    }
    spans
}

/// Returns the rows of `spans` that show in a view `view` tall scrolled by `offset`.
fn shown(spans: &[Span], offset: f32, view: f32) -> Vec<Span> {
    spans
        .iter()
        .copied()
        .filter(|row| whole(*row, offset, view))
        .collect()
}

/// Rows 28 tall every 36 in a view 260 tall: the eighth row, from 252 to 280, is cut at the
/// bottom, so it is hidden, and Page Down brings it to the top, whole.
#[test]
fn a_cut_row_is_hidden_then_comes_first() {
    let spans: Vec<Span> = (0..20)
        .map(|i| (i as f32 * 36.0, i as f32 * 36.0 + 28.0))
        .collect();
    assert_eq!(shown(&spans, 0.0, 260.0), spans[..7].to_vec());
    assert!(!whole(spans[7], 0.0, 260.0));
    let next = page(&spans, 0.0, 260.0, true);
    assert_eq!(next, spans[7].0);
    assert_eq!(shown(&spans, next, 260.0), spans[7..14].to_vec());
    assert_eq!(page(&spans, next, 260.0, false), 0.0);
}

/// For the room of the panel and the longest card, every row shown at the first page and
/// after one Page Down lies whole inside the view, the shown rows follow each other with none
/// hidden between them, and the second page starts on the first row the first page left out.
#[test]
fn every_shown_row_is_whole_on_the_first_two_pages() {
    let (spans, view) = (long_card(), room());
    assert!(below(&spans, 0.0, view), "the card fits: {view} px");
    let second = page(&spans, 0.0, view, true);
    for offset in [0.0, second] {
        let rows = shown(&spans, offset, view);
        assert!(!rows.is_empty());
        assert!(
            rows.iter()
                .all(|row| row.0 >= offset && row.1 <= offset + view)
        );
        let first = spans.iter().position(|row| *row == rows[0]).unwrap();
        assert_eq!(rows, spans[first..first + rows.len()].to_vec());
        assert_eq!(Some(first), spans.iter().position(|row| row.0 >= offset));
    }
    let left = spans.iter().find(|row| !whole(**row, 0.0, view)).unwrap();
    assert_eq!(second, left.0);
}

/// On the last page nothing is below and Page Down stays.
#[test]
fn page_down_stays_on_the_last_page() {
    let spans: Vec<Span> = (0..10)
        .map(|i| (i as f32 * 36.0, i as f32 * 36.0 + 28.0))
        .collect();
    let last = page(&spans, 0.0, 260.0, true);
    assert!(!below(&spans, last, 260.0));
    assert_eq!(page(&spans, last, 260.0, true), last);
    assert!(below(&spans, 0.0, 260.0));
}
