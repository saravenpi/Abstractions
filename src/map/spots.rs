//! Which body of a chart a marker is shown on: its planet, its star or its galaxy, whichever
//! the chart lists.

use crate::computer::{Line, Target};
use crate::menus::{Marker, MarkerPlace};

/// Returns the row the marker sits on in `lines`, when it stands on a body or star the chart shows.
pub fn row_of(marker: &Marker, lines: &[Line]) -> Option<usize> {
    let targets: &[Target] = match marker.place {
        MarkerPlace::Body(body, _) => &[
            Target::Body(body),
            Target::Star(body.star),
            Target::Galaxy(body.star.galaxy),
        ],
        MarkerPlace::Star(star, _) => &[Target::Star(star), Target::Galaxy(star.galaxy)],
        MarkerPlace::Anchor(_) => return None,
    };
    targets
        .iter()
        .find_map(|target| lines.iter().position(|line| line.target == *target))
}
