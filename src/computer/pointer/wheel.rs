//! The wheel, the trackpad and the zoom keys on the flat chart: zooming around the pointer,
//! always inside the chart shown, and panning by a swipe of two fingers.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::prelude::*;

use super::{MapView, RESET_KEY, ZOOM_STEP};
use crate::computer::hand::{Hand, swipe, to_map, turn, zoom_keys};
use crate::computer::lens::Lens;
use crate::computer::typing::Typing;

/// What the wheel reads: the scroll, the keys and the typing.
type Wheel<'w> = (
    Res<'w, AccumulatedMouseScroll>,
    Res<'w, ButtonInput<KeyCode>>,
    Option<Res<'w, Typing>>,
);

/// Zooms around the pointer with the wheel and a pinch while the pointer is over the map, and
/// around the middle with the zoom keys, within the zoom of the chart shown. A swipe of two
/// fingers over the map pans it. The reset key shows the whole chart again unless a search is
/// typed. The wheel never changes the chart.
pub(crate) fn zoom(
    (scroll, keys, typing): Wheel,
    (hand, time): (Res<Hand>, Res<Time>),
    mut view: ResMut<MapView>,
) {
    let free = typing.is_none_or(|typing| typing.is_off());
    if keys.just_pressed(RESET_KEY) && free {
        view.goal = Lens::default();
    }
    let over = f32::from(u8::from(view.over));
    let wheel = hand.notches(turn(&scroll) * over) * over;
    if wheel != 0.0 {
        view.goal = view.goal.zoomed(view.at, ZOOM_STEP.powf(wheel));
    }
    let keyed = zoom_keys(&keys, free, time.delta_secs());
    if keyed != 0.0 {
        view.goal = view
            .goal
            .zoomed(Vec2::splat(0.5 * super::SIZE), ZOOM_STEP.powf(keyed));
    }
    let swiped = to_map(swipe(&scroll), view.side) * over;
    if swiped != Vec2::ZERO {
        view.lens = view.lens.panned(swiped);
        view.goal = view.goal.panned(swiped);
    }
}
