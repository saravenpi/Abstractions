//! The hands on the 3D view, with the meaning they have on every level of the map: pointing at
//! a ball or a mark lights it and names it, a click selects it and a double click goes into its
//! place. A drag with the left button, the pan keys and a swipe of two fingers slide the view;
//! a drag with the right button turns it. The wheel, a pinch and the zoom keys bring it closer
//! around the pointer, onto the ball under it when there is one.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;

use super::draw::{Spot, Spots, to_map, unit};
use super::marks::Marked;
use super::orbit::Orbit;
use crate::computer::{
    Area, Board, Dot, Field, Hand, MapView, REACH, SIZE, SLOP, Typing, keyed, swipe, tap, turn,
};
use crate::computer::{to_map as screen_to_map, zoom_keys};
use crate::space::UniPos;

/// The square map and the room around it, which say where the pointer is.
type Under<'w, 's> = (
    Query<'w, 's, &'static RelativeCursorPosition, With<Field>>,
    Query<'w, 's, &'static RelativeCursorPosition, With<Area>>,
);

/// Returns the row of `spots` under the pointer at `at`, in map units, on a map `scale` pixels
/// to the map unit: the nearest whose ball, or the reach around a small one, holds it.
pub fn under(spots: &[Spot], at: Vec2, scale: f32) -> Option<usize> {
    let away = |(_, point, _): &Spot| to_map(*point).distance(at);
    let held = |spot: &&Spot| away(*spot) <= REACH.max(spot.2 / scale);
    let nearest = spots
        .iter()
        .filter(held)
        .min_by(|a, b| away(*a).total_cmp(&away(*b)));
    nearest.map(|spot| spot.0)
}

/// Follows the pointer and lights the ball under it, or else the mark under it. The pointer
/// counts as on the map anywhere in the room around the square, as on the flat chart.
pub(super) fn aim(
    (fields, areas): Under,
    spots: Res<Spots>,
    mut marked: ResMut<Marked>,
    mut view: ResMut<MapView>,
) {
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
    let mark = marked.near(at).filter(|_| over && row.is_none());
    if marked.hover != mark {
        marked.hover = mark;
    }
}

/// What a press of the pointer reads: its buttons and the time.
type Buttons<'w> = (Res<'w, ButtonInput<MouseButton>>, Res<'w, Time>);

/// Slides the view while the left button is held from the map, so the picture follows the hand
/// at once, and clicks on a release that did not drag: the click of the flat chart, which
/// selects a row or goes into its place.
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
            let goal = orbit.goal.panned(view.at - from);
            (orbit.eye.focus, orbit.goal, orbit.led) = (goal.focus, goal, None);
            (view.held, view.dragged) = (Some(view.at), true);
        }
        return;
    }
    view.held = None;
    if !view.dragged {
        tap(&mut view, &mut board, time.elapsed_secs());
    }
}

/// Turns the view while the right button is held from the map.
pub(super) fn swing(
    buttons: Res<ButtonInput<MouseButton>>,
    view: Res<MapView>,
    mut orbit: ResMut<Orbit>,
) {
    if buttons.just_pressed(MouseButton::Right) && view.over {
        orbit.held = Some(view.at);
    }
    let from = orbit.held.filter(|_| buttons.pressed(MouseButton::Right));
    if from != orbit.held {
        orbit.held = from;
    }
    let Some(from) = from.filter(|from| *from != view.at) else {
        return;
    };
    let goal = orbit.goal.turned(view.at - from);
    (orbit.eye.yaw, orbit.eye.pitch) = (goal.yaw, goal.pitch);
    (orbit.goal, orbit.held) = (goal, Some(view.at));
}

/// What the keys of the view read: the time, the keys and the typing.
type Keys<'w> = (
    Res<'w, Time>,
    Res<'w, ButtonInput<KeyCode>>,
    Option<Res<'w, Typing>>,
);

/// Slides the view by the pan keys held, unless a search or a name is typed, and by a swipe of
/// two fingers over the map. A view moved by hand no longer follows the selection.
pub(super) fn pan(
    (time, keys, typing): Keys,
    scroll: Res<AccumulatedMouseScroll>,
    view: Res<MapView>,
    mut hand: ResMut<Hand>,
    mut orbit: ResMut<Orbit>,
) {
    let free = typing.is_none_or(|typing| typing.is_off());
    let held = [Vec2::ZERO, keyed(&keys, view.over)][usize::from(free)];
    let swiped = screen_to_map(swipe(&scroll), view.side) * f32::from(u8::from(view.over));
    let by = swiped + hand.coast(held, time.delta_secs());
    if by != Vec2::ZERO {
        orbit.goal = orbit.goal.panned(by);
        orbit.led = None;
    }
}

/// Returns the point the wheel zooms toward: the ball under the pointer, else the point under
/// the pointer on the plane of the focus, and the focus itself off the map.
fn toward(board: &Board, view: &MapView, orbit: &Orbit) -> UniPos {
    let ball = match view.hover {
        Some(Dot::Row(index)) => board.lines.get(index).map(|line| line.at),
        _ => None,
    };
    let pointed = view.over.then(|| orbit.goal.pointed(view.at));
    ball.or(pointed).unwrap_or(orbit.goal.focus)
}

/// Brings the view closer around the pointer with the wheel and a pinch while the pointer is
/// over the map, and around the middle with the plus and minus keys unless a search or a name
/// is typed. A zoom that moves the focus lets go of the row it followed.
pub(super) fn zoom(
    (time, keys, typing): Keys,
    scroll: Res<AccumulatedMouseScroll>,
    (hand, view, board): (Res<Hand>, Res<MapView>, Res<Board>),
    mut orbit: ResMut<Orbit>,
) {
    let free = typing.is_none_or(|typing| typing.is_off());
    let keyed = zoom_keys(&keys, free, time.delta_secs());
    if keyed != 0.0 {
        orbit.goal = orbit.goal.zoomed(keyed);
    }
    let over = f32::from(u8::from(view.over));
    let wheel = hand.notches(turn(&scroll) * over) * over;
    if wheel == 0.0 {
        return;
    }
    let at = toward(&board, &view, &orbit);
    if at != orbit.goal.focus {
        orbit.led = None;
    }
    orbit.goal = orbit.goal.zoomed_at(wheel, at);
}

#[cfg(test)]
#[path = "hand_tests.rs"]
mod tests;
