//! Deeds of flight: the wingsuit, the events of the ship, and where its instruments say it is.

use bevy::prelude::*;

use super::note;
use crate::journey::deed::Deed;
use crate::journey::progress::Progress;
use crate::player::Spread;
use crate::ship::{ShipEvent, ShipTelemetry, WarpState};
use crate::space::{Frame, Location, Travel};
use crate::universe::{BodyId, Universe};

/// Speed in metres per second under which a touchdown on the gear does not hurt the ship.
pub const SOFT: f64 = 6.0;

/// Marks that the wingsuit was spread.
pub(super) fn wings(mut spread: MessageReader<Spread>, mut progress: ResMut<Progress>) {
    if spread.read().filter(|spread| spread.open).count() > 0 {
        note(&mut progress, Deed::Wings, 1);
    }
}

/// Returns the deed `event` proves, with the player `seated` in the ship or not. A lift-off and
/// a landing count only from the seat: a ship also moves when nobody flies it.
pub fn deed_of(event: &ShipEvent, seated: bool) -> Option<Deed> {
    match *event {
        ShipEvent::Boarded => Some(Deed::Boarded),
        ShipEvent::WarpEngaged => Some(Deed::Warp),
        ShipEvent::Liftoff if seated => Some(Deed::Liftoff),
        ShipEvent::Touchdown { speed, .. } if seated && speed < SOFT => Some(Deed::SoftLanding),
        _ => None,
    }
}

/// Marks what the events of the ship prove.
pub(super) fn ship(
    mut events: MessageReader<ShipEvent>,
    location: Option<Res<Location>>,
    mut progress: ResMut<Progress>,
) {
    let seated = location.is_some_and(|location| location.travel == Travel::InShip);
    for event in events.read() {
        if let Some(deed) = deed_of(event, seated) {
            note(&mut progress, deed, 1);
        }
    }
}

/// Returns true when the instruments show a closed path that clears the ground, flown without
/// the warp drive.
pub fn orbiting(telemetry: &ShipTelemetry) -> bool {
    let clear = telemetry.periapsis.is_some_and(|lowest| lowest > 0.0);
    telemetry.warp == WarpState::Off && telemetry.apoapsis.is_some() && clear
}

/// Returns the deeds the instruments prove for a universe whose home planet is `home`. `out`
/// says the ship has been above the air since it last rested on the home planet, and is kept
/// up to date.
pub fn deeds_aloft(
    telemetry: &ShipTelemetry,
    home: Option<BodyId>,
    out: &mut bool,
) -> [Option<Deed>; 3] {
    match telemetry.frame {
        Frame::System(star) => {
            *out = true;
            let far = home.is_some_and(|home| home.star != star);
            [
                Some(Deed::Space),
                far.then_some(Deed::Star),
                orbiting(telemetry).then_some(Deed::Orbit),
            ]
        }
        Frame::Surface(body) if *out && telemetry.landed && home == Some(body) => {
            *out = false;
            [Some(Deed::Returned), None, None]
        }
        _ => [None; 3],
    }
}

/// Marks what the instruments of the ship prove while the player sits in it.
pub(super) fn aloft(
    telemetry: Res<ShipTelemetry>,
    universe: Option<Res<Universe>>,
    mut out: Local<bool>,
    mut progress: ResMut<Progress>,
) {
    let home = universe.map(|universe| universe.home());
    for deed in deeds_aloft(&telemetry, home, &mut out)
        .into_iter()
        .flatten()
    {
        note(&mut progress, deed, 1);
    }
}
