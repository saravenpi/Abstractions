//! The soft lock-on: the middle mouse button picks the living animal nearest the middle of the view
//! within reach, and the view then turns toward it a little each frame on top of what the mouse
//! asks. The mouse always wins: a flick, the button again, the animal dying or going out of reach
//! lets go. The lock looks at the hips of the animal, by the height of its species, and only a
//! turn of the mouse faster than a flick breaks it, at any frame rate. Practice from
//! https://www.github.com/donanroherty/UE4_DarkSoulsCamera and
//! https://ravenwhisp.github.io/Ravenwhisp/blog/implementing-directional-target-selection-for-player-combat
//! (both read in search results only): score by how near the aim, then by distance; break on a
//! flick or with no target left.

use bevy::prelude::*;

use super::tune::{LOCK_BREAK, LOCK_CONE, LOCK_FLICK, LOCK_HEIGHT, LOCK_RANGE, LOCK_RATE};
use crate::fauna::{Beast, Dead};
use crate::view::{CameraPose, Look, Target};
use crate::world::Terrain;

/// The button that locks on and lets go.
pub const LOCK: MouseButton = MouseButton::Middle;

/// The animal the view is locked on to, if any.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Lock(pub Option<Entity>);

/// Returns the animal to lock on to among `seen`, each an entity and where it is, from a camera at
/// `eye` looking along `ahead`: the one nearest the middle of the view inside [`LOCK_CONE`] and
/// [`LOCK_RANGE`], the nearer one between two as near the middle.
pub fn pick(eye: Vec3, ahead: Vec3, seen: impl Iterator<Item = (Entity, Vec3)>) -> Option<Entity> {
    let score = |at: Vec3| {
        let to = at - eye;
        let cos = to.normalize_or_zero().dot(ahead);
        (to.length() <= LOCK_RANGE && cos >= LOCK_CONE)
            .then_some(cos - to.length() / (10.0 * LOCK_RANGE))
    };
    seen.filter_map(|(entity, at)| score(at).map(|s| (entity, s)))
        .max_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(entity, _)| entity)
}

/// Returns the turn left and up, in radians, that closes `share` of the angle between where a camera
/// turned `rotation` looks and the direction `to`.
pub fn toward(rotation: Quat, to: Vec3, share: f32) -> Vec2 {
    let local = rotation.inverse() * to;
    let yaw = (-local.x).atan2(-local.z);
    let pitch = local.y.atan2(Vec2::new(local.x, local.z).length());
    Vec2::new(yaw, pitch) * share
}

/// Returns the height above its root at which the lock looks at `beast` on the planet of `terrain`:
/// the hips of its species, at least [`LOCK_HEIGHT`].
pub fn height(terrain: Option<&Terrain>, beast: &Beast) -> f32 {
    let life = terrain.and_then(|t| t.globe().life());
    let species = life.and_then(|life| life.species.get(usize::from(beast.index)));
    species.map_or(LOCK_HEIGHT, |s| s.body.height.max(LOCK_HEIGHT))
}

/// Returns true when the mouse asked the turn `look` over `dt` seconds faster than [`LOCK_FLICK`].
pub fn flicked(look: &Look, dt: f32) -> bool {
    Vec2::new(look.yaw_delta, look.pitch_delta).length() > LOCK_FLICK * dt
}

/// Run condition: the view is locked on to an animal.
pub fn locked(lock: Res<Lock>) -> bool {
    lock.0.is_some()
}

/// The living animals, where they are and what they are.
type Animals<'w, 's> =
    Query<'w, 's, (Entity, &'static GlobalTransform, &'static Beast), Without<Dead>>;

/// Locks on to the animal nearest the middle of the view when the button goes down, or lets go of
/// the one locked.
pub fn toggle(
    (pose, target): (Res<CameraPose>, Res<Target>),
    (animals, terrain): (Animals, Option<Res<Terrain>>),
    mut lock: ResMut<Lock>,
) {
    let up = |beast: &Beast| target.up * height(terrain.as_deref(), beast);
    let seen = animals
        .iter()
        .map(|(entity, at, beast)| (entity, at.translation() + up(beast)));
    lock.0 = match lock.0 {
        Some(_) => None,
        None => pick(pose.position, pose.rotation * Vec3::NEG_Z, seen),
    };
}

/// Turns the view toward the locked animal on top of what the mouse asks, and lets go of it once it
/// died, went out of reach or the mouse flicked away.
pub fn steer(
    (time, pose, target): (Res<Time>, Res<CameraPose>, Res<Target>),
    (animals, terrain): (Animals, Option<Res<Terrain>>),
    (mut lock, mut look): (ResMut<Lock>, ResMut<Look>),
) {
    let Some(locked) = lock.0 else { return };
    let at = animals
        .get(locked)
        .ok()
        .map(|(_, at, beast)| at.translation() + target.up * height(terrain.as_deref(), beast));
    let away = flicked(&look, time.delta_secs());
    let Some(at) = at.filter(|at| at.distance(pose.position) <= LOCK_BREAK && !away) else {
        lock.0 = None;
        return;
    };
    let share = 1.0 - (-LOCK_RATE * time.delta_secs()).exp();
    let turn = toward(pose.rotation, at - pose.position, share);
    look.yaw_delta += turn.x;
    look.pitch_delta += turn.y;
}
