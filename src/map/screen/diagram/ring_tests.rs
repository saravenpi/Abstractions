//! Tests of the rings of the diagram: where the box of a ring lies on the sheet.

use super::frame;

/// A ring is centred on the middle of the sheet: its box starts as far from the left as it
/// ends from the right. The ring that touches the edge of the chart fills the sheet.
#[test]
fn a_ring_is_centred_on_the_sheet() {
    assert_eq!(frame(1.0), (0.0, 100.0));
    let (corner, side) = frame(0.5);
    assert_eq!((corner, side), (25.0, 50.0));
    assert_eq!(corner + side + corner, 100.0);
}
