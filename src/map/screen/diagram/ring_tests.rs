//! Tests of the rings of the diagram: where the box of a ring lies on the sheet, which rings
//! carry a distance, which kind each chart draws and how quiet each kind is.

use bevy::prelude::*;

use super::{DASH, DISTANCE, Kind, ORBIT, ORBIT_CHOSEN, OVERLAP, frame, marks, rounds, tag_size};
use crate::computer::{Board, Tab};
use crate::map::screen::diagram::spots::rings;
use crate::map::screen::diagram::system::{layout, tests::system};
use crate::ui::{Role, theme};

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

/// Returns a board of `tab` that lists the star, the two planets and the moons of the test
/// system, with where the system diagram draws them.
fn charted(tab: Tab) -> (Board, Vec<Vec2>) {
    let lines = system();
    let spots = layout(&lines);
    let board = Board {
        tab,
        lines,
        ..Board::default()
    };
    (board, spots)
}

/// A system draws one orbit for each planet and no ring of distance. The stars and the
/// galaxies draw their three rings of distance and no orbit, whatever rows they list.
#[test]
fn each_chart_draws_its_own_kind_of_ring() {
    let (board, spots) = charted(Tab::System);
    let kinds: Vec<Kind> = rounds(&board, &spots, None)
        .iter()
        .map(|ring| ring.1)
        .collect();
    assert_eq!(kinds, [Kind::Orbit, Kind::Orbit]);
    for tab in [Tab::Galaxy, Tab::Universe] {
        let (board, spots) = charted(tab);
        let kinds: Vec<Kind> = rounds(&board, &spots, Some(1))
            .iter()
            .map(|ring| ring.1)
            .collect();
        assert_eq!(kinds, [Kind::Distance; 3], "{tab:?}");
    }
}

/// The orbit of the planet of a selected moon is a little brighter than the others, and a ring
/// is drawn where its planet is.
#[test]
fn the_chosen_orbit_is_a_little_brighter() {
    let (board, spots) = charted(Tab::System);
    let drawn = rounds(&board, &spots, Some(2));
    assert_eq!(drawn[0].2, ORBIT_CHOSEN);
    assert_eq!(drawn[1].2, ORBIT);
    assert!((drawn[0].0 - spots[1].length()).abs() < 1e-6);
}

/// A ring of distance is quieter than an orbit, and every ring is quieter than the dimmest
/// disc, a pin and a name.
#[test]
fn rings_stay_under_bodies_and_pins() {
    let alpha = |color: Color| color.alpha();
    assert!(alpha(DISTANCE) < alpha(ORBIT) && alpha(ORBIT) < alpha(ORBIT_CHOSEN));
    let dimmest = [theme::TEXT_2, theme::PIN, theme::TEXT].map(alpha);
    assert!(dimmest.iter().all(|body| alpha(ORBIT_CHOSEN) < *body));
}
