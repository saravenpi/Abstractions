//! Taking by walking over, as in Minecraft: a thing on the ground within [`MAGNET`] metres of the
//! robot flies into it over [`PULL`] seconds and goes into the pack through [`Ground::reach`], so
//! in a session the server grants it once. A thing is taken only once it is ready, a few seconds
//! after it was put down, so a drop is not taken straight back. A pack without the room leaves it
//! where it lies and the banner says why, once until the robot walks away from it.

use bevy::prelude::*;

use super::hand::wanted;
use super::show::Lies;
use super::take::slot_room;
use super::tune::{MAGNET, PULL};
use super::{Ground, Note, Shed};
use crate::craft::pack::{Burden, Pack};
use crate::player::Player;
use crate::space::Clock;

/// A thing of the ground on its way into the robot: the seconds of the flight left.
#[derive(Component, Debug, Clone, Copy, PartialEq)]
pub struct Pull(pub f32);

/// What the magnet changes: the ground, the pack, and where what the pack cannot hold goes.
type Takes<'w> = (ResMut<'w, Ground>, ResMut<'w, Pack>, ResMut<'w, Shed>);

/// The things of the ground drawn in the world, with their flight when one is drawn in.
type Drawn<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Lies,
        &'static mut Transform,
        Option<&'static mut Pull>,
    ),
    Without<Player>,
>;

/// Returns the kilograms the pack takes of the thing `id`: the room of its slots, and of its
/// mass when the pack has a `burden`.
fn room(ground: &Ground, pack: &Pack, (burden, id): (Option<&Burden>, u64)) -> f32 {
    let mass = burden.map_or(f32::MAX, Burden::room);
    slot_room(ground, pack, id).min(mass)
}

/// Returns whether the thing `lies` is ready to be drawn in at universe time `now`, within
/// [`MAGNET`] metres of the robot at `robot` from `at`; or the line why the pack does not take it.
pub fn drawn_in(
    (ground, pack, burden): (&Ground, &Pack, Option<&Burden>),
    (lies, now): (&Lies, f64),
    (robot, at): (Vec3, Vec3),
) -> Option<Result<(), String>> {
    let lying = ground.pile.get(lies.id)?;
    if robot.distance(at) > MAGNET || !lying.ready(now) {
        return None;
    }
    let room = room(ground, pack, (burden, lies.id));
    Some(wanted(lying, room, lies.name).map(|_| ()))
}

/// Flies the thing at `shown` a step of `dt` seconds of its `pull` toward `robot`, and returns
/// true once it arrives.
fn fly(shown: &mut Transform, pull: &mut Pull, (robot, dt): (Vec3, f32)) -> bool {
    let share = (dt / pull.0.max(f32::EPSILON)).min(1.0);
    shown.translation = shown.translation.lerp(robot, share);
    pull.0 -= dt;
    pull.0 <= 0.0
}

/// Returns whether to draw in the thing `id` that `found` says of, and the line to say of it:
/// a refusal is said once, until the thing leaves the magnet, and `told` keeps those said.
fn heed(told: &mut Vec<u64>, id: u64, found: Option<Result<(), String>>) -> (bool, Option<String>) {
    match found {
        Some(Ok(())) => (true, None),
        Some(Err(_)) if told.contains(&id) => (false, None),
        Some(Err(line)) => {
            told.push(id);
            (false, Some(line))
        }
        None => {
            told.retain(|said| *said != id);
            (false, None)
        }
    }
}

/// Takes the thing `lies` that flew in into the pack, and returns the line why not, if any.
fn arrive(
    lies: &Lies,
    (ground, pack, shed): (&mut Ground, &mut Pack, &mut Shed),
    burden: Option<&Burden>,
) -> Option<String> {
    let room = room(ground, pack, (burden, lies.id));
    ground.reach(lies.id, room, (pack, shed)).err()
}

/// Draws in the things ready to take near the robot, and takes each one as it arrives.
pub(super) fn magnet(
    mut commands: Commands,
    (robot, mut drawn): (Query<&Transform, With<Player>>, Drawn),
    (time, clock, burden): (Res<Time>, Option<Res<Clock>>, Option<Res<Burden>>),
    (mut ground, mut pack, mut shed): Takes,
    (mut notes, mut told): (MessageWriter<Note>, Local<Vec<u64>>),
) {
    let (Ok(body), Some(clock)) = (robot.single(), clock) else {
        return;
    };
    let (robot, now, dt) = (body.translation, clock.seconds, time.delta_secs());
    for (entity, lies, mut shown, pull) in &mut drawn {
        let line = match pull {
            Some(mut pull) => {
                if !fly(&mut shown, &mut pull, (robot, dt)) {
                    continue;
                }
                commands.entity(entity).despawn();
                let into = (&mut *ground, &mut *pack, &mut *shed);
                arrive(lies, into, burden.as_deref())
            }
            None => {
                let state = (&*ground, &*pack, burden.as_deref());
                let found = drawn_in(state, (lies, now), (robot, shown.translation));
                let (draw, line) = heed(&mut told, lies.id, found);
                if draw {
                    commands.entity(entity).insert(Pull(PULL));
                }
                line
            }
        };
        notes.write_batch(line.map(Note));
    }
}
