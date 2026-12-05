//! The flat diagram the map shows for a chart: a system as a star with its planets on rings,
//! the stars of a galaxy or the galaxies seen from above with rings of distance. It is always
//! seen from straight above with north up, and only pans and zooms: there is no camera to
//! turn, so a body is always where it was.

pub mod draw;
pub mod paint;
pub mod pointer;
pub mod ring;
pub mod spots;
pub mod system;
pub mod tags;

use bevy::prelude::*;

use super::desk::Scope;
use crate::computer::{Board, Line, Tab};
use crate::universe::Universe;

/// Marks the layer of the diagram, shown on every level but a surface.
#[derive(Component)]
pub struct ChartLayer;

/// Marks the sheet the diagram is drawn on, which the lens moves and sizes inside the map.
#[derive(Component)]
pub struct Sheet;

/// The layer of the diagram, with its empty sheet. It lets the pointer through: the map
/// reads the pointer itself.
pub fn diagram_layer() -> impl Bundle {
    let cover = Node {
        position_type: PositionType::Absolute,
        width: percent(100),
        height: percent(100),
        ..default()
    };
    (ChartLayer, cover.clone(), children![(Sheet, cover)])
}

/// Works out where each row is drawn, how wide its disc is and in what colour, when the rows
/// changed. Only the star of a system diagram is coloured: a chart of far things lists too
/// many stars to read each one.
pub(super) fn place(board: Res<Board>, universe: Option<Res<Universe>>, mut scope: ResMut<Scope>) {
    if !(board.is_changed() || scope.spots.len() != board.lines.len()) {
        return;
    }
    let on_system = board.tab == Tab::System;
    let star = universe.as_deref().filter(|_| on_system);
    let world = |index: usize| board.worlds.get(index).and_then(Option::as_ref);
    let width = |(index, line): (usize, &Line)| system::disc(line.target, world(index), on_system);
    let tint = |(index, line): (usize, &Line)| paint::of(line.target, world(index), star);
    scope.widths = board.lines.iter().enumerate().map(width).collect();
    scope.paints = board.lines.iter().enumerate().map(tint).collect();
    scope.spots = spots::spots(board.tab, &board.lines, board.ship);
}

/// Moves and sizes the sheet as the lens looks at it, when the lens changed or the sheet was
/// just spawned.
pub(super) fn frame(
    scope: Res<Scope>,
    mut sheets: Query<&mut Node, With<Sheet>>,
    fresh: Query<(), Added<Sheet>>,
) {
    if !(scope.is_changed() || !fresh.is_empty()) {
        return;
    }
    let (corner, size) = spots::sheet(scope.lens);
    let wanted = (percent(corner.x), percent(corner.y), percent(size));
    for mut node in &mut sheets {
        if (node.left, node.top, node.width) != wanted {
            (node.left, node.top) = (wanted.0, wanted.1);
            (node.width, node.height) = (wanted.2, wanted.2);
        }
    }
}
