//! Tests of the flat map of a planet over its whole panel: in a panel taller than wide and in
//! one much wider than high, the picture covers the panel with no empty band, and a place on
//! the ground is drawn where a click on that pixel finds it again.

use bevy::math::DVec2;
use bevy::prelude::*;

use super::{field_node, info_node};
use crate::computer::{SIZE, direction};
use crate::map::level::{GROUND, WHOLE, framed};
use crate::map::screen::measure::measure;
use crate::map::sight::Sight;
use crate::map::to_chart;

/// The panels of the map in a 16:9 window and in a 21:9 one, at the 720 pixel reference.
fn views() -> [Vec2; 2] {
    [
        measure(Vec2::new(1280.0, 720.0)).view(),
        measure(Vec2::new(1680.0, 720.0)).view(),
    ]
}

/// Returns the lens of the flat map at `zoom` looking at `centre`, held to the planet, in a
/// panel of `view` pixels.
fn lens(zoom: f32, centre: DVec2, view: Vec2) -> Sight {
    framed(Sight {
        zoom,
        centre,
        wide: view.x / view.y,
    })
}

/// Returns true when every corner of the panel shows the picture through `lens`: inside the
/// planet from north to south, and inside the three copies of the picture laid around it.
fn covered(lens: Sight) -> bool {
    let turn = (lens.centre.x * 0.5).round() * 2.0;
    let inside = |at: DVec2| {
        let across = (turn - 3.0..=turn + 3.0).contains(&at.x);
        across && (-0.5..=0.5).contains(&(at.y * 0.999_999))
    };
    [Vec2::ZERO, lens.frame()]
        .into_iter()
        .all(|corner| inside(lens.to_chart(corner)))
}

/// In both panels, from the whole planet to the ground and with the view at a pole or past
/// the turn of longitude, every corner of the panel shows the picture: no empty band.
#[test]
fn the_picture_covers_the_panel() {
    let centres = [DVec2::ZERO, DVec2::new(0.97, 0.4), DVec2::new(-2.6, -0.5)];
    for view in views() {
        assert!(view.x > 0.0 && view.y > 0.0, "{view}");
        for zoom in [WHOLE, 3.0, GROUND] {
            for centre in centres {
                assert!(covered(lens(zoom, centre, view)), "{view} {zoom} {centre}");
            }
        }
    }
}

/// A place on the ground is drawn on the pixel of the panel the markers use, inside the panel,
/// and a click on that pixel, read as the share of the panel the pointer is at, finds the same
/// place again.
#[test]
fn a_place_drawn_is_found_again_by_a_click() {
    for view in views() {
        let place = to_chart(direction(0.4, 0.2));
        let lens = lens(GROUND * 0.5, place + DVec2::new(1e-5, -2e-5), view);
        let drawn = lens.to_map(place) / SIZE * view.y;
        assert!(
            drawn.cmpge(Vec2::ZERO).all() && drawn.cmple(view).all(),
            "{view}: {drawn}"
        );
        let share = drawn / view - 0.5;
        let found = lens.to_chart((share + 0.5) * lens.frame());
        let gap = (found - place).length() * f64::from(lens.zoom) * f64::from(view.y);
        assert!(gap < 0.01, "{view}: {gap} pixels off");
    }
}

/// On a planet the map is laid over the whole panel from its corner and its words over its
/// bottom edge; on a chart the map fills the full rectangular inner panel above its words.
#[test]
fn a_planet_covers_the_panel_and_a_chart_fills_the_width() {
    let wide = measure(Vec2::new(1680.0, 720.0));
    let view = wide.view();
    let chart_size = wide.chart();
    assert!(chart_size.x > chart_size.y);
    let planet = field_node(true, chart_size, view);
    assert_eq!(planet.position_type, PositionType::Absolute);
    assert_eq!((planet.left, planet.top), (px(0), px(0)));
    assert_eq!((planet.width, planet.height), (px(view.x), px(view.y)));
    let chart = field_node(false, chart_size, view);
    assert_eq!(chart.position_type, PositionType::Relative);
    assert_eq!(
        (chart.width, chart.height),
        (px(chart_size.x), px(chart_size.y))
    );
    let words = info_node(true);
    assert_eq!(words.position_type, PositionType::Absolute);
    assert!(words.bottom != Val::Auto && words.top == Val::Auto);
    assert_eq!(info_node(false).position_type, PositionType::Relative);
}
