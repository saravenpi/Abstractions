//! Map tests: the names of the 3D view step aside from the markers and from each other, and
//! are left out only when no place around their point is free.

use bevy::prelude::*;

use super::{Named, Sign, named};
use crate::map::pins::{GLYPH_SIZE, NAME_GAP};
use crate::map::space::draw::{Spot, to_map};
use crate::map::space::tune::LABELS;
use crate::ui::{Role, theme};

/// Returns the room the words of a row name of `chars` characters take, on a map one pixel to
/// the map unit.
fn words(((_, point, _), corner): Named, chars: usize) -> Rect {
    let min = to_map(point) + corner + Vec2::new(theme::S1, 0.0);
    let size = Vec2::new(chars as f32 * Role::Small.glyph(), Role::Small.line());
    Rect::from_corners(min, min + size)
}

/// Returns true when no two of `rooms` cross.
fn apart(rooms: &[Rect]) -> bool {
    let crossed = |(at, room): (usize, &Rect)| {
        rooms[at + 1..]
            .iter()
            .any(|other| !other.intersect(*room).is_empty())
    };
    !rooms.iter().enumerate().any(crossed)
}

/// Returns the chart point drawn at the pixel `pixel` of a map one pixel to the map unit.
fn chart(pixel: Vec2) -> Vec2 {
    let share = pixel / 240.0 - 0.5;
    Vec2::new(share.x, -share.y) * 2.0
}

/// A name that would cross a name placed before it steps to the other side of its point, the
/// selected row keeps its place on the right, no two names cross, and no more names are kept
/// than the pool holds.
#[test]
fn names_step_aside_and_never_cross() {
    let spots: [Spot; 3] = [
        (0, Vec2::ZERO, 4.0),
        (1, Vec2::new(0.01, 0.0), 2.0),
        (2, Vec2::new(0.0, 0.5), 2.0),
    ];
    let (kept, _) = named(&spots, [None, None], &[6, 6, 6], &[], 1.0);
    let rows: Vec<usize> = kept.iter().map(|named| named.0.0).collect();
    assert_eq!(rows, [0, 1, 2]);
    assert!(kept[1].1.x < 0.0, "{:?}", kept[1]);
    assert!(apart(
        &kept
            .iter()
            .map(|named| words(*named, 6))
            .collect::<Vec<_>>()
    ));
    let (first, _) = named(&spots, [Some(1), None], &[6, 6, 6], &[], 1.0);
    assert_eq!((first[0].0.0, first[0].1.x > 0.0), (1, true));
    let spread = |row: usize| (row, Vec2::new(-0.9, 0.9 - 0.04 * row as f32), 1.0);
    let many: Vec<Spot> = (0..40).map(spread).collect();
    assert!(named(&many, [None, None], &[1; 40], &[], 4.0).0.len() <= LABELS);
}

/// The icon of a marker covers the place on the right of a row name: the name goes to the
/// left of its point instead, the marker keeps its own name, and neither name lies under the
/// icon or over the other name.
#[test]
fn a_name_never_lies_under_a_marker() {
    let row: Spot = (0, Vec2::ZERO, 4.0);
    let centre = to_map(Vec2::ZERO);
    let icon_at = centre + Vec2::new(24.0, 0.0);
    let sign: Sign = (chart(icon_at), 4);
    let (kept, signs) = named(&[row], [None, None], &[8], &[sign], 1.0);
    let icon = Rect::from_center_size(icon_at, Vec2::splat(GLYPH_SIZE));
    let name = words(kept[0], 8);
    assert!(icon.intersect(name).is_empty(), "{name:?}");
    assert!(kept[0].1.x < 0.0);
    let corner = signs[0].expect("the marker keeps its name");
    let min = icon_at + corner;
    let own = Rect::from_corners(
        min,
        min + Vec2::new(4.0 * Role::Small.glyph(), Role::Small.line()),
    );
    assert!(own.intersect(name).is_empty() && own.intersect(icon).is_empty());
    assert!(corner.distance(Vec2::new(NAME_GAP, -0.5 * Role::Small.line())) < 1e-3);
}

/// Where a marker and a row ask for the same place, the marker's name is placed first and the
/// row name steps aside, unless the row is the selected one: then the marker's name does.
#[test]
fn a_marker_name_comes_before_a_row_name() {
    let pixel = to_map(Vec2::ZERO) + Vec2::new(0.0, 40.0);
    let row: Spot = (0, chart(pixel + Vec2::new(20.0, 16.0)), 2.0);
    let sign: Sign = (chart(pixel), 4);
    let room = |corner: Vec2| {
        let min = pixel + corner;
        Rect::from_corners(
            min,
            min + Vec2::new(4.0 * Role::Small.glyph(), Role::Small.line()),
        )
    };
    let (kept, signs) = named(&[row], [None, None], &[4], &[sign], 1.0);
    let corner = signs[0].expect("the marker keeps its name");
    assert!(corner.x > 0.0);
    assert!(
        kept.iter()
            .all(|named| words(*named, 4).intersect(room(corner)).is_empty())
    );
    let (chosen, signs) = named(&[row], [Some(0), None], &[4], &[sign], 1.0);
    assert!(chosen[0].1.x > 0.0);
    let corner = signs[0].expect("the marker steps aside");
    assert!(corner.x < 0.0);
    assert!(words(chosen[0], 4).intersect(room(corner)).is_empty());
}
