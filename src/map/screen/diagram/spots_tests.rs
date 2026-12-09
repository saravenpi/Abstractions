//! Tests of the places of the rows on the map: which body a click selects, and how the stars
//! are laid out around the ship.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::{REACH, hit, lane_hit, pixel, rings, sheet, spots};
use crate::computer::{FILL, Lens, Tab, Target};
use crate::map::screen::diagram::lanes::system_lanes;
use crate::map::screen::diagram::system::tests::{row, system};
use crate::space::UniPos;
use crate::universe::{StarId, Universe};

/// A map 400 pixels wide seen whole.
const VIEW: (Lens, f32) = (
    Lens {
        zoom: 1.0,
        centre: Vec2::ZERO,
    },
    400.0,
);

/// The middle of the chart is the middle of the map, north is up, and zooming in spreads the
/// points from the centre of the lens.
#[test]
fn chart_points_land_on_the_map() {
    assert_eq!(pixel(VIEW.0, 400.0, Vec2::ZERO), Vec2::splat(200.0));
    assert_eq!(
        pixel(VIEW.0, 400.0, Vec2::new(0.5, 0.5)),
        Vec2::new(300.0, 100.0)
    );
    let close = Lens {
        zoom: 2.0,
        centre: Vec2::ZERO,
    };
    assert_eq!(
        pixel(close, 400.0, Vec2::new(0.5, 0.0)),
        Vec2::new(400.0, 200.0)
    );
}

/// A click selects the disc under it, or the nearest one within reach of its edge, and
/// nothing on bare map.
#[test]
fn a_click_selects_the_disc_under_it() {
    let places = [Vec2::ZERO, Vec2::new(0.5, 0.0)];
    let widths = [28.0, 16.0];
    let on = (&places[..], &widths[..]);
    assert_eq!(hit(on, VIEW, Vec2::splat(200.0)), Some(0));
    assert_eq!(hit(on, VIEW, Vec2::new(300.0, 200.0)), Some(1));
    let edge = 300.0 + 8.0 + REACH;
    assert_eq!(hit(on, VIEW, Vec2::new(edge - 1.0, 200.0)), Some(1));
    assert_eq!(hit(on, VIEW, Vec2::new(edge + 1.0, 200.0)), None);
    assert_eq!(hit(on, VIEW, Vec2::new(200.0, 300.0)), None);
}

/// Between two discs in reach, the click takes the one whose edge is nearer, so a small moon
/// beside a large planet can still be clicked.
#[test]
fn a_small_disc_beside_a_large_one_can_be_clicked() {
    let places = [Vec2::ZERO, Vec2::new(0.1, 0.0)];
    let widths = [28.0, 8.0];
    let on = (&places[..], &widths[..]);
    assert_eq!(hit(on, VIEW, Vec2::new(219.0, 200.0)), Some(1));
    assert_eq!(hit(on, VIEW, Vec2::new(204.0, 200.0)), Some(0));
}

/// A system is laid out as its diagram. Far things are seen from above around the ship, the
/// farthest on the outer ring.
#[test]
fn far_things_stand_around_the_ship() {
    assert_eq!(spots(Tab::System, &system(), UniPos::default()).len(), 6);
    let star = Target::Star(StarId::default());
    let lines = [
        row(star, DVec3::X * 4.0e16),
        row(star, DVec3::NEG_Z * 2.0e16),
    ];
    let found = spots(Tab::Galaxy, &lines, UniPos::default());
    assert!(found[0].distance(Vec2::X * FILL) < 1e-4);
    assert!(found[1].distance(Vec2::Y * 0.5 * FILL) < 1e-4);
    assert!((rings()[2] - FILL).abs() < 1e-6);
}

/// The sheet moved and sized by the lens puts each chart point on the pixel the lens gives
/// it inside both square and widescreen containers, keeping a square pixel aspect.
#[test]
fn the_sheet_follows_the_lens() {
    let lens = Lens {
        zoom: 3.0,
        centre: Vec2::new(0.2, -0.1),
    };
    for chart in [Vec2::splat(400.0), Vec2::new(856.0, 468.0)] {
        let side = 400.0;
        let (corner, size) = sheet(lens, side, chart);
        let shift = 0.5 * (chart - Vec2::splat(side));
        for at in [Vec2::ZERO, Vec2::new(0.4, 0.7), Vec2::new(-1.0, 1.0)] {
            let share = Vec2::new(at.x, -at.y) * 0.5 + 0.5;
            let on_sheet = corner + share * size;
            assert!(on_sheet.distance(pixel(lens, side, at) + shift) < 1e-3);
        }
    }
    assert_eq!(
        sheet(VIEW.0, 400.0, Vec2::splat(400.0)),
        (Vec2::ZERO, 400.0)
    );
}

/// A click on a comet picks the comet, a click inside a belt's band picks a belt, and a click
/// in the corner of the map picks nothing.
#[test]
fn a_click_picks_a_comet_or_a_belt_band() {
    let universe = Universe::new(42);
    let lanes = system_lanes(&universe.system(universe.home().star), 0.0);
    let comet = lanes.iter().position(|lane| lane.swarm.is_none());
    let comet = comet.expect("the home system has a comet");
    let belt = lanes.iter().position(|lane| lane.swarm.is_some());
    let belt = belt.expect("the home system has a belt");
    let (lens, side) = VIEW;
    let pixel_of = |at: Vec2| pixel(lens, side, at);
    assert_eq!(
        lane_hit(&lanes, VIEW, pixel_of(lanes[comet].at)),
        Some(comet)
    );
    let mid = 0.5 * (lanes[belt].radii.0 + lanes[belt].radii.1);
    let band = lane_hit(&lanes, VIEW, pixel_of(Vec2::new(mid, 0.0)));
    assert!(band.is_some_and(|hit| lanes[hit].swarm.is_some()));
    assert_eq!(lane_hit(&lanes, VIEW, Vec2::ZERO), None);
}
