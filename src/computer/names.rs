//! The names of the flat chart: every row in view asks for one, the most important first.
//! A name steps aside from the ship and from the names placed before it, to the left of its
//! mark, above or under it, and is left out when no place is free. The marks stay.

use bevy::prelude::*;

use super::chart::Dot;
use super::draw::{GAP, Picture};
use super::labels::{MOST_LABELS, Plea, place, priority};
use super::layout::clear_of_bands;
use super::map::{SHIP_FRAME, SIZE, label_at};
use super::moons::seen;
use super::rim::{home_row, rank};

/// One name wanted: how much it matters, the lowest first, its chart point and its words.
type Wanted<'a> = (u8, Vec2, &'a str);

/// Returns the names the rows in view ask for, the most important first.
fn wanted<'a>(picture: &Picture<'a>) -> Vec<Wanted<'a>> {
    let (view, board) = (picture.view, picture.board);
    let pixel = |at: Vec2| view.lens.to_map(at);
    let inside = |at: Vec2| pixel(at).min_element() >= 0.0 && pixel(at).max_element() <= SIZE;
    let drawn = |dot: Dot, at: Vec2| inside(at) && seen(dot, &board.lines, view.lens.zoom);
    let mut wanted: Vec<Wanted<'a>> = Vec::new();
    for (dot, at) in view.dots.iter().filter(|(dot, at)| drawn(*dot, *at)) {
        let Dot::Row(index) = *dot else {
            continue;
        };
        if let Some(line) = board.lines.get(index) {
            let chosen = Some(line.target) == picture.chosen;
            let base = priority(picture.marked(index).is_some(), chosen, line.visited);
            let rank = rank(home_row(board) == Some(index), base);
            wanted.push((rank, *at, line.title.as_str()));
        }
    }
    wanted.sort_by_key(|label| label.0);
    wanted
}

/// Spawns the names that fit: each takes the first free place around its mark, clear of the
/// ship, of the names already placed and of the header and footer words, or is left out.
pub(super) fn labels(sheet: &mut ChildSpawnerCommands, picture: &Picture) {
    let view = picture.view;
    let scale = [1.0, view.side / SIZE][usize::from(view.side > 0.0)];
    let side = [SIZE, view.side][usize::from(view.side > 0.0)];
    let pixel = |at: Vec2| view.lens.to_map(at) * scale;
    let wanted = wanted(picture);
    let asks: Vec<Plea> = wanted
        .iter()
        .map(|(_, at, title)| (pixel(*at), GAP, title.len()))
        .collect();
    let ship = picture.place(Dot::Ship).map(pixel);
    let mut taken: Vec<Rect> = ship
        .map(|at| Rect::from_center_size(at, Vec2::splat(SHIP_FRAME)))
        .into_iter()
        .collect();
    let fits = |room: Rect| clear_of_bands(room, side);
    let rooms = place(&asks, &mut taken, (MOST_LABELS, fits));
    for (((_, at, title), ask), room) in wanted.iter().zip(&asks).zip(rooms) {
        if let Some(room) = room {
            label_at(sheet, *at, room.min - ask.0, title);
        }
    }
}
