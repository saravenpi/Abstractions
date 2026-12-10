//! The thrust of the engines in the surface frame: the lever's thrust without assist, and with it
//! the push that asks for speeds against the ground and cancels the weight and the drag.

use bevy::math::DVec3;

use crate::ship::assist::NEUTRAL;
use crate::ship::body::Ship;
use crate::ship::cruise::Cruise;
use crate::ship::flight::{Controls, thrusters};
use crate::ship::landing::Contact;
use crate::ship::rest::{REBOUND_HEIGHT, bounce_time};

/// Returns the acceleration of the engines in frame axes over a step `(h, landable)` of `h`
/// seconds, where the weight pulls with `hold.0` and the drag with `hold.1`, the assist keeps
/// the share `hold.2` of its push across the nose, the circular orbit at the ship runs at
/// `hold.3` metres per second and the air is `hold.4` kilograms per cubic metre.
///
/// Without assist the lever and the stick are thrusts. With it they ask for speeds against
/// the ground, reached as fast as the mass of the ship lets the engines, and the weight and the
/// drag are cancelled in full, so a ship that is let go hangs still and a ship under way flies
/// the speed asked for in any air. Over a `landable` body, a ship whose weight is more than its
/// lift nozzles bear gets no more than they give, and sinks; over a non-landable gas giant the
/// nozzles stay unclamped so `deck::buoyed` and the speed hold smoothly hold `deck::FLOOR`
/// without bouncing. The lift of the deep air of a giant is not in `hold.0`: the assist leaves
/// it to float the ship back up. A ship that touches the ground or the sea with idle engines is
/// left to settle on it, unless the stick asks to rise. A ship whose gear is on the ground with
/// no rise asked is set down whatever the lever was: the lever is put back to idle, since a
/// lever left up would hold the engines on and keep the ship from ever resting.
pub(super) fn engines(
    ship: &Ship,
    controls: &Controls,
    touch: &Contact,
    hold: (DVec3, DVec3, f64, f64, f64),
    (h, landable): (f64, bool),
) -> DVec3 {
    if !ship.assist {
        return thrusters(ship, controls);
    }
    let bounce =
        ship.since < bounce_time((hold.0 + hold.1).length()) && touch.radar < REBOUND_HEIGHT;
    let set_down = (touch.ground || touch.wet || bounce) && controls.lift <= 0.0;
    if set_down && ship.throttle < NEUTRAL {
        return DVec3::ZERO;
    }
    let push = cruise_push(ship, controls, touch, hold, h);
    if landable {
        ship.bound(push, hold.0)
    } else {
        push
    }
}

/// Returns the push the cruise asks of the engines over `h` seconds, less the weight and the drag
/// that `hold` gives, which the assist cancels in full.
fn cruise_push(
    ship: &Ship,
    controls: &Controls,
    touch: &Contact,
    hold: (DVec3, DVec3, f64, f64, f64),
    h: f64,
) -> DVec3 {
    let up = ship.pos.normalize();
    let cruise = Cruise {
        vel: ship.vel,
        nose: ship.forward(),
        rise: up,
        up,
        throttle: ship.throttle,
        lift: controls.lift,
        boost: controls.boost,
        brake: controls.brake,
        clearance: touch.radar,
        ground: touch.normal != DVec3::ZERO,
        grip: hold.2,
        orbital: hold.3,
        air: hold.4,
    };
    cruise.push(h) * ship.share() - hold.0 - hold.1
}
