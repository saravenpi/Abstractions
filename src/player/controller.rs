//! Kinematic character controller built on avian's move and slide.
//!
//! The movement rules run in the upright frame of the body, where +Y is the local up. The
//! flight gear takes the body over in the air; walking and swimming are the rules of `walk`.

use avian3d::prelude::*;
use bevy::prelude::*;

use super::asks::{Intents, ask, gather};
use super::climb::ease;
use super::env::{Env, Moved};
use super::finish::{placed, plane, snapping};
use super::flight::{Air, settle};
use super::ground::Ground;
use super::intent::Intent;
use super::keys::send;
use super::lead::lead;
use super::lost::Stranded;
pub use super::motion::Motion;
use super::ride::{Ride, Rider, steer};
use super::spread::{Spread, tell};
use super::upright::{facing, tilt};
use super::walk::{Step, velocity};
use super::{Player, PlayerSet};
use crate::gear::Gear;
use crate::screens::{in_control, playing};
use crate::sim::IntentOf;
use crate::space::{DeckSet, footing, on_foot, up};
use crate::view::ViewSet;

/// Metres move and slide keeps between the body and what it meets: thicker than avian's default,
/// so the capsule rides over the seam between two ground colliders instead of catching on the
/// edge of the next one.
const SLIDE_SKIN: f32 = 0.02;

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

/// One player body as the query hands it to the controller.
type Moving<'a> = (
    Entity,
    Mut<'a, Transform>,
    Mut<'a, Motion>,
    &'a Collider,
    Mut<'a, Gear>,
    &'a Intents,
    Mut<'a, Ride>,
);

/// Moves every player body by the intents of its player, and tells when its wings change. The
/// move and slide settings are kept from frame to frame, so the ground plane they carry never
/// allocates once warm.
pub(super) fn drive(
    env: Env,
    mut players: Query<Body, (With<Player>, Without<Stranded>)>,
    mut spread: Option<ResMut<Messages<Spread>>>,
    mut config: Local<MoveAndSlideConfig>,
) {
    config.skin_width = SLIDE_SKIN;
    for body in &mut players {
        let (entity, was) = (body.0, body.2.wings);
        let now = step_body(&env, &mut config, body);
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

/// Returns the velocity a body that moved at `moved` and asked for `wanted`, in its upright
/// frame, keeps for the next step. On the ground it keeps its full speed laid flat, so the next
/// step starts from the speed it walked at along the slope, whatever the frame rate; in the air
/// it never keeps more climb than it asked for.
fn kept(motion: &Motion, gear: &mut Gear, (moved, wanted): (Vec3, Vec3)) -> Vec3 {
    match (gear.state.mode.drives(), motion.grounded) {
        (true, _) => settle(gear, moved),
        (false, true) => moved.with_y(0.0).normalize_or_zero() * moved.length(),
        (false, false) => moved.with_y(moved.y.min(wanted.y.max(0.0))),
    }
}

/// Keeps what the move `moved` left the body of `motion`, whose upright frame `tilt` turns into
/// render space: the crease of two steep faces it rests in, off the ground and on foot, and the
/// velocity it goes on with: `wanted` when it `stepped` up a step, else what the move left of it
/// with the part `shed` to the hull added back, see [`kept`].
fn keep(
    motion: &mut Motion,
    gear: &mut Gear,
    (moved, tilt): (&Moved, Quat),
    (wanted, shed, stepped): (Vec3, Vec3, bool),
) {
    let on_foot = !gear.state.mode.drives();
    let crease = moved.crease.filter(|_| !motion.grounded && on_foot);
    motion.feet.crease = crease.map(|n| tilt.inverse() * n).or(motion.feet.crease);
    let going = match stepped {
        true => wanted,
        false => tilt.inverse() * moved.out.projected_velocity + shed,
    };
    motion.velocity = kept(motion, gear, (going, wanted));
}

/// What a body senses on one step before it moves.
struct Sensed {
    /// The step of the frame, with its timing and its view.
    step: Step,
    /// The rotation from the upright frame of the body to render space.
    tilt: Quat,
    /// The filter that leaves the body itself out of its own probes.
    filter: SpatialQueryFilter,
    /// How far the ground probes reach.
    reach: f32,
    /// Whether the body stood on the ground before this step.
    was: bool,
    /// The ground the probe found under the body.
    floor: Option<Ground>,
    /// The air around the body.
    air: Air,
    /// The intent the body acts on this step.
    intent: Intent,
}

/// Senses what a body needs to move on this step: the frame, the ground and the air around it.
fn sense(
    env: &Env,
    (entity, collider, asks): (Entity, &Collider, &Intents),
    (transform, motion): (&Transform, &mut Motion),
) -> Sensed {
    let step = env.step(transform.translation, asks);
    let to_render = tilt(up(&env.anchor, transform.translation));
    let filter = SpatialQueryFilter::from_excluded_entities([entity]);
    let (was, speed) = (motion.grounded, motion.velocity.with_y(0.0).length());
    let reach = footing::reach(speed, step.dt);
    let floor = env.ground((collider, transform), to_render, &filter, reach);
    let down = (transform.translation, to_render * Vec3::NEG_Y);
    let air = env.air(down, motion.grounded, &filter, &step);
    let intent = ask(motion, asks, (&step, air.clearance));
    Sensed {
        step,
        tilt: to_render,
        filter,
        reach,
        was,
        floor,
        air,
        intent,
    }
}

/// Moves a body, keeps what the move left of it, and returns the place it stands at.
fn advance(
    env: &Env,
    config: &mut MoveAndSlideConfig,
    rider: &Rider,
    (collider, transform, motion, gear): (&Collider, &Transform, &mut Motion, &mut Gear),
    (sensed, wanted, shed): (&Sensed, Vec3, Vec3),
) -> Vec3 {
    let wished = sensed.tilt * (wanted - shed);
    let on_foot = (!gear.state.mode.drives()).then_some(motion.grounded);
    plane(config, motion, (sensed.tilt, on_foot.is_some()));
    let moved = env.moved(
        (collider, transform),
        (wished, sensed.step.dt),
        on_foot,
        (&sensed.filter, config),
    );
    let snapped = snapping(
        motion,
        (sensed.was, on_foot.is_some()),
        (sensed.reach, &sensed.step),
    );
    let (at, stepped, jump) = placed(env, rider, &moved, (wished * sensed.step.dt, snapped));
    motion.lag = ease(motion.lag, sensed.step.dt) + jump;
    keep(motion, gear, (&moved, sensed.tilt), (wanted, shed, stepped));
    at
}

/// Runs one step of intents, ground detection, flight gear and collision-aware movement,
/// climbing low steps when steep contact blocks footed motion. A body that rides a hull is
/// first moved with it, and its velocity is then the one against the deck, see [`super::ride`].
fn step_body(
    env: &Env,
    config: &mut MoveAndSlideConfig,
    (entity, mut transform, mut motion, collider, mut gear, asks, mut ride): Moving<'_>,
) -> bool {
    env.decks.carry(&mut ride, (&mut *transform, &mut *motion));
    let sensed = sense(env, (entity, collider, asks), (&*transform, &mut *motion));
    let rider = Rider {
        pose: (collider, &*transform),
        tilt: sensed.tilt,
        floor: sensed.floor,
        air: &sensed.air,
        thickness: sensed.step.air,
        filter: &sensed.filter,
    };
    let body = (&mut *motion, &mut *gear, &mut *ride);
    let (wanted, shed) = ridden(env, body, &rider, (&sensed.intent, &sensed.step));
    let at = advance(
        env,
        config,
        &rider,
        (collider, &*transform, &mut *motion, &mut *gear),
        (&sensed, wanted, shed),
    );
    let toward = lead(&motion, &gear, &sensed.intent, &sensed.step.view);
    let body = &mut *motion;
    body.yaw = body.turn.step(body.yaw, toward, sensed.step.dt);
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
    let moving = playing.and_then(on_foot);
    let movement = (gather, (drive, super::crouch::fit).chain().run_if(moving)).chain();
    app.add_message::<IntentOf>()
        .add_message::<Spread>()
        .configure_sets(Update, sets.after(ViewSet::Input).before(ViewSet::Rig))
        .add_systems(Update, in_control.pipe(send).in_set(PlayerSet::Intend))
        .add_systems(Update, movement.in_set(PlayerSet::Move));
}
