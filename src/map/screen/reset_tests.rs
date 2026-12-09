//! Tests of the reset button: it brings any view back to the whole one, and it is dimmed
//! exactly while the view is whole.

use bevy::math::{DVec2, Vec2};

use super::reset::{is_whole, whole_goal};
use crate::computer::Lens;
use crate::map::level::{Level, WHOLE};
use crate::map::sight::Sight;
use crate::universe::BodyId;

/// The reset brings a zoomed and panned planet back to the whole planet, and keeps its shape.
#[test]
fn the_reset_shows_the_whole_planet() {
    let far = Sight {
        zoom: 40.0,
        centre: DVec2::new(0.3, -0.2),
        wide: 2.0,
    };
    let whole = whole_goal(far);
    assert_eq!(
        (whole.zoom, whole.centre, whole.wide),
        (WHOLE, DVec2::ZERO, 2.0)
    );
    let planet = Level::Planet(BodyId::default());
    assert!(is_whole(planet, Lens::default(), whole));
    assert!(!is_whole(planet, Lens::default(), far));
}

/// A diagram is whole only at its default lens, and a zoomed one is not.
#[test]
fn a_diagram_is_whole_only_at_its_default_lens() {
    let zoomed = Lens {
        zoom: 3.0,
        centre: Vec2::ZERO,
    };
    assert!(is_whole(Level::Chart, Lens::default(), Sight::default()));
    assert!(!is_whole(Level::Chart, zoomed, Sight::default()));
}
