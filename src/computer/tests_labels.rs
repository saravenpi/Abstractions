//! Computer tests: the names on the map that step aside from each other, the scale bar and the
//! sizes of the marks.

use bevy::math::{Rect, Vec2};

use super::chart::span;
use super::draw::side;
use super::labels::{BAR, GLYPH, MOST_LABELS, Plea, around, place, priority, room, scale_bar};
use super::layout::LINE_HEIGHT;
use super::*;
use crate::universe::{BodyId, GalaxyId, StarId, Universe};

/// A name takes the room of its characters to the right of its mark, centred on its height.
#[test]
fn a_label_takes_the_room_of_its_characters() {
    let taken = room(Vec2::new(100.0, 50.0), 10.0, 5);
    assert!(
        taken
            .min
            .distance(Vec2::new(110.0, 50.0 - 0.5 * LINE_HEIGHT))
            < 1e-3
    );
    assert!(taken.size().distance(Vec2::new(5.0 * GLYPH, LINE_HEIGHT)) < 1e-3);
    assert!(room(Vec2::ZERO, 0.0, 0).is_empty());
}

/// Returns whether each name of `asks` is drawn, with nothing taken before and every room
/// fitting.
fn kept(asks: &[Plea]) -> Vec<bool> {
    let rooms = place(asks, &mut Vec::new(), (MOST_LABELS, |_: Rect| true));
    rooms.iter().map(Option::is_some).collect()
}

/// When two names ask for the same room the less important one steps to the left of its
/// point, a name boxed in on every side by marks is hidden, and a hidden name does not hide
/// the names after it.
#[test]
fn the_lower_priority_label_steps_aside() {
    let at = |x: f32, y: f32| -> Plea { (Vec2::new(x, y), 10.0, 6) };
    let rooms = place(
        &[at(0.0, 0.0), at(0.0, 0.0)],
        &mut Vec::new(),
        (MOST_LABELS, |_: Rect| true),
    );
    let (first, second) = (rooms[0].unwrap(), rooms[1].unwrap());
    assert_eq!(first, room(Vec2::ZERO, 10.0, 6));
    assert!(second.max.x <= -10.0 + 1e-3 && first.intersect(second).is_empty());
    let mut walls: Vec<Rect> = around(at(100.0, 100.0)).to_vec();
    let boxed = place(
        &[at(100.0, 100.0), at(400.0, 400.0)],
        &mut walls,
        (MOST_LABELS, |_: Rect| true),
    );
    assert_eq!(
        boxed.iter().map(Option::is_some).collect::<Vec<_>>(),
        [false, true]
    );
    assert_eq!(walls.len(), 5);
    let west = |room: Rect| room.min.x < 0.0;
    let left = place(&[at(0.0, 0.0)], &mut Vec::new(), (MOST_LABELS, west));
    assert!(left[0].unwrap().max.x <= 0.0);
    assert!(kept(&[]).is_empty());
}

/// A label matters most under the cursor or the pointer, then on the destination, then on a
/// visited place.
#[test]
fn labels_rank_by_importance() {
    let ranks = [
        (true, true, false),
        (false, true, true),
        (false, false, true),
    ];
    assert_eq!(
        ranks.map(|(under, chosen, seen)| priority(under, chosen, seen)),
        [0, 1, 2]
    );
    assert_eq!(priority(false, false, false), 3);
}

/// However many names ask for room, no more than the cap are drawn.
#[test]
fn a_crowded_map_draws_a_capped_number_of_labels() {
    let column = |row: usize| -> Plea { (Vec2::new(0.0, row as f32 * 40.0), 0.0, 4) };
    let asks: Vec<Plea> = (0..MOST_LABELS + 20).map(column).collect();
    let kept = kept(&asks);
    assert_eq!(kept.iter().filter(|shown| **shown).count(), MOST_LABELS);
    assert!(kept[..MOST_LABELS].iter().all(|shown| *shown));
}

/// The scale bar is a round distance, 1, 2 or 5 times a power of ten, between two fifths of
/// its longest length and that length, and it follows the zoom.
#[test]
fn the_scale_bar_is_round_and_follows_the_zoom() {
    let cases = [
        (1.0, 50.0),
        (13.0, 1000.0),
        (30.0, 2000.0),
        (1.0e9, 5.0e10),
        (0.02, 1.0),
    ];
    for (scale, metres) in cases {
        let (pixels, round) = scale_bar(scale);
        assert_eq!(round, metres, "{scale}");
        assert!((pixels - (metres / scale) as f32).abs() < 1e-3);
        assert!(
            f64::from(pixels) <= BAR && f64::from(pixels) >= BAR * 0.4,
            "{pixels}"
        );
    }
    let far = scale_bar(1000.0).1;
    assert!(scale_bar(250.0).1 < far && scale_bar(4000.0).1 > far);
}

/// A galaxy chart is drawn to scale and a system chart is not, and a star is drawn larger
/// than a planet or a galaxy, each larger while selected.
#[test]
fn only_far_charts_are_to_scale_and_stars_are_larger() {
    let universe = Universe::new(7);
    let atlas = Atlas::new(&universe);
    let star = universe.home().star;
    let ship = universe.star_position(star).unwrap();
    let (universe, atlas, time) = (&universe, &atlas, 0.0);
    let view = View {
        universe,
        atlas,
        ship,
        time,
    };
    assert_eq!(span(Tab::System, &view.system(star), ship), None);
    let galaxies = view.universe();
    let reach = galaxies
        .iter()
        .map(|line| line.distance)
        .fold(0.0, f64::max);
    let unit = span(Tab::Universe, &galaxies, ship).unwrap();
    assert!(unit > 0.0 && unit < 1.2 * reach, "{unit} against {reach}");
    let (sun, planet) = (
        Target::Star(StarId::default()),
        Target::Body(BodyId::default()),
    );
    let galaxy = Target::Galaxy(GalaxyId::default());
    assert!(side(sun, false) > side(planet, false) && side(sun, true) > side(sun, false));
    assert!(side(planet, true) > side(planet, false) && side(galaxy, true) > side(galaxy, false));
}
