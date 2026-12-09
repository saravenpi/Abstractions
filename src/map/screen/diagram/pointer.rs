//! The pointer and the view keys on the diagram: pointing at a body lights it, one click
//! selects it in the list and glides the diagram onto it (see [`crate::map::screen::focus`]),
//! a drag past [`SLOP`] pixels pans, the wheel zooms around the pointer and a right click goes
//! back. A hand that moves the diagram stops a glide. The diagram never turns.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::spots::under;
use crate::computer::{
    Hand, KEY_SPEED, Lens, RESET_KEY, SIZE, SLOP, ZOOM_STEP, keyed, swipe, to_map, turn, zoom_keys,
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

/// Follows the pointer on the diagram: where it is, and the row or the belt or comet it is on,
/// which the list lights too. Off the map it lets go of what it lit and leaves alone one lit
/// from the list.
pub fn aim(
    (fields, areas): Under,
    (mut scope, mut desk): (ResMut<Scope>, ResMut<Desk>),
    mut was_over: Local<bool>,
) {
    let share = fields.iter().next().and_then(|field| field.normalized);
    let over = areas.iter().next().is_some_and(|area| area.cursor_over);
    let at = share.map_or(scope.at, |share| share * scope.chart() + 0.5 * scope.side);
    if (scope.at, scope.over) != (at, over) {
        (scope.at, scope.over) = (at, over);
    }
    let picked = under(&scope);
    if (over || *was_over) && (desk.hover, desk.lane) != picked {
        (desk.hover, desk.lane) = picked;
    }
    *was_over = over;
}

/// Applies one click on the body under the pointer, or on the belt or comet: it is selected,
/// the detail panel shows it and the diagram glides onto it. The level stays: Enter and the
/// Open button go in. A click on bare map changes nothing, so the focus stays where it was.
fn click(doer: &mut Doer) {
    match (doer.nav.desk.hover, doer.nav.desk.lane) {
        (Some(row), _) => doer.select(Entry::Row(row)),
        (None, Some(lane)) => doer.pick_lane(lane),
        (None, None) => return,
    }
    doer.focus();
}

/// Drags the diagram while the left button is held from it, and clicks on a release that
/// did not drag.
fn drag(buttons: &ButtonInput<MouseButton>, doer: &mut Doer) {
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
            click(doer);
        }
        return;
    }
    if doer.nav.scope.dragged || from.distance(at) > SLOP {
        let scope = &mut doer.nav.scope;
        let moved = to_map(at - from, scope.side);
        scope.lens = scope.lens.panned(moved);
        (scope.held, scope.dragged, scope.goal) = (Some(at), true, None);
    }
}

/// Goes back on a right click on the map, a press and a release with no drag between them,
/// and hands the left button to [`drag`].
pub fn press(
    buttons: Res<ButtonInput<MouseButton>>,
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
    drag(&buttons, &mut doer);
}

/// What the wheel reads: the scroll and the pinch.
type Scroll<'w> = (Res<'w, AccumulatedMouseScroll>, Res<'w, Hand>);

/// What the view keys read: the keys and the time.
type Keys<'w> = (Res<'w, ButtonInput<KeyCode>>, Res<'w, Time>);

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

/// Moves the view of `scope` by one frame of `moves`, which stops a glide, and leaves it
/// unchanged when they move nothing.
fn apply(scope: &mut Scope, moves: Moves) {
    let lens = moved(scope.lens, moves);
    if scope.lens != lens {
        (scope.lens, scope.goal) = (lens, None);
    }
}

/// Zooms around the pointer with the wheel and a pinch and pans with a swipe of two fingers,
/// both only over the map.
pub fn view((scroll, hand): Scroll, mut scope: ResMut<Scope>) {
    let over = f32::from(u8::from(scope.over));
    let moves = Moves {
        wheel: hand.notches(turn(&scroll) * over) * over,
        pan: to_map(swipe(&scroll) * over, scope.side),
        at: to_map(scope.at, scope.side),
        ..default()
    };
    apply(&mut scope, moves);
}

/// Zooms around the middle with the zoom keys, pans with the pan keys and shows the whole
/// diagram again on the reset key. It runs only while nothing is typed, see
/// [`crate::map::not_typing`].
pub fn view_keys((keys, time): Keys, mut scope: ResMut<Scope>) {
    let moves = Moves {
        keys: zoom_keys(&keys, time.delta_secs()),
        pan: keyed(&keys) * KEY_SPEED * time.delta_secs(),
        reset: keys.just_pressed(RESET_KEY),
        ..default()
    };
    apply(&mut scope, moves);
}

#[cfg(test)]
#[path = "pointer_tests.rs"]
mod tests;
