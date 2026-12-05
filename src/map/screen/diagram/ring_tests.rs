//! Tests of the rings of the diagram: where the box of a ring lies on the sheet, and which
//! rings carry a distance.

use super::{frame, marks, tag_size};
use crate::computer::{Board, Tab};
use crate::map::screen::diagram::spots::rings;
use crate::ui::Role;

/// A ring is centred on the middle of the sheet: its box starts as far from the left as it
/// ends from the right. The ring that touches the edge of the chart fills the sheet.
#[test]
fn a_ring_is_centred_on_the_sheet() {
    assert_eq!(frame(1.0), (0.0, 100.0));
    let (corner, side) = frame(0.5);
    assert_eq!((corner, side), (25.0, 50.0));
    assert_eq!(corner + side + corner, 100.0);
}

/// A system has no ring of distance: it is not to scale. A chart of far things has its three,
/// each with a distance in words, and the label of a ring is as high as a line of small text
/// and wider than its words.
#[test]
fn only_a_chart_of_far_things_names_its_rings() {
    let system = Board {
        tab: Tab::System,
        ..Board::default()
    };
    assert!(marks(&system).is_empty());
    let far = Board {
        tab: Tab::Galaxy,
        ..Board::default()
    };
    let named = marks(&far);
    let radii: Vec<f32> = named.iter().map(|(radius, _)| *radius).collect();
    assert_eq!(radii, rings());
    assert!(named.iter().all(|(_, words)| !words.is_empty()));
    let size = tag_size("3.22 ly");
    assert_eq!(size.y, Role::Small.line());
    assert!(size.x > 7.0 * Role::Small.glyph());
}
