//! The hands on the 3D view: pointing at a ball lights it, a click selects it and a double
//! click goes into its place, as on the flat chart. A drag with the left button turns the
//! view, a drag with the right button and the pan keys slide it, and the wheel, a pinch and
//! the zoom keys bring it closer or farther.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::draw::{Spot, Spots, to_map, unit};
use super::orbit::Orbit;
use super::tune::KEY_ZOOM;
use crate::computer::{
    Area, Board, Dot, Field, Hand, MapView, REACH, SIZE, SLOP, Typing, keyed, tap, turn,
};

/// The square map and the room around it, which say where the pointer is.
type Under<'w, 's> = (
    Query<'w, 's, &'static RelativeCursorPosition, With<Field>>,
    Query<'w, 's, &'static RelativeCursorPosition, With<Area>>,
);

/// Returns the row of `spots` under the pointer at `at`, in map units, on a map `scale`
/// pixels to the map unit: the nearest whose ball, or the reach around a small one, holds it.
pub fn under(spots: &[Spot], at: Vec2, scale: f32) -> Option<usize> {
    let away = |(_, point, _): &Spot| to_map(*point).distance(at);
    let held = |spot: &&Spot| away(*spot) <= REACH.max(spot.2 / scale);
    let nearest = spots
        .iter()
        .filter(held)
        .min_by(|a, b| away(*a).total_cmp(&away(*b)));
    nearest.map(|spot| spot.0)
}

/// Follows the pointer and lights the ball under it. The pointer counts as on the map anywhere
/// in the room around the square, as on the flat chart.
pub(super) fn aim((fields, areas): Under, spots: Res<Spots>, mut view: ResMut<MapView>) {
    let seen = fields.iter().next();
    let room = areas.iter().next().map(|area| area.cursor_over);
    let pointer =
        seen.and_then(|field| Some((room.unwrap_or(field.cursor_over), field.normalized?)));
    let (over, at) = match pointer {
        Some((over, share)) => (over, (share + 0.5) * SIZE),
        None => (false, view.at),
    };
    if (view.over, view.at) != (over, at) {
        (view.over, view.at) = (over, at);
    }
    if view.held.is_some() {
        return;
    }
    let row = under(&spots.0, at, unit(view.side)).filter(|_| over);
    let hover = row.map(Dot::Row);
    if hover != view.hover {
        view.hover = hover;
    }
}

/// What a press of the pointer reads: its buttons and the time.
type Buttons<'w> = (Res<'w, ButtonInput<MouseButton>>, Res<'w, Time>);

/// Turns the view while the left button is held from the map, and clicks on a release that
/// did not drag: the click of the flat chart, which selects a row or goes into its place.
pub(super) fn press(
    (buttons, time): Buttons,
    mut board: ResMut<Board>,
    mut view: ResMut<MapView>,
    mut orbit: ResMut<Orbit>,
) {
    if buttons.just_pressed(MouseButton::Left) && view.over {
        (view.held, view.dragged) = (Some(view.at), false);
    }
    let Some(from) = view.held else {
        return;
    };
    if buttons.pressed(MouseButton::Left) {
        if view.dragged || from.distance(view.at) > SLOP {
            let goal = orbit.goal.turned(view.at - from);
            (orbit.eye.yaw, orbit.eye.pitch) = (goal.yaw, goal.pitch);
            orbit.goal = goal;
            (view.held, view.dragged) = (Some(view.at), true);
        }
        return;
    }
    view.held = None;
    if !view.dragged {
        tap(&mut view, &mut board, time.elapsed_secs());
    }
}

/// What the keys of the view read: the time, the keys and the typing.
type Keys<'w> = (
    Res<'w, Time>,
    Res<'w, ButtonInput<KeyCode>>,
    Option<Res<'w, Typing>>,
);

/// Slides the view under a drag with the right button and by the pan keys held, unless a
/// search or a name is typed. A view moved by hand no longer follows the selection.
pub(super) fn pan(
    (time, keys, typing): Keys,
    buttons: Res<ButtonInput<MouseButton>>,
    view: Res<MapView>,
    mut hand: ResMut<Hand>,
    mut orbit: ResMut<Orbit>,
) {
    if buttons.just_pressed(MouseButton::Right) && view.over {
        orbit.held = Some(view.at);
    }
    let from = orbit.held.filter(|_| buttons.pressed(MouseButton::Right));
    if from != orbit.held {
        orbit.held = from;
    }
    let free = typing.is_none_or(|typing| typing.is_off());
    let held = [Vec2::ZERO, keyed(&keys, view.over)][usize::from(free)];
    let by = from.map_or(Vec2::ZERO, |from| view.at - from) + hand.coast(held, time.delta_secs());
    if by != Vec2::ZERO {
        orbit.goal = orbit.goal.panned(by);
        (orbit.held, orbit.led) = (from.map(|_| view.at), None);
    }
}

/// Brings the view closer with the wheel and a pinch while the pointer is over the map, and
/// with the plus and minus keys unless a search or a name is typed.
pub(super) fn zoom(
    (time, keys, typing): Keys,
    scroll: Res<AccumulatedMouseScroll>,
    (hand, view): (Res<Hand>, Res<MapView>),
    mut orbit: ResMut<Orbit>,
) {
    let free = typing.is_none_or(|typing| typing.is_off());
    let held = |a: KeyCode, b: KeyCode| f32::from(u8::from(free && keys.any_pressed([a, b])));
    let closer = held(KeyCode::Equal, KeyCode::NumpadAdd);
    let farther = held(KeyCode::Minus, KeyCode::NumpadSubtract);
    let wheel = hand.notches(turn(&scroll)) * f32::from(u8::from(view.over));
    let notches = wheel + (closer - farther) * KEY_ZOOM * time.delta_secs();
    if notches != 0.0 {
        orbit.goal = orbit.goal.zoomed(notches);
    }
}

#[cfg(test)]
#[path = "hand_tests.rs"]
mod tests;
