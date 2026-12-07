//! One step of a body on a hull: which hull is under it, whether it gets on or off it, and what
//! the soles leave of the velocity its legs ask for.

use avian3d::prelude::*;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::rule::{blown, grip, push, traction};
use super::tune::{AIR_REACH, FLUNG};
use super::{Decks, Hold, Ride};
use crate::gear::{Gear, Mode};
use crate::player::controller::Motion;
use crate::player::flight::Air;
use crate::player::ground::{Ground, RISING_SPEED, slope_velocity, walkable};

/// The body as the ride reads it on one step.
pub(in crate::player) struct Rider<'a> {
    /// The collider of the body and its pose in render space.
    pub(in crate::player) pose: (&'a Collider, &'a Transform),
    /// The rotation from the upright frame of the body to render space.
    pub(in crate::player) tilt: Quat,
    /// The ground the probe found under the body.
    pub(in crate::player) floor: Option<Ground>,
    /// The air around the body.
    pub(in crate::player) air: &'a Air,
    /// How thick the air of the planet is against the home planet, 0 without air.
    pub(in crate::player) thickness: f32,
    /// What the casts of the body leave out: itself.
    pub(in crate::player) filter: &'a SpatialQueryFilter,
}

/// What the hull under a body does to it on one step, in the upright frame of the body.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::player) struct Footing {
    /// The hull.
    deck: Entity,
    /// Velocity of the hull under the body, in metres per second.
    carried: Vec3,
    /// Acceleration the body takes against the hull where nothing holds it, in metres per
    /// second squared: the wind on it less the acceleration of the hull under it.
    push: Vec3,
    /// Largest acceleration the soles give along the deck, in metres per second squared: zero
    /// when nothing presses the body on it.
    grip: f32,
    /// The normal of the deck under the body, straight up when it is in the air over it.
    normal: Vec3,
}

impl Decks<'_, '_> {
    /// Returns the hull under `rider`: the one it stands on, or for a body that rides `ridden`
    /// and has no ground under it, that hull while it is within [`AIR_REACH`] under it.
    fn under(&self, rider: &Rider, ridden: Option<Entity>) -> Option<Entity> {
        if let Some(ground) = rider.floor {
            return ground.under.and_then(|collider| self.hull_of(collider));
        }
        let (shape, at) = rider.pose;
        let down = Dir3::new(rider.tilt * Vec3::NEG_Y).ok()?;
        let reach = ShapeCastConfig::from_max_distance(AIR_REACH);
        let (from, turn) = (at.translation, at.rotation);
        let hit = self
            .query
            .cast_shape(shape, from, turn, down, &reach, rider.filter)?;
        self.hull_of(hit.entity)
            .filter(|hull| ridden == Some(*hull))
    }

    /// Returns what the hull `deck` does to `rider` on this step.
    fn footing(&self, deck: Entity, rider: &Rider) -> Option<Footing> {
        let motion = self.hulls.get(deck).ok()?;
        let placed = motion.pose()?;
        let arm = self.anchor.to_frame(rider.pose.1.translation) - placed.pos;
        let upright =
            |frame: DVec3| rider.tilt.inverse() * (self.anchor.rotation * frame).as_vec3();
        let carried = upright(motion.velocity_at(arm));
        let air = rider.air;
        let wind = blown(air.density * rider.thickness, air.wind - carried);
        let shove = push(upright(motion.acceleration_at(arm)), wind);
        let normal = rider.floor.map_or(Vec3::Y, |ground| ground.normal);
        Some(Footing {
            deck,
            carried,
            push: shove,
            grip: grip(normal, air.gravity, shove),
            normal,
        })
    }

    /// Puts a body that rides no hull on the one of `footing` when it stands on it with its
    /// gear off: from then on its velocity is counted against the deck. The hull did not carry it
    /// at the start of this step, so this step moves it by the velocity of the hull on top of its
    /// own, see [`Ride::shed`]: a body that boards a moving hull is never left a step behind it.
    fn board(&self, ride: &mut Ride, motion: &mut Motion, (footing, rider): (&Footing, &Rider)) {
        let against = motion.velocity - footing.carried;
        let lands = walkable(rider.floor, against.y > RISING_SPEED, motion.grounded).is_some();
        let held = lands && footing.grip > 0.0;
        let hold = self.hold(footing.deck, rider.pose.1.translation, footing.carried);
        if let Some(hold) = hold.filter(|_| held) {
            ride.hold = Some(hold);
            ride.shed -= footing.carried;
            motion.velocity = against;
        }
    }

    /// Settles which hull `rider` rides on this step and returns the ground its legs stand on
    /// and what that hull does to it. A body that leaves its hull takes the velocity of the hull
    /// with it, see [`leave`]. A riding body that nothing presses on the deck has no ground.
    pub(in crate::player) fn meet(
        &self,
        ride: &mut Ride,
        (motion, gear): (&mut Motion, &mut Gear),
        rider: &Rider,
    ) -> (Option<Ground>, Option<Footing>) {
        let found = self.under(rider, ride.deck());
        let footing = found.and_then(|deck| self.footing(deck, rider));
        match footing.filter(|footing| ride.deck() == Some(footing.deck)) {
            Some(Footing { carried, .. }) => {
                ride.hold = ride.hold.map(|hold| Hold { carried, ..hold });
            }
            None => leave(ride, motion, gear),
        }
        if let (None, Some(footing), false) = (ride.hold, footing, gear.state.mode.drives()) {
            self.board(ride, motion, (&footing, rider));
        }
        let footing = footing.filter(|_| ride.hold.is_some());
        let held = footing.is_none_or(|footing| footing.grip > 0.0);
        (rider.floor.filter(|_| held), footing)
    }
}

/// Takes a body off the hull it rides: it keeps the velocity of the hull on top of its own, less
/// the way the hull already took it on this step, see [`Ride::shed`]. One
/// that leaves faster than [`FLUNG`] with its gear off is handed to the gear as a fall, which
/// keeps that speed and lets the air and the ground take it, where the legs would stop it dead.
fn leave(ride: &mut Ride, motion: &mut Motion, gear: &mut Gear) {
    let Some(hold) = ride.hold else {
        return;
    };
    ride.off(hold.carried);
    motion.velocity += hold.carried;
    if !gear.state.mode.drives() && motion.velocity.with_y(0.0).length() > FLUNG {
        gear.state.mode = Mode::Fall;
        gear.state.velocity = motion.velocity;
    }
}

/// Returns the velocity a riding body moves by on a step of `dt` seconds, against its deck: of
/// the velocity `wanted` its legs ask for, what its soles hold against the push of `footing`
/// from the velocity `was` it had; in the air, `wanted` with that push, which nothing holds.
/// A body whose gear took over on this step leaves the hull with the velocity of the hull.
pub(in crate::player) fn steer(
    ride: &mut Ride,
    footing: Option<&Footing>,
    (motion, gear): (&Motion, &mut Gear),
    (was, wanted): (Vec3, Vec3),
    dt: f32,
) -> Vec3 {
    let Some(footing) = footing.filter(|_| ride.hold.is_some() && !motion.swimming) else {
        return wanted;
    };
    if gear.state.mode.drives() {
        ride.off(footing.carried);
        gear.state.velocity += footing.carried;
        return wanted + footing.carried;
    }
    if !motion.grounded {
        return wanted + footing.push * dt;
    }
    let along = footing.push.reject_from_normalized(footing.normal);
    let free = (was + along * dt).with_y(0.0);
    let asked = wanted.with_y(0.0).normalize_or_zero() * wanted.length();
    slope_velocity(traction(free, asked, footing.grip, dt), footing.normal)
}
