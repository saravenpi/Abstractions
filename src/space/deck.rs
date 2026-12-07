//! Decks: hulls a body can stand on while they move. A [`Deck`] keeps how its hull moves, read
//! from the pose it is given each frame, and its collider follows that pose on the same frame,
//! so that whoever stands on it finds it where it is drawn and can be carried by it.

use avian3d::prelude::*;
use bevy::math::DVec3;
use bevy::prelude::*;

use super::{Anchor, Frame, Location, Placed, on_foot};

/// Seconds over which the motion of a hull is smoothed before its acceleration is read. The
/// poses of a remote hull come from records sent thirty times a second, so the speed between
/// two frames carries their steps: over 0.2 s they average out.
pub const SMOOTH: f64 = 0.2;

/// In `Update`: the motion of every [`Deck`] is read and its collider is moved. Whatever poses
/// a hull runs before it, and whatever stands on one runs after it.
#[derive(SystemSet, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct DeckSet;

/// How a hull moves, in the axes of the anchor frame, read from the poses it is given: a ship
/// from its [`Placed`] pose, the body of a giant from the pose of its part. A body that stands
/// on it is carried by this motion.
#[derive(Component, Debug, Default, Clone, Copy, PartialEq)]
pub struct Deck {
    /// Velocity of the origin of the hull over the last frame, in metres per second.
    pub linear: DVec3,
    /// Angular velocity of the hull over the last frame, in radians per second.
    pub angular: DVec3,
    /// Acceleration of the origin of the hull in metres per second squared, smoothed over
    /// [`SMOOTH`].
    pub accel: DVec3,
    /// Angular velocity in radians per second, smoothed over [`SMOOTH`].
    pub spin: DVec3,
    /// Velocity of the origin in metres per second, smoothed over [`SMOOTH`].
    steady: DVec3,
    /// The frame and the pose the hull was last seen at, and whether a motion was read since.
    last: Option<(Frame, Placed, bool)>,
}

impl Deck {
    /// Returns the velocity in metres per second of the point of the hull `arm` metres from its
    /// origin: the velocity of the origin plus the angular velocity cross the arm.
    pub fn velocity_at(&self, arm: DVec3) -> DVec3 {
        self.linear + self.angular.cross(arm)
    }

    /// Returns the acceleration in metres per second squared of the point of the hull `arm`
    /// metres from its origin: that of the origin plus the pull toward the axis a turn at the
    /// smoothed rate takes. The change of the turn rate itself is left out: read from poses
    /// kept within 0.005 rad, it is noise.
    pub fn acceleration_at(&self, arm: DVec3) -> DVec3 {
        self.accel + self.spin.cross(self.spin.cross(arm))
    }

    /// Returns the pose the hull was last given, in the anchor frame: where a body that stands
    /// on it is carried to. None before the first pose.
    pub fn pose(&self) -> Option<Placed> {
        self.last.map(|(_, pose, _)| pose)
    }

    /// Takes the pose `pose` the hull has in `frame`, `dt` seconds after the last one. A hull
    /// seen for the first time, or in another frame than before, is at rest: a change of frame
    /// is not a motion. A pose given no time after the last one moves the hull and reads no motion.
    pub fn advance(&mut self, frame: Frame, pose: Placed, dt: f64) {
        let Some((_, was, moved)) = self.last.filter(|(seen, ..)| *seen == frame) else {
            *self = Self {
                last: Some((frame, pose, false)),
                ..Self::default()
            };
            return;
        };
        if dt <= 0.0 {
            self.last = Some((frame, pose, moved));
            return;
        }
        let turn = pose.rot * was.rot.inverse();
        let turn = if turn.w < 0.0 { -turn } else { turn };
        self.linear = (pose.pos - was.pos) / dt;
        self.angular = turn.to_scaled_axis() / dt;
        self.last = Some((frame, pose, true));
        self.smooth(moved, dt);
    }

    /// Moves the smoothed motion toward the motion of the last frame, `dt` seconds long, and
    /// reads the acceleration from it. The first motion read is taken as it is: a hull that
    /// appears at speed did not speed up.
    fn smooth(&mut self, moved: bool, dt: f64) {
        if !moved {
            (self.steady, self.spin, self.accel) = (self.linear, self.angular, DVec3::ZERO);
            return;
        }
        let share = 1.0 - (-dt / SMOOTH).exp();
        let gain = (self.linear - self.steady) * share;
        self.accel = gain / dt;
        self.steady += gain;
        self.spin += (self.angular - self.spin) * share;
    }
}

/// Reads the motion of every deck from its pose and, while the player is on foot, moves its
/// collider to it at once: the physics would only do so at its next step, and a body that
/// stands on a hull which moved since would probe the place it left. In the ship the anchor is
/// moored to the hull again after this, so the colliders are left to the physics.
pub(crate) fn track(
    time: Res<Time>,
    (anchor, location): (Res<Anchor>, Option<Res<Location>>),
    mut decks: Query<(
        &Placed,
        &mut Deck,
        Option<&mut Position>,
        Option<&mut Rotation>,
    )>,
) {
    let dt = time.delta_secs_f64();
    let afoot = on_foot(location);
    for (placed, mut deck, position, rotation) in &mut decks {
        deck.advance(anchor.frame, *placed, dt);
        if afoot {
            seat(&anchor, *placed, (position, rotation));
        }
    }
}

/// Moves the collider of a hull to its pose `placed` in the anchor frame of `anchor` at once,
/// where the physics would only move it at its next step.
pub(crate) fn seat(
    anchor: &Anchor,
    placed: Placed,
    (position, rotation): (Option<Mut<Position>>, Option<Mut<Rotation>>),
) {
    let at = anchor.to_render(placed.pos);
    let turn = anchor.rotation_to_render(placed.rot);
    if let Some(mut position) = position.filter(|position| position.0 != at) {
        position.0 = at;
    }
    if let Some(mut rotation) = rotation.filter(|rotation| rotation.0 != turn) {
        rotation.0 = turn;
    }
}

/// Registers the tracking of the decks, which waits for an anchor and for a deck.
pub(super) fn plugin(app: &mut App) {
    let ready = resource_exists::<Anchor>;
    app.add_systems(
        Update,
        track
            .in_set(DeckSet)
            .run_if(ready)
            .run_if(any_with_component::<Deck>),
    );
}
