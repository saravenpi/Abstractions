//! The names of the 3D view: the name of each marker and of the rows that fit. A name never
//! lies under a marker: it steps aside from the icons of the markers and from the names placed
//! before it, to the left of its point, above or under it, and is left out when no place is
//! free. The selected row and the one under the pointer are placed first, then the markers,
//! the ship first, then the other rows.

use bevy::ecs::system::SystemParam;
use bevy::prelude::*;

use super::draw::{Spot, Spots, hide, to_map, unit};
use super::layer::{Label, MarkName};
use super::look::tag;
use super::marks::{Drawn, Marked};
use super::tune::{LABELS, MARKS};
use crate::computer::{Plea, Board, Dot, MapView, place, selected};
use crate::map::pins::{GLYPH_SIZE, NAME_GAP};
use crate::ui::theme;

/// A row named: where it is drawn, and the corner of its name in pixels from its point.
pub type Named = (Spot, Vec2);

/// A marker drawn: its chart point and the characters of its name.
pub type Sign = (Vec2, usize);

/// Returns the rows in the order their names are placed, each once: `first`, the selected
/// row and the one under the pointer, when drawn, then the others, with how many of `first`
/// lead.
fn order(spots: &[Spot], first: [Option<usize>; 2]) -> (Vec<Spot>, usize) {
    let of = |row: Option<usize>| spots.iter().copied().find(|spot| Some(spot.0) == row);
    let leading = first.into_iter().filter_map(of).map(|spot| (spot, 1));
    let wanted = leading.chain(spots.iter().map(|spot| (*spot, 0)));
    let (mut rows, mut lead): (Vec<Spot>, usize) = (Vec::with_capacity(spots.len()), 0);
    for (spot, leads) in wanted {
        if !rows.iter().any(|kept| kept.0 == spot.0) {
            rows.push(spot);
            lead += leads;
        }
    }
    (rows, lead)
}

/// Returns the names that ask for room, in the order they are placed: the `lead` first of
/// `rows`, then the markers of `signs`, then the other rows, on a map `scale` pixels to the map
/// unit. A row name keeps clear of its ball and the fill of its selection, a marker name of its
/// icon.
fn asks((rows, lead): (&[Spot], usize), chars: &[usize], signs: &[Sign], scale: f32) -> Vec<Plea> {
    let pixel = |point: Vec2| to_map(point) * scale;
    let row = |spot: &Spot| -> Plea {
        let words = chars.get(spot.0).copied().unwrap_or(0);
        (pixel(spot.1), spot.2 + theme::S1, words)
    };
    let sign = |(point, words): &Sign| -> Plea { (pixel(*point), NAME_GAP, *words) };
    (rows[..lead].iter().map(&row))
        .chain(signs.iter().map(sign))
        .chain(rows[lead..].iter().map(&row))
        .collect()
}

/// Returns where the names go on a map `scale` pixels to the map unit: the rows of `spots`
/// named, at most [`LABELS`], each with the corner of its name, and for each marker of `signs`
/// the corner of its name, or nothing where it is left out. `chars` gives the characters of
/// the name of each row.
pub fn named(
    spots: &[Spot],
    first: [Option<usize>; 2],
    chars: &[usize],
    signs: &[Sign],
    scale: f32,
) -> (Vec<Named>, Vec<Option<Vec2>>) {
    let pixel = |point: Vec2| to_map(point) * scale;
    let (rows, lead) = order(spots, first);
    let asks = asks((rows.as_slice(), lead), chars, signs, scale);
    let icon = |(point, _): &Sign| Rect::from_center_size(pixel(*point), Vec2::splat(GLYPH_SIZE));
    let mut taken: Vec<Rect> = signs.iter().map(icon).collect();
    let rooms = place(&asks, &mut taken, (LABELS + MARKS, |_: Rect| true));
    let (lead_rooms, rest) = rooms.split_at(lead);
    let (sign_rooms, rest_rooms) = rest.split_at(signs.len());
    let pad = Vec2::new(theme::S1, 0.0);
    let kept = (rows.iter().zip(lead_rooms.iter().chain(rest_rooms)))
        .filter_map(|(spot, room)| Some((*spot, room.as_ref()?.min - pixel(spot.1) - pad)))
        .take(LABELS)
        .collect();
    let marked = (signs.iter().zip(sign_rooms))
        .map(|((point, _), room)| Some(room.as_ref()?.min - pixel(*point)))
        .collect();
    (kept, marked)
}

/// The names of the pool: of the rows and of the markers.
#[derive(SystemParam)]
pub struct Names<'w, 's> {
    /// The names of the rows.
    rows: Query<
        'w,
        's,
        (
            &'static Label,
            &'static mut Node,
            &'static mut Text,
            &'static mut BackgroundColor,
        ),
        Without<MarkName>,
    >,
    /// The names of the markers, which the markers write.
    signs: Query<'w, 's, (&'static MarkName, &'static mut Node, &'static Text), Without<Label>>,
}

/// Writes the names of the rows `kept`, on the selection fill for the row `chosen`, and hides
/// the names left over.
fn write_rows(names: &mut Names, kept: &[Named], board: &Board, chosen: Option<usize>) {
    for (Label(index), mut node, mut text, mut fill) in &mut names.rows {
        let Some(((row, point, _), corner)) = kept.get(*index).copied() else {
            hide(&mut node);
            continue;
        };
        node.set_if_neq(tag(point, corner));
        let line = &board.lines[row];
        if text.0 != line.title {
            text.0.clone_from(&line.title);
        }
        let tint = [Color::NONE, theme::SELECT][usize::from(chosen == Some(row))];
        fill.set_if_neq(BackgroundColor(tint));
    }
}

/// Moves the name of each marker drawn, in the order of `drawn`, to its corner, and hides the
/// names left out.
fn write_signs(names: &mut Names, drawn: &[Drawn], corners: &[Option<Vec2>]) {
    for (MarkName(index), mut node, _) in &mut names.signs {
        let at = drawn.iter().position(|(slot, ..)| slot == index);
        let corner = at.and_then(|at| corners.get(at).copied().flatten());
        let wanted = (
            corner.map_or(Display::None, |_| Display::Flex),
            corner.map_or(node.left, |corner| px(corner.x)),
            corner.map_or(node.top, |corner| px(corner.y)),
        );
        if (node.display, node.left, node.top) != wanted {
            (node.display, node.left, node.top) = wanted;
        }
    }
}

/// Places the names of the markers and of the rows drawn, when those changed.
pub(super) fn names(
    (spots, marked): (Res<Spots>, Res<Marked>),
    (board, view): (Res<Board>, Res<MapView>),
    mut pool: Names,
    mut kept: Local<(Vec<usize>, Vec<Sign>)>,
) {
    if !(spots.is_changed() || marked.is_changed()) {
        return;
    }
    let (chars, signs) = &mut *kept;
    chars.clear();
    chars.extend(board.lines.iter().map(|line| line.title.chars().count()));
    signs.clear();
    for (slot, _, point) in &marked.spots {
        let name = pool
            .signs
            .iter()
            .find(|(MarkName(index), ..)| index == slot);
        let words = name.map_or(0, |(.., text)| text.0.chars().count());
        signs.push((*point, words));
    }
    let chosen = selected(&board, &view);
    let hover = view.hover.and_then(|dot| match dot {
        Dot::Row(index) => Some(index),
        _ => None,
    });
    let (rows, corners) = named(
        &spots.0,
        [chosen, hover],
        chars.as_slice(),
        signs.as_slice(),
        unit(view.side),
    );
    write_rows(&mut pool, &rows, &board, chosen);
    write_signs(&mut pool, &marked.spots, &corners);
}

#[cfg(test)]
#[path = "names_tests.rs"]
mod tests;
