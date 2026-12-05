//! Pins on the flat map: a right click on bare ground drops one there, and the marker a click
//! selects is the pin whose card shows. A right click is a press and a release with no drag
//! between them, so a hand that drags with the right button drops nothing.

use bevy::prelude::*;

use crate::computer::SLOP;
use crate::map::level::Level;
use crate::map::pins::{Pin, Pins};
use crate::map::places::Places;
use crate::map::surface::Surface;
use crate::menus::{MarkerKind, MarkerPlace, Markers};
use crate::net::SessionNotice;

/// Drops a pin at the place under the pointer on a right click on bare ground of the flat map:
/// the right button let go within [`SLOP`] of where it went down. A right click on a marker,
/// a drag, or a click off the map does nothing. The banner says what happened.
pub(in crate::map) fn drop_click(
    buttons: Res<ButtonInput<MouseButton>>,
    (level, mut surface): (Res<Level>, ResMut<Surface>),
    mut places: ResMut<Places>,
    mut notices: MessageWriter<SessionNotice>,
) {
    if buttons.just_pressed(MouseButton::Right) && surface.over {
        surface.right = Some(surface.at);
    }
    if !buttons.just_released(MouseButton::Right) {
        return;
    }
    let still = surface
        .right
        .take()
        .is_some_and(|from| from.distance(surface.at) <= SLOP);
    let (Level::Planet(body), Some(dir)) = (*level, surface.point) else {
        return;
    };
    if !still || !surface.over || surface.hover.is_some() {
        return;
    }
    let line = match places.drop(body, dir) {
        Some(index) => format!("{} placed", places.pins[index].name),
        None => "Pins full: remove one".to_string(),
    };
    notices.write(SessionNotice { line });
}

/// Makes the pin whose marker was selected by a click the selected pin, and no pin when the
/// click let go of the selection or selected another marker. It reads the selection only when
/// that changes, so a pin picked in the list stays picked.
pub(in crate::map) fn pick(
    surface: Res<Surface>,
    (pins, markers): (Res<Pins>, Res<Markers>),
    mut places: ResMut<Places>,
    mut seen: Local<Option<usize>>,
) {
    if surface.chosen == *seen {
        return;
    }
    *seen = surface.chosen;
    let marker = surface
        .chosen
        .and_then(|chosen| pins.0.get(chosen)?.marker)
        .and_then(|index| markers.0.get(index))
        .filter(|marker| marker.owner == 0)
        .filter(|marker| matches!(marker.kind, MarkerKind::Waypoint | MarkerKind::Favourite));
    let at = match marker.map(|marker| marker.place) {
        Some(MarkerPlace::Body(body, pos)) => places.at(body, pos),
        _ => None,
    };
    places.selected = at;
}

/// Returns the drawn marker that stands for the selected pin of `places`, so a pin picked in
/// the list is drawn as the selected one on the map too.
pub(in crate::map) fn listed(places: &Places, pins: &Pins, markers: &Markers) -> Option<usize> {
    let wanted = places.selected?;
    let stands = |pin: &Pin| {
        let marker = pin.marker.and_then(|at| markers.0.get(at));
        let own = marker.filter(|marker| marker.owner == 0);
        let kept = own
            .filter(|marker| matches!(marker.kind, MarkerKind::Waypoint | MarkerKind::Favourite));
        match kept.map(|marker| marker.place) {
            Some(MarkerPlace::Body(body, pos)) => places.at(body, pos) == Some(wanted),
            _ => false,
        }
    };
    pins.0.iter().position(stands)
}

#[cfg(test)]
#[path = "../glance_pin_tests.rs"]
mod tests;
