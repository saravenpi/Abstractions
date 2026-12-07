//! Focusing the map on the thing selected. One click on a body of a chart, or on its row in
//! the list, selects it and glides the diagram onto it, centred and framed for its size: the
//! star of a system frames every orbit, a planet frames itself and its moons, a moon its row,
//! a star of a galaxy or a galaxy its neighbours. On a surface, a click on a pin, a mark or a
//! player in the list looks at it on the flat map, as a click on its marker does. The level
//! never changes on a click: Enter and the Open button go in.

use bevy::prelude::*;

use super::actions::Doer;
use super::desk::{Pick, Scope};
use super::diagram::tune::{FAR_SPAN, MOON_ROOM, MOON_SPAN, PLANET_SPAN};
use crate::computer::{Lens, Line, MAX_ZOOM, Tab, Target, host, is_moon};
use crate::map::level::Level;
use crate::ui::motion;

/// Returns half the width of the chart that frames the row `index` drawn at `at`, among the
/// rows `lines` drawn at `spots` on a chart of `tab`, in chart units.
fn span(tab: Tab, (lines, spots): (&[Line], &[Vec2]), index: usize, at: Vec2) -> f32 {
    if tab != Tab::System {
        return FAR_SPAN;
    }
    if is_moon(lines[index].target) {
        return MOON_SPAN;
    }
    let moons = (0..lines.len()).filter(|moon| host(lines, *moon) == Some(index));
    let reach = moons
        .filter_map(|moon| spots.get(moon))
        .map(|spot| spot.distance(at))
        .fold(0.0, f32::max);
    (reach + MOON_ROOM).max(PLANET_SPAN)
}

/// Returns the lens that frames the row `index` of `lines`, drawn at `spots` on a chart of
/// `tab`: centred on it and as close as its size asks, or the whole diagram for the star of
/// a system, which frames its orbits. Nothing for a row that is not drawn.
pub fn framing(tab: Tab, (lines, spots): (&[Line], &[Vec2]), index: usize) -> Option<Lens> {
    let (line, at) = (lines.get(index)?, *spots.get(index)?);
    if tab == Tab::System && matches!(line.target, Target::Star(_)) {
        return Some(Lens::default());
    }
    let zoom = (1.0 / span(tab, (lines, spots), index, at)).min(MAX_ZOOM);
    Some(Lens { zoom, centre: at }.clamped())
}

impl Doer<'_, '_> {
    /// Focuses the map on the thing selected: the diagram glides onto the selected row of a
    /// chart, and the flat map of a planet onto the selected pin, mark or player. A thing
    /// already in focus stays as it is.
    pub fn focus(&mut self) {
        match (*self.nav.level, self.nav.desk.pick) {
            (Level::Chart, Pick::Row) => self.frame(),
            (Level::Planet(_), Pick::Pin | Pick::Mark(_) | Pick::Friend(_)) => self.open(),
            _ => {}
        }
    }

    /// Sets the goal of the diagram to the lens that frames the row under the cursor, or no
    /// goal when the diagram already shows it so.
    fn frame(&mut self) {
        let board = &self.nav.board;
        let scope = &mut self.nav.scope;
        let drawn = (&board.lines[..], &scope.spots[..]);
        let Some(goal) = framing(board.tab, drawn, board.cursor) else {
            return;
        };
        let wanted = (scope.lens != goal).then_some(goal);
        if scope.goal != wanted {
            scope.goal = wanted;
        }
    }
}

/// Glides the diagram toward the lens a click asked for, see [`motion::glide`], and lets go of
/// the goal once the diagram is there.
pub(super) fn glide(time: Res<Time>, mut scope: ResMut<Scope>) {
    let Some(goal) = scope.goal else {
        return;
    };
    let lens = scope.lens.toward(goal, motion::glide(time.delta_secs()));
    scope.lens = lens;
    if lens == goal {
        scope.goal = None;
    }
}

#[cfg(test)]
#[path = "focus_tests.rs"]
mod tests;
