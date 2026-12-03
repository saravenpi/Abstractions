//! The wheel, the trackpad and the keys on the flat map of a planet: zooming around the pointer
//! from the whole planet to the ground and back out to its system, panning, and looking at the
//! player again.

use bevy::input::mouse::AccumulatedMouseScroll;
use bevy::math::DVec2;
use bevy::prelude::*;

use crate::computer::{Hand, MapView, RESET_KEY, SIZE, Typing, ZOOM_STEP, keyed, swipe, to_map};
use crate::computer::{turn, zoom_keys};
use crate::map::geo::{copy_near, to_chart};
use crate::map::level::{Level, WHOLE, framed};
use crate::map::me::Me;
use crate::map::nav::{Place, Trail};
use crate::map::roam::{scaled, slid};
use crate::map::surface::Surface;

/// What the wheel reads: the scroll, the pinch, the keys, the time and the typing.
type Scroll<'w> = (
    Res<'w, AccumulatedMouseScroll>,
    Res<'w, Hand>,
    Res<'w, ButtonInput<KeyCode>>,
    Res<'w, Time>,
    Res<'w, Typing>,
);

/// Returns true when the zoom of `surface` asks to leave the planet: zooming out by `notches`
/// while the map already shows the whole planet.
pub fn leaving(surface: &Surface, notches: f32) -> bool {
    notches < 0.0 && surface.goal.zoom <= WHOLE
}

/// Zooms around the pointer with the wheel and a pinch, and around the middle with the zoom
/// keys, within what [`framed`] allows. Zooming out of the whole planet goes back out to its
/// system, framed on it. A swipe of two fingers pans the map.
pub(crate) fn wheel(
    (scroll, hand, keys, time, typing): Scroll,
    (level, view): (Res<Level>, Res<MapView>),
    mut trail: ResMut<Trail>,
    mut surface: ResMut<Surface>,
) {
    let over = f32::from(u8::from(surface.over));
    let wheel = hand.notches(turn(&scroll) * over) * over;
    let keyed = zoom_keys(&keys, typing.is_off(), time.delta_secs());
    if let Level::Planet(body) = *level
        && leaving(&surface, wheel + keyed)
    {
        trail.pending = Some((Place::System(body.star), 0.0));
        return;
    }
    if wheel != 0.0 {
        surface.goal = scaled(surface.goal, surface.at, ZOOM_STEP.powf(wheel));
    }
    if keyed != 0.0 {
        surface.goal = scaled(surface.goal, Vec2::splat(0.5 * SIZE), ZOOM_STEP.powf(keyed));
    }
    let swiped = to_map(swipe(&scroll), view.side) * over;
    if swiped != Vec2::ZERO {
        surface.lens = slid(surface.lens, swiped);
        surface.goal = slid(surface.goal, swiped);
    }
}

/// Looks at the player again on the reset key, unless something is typed: where they stand,
/// or the ground under them in orbit.
pub(crate) fn recentre(
    (keys, typing): (Res<ButtonInput<KeyCode>>, Res<Typing>),
    (me, level): (Me, Res<Level>),
    mut surface: ResMut<Surface>,
) {
    let Level::Planet(body) = *level else {
        return;
    };
    if !(keys.just_pressed(RESET_KEY) && typing.is_off()) {
        return;
    }
    let here = me.over().filter(|(on, _)| *on == body);
    let x = surface.goal.centre.x;
    surface.goal.centre = here.map_or(DVec2::ZERO, |(_, at)| copy_near(to_chart(at), x));
    surface.goal = framed(surface.goal);
}

/// What the pan keys read.
type Keys<'w> = (
    Res<'w, Time>,
    Res<'w, ButtonInput<KeyCode>>,
    Res<'w, Typing>,
);

/// Moves the flat map by the drift a drag left and by the pan keys held, unless a search or a
/// name is typed.
pub(crate) fn coast(
    (time, keys, typing): Keys,
    mut hand: ResMut<Hand>,
    mut surface: ResMut<Surface>,
) {
    if surface.held.is_some() {
        return;
    }
    let held = [Vec2::ZERO, keyed(&keys, surface.over)][usize::from(typing.is_off())];
    let step = hand.coast(held, time.delta_secs());
    if step != Vec2::ZERO {
        surface.lens = slid(surface.lens, step);
        surface.goal = slid(surface.goal, step);
    }
}
