//! One name for the player and the ship while they stand together on the map. Their two marks
//! then lie on each other and two names around them read as a knot, so the player is named
//! "You, at the ship" and the ship keeps its icon without a name.

use bevy::prelude::*;

use super::pins::{POOL, Pins};
use super::pins_draw::{Dress, dress};
use crate::menus::Markers;
use crate::ui::Icon;

/// Pixels of the map under which the player and the ship share one name: about the width of
/// the name of the ship and its icon, so the two names would touch.
pub const TOGETHER: f32 = 48.0;

/// What the player is named while they stand at the ship.
pub const AT_SHIP: &str = "You, at the ship";

/// Returns true when the player drawn at `me` and the ship drawn at `ship` are close enough to
/// share one name. Either one not drawn shares nothing.
pub fn together(me: Option<Vec2>, ship: Option<Vec2>) -> bool {
    me.zip(ship)
        .is_some_and(|(me, ship)| me.distance(ship) < TOGETHER)
}

/// Returns the look of the marker `index` when `pair`, the player and the ship, share one
/// name: the player says both and the ship says nothing. Every other marker keeps its look.
pub fn joined(look: Dress<'_>, index: usize, pair: Option<(usize, usize)>) -> Dress<'_> {
    match pair {
        Some((me, _)) if me == index => Dress {
            name: AT_SHIP,
            ..look
        },
        Some((_, ship)) if ship == index => Dress { name: "", ..look },
        _ => look,
    }
}

/// Returns the look of each marker of `pins`, drawn at `places` in pixels of the map, with one
/// name for the player and the ship while they stand [`together`].
pub fn told<'a>(
    pins: &Pins,
    markers: &'a Markers,
    places: &[Option<Vec2>; POOL],
) -> [Option<Dress<'a>>; POOL] {
    let marker = |index: usize| pins.0.get(index).map(|pin| pin.marker);
    let plain = |index: usize| marker(index).map(|at| dress(at.and_then(|at| markers.0.get(at))));
    let looks: [Option<Dress>; POOL] = std::array::from_fn(plain);
    let me = (0..POOL).find(|index| marker(*index) == Some(None));
    let parked = |look: &Option<Dress>| matches!(look, Some(look) if look.icon == Icon::ShipParked);
    let pair = me
        .zip(looks.iter().position(parked))
        .filter(|(me, ship)| together(places[*me], places[*ship]));
    std::array::from_fn(|index| looks[index].map(|look| joined(look, index, pair)))
}

#[cfg(test)]
#[path = "pins_join_tests.rs"]
mod tests;
