//! Kinematic character controller built on avian's move and slide.
//!
//! The movement rules run in the upright frame of the body, where +Y is the local up. The
//! flight gear takes the body over in the air; walking and swimming are the rules of `walk`.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::asks::{Intents, ask, gather};
use super::climb::{Reach, ease};
use super::env::Env;
use super::flight::settle;
use super::ground::snap;
use super::intent::Intent;
use super::keys::send;
use super::lead::lead;
pub use super::motion::Motion;
use super::ride::{Ride, Rider, steer};
use super::spread::{Spread, tell};
use super::upright::{facing, tilt};
use super::walk::{Step, velocity};
use super::{Player, PlayerSet};
use crate::gear::Gear;
use crate::screens::playing;
use crate::sim::IntentOf;
use crate::space::{DeckSet, on_foot, up};
use crate::view::ViewSet;

/// The parts of a player body the controller moves.
type Body = (
    Entity,
    &'static mut Transform,
    &'static mut Motion,
    &'static Collider,
    &'static mut Gear,
    &'static Intents,
    &'static mut Ride,
);

/// Moves every player body by the intents of its player, and tells when its wings change.
pub(super) fn drive(
    env: Env,
    mut players: Query<Body, With<Player>>,
    mut spread: Option<ResMut<Messages<Spread>>>,
) {
    for body in &mut players {
        let (entity, was) = (body.0, body.2.wings);
        let now = step_body(&env, body);
        tell(spread.as_deref_mut(), entity, (was, now));
    }
}

/// Returns the velocity a body asks for on this step, in its upright frame and, while it rides
/// a hull, against its deck, and the part of it the hull already moved it by: it gets on or off
/// the hull under it, its gear and its legs give a velocity on the ground that leaves it, and
/// its soles hold what they can of that.
fn ridden(
    env: &Env,
    (motion, gear, ride): (&mut Motion, &mut Gear, &mut Ride),
    rider: &Rider,
    (intent, step): (&Intent, &Step),
) -> (Vec3, Vec3) {
    let (floor, footing) = env.decks.meet(ride, (&mut *motion, &mut *gear), rider);
    let was = motion.velocity;
    let asked = velocity((&mut *motion, &mut *gear), intent, floor, rider.air, step);
    let riding = (&*motion, gear);
    let held = steer(ride, footing.as_ref(), riding, (was, asked), step.dt);
    (held, ride.shed())
}

/// Runs one step of intents, ground detection, flight gear and collision-aware movement,
/// climbing low steps when steep contact blocks footed motion. A body that rides a hull is
/// first moved with it, and its velocity is then the one against the deck, see [`super::ride`].
fn step_body(
    env: &Env,
    (entity, mut transform, mut motion, collider, mut gear, asks, mut ride): (
        Entity,
        Mut<Transform>,
        Mut<Motion>,
        &Collider,
        Mut<Gear>,
        &Intents,
        Mut<Ride>,
    ),
) -> bool {
    env.decks.carry(&mut ride, (&mut *transform, &mut *motion));
    let step = env.step(transform.translation, asks);
    let to_render = tilt(up(&env.anchor, transform.translation));
    let up_dir = to_render * Vec3::Y;
    let intent = ask(&mut motion, asks, &step);
    let filter = SpatialQueryFilter::from_excluded_entities([entity]);
    let floor = env.ground((collider, &transform), to_render, &filter);
    let down = (transform.translation, to_render * Vec3::NEG_Y);
    let air = env.air(down, motion.grounded, &filter, &step);
    let rider = Rider {
        pose: (collider, &*transform),
        tilt: to_render,
        floor,
        air: &air,
        thickness: step.air,
        filter: &filter,
    };
    let body = (&mut *motion, &mut *gear, &mut *ride);
    let (wanted, shed) = ridden(env, body, &rider, (&intent, &step));
    let wished = to_render * (wanted - shed);
    let on_foot = (!gear.state.mode.drives()).then_some(motion.grounded);
    let (out, steep) = env.moved((collider, &transform), (wished, step.dt), on_foot, &filter);
    let footed = motion.grounded && !motion.swimming && on_foot.is_some();
    let stepped = (steep && footed)
        .then(|| Reach::of(&env.query, (collider, &transform), &filter, to_render))
        .and_then(|reach| reach.climb((transform.translation, out.position), wished * step.dt));
    let step_lag = stepped.map_or(Vec3::ZERO, |to| to_render.inverse() * (to - out.position));
    let at = stepped
        .or_else(|| {
            footed.then(|| {
                let pose = (collider, out.position, transform.rotation);
                snap(&env.query, pose, to_render, &filter).or_else(|| {
                    env.bare((collider, transform.rotation))
                        .snap(out.position, up_dir)
                })
            })?
        })
        .unwrap_or(out.position);
    motion.lag = ease(motion.lag, step.dt) + step_lag;
    let moved = stepped.map_or(to_render.inverse() * out.projected_velocity + shed, |_| {
        wanted
    });
    motion.velocity = match (gear.state.mode.drives(), motion.grounded) {
        (true, _) => settle(&mut gear, moved),
        (false, true) => moved.with_y(0.0),
        (false, false) => moved.with_y(moved.y.min(wanted.y.max(0.0))),
    };
    let toward = lead(&motion, &gear, &intent, &step.view);
    let body = &mut *motion;
    body.yaw = body.turn.step(body.yaw, toward, step.dt);
    env.decks.keep(&mut ride, at);
    transform.translation = at;
    transform.rotation = facing(up(&env.anchor, at), motion.yaw);
    motion.wings
}

/// Registers the controller: the local intents are sent after the mouse is read, then every
/// body takes in its intents and moves, before the camera rig runs. The intents are sent and
/// gathered on every frame, so the step before the body takes over is never stale. The bodies
/// move after the hulls of the frame are where they are drawn, so one that rides a hull is
/// drawn on it and not a frame behind it.
pub(super) fn plugin(app: &mut App) {
    let sets = (PlayerSet::Intend, PlayerSet::Move).chain().after(DeckSet);
    let movement = (gather, drive.run_if(playing.and_then(on_foot))).chain();
    app.add_message::<IntentOf>()
        .add_message::<Spread>()
        .configure_sets(Update, sets.after(ViewSet::Input).before(ViewSet::Rig))
        .add_systems(Update, send.in_set(PlayerSet::Intend))
        .add_systems(Update, movement.in_set(PlayerSet::Move));
}
