//! Names on the map that never overlap, and the scale bar: where a label steps aside to when
//! a mark or another label covers its first place, which labels are hidden when no place is
//! free, and how long a round distance is on the map.

use bevy::math::{Rect, Vec2};

use super::layout::LINE_HEIGHT;
use crate::ui::Role;

/// Width in pixels of one character of a label.
pub const GLYPH: f32 = Role::Small.glyph();

/// Most labels drawn at once, so a crowded galaxy stays readable and cheap to lay out.
pub const MOST_LABELS: usize = 48;

/// Longest scale bar in pixels. The bar is never shorter than two fifths of it.
pub const BAR: f64 = 80.0;

/// Returns how much a label matters, the lowest first: the row under the cursor or the
/// pointer, then the destination, then the visited places, then the others.
pub fn priority(under: bool, chosen: bool, visited: bool) -> u8 {
    match (under, chosen, visited) {
        (true, _, _) => 0,
        (_, true, _) => 1,
        (_, _, true) => 2,
        _ => 3,
    }
}

/// Returns the room a label of `chars` characters takes when its left edge is `gap` pixels to
/// the right of the pixel `at` and its middle at the height of `at`.
pub fn room(at: Vec2, gap: f32, chars: usize) -> Rect {
    let corner = at + Vec2::new(gap, -0.5 * LINE_HEIGHT);
    Rect::from_corners(
        corner,
        corner + Vec2::new(chars as f32 * GLYPH, LINE_HEIGHT),
    )
}

/// One name that asks for room: the pixel of the point it names, the pixels its room keeps
/// clear of that point, and its characters.
pub type Plea = (Vec2, f32, usize);

/// Returns the rooms a name may take around its point, in the order they are tried: to the
/// right of the point, to its left, above it and under it, each `gap` pixels clear of it.
pub fn around((at, gap, chars): Plea) -> [Rect; 4] {
    let right = room(at, gap, chars);
    let size = right.size();
    let corners = [
        right.min,
        Vec2::new(at.x - gap - size.x, right.min.y),
        Vec2::new(at.x - 0.5 * size.x, at.y - gap - size.y),
        Vec2::new(at.x - 0.5 * size.x, at.y + gap),
    ];
    corners.map(|corner| Rect::from_corners(corner, corner + size))
}

/// Returns, for each name in order of importance, the room it is drawn in: the first room
/// [`around`] its point that `fits` and that crosses nothing in `taken`, a mark or a name placed
/// before it. A name with no such room is hidden, and so is every name past `most`. Each room
/// given joins `taken`, so a later name steps aside from it.
pub fn place(
    asks: &[Plea],
    taken: &mut Vec<Rect>,
    (most, fits): (usize, impl Fn(Rect) -> bool),
) -> Vec<Option<Rect>> {
    let mut placed = 0;
    let mut rooms = Vec::with_capacity(asks.len());
    for ask in asks {
        let free = |room: &Rect| {
            fits(*room) && taken.iter().all(|other| other.intersect(*room).is_empty())
        };
        let found = around(*ask)
            .into_iter()
            .find(free)
            .filter(|_| placed < most);
        if let Some(room) = found {
            taken.push(room);
            placed += 1;
        }
        rooms.push(found);
    }
    rooms
}

/// Returns the length in pixels and in metres of the scale bar, for a map where one pixel is
/// `metres_per_pixel` metres: the longest of 1, 2 or 5 times a power of ten that fits [`BAR`].
pub fn scale_bar(metres_per_pixel: f64) -> (f32, f64) {
    let most = metres_per_pixel * BAR;
    let power = 10f64.powi(most.log10().floor() as i32);
    let steps = [5.0, 2.0, 1.0].map(|step| step * power);
    let metres = steps
        .into_iter()
        .find(|step| *step <= most)
        .unwrap_or(power);
    ((metres / metres_per_pixel) as f32, metres)
}
