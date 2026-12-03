//! Clicking a mark of the 3D view: a click on one of the player's pins selects it, as a click
//! in the list does, and a double click on any mark on a planet opens the flat map of that
//! planet, looking at the mark.

use bevy::math::DVec3;
use bevy::prelude::*;

use super::marks::Marked;
use crate::computer::{DOUBLE_CLICK, MapView};
use crate::map::nav::{Place, Trail};
use crate::map::places::Places;
use crate::map::surface::Surface;
use crate::menus::{Marker, MarkerKind, MarkerPlace, Markers};
use crate::universe::BodyId;

/// Returns the planet `marker` is on and its point there, in metres from its centre, or
/// nothing for a marker that is not on a planet.
pub fn ground(marker: &Marker) -> Option<(BodyId, DVec3)> {
    match marker.place {
        MarkerPlace::Body(body, at) => Some((body, at)),
        _ => None,
    }
}

/// Returns true for a pin of the player, which a click selects.
fn own_pin(marker: &Marker) -> bool {
    let pin = matches!(marker.kind, MarkerKind::Waypoint | MarkerKind::Favourite);
    pin && marker.owner == 0
}

/// What a click reads: the buttons, the time, the pointer, the marks and the markers.
type Click<'w> = (
    Res<'w, ButtonInput<MouseButton>>,
    Res<'w, Time>,
    Res<'w, MapView>,
    Res<'w, Marked>,
    Res<'w, Markers>,
);

/// Selects the pin a click let go on, and on a double click on a mark on a planet goes to the
/// flat map of that planet, looking at the mark. A drag clicks nothing.
pub(super) fn click(
    (buttons, time, view, marked, markers): Click,
    mut places: ResMut<Places>,
    (mut surface, mut trail): (ResMut<Surface>, ResMut<Trail>),
    mut last: Local<Option<(usize, f32)>>,
) {
    if !(buttons.just_released(MouseButton::Left) && !view.dragged && view.over) {
        return;
    }
    let Some((index, marker)) = marked
        .pointed()
        .and_then(|at| Some((at, markers.0.get(at)?)))
    else {
        *last = None;
        return;
    };
    let now = time.elapsed_secs();
    let before = last.replace((index, now));
    let double = before.is_some_and(|(was, then)| was == index && now - then < DOUBLE_CLICK);
    let Some((body, at)) = ground(marker) else {
        return;
    };
    if own_pin(marker) {
        places.selected = places.at(body, at);
    }
    if double {
        (surface.focus, *last) = (Some(at), None);
        trail.pending = Some((Place::Planet(body), 0.0));
    }
}
