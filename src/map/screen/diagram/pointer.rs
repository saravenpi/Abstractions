//! The pointer and the view keys on the diagram: pointing at a body lights it, a click
//! selects it, a second click opens it, a drag pans, the wheel zooms around the pointer and a
//! right click goes back. The diagram never turns.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::spots::hit;
use crate::computer::{
    DOUBLE_CLICK, Hand, KEY_SPEED, Lens, RESET_KEY, SIZE, SLOP, Typing, ZOOM_STEP, keyed, swipe,
    to_map, turn, zoom_keys,
};
use crate::map::screen::actions::Doer;
use crate::map::screen::desk::{Desk, Scope};
use crate::map::screen::entries::Entry;
use crate::map::screen::frame::{Area, Field};
use crate::map::screen::offers::Act;

/// The square map and the panel around it, which say where the pointer is.
type Under<'w, 's> = (
    Query<'w, 's, &'static RelativeCursorPosition, With<Field>>,
    Query<'w, 's, &'static RelativeCursorPosition, With<Area>>,
);

/// Follows the pointer on the diagram: where it is, and the body it is on, which the list
/// lights too. Off the map it lets go of the body it lit and leaves alone one lit from the
/// list.
pub fn aim(
    (fields, areas): Under,
    (mut scope, mut desk): (ResMut<Scope>, ResMut<Desk>),
    mut was_over: Local<bool>,
) {
    let share = fields.iter().next().and_then(|field| field.normalized);
    let over = areas.iter().next().is_some_and(|area| area.cursor_over);
    let at = share.map_or(scope.at, |share| (share + 0.5) * scope.side);
    if (scope.at, scope.over) != (at, over) {
        (scope.at, scope.over) = (at, over);
    }
    let free = over && scope.held.is_none();
    let on = (&scope.spots[..], &scope.widths[..]);
    let hover = hit(on, (scope.lens, scope.side), at).filter(|_| free);
    if (over || *was_over) && desk.hover != hover {
        desk.hover = hover;
    }
    *was_over = over;
}

/// Applies one click at `now` seconds on the body under the pointer: it is selected, and a
/// second click on it within [`DOUBLE_CLICK`] opens it. A click on bare map changes nothing.
fn click(doer: &mut Doer, now: f32) {
    let Some(row) = doer.nav.desk.hover else {
        return;
    };
    let again = doer.nav.desk.clicked.replace((row, now));
    doer.select(Entry::Row(row));
    if again.is_some_and(|(last, then)| last == row && now - then < DOUBLE_CLICK) {
        doer.nav.desk.clicked = None;
        doer.run(Act::Open);
    }
}

/// Drags the diagram while the left button is held from it, and clicks on a release that
/// did not drag.
fn drag(buttons: &ButtonInput<MouseButton>, now: f32, doer: &mut Doer) {
    let (at, over) = (doer.nav.scope.at, doer.nav.scope.over);
    if buttons.just_pressed(MouseButton::Left) && over {
        (doer.nav.scope.held, doer.nav.scope.dragged) = (Some(at), false);
    }
    let Some(from) = doer.nav.scope.held else {
        return;
    };
    if !buttons.pressed(MouseButton::Left) {
        doer.nav.scope.held = None;
        if !doer.nav.scope.dragged {
            click(doer, now);
        }
        return;
    }
    if doer.nav.scope.dragged || from.distance(at) > SLOP {
        let scope = &mut doer.nav.scope;
        let moved = to_map(at - from, scope.side);
        scope.lens = scope.lens.panned(moved);
        (scope.held, scope.dragged) = (Some(at), true);
    }
}

/// Goes back on a right click on the map, a press and a release with no drag between them,
/// and hands the left button to [`drag`].
pub fn press(
    (buttons, time): (Res<ButtonInput<MouseButton>>, Res<Time>),
    mut doer: Doer,
    mut right: Local<Option<Vec2>>,
) {
    let (at, over) = (doer.nav.scope.at, doer.nav.scope.over);
    if buttons.just_pressed(MouseButton::Right) && over {
        *right = Some(at);
    }
    if buttons.just_released(MouseButton::Right) {
        let still = right.take().is_some_and(|from| from.distance(at) <= SLOP);
        if still && over {
            doer.run(Act::Back);
            return;
        }
    }
    drag(&buttons, time.elapsed_secs(), &mut doer);
}

/// What the view keys read: the scroll, the pinch, the keys, the time and the typing.
type Scroll<'w> = (
    Res<'w, AccumulatedMouseScroll>,
    Res<'w, Hand>,
    Res<'w, ButtonInput<KeyCode>>,
    Res<'w, Time>,
    Res<'w, Typing>,
);

/// What the hands ask of the view in one frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moves {
    /// Notches the wheel and the pinch zoom by, around the pointer.
    pub wheel: f32,
    /// Notches the zoom keys zoom by, around the middle.
    pub keys: f32,
    /// Map pixels a swipe and the pan keys move the picture by.
    pub pan: Vec2,
    /// The map pixel under the pointer.
    pub at: Vec2,
    /// True when the whole diagram is asked for again.
    pub reset: bool,
}

/// Returns `lens` after one frame of `moves`. The zoom stops at the whole diagram, so
/// nothing here leaves the level.
pub fn moved(lens: Lens, moves: Moves) -> Lens {
    if moves.reset {
        return Lens::default();
    }
    let mut next = lens;
    if moves.wheel != 0.0 {
        next = next.zoomed(moves.at, ZOOM_STEP.powf(moves.wheel));
    }
    if moves.keys != 0.0 {
        next = next.zoomed(Vec2::splat(0.5 * SIZE), ZOOM_STEP.powf(moves.keys));
    }
    if moves.pan != Vec2::ZERO {
        next = next.panned(moves.pan);
    }
    next
}

/// Zooms around the pointer with the wheel and a pinch and around the middle with the zoom
/// keys, pans with a swipe of two fingers and with the pan keys, and shows the whole diagram
/// again on the reset key. The wheel and the swipe count only over the map, and the keys
/// only while nothing is typed.
pub fn view((scroll, hand, keys, time, typing): Scroll, mut scope: ResMut<Scope>) {
    let free = typing.is_off();
    let over = f32::from(u8::from(scope.over));
    let held = [Vec2::ZERO, keyed(&keys)][usize::from(free)];
    let moves = Moves {
        wheel: hand.notches(turn(&scroll) * over) * over,
        keys: zoom_keys(&keys, free, time.delta_secs()),
        pan: to_map(swipe(&scroll) * over, scope.side) + held * KEY_SPEED * time.delta_secs(),
        at: to_map(scope.at, scope.side),
        reset: free && keys.just_pressed(RESET_KEY),
    };
    let lens = moved(scope.lens, moves);
    if scope.lens != lens {
        scope.lens = lens;
    }
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
