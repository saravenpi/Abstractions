//! The companions of the other players: the shared companion look with no brain, placed and
//! posed from the records. The companion code measures how it moves, leans and bobs it, moves
//! its hands and lays its trail from that motion and the pose. Its face shows the expression
//! and the gaze of the records, with blinks and changes of its own. While its robot sits in a
//! hull drawn here it rides in that cockpit, hung from the seat of its robot, as the companion
//! of this machine rides beside its own seat; seated in a hull not drawn here, it is hidden.

use abstractions_net::jitter::View;
use abstractions_net::wire::CompanionBody;
use bevy::prelude::*;

use super::{Eye, Sight, drop_puppet, seen, shown, visible};
use crate::avatar::{Avatar, Mode};
use crate::companion::tune::{SEAT, SEAT_SCALE};
use crate::companion::{self, Face, Float, Frame, Look, Pose, Stock};
use crate::net::state::Remote;
use crate::net::state::robot::mode;
use crate::net::state::track::{Remotes, Track};
use crate::space::{Placed, Rebased};

/// The companion puppets.
type Bots<'w, 's> = Query<
    'w,
    's,
    (
        Option<&'static mut Placed>,
        Option<&'static ChildOf>,
        &'static mut Visibility,
        &'static mut Float,
        &'static mut Face,
        &'static mut Look,
    ),
    (With<Remote>, With<companion::Companion>),
>;

/// The seats the robot puppets hang from: the parent of a seated robot.
pub(super) type Hung<'w, 's> = Query<'w, 's, &'static ChildOf, (With<Avatar>, With<Remote>)>;

/// What spawning a companion puppet needs.
type Spawner<'w, 's> = (Commands<'w, 's>, Stock<'w>, Res<'w, Time>);

/// Spawns the puppet of a companion at `placed` and returns it. It is placed from its pose,
/// not carried by the rebase.
fn spawn((commands, stock, _): &mut Spawner, eye: &Eye, placed: Placed) -> Entity {
    let (at, _) = seen(eye, &placed);
    let root = companion::look(commands, stock, at);
    let face = (Face::new(root.to_bits()), Look::default());
    commands.entity(root).remove::<Rebased>().insert((
        Name::new("Remote companion"),
        Remote,
        placed,
        face,
    ));
    root
}

/// Returns the pose between the two records of `view`.
pub(super) fn posed(view: &View<CompanionBody>) -> Pose {
    let (a, b, t) = (&view.older, &view.newer, view.blend);
    Pose {
        lift: a.lift.lerp(b.lift, t),
        yaw: a.yaw.lerp(b.yaw, t),
        pitch: a.pitch.lerp(b.pitch, t),
        roll: a.roll.lerp(b.roll, t),
        spread: a.spread.lerp(b.spread, t),
        wave: a.wave.lerp(b.wave, t),
    }
}

/// Returns the pose of a companion that rides in the seat it hangs from: beside the seat, at
/// its cockpit size, as [`companion::tune::SEAT`] places the companion of this machine.
pub(super) fn aboard() -> Transform {
    Transform::from_translation(Vec3::from_array(SEAT)).with_scale(Vec3::splat(SEAT_SCALE))
}

/// Hangs the companion `entity`, which hangs from `parent`, from `seat`, or stands it at
/// `placed` again when no seat holds it. Its pose is no longer placed while it hangs.
pub(super) fn ride(
    commands: &mut Commands,
    entity: Entity,
    (parent, seat): (Option<Entity>, Option<Entity>),
    placed: Placed,
) {
    match seat {
        Some(seat) if parent != Some(seat) => {
            commands
                .entity(entity)
                .remove::<Placed>()
                .insert((ChildOf(seat), aboard()));
        }
        None if parent.is_some() => {
            let free = (placed, Transform::IDENTITY);
            commands.entity(entity).remove::<ChildOf>().insert(free);
        }
        _ => {}
    }
}

/// Draws one companion of `track`, riding in `seat` when its robot hangs from one, hidden while
/// its player sits in a ship not drawn here when `seated`.
fn draw(
    (spawner, bots): (&mut Spawner, &mut Bots),
    sight: &mut Sight,
    eye: &Eye,
    track: &mut Track<CompanionBody>,
    (seated, seat): (bool, Option<Entity>),
) {
    let Some((view, placed)) = sight.locate(track, eye) else {
        return;
    };
    let Some(entity) = track.puppet else {
        track.puppet = Some(spawn(spawner, eye, placed));
        return;
    };
    let Ok((at, parent, mut shown, mut float, mut face, mut look)) = bots.get_mut(entity) else {
        track.puppet = None;
        return;
    };
    match (at, seat) {
        (Some(mut at), None) => *at = placed,
        _ => ride(
            &mut spawner.0,
            entity,
            (parent.map(ChildOf::parent), seat),
            placed,
        ),
    }
    float.seated = seat.is_some();
    float.pose = posed(&view);
    let wire = Frame::unpack(view.newer.expr, view.newer.face);
    face.advance(wire.expr, spawner.2.delta_secs());
    look.set_if_neq(Look(wire.gaze));
    let (_, far) = seen(eye, &placed);
    shown.set_if_neq(visible(far, seated && seat.is_none()));
}

/// Returns whether the robot of `track` sits in a ship, and the seat its puppet hangs from in
/// a hull drawn here, if any.
pub(super) fn seated(
    track: Option<&Track<abstractions_net::wire::RobotBody>>,
    hung: &Hung,
) -> (bool, Option<Entity>) {
    let Some(track) = track.filter(|track| mode(track.latest.mode) == Mode::Seated) else {
        return (false, None);
    };
    let seat = track.puppet.and_then(|robot| hung.get(robot).ok());
    (true, seat.map(ChildOf::parent))
}

/// Draws the companion of every other player at the body this player is at, and takes away
/// the puppets of the others.
pub fn companions(
    mut spawner: Spawner,
    mut sight: Sight,
    mut remotes: ResMut<Remotes>,
    (mut bots, hung): (Bots, Hung),
) {
    let Some(eye) = sight.eye() else {
        return;
    };
    let Remotes {
        robots, companions, ..
    } = &mut *remotes;
    for (player, track) in companions.iter_mut() {
        if !shown(track.frame, eye.body) {
            drop_puppet(&mut spawner.0, track);
            continue;
        }
        let sitting = seated(robots.get(player), &hung);
        draw((&mut spawner, &mut bots), &mut sight, &eye, track, sitting);
    }
}
