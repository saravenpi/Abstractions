//! The wheel, the trackpad and the keys on the flat map of a planet: zooming around the pointer
//! from the whole planet to the ground, panning, and looking at the player again. The keys run
//! only while nothing is typed, see [`crate::map::not_typing`].

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::math::DVec2;
use bevy::prelude::*;

use crate::computer::{Hand, KEY_SPEED, RESET_KEY, ZOOM_STEP, keyed, swipe, to_map};
use crate::computer::{turn, zoom_keys};
use crate::map::geo::{copy_near, to_chart};
use crate::map::level::{Level, framed};
use crate::map::me::Me;
use crate::map::roam::{scaled, slid};
use crate::map::screen::Scope;
use crate::map::surface::Surface;

/// What the wheel reads: the scroll and the pinch.
type Scroll<'w> = (Res<'w, AccumulatedMouseScroll>, Res<'w, Hand>);

/// What the keys of the map read: the keys and the time.
type Keys<'w> = (Res<'w, ButtonInput<KeyCode>>, Res<'w, Time>);

/// Zooms around the pointer with the wheel and a pinch, within what [`framed`] allows: it stops
/// at the whole planet and never leaves the level. A swipe of two fingers pans the map.
pub(crate) fn wheel((scroll, hand): Scroll, scope: Res<Scope>, mut surface: ResMut<Surface>) {
    let over = f32::from(u8::from(surface.over));
    let wheel = hand.notches(turn(&scroll) * over) * over;
    if wheel != 0.0 {
        surface.goal = scaled(surface.goal, surface.at, ZOOM_STEP.powf(wheel));
    }
    let swiped = to_map(swipe(&scroll), scope.view.y) * over;
    if swiped != Vec2::ZERO {
        surface.lens = slid(surface.lens, swiped);
        surface.goal = slid(surface.goal, swiped);
    }
}

/// Zooms around the middle with the zoom keys held, within what [`framed`] allows.
pub(crate) fn zoom((keys, time): Keys, mut surface: ResMut<Surface>) {
    let keyed = zoom_keys(&keys, time.delta_secs());
    if keyed != 0.0 {
        let middle = 0.5 * surface.goal.frame();
        surface.goal = scaled(surface.goal, middle, ZOOM_STEP.powf(keyed));
    }
}

/// Looks at the player again on the reset key: where they stand, or the ground under them in
/// orbit.
pub(crate) fn recentre(
    keys: Res<ButtonInput<KeyCode>>,
    (me, level): (Me, Res<Level>),
    mut surface: ResMut<Surface>,
) {
    let Level::Planet(body) = *level else {
        return;
    };
    if !keys.just_pressed(RESET_KEY) {
        return;
    }
    let here = me.over().filter(|(on, _)| *on == body);
    let x = surface.goal.centre.x;
    surface.goal.centre = here.map_or(DVec2::ZERO, |(_, at)| copy_near(to_chart(at), x));
    surface.goal = framed(surface.goal);
}

/// Moves the flat map by the drift a drag left.
pub(crate) fn coast(time: Res<Time>, mut hand: ResMut<Hand>, mut surface: ResMut<Surface>) {
    if surface.held.is_some() {
        return;
    }
    let step = hand.coast(time.delta_secs());
    if step != Vec2::ZERO {
        surface.lens = slid(surface.lens, step);
        surface.goal = slid(surface.goal, step);
    }
}

/// Moves the flat map by the pan keys held, unless a drag holds it.
pub(crate) fn pan((keys, time): Keys, mut surface: ResMut<Surface>) {
    let step = keyed(&keys) * KEY_SPEED * time.delta_secs();
    if surface.held.is_none() && step != Vec2::ZERO {
        surface.lens = slid(surface.lens, step);
        surface.goal = slid(surface.goal, step);
    }
}
