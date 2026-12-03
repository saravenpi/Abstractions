//! Drawing the rows of the chart in the 3D view: each star, planet, moon and galaxy a square
//! mark at its place in the universe, at its true size once that is larger than its mark, in
//! a faint tone then. The ball under the pointer grows a step and the selected ball grows
//! more. The rows of a level fade as the zoom carries the camera out of it. Only what changed
//! is written. The names beside them are laid out by [`super::names`].

use bevy::prelude::*;

use super::layer::Ball;
use super::look::{CHOSEN, round, sized, tone};
use super::orbit::Orbit;
use super::tune::EDGE;
use crate::computer::{Board, Dot, MapView, SIZE, selected, side};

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
    let shown = orbit.eye.fade(orbit.leave);
    spots.0.clear();
    for (Ball(index), mut node, mut fill) in &mut balls {
        let line = board.lines.get(*index);
        let seen = line.and_then(|line| Some((line, orbit.eye.project(line.at)?)));
        let Some((line, (point, per))) = seen.filter(|(_, (at, _))| at.abs().max_element() < EDGE)
        else {
            hide(&mut node);
            continue;
        };
        let picked = chosen == Some(*index);
        let lit = picked || view.hover == Some(Dot::Row(*index));
        let world = board.worlds.get(*index).and_then(Option::as_ref);
        let real = world.map_or(0.0, |planet| planet.radius * per) as f32 * scale;
        let mark = 0.5 * side(line.target, lit) * [1.0, CHOSEN][usize::from(picked)];
        let radius = real.max(mark).min(view.side.max(SIZE));
        node.set_if_neq(round(point, radius));
        let tint = sized(tone(line, board.tab, shown), real > mark);
        fill.set_if_neq(BackgroundColor(tint));
        if tint.alpha() > 0.0 {
            spots.0.push((*index, point, radius));
        }
    }
}

#[cfg(test)]
#[path = "draw_tests.rs"]
mod tests;
