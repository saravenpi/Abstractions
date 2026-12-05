//! Map tests: a level fades in, the flat map opens where it was asked to look and no closer
//! than its cap, pins cross the wire, and crowded names on it step aside.

use bevy::math::{DVec2, DVec3, Rect, Vec2};

use super::fade::{FADE, shade};
use super::level::{CLOSEST, GROUND, REFERENCE_MAP, WHOLE, first, framed};
use super::raster::tile::{LEVEL_MAX, SIDE, TileId};
use super::{Places, to_chart};
use crate::universe::BodyId;

#[test]
fn a_level_fades_in_and_opens_where_asked() {
    assert_eq!(shade(0.0), 1.0);
    assert!((shade(FADE * 0.5) - 0.5).abs() < 1e-6);
    assert_eq!(shade(FADE * 2.0), 0.0);
    let whole = first(None, None);
    assert_eq!((whole.zoom, whole.centre), (WHOLE, DVec2::ZERO));
    let here = DVec3::new(0.3, 0.2, -0.9);
    let close = first(None, Some(here));
    assert_eq!(close.zoom, GROUND);
    const { assert!(GROUND < CLOSEST) };
    assert!(close.centre.distance(to_chart(here)) < 1e-6);
    let asked = first(Some(DVec3::Z), Some(here));
    assert!(asked.centre.distance(to_chart(DVec3::Z)) < 1e-6);
}

/// At the closest zoom a pixel of the finest tile takes between one and two pixels of the map
/// of a 1280 by 720 window, and the closest zoom still comes closer than the whole planet.
#[test]
fn the_closest_zoom_keeps_tile_pixels_small() {
    let across = f64::from(TileId::cols(LEVEL_MAX)) * SIDE as f64;
    let pixel = f64::from(CLOSEST * REFERENCE_MAP) / across;
    assert!((1.0..2.0).contains(&pixel), "{pixel}");
    const { assert!(CLOSEST > WHOLE) };
}

/// The flat map never zooms out past the whole planet nor in past its cap, and never pans
/// past the poles, so the picture fills the view. East and west it pans on and wraps.
#[test]
fn the_planet_lens_keeps_the_picture_in_view() {
    use super::sight::Sight;
    let far = framed(Sight {
        zoom: 1.0,
        centre: DVec2::new(0.9, 0.9),
        ..Sight::default()
    });
    assert_eq!((far.zoom, far.centre), (WHOLE, DVec2::new(0.9, 0.0)));
    let close = framed(Sight {
        zoom: 1.0e6,
        centre: DVec2::new(-2.0, -0.6),
        ..Sight::default()
    });
    assert_eq!(close.zoom, CLOSEST);
    assert!((close.centre.y - (1.0 / f64::from(CLOSEST) - 0.5)).abs() < 1e-9);
    assert_eq!(close.centre.x, -2.0);
}

/// A pin crosses the wire as the active pin of a player, and the pins ride the record.
#[test]
fn pins_cross_the_wire() {
    use super::{from_wire, marks_of, marks_text, to_wire};
    let mut places = Places::default();
    places.drop(BodyId::default(), DVec3::new(3.0, 4.0, 0.0));
    assert_eq!(marks_of(&marks_text(&places.pins)), places.pins);
    let mine = places.pins[0].clone();
    let back = from_wire(&to_wire(&mine)).unwrap();
    let (was, now) = (DVec3::from_array(mine.dir), DVec3::from_array(back.dir));
    assert!(was.distance(now) < 1e-6 && back.body == mine.body);
}

/// Returns the room the words of a name of `chars` characters take, its top left corner
/// `corner` pixels from the pixel `at` of its marker.
fn words((at, chars, corner): (Vec2, usize, Vec2)) -> Rect {
    use crate::ui::Role;
    let size = Vec2::new(chars as f32 * Role::Small.glyph(), Role::Small.line());
    Rect::from_corners(at + corner, at + corner + size)
}

/// Returns true when no name of `drawn` lies under a marker at one of `markers` or over
/// another name.
fn clear(drawn: &[(Vec2, usize, Vec2)], markers: &[Vec2]) -> bool {
    use super::pins::GLYPH_SIZE;
    let icon = |at: &Vec2| Rect::from_center_size(*at, Vec2::splat(GLYPH_SIZE));
    let free = |one: Rect, others: &[(Vec2, usize, Vec2)]| {
        let named = others
            .iter()
            .all(|other| words(*other).intersect(one).is_empty());
        named && markers.iter().all(|at| icon(at).intersect(one).is_empty())
    };
    let mut rest = drawn.iter().enumerate();
    rest.all(|(index, one)| free(words(*one), &drawn[index + 1..]))
}

/// Where markers crowd, each name steps aside from every marker and from the names placed
/// before it, the player first: no name lies under a marker or over another name. A marker
/// far enough away keeps its name on the right, and one at the right edge of the map has its
/// name on its left: nothing is written over the map but the names, so a name only has to stay
/// inside it.
#[test]
fn crowded_names_step_aside() {
    use super::pins::{NAME_GAP, POOL};
    use super::pins_draw::{Spot, named};
    let mut spots: [Spot; POOL] = [None; POOL];
    spots[0] = Some((Vec2::new(500.0, 358.0), 3));
    spots[1] = Some((Vec2::new(503.0, 359.0), 4));
    spots[2] = Some((Vec2::new(520.0, 362.0), 8));
    spots[3] = Some((Vec2::new(500.0, 420.0), 4));
    let corners = named(&spots, Vec2::splat(720.0));
    let drawn: Vec<(Vec2, usize, Vec2)> = (0..4)
        .filter_map(|at| Some((spots[at]?.0, spots[at]?.1, corners[at]?)))
        .collect();
    let markers: Vec<Vec2> = spots.iter().flatten().map(|(at, _)| *at).collect();
    assert_eq!(drawn.len(), 4);
    assert!(clear(&drawn, &markers));
    let line = crate::ui::Role::Small.line();
    assert_eq!(corners[3], Some(Vec2::new(NAME_GAP, -0.5 * line)));
    spots[3] = Some((Vec2::new(716.0, 420.0), 4));
    let left = named(&spots, Vec2::splat(720.0))[3];
    assert!(left.is_some_and(|corner| corner.x < 0.0), "{left:?}");
}
