//! Drawing the rows of the chart in the 3D view: each star, planet, moon and galaxy a ball at
//! its place in the universe, at its true size once that is larger than its mark, and the
//! names that fit beside them. Only what changed is written.

use bevy::prelude::*;

use super::layer::{Ball, Label};
use super::orbit::Orbit;
use super::tune::{EDGE, LABELS};
use crate::computer::{Board, Dot, GLYPH, MapView, SIZE, selected, side, spot};
use crate::ui::Role;
use crate::ui::theme;

/// A row drawn: its index, its chart point and its radius in pixels.
pub type Spot = (usize, Vec2, f32);

/// The rows drawn this frame, which the pointer picks from and the names are laid beside.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct Spots(pub Vec<Spot>);

/// Returns the pixels of the screen one map unit takes on a map `side` pixels high.
pub fn unit(side: f32) -> f32 {
    [1.0, side / SIZE][usize::from(side > 0.0)]
}

/// Returns the map point, in map units from its top left corner, of the chart point `point`,
/// which runs from -1 to 1 across the map with up positive.
pub fn to_map(point: Vec2) -> Vec2 {
    (Vec2::new(point.x, -point.y) * 0.5 + 0.5) * SIZE
}

/// Hides `node` when it is shown.
pub fn hide(node: &mut Mut<Node>) {
    if node.display != Display::None {
        node.display = Display::None;
    }
}

/// Returns the colour of a row: the selected one in the accent, a place the player has been
/// to in the primary text colour, any other in the secondary one.
fn tone(chosen: bool, visited: bool) -> Color {
    match (chosen, visited) {
        (true, _) => theme::ACCENT,
        (_, true) => theme::TEXT,
        _ => theme::TEXT_2,
    }
}

/// What the rows are drawn from: the camera, the rows, and the pointer and the selection.
type Seen<'w> = (Res<'w, Orbit>, Res<'w, Board>, Res<'w, MapView>);

/// Places the ball of every row in view and hides the others, when the camera, the rows, the
/// pointer or the selection changed.
pub(super) fn balls(
    (orbit, board, view): Seen,
    mut spots: ResMut<Spots>,
    mut balls: Query<(&Ball, &mut Node, &mut BackgroundColor)>,
) {
    if !(orbit.is_changed() || board.is_changed() || view.is_changed()) {
        return;
    }
    let (scale, chosen) = (unit(view.side), selected(&board, &view));
    spots.0.clear();
    for (Ball(index), mut node, mut fill) in &mut balls {
        let line = board.lines.get(*index);
        let seen = line.and_then(|line| Some((line, orbit.eye.project(line.at)?)));
        let Some((line, (point, per))) = seen.filter(|(_, (at, _))| at.abs().max_element() < EDGE)
        else {
            hide(&mut node);
            continue;
        };
        let lit = chosen == Some(*index) || view.hover == Some(Dot::Row(*index));
        let world = board.worlds.get(*index).and_then(Option::as_ref);
        let real = world.map_or(0.0, |planet| planet.radius * per) as f32 * scale;
        let radius = real
            .max(0.5 * side(line.target, lit))
            .min(view.side.max(SIZE));
        let placed = spot(point, Vec2::splat(-radius), Vec2::splat(2.0 * radius));
        node.set_if_neq(placed);
        fill.set_if_neq(BackgroundColor(tone(chosen == Some(*index), line.visited)));
        spots.0.push((*index, point, radius));
    }
}

/// Returns the rectangle the name of `chars` letters takes beside the row at `spot`, in pixels
/// of a map `scale` pixels to the map unit.
fn room((_, point, radius): Spot, chars: usize, scale: f32) -> Rect {
    let corner = to_map(point) * scale + Vec2::new(radius + theme::S1, -0.5 * Role::Small.line());
    let size = Vec2::new(chars as f32 * GLYPH, Role::Small.line());
    Rect::from_corners(corner, corner + size)
}

/// Returns which rows of `spots` show their name, at most [`LABELS`]: the selected one and
/// the one under the pointer first, then each whose name crosses no name kept before it.
pub fn named(spots: &[Spot], first: [Option<usize>; 2], chars: &[usize], scale: f32) -> Vec<Spot> {
    let of = |row: Option<usize>| spots.iter().copied().find(|spot| Some(spot.0) == row);
    let wanted = first
        .into_iter()
        .filter_map(of)
        .chain(spots.iter().copied());
    let mut kept: Vec<(Spot, Rect)> = Vec::with_capacity(LABELS);
    for spot in wanted {
        let words = room(spot, chars.get(spot.0).copied().unwrap_or(0), scale);
        let crossed =
            |(other, rect): &(Spot, Rect)| other.0 == spot.0 || !rect.intersect(words).is_empty();
        if kept.len() < LABELS && !kept.iter().any(crossed) {
            kept.push((spot, words));
        }
    }
    kept.into_iter().map(|(spot, _)| spot).collect()
}

/// Writes the names beside the rows drawn, when those changed.
pub(super) fn names(
    spots: Res<Spots>,
    board: Res<Board>,
    view: Res<MapView>,
    mut labels: Query<(&Label, &mut Node, &mut Text, &mut TextColor)>,
    mut chars: Local<Vec<usize>>,
) {
    if !spots.is_changed() {
        return;
    }
    chars.clear();
    chars.extend(board.lines.iter().map(|line| line.title.chars().count()));
    let chosen = selected(&board, &view);
    let hover = view.hover.and_then(|dot| match dot {
        Dot::Row(index) => Some(index),
        _ => None,
    });
    let kept = named(&spots.0, [chosen, hover], &chars, unit(view.side));
    for (Label(index), mut node, mut text, mut color) in &mut labels {
        let Some((row, point, radius)) = kept.get(*index).copied() else {
            hide(&mut node);
            continue;
        };
        let corner = Vec2::new(radius + theme::S1, -0.5 * Role::Small.line());
        let placed = Node {
            width: auto(),
            height: auto(),
            ..spot(point, corner, Vec2::ZERO)
        };
        node.set_if_neq(placed);
        let line = &board.lines[row];
        if text.0 != line.title {
            text.0.clone_from(&line.title);
        }
        let tint = [theme::TEXT, theme::ACCENT][usize::from(chosen == Some(row))];
        color.set_if_neq(TextColor(tint));
    }
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
