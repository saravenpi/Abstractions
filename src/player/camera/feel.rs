//! The camera in a fight: every blow the robot of this machine deals or takes shakes its camera by
//! weight and a heavy one narrows the view for a moment, every shake asked through
//! [`CameraShake`] adds to it, and the "Screen shake" setting scales all of it. The shake is laid
//! on the game camera once the rig placed it, and taken off again before the next frame.

use bevy::prelude::*;

use super::shake::Shake;
use super::tune::{PUNCH, SHAKE_SECONDS, STRUCK, TRAUMA};
use crate::avatar::Avatar;
use crate::combat::{Hit, Weight};
use crate::player::Player;
use crate::render::{CameraShake, GameCamera};
use crate::settings::{Persistent, Settings};

/// Returns the shake a blow of `weight` gives the camera of the robot that dealt it, or that took
/// it when `struck`, and the narrowing of the view it punches, if any.
pub fn of_blow(weight: &Weight, struck: bool) -> (CameraShake, Option<f32>) {
    let (at, punch) = match weight {
        Weight::Light => (0, None),
        Weight::Heavy => (1, Some(PUNCH[0])),
        Weight::Crushing => (2, Some(PUNCH[1])),
    };
    let gain = if struck { STRUCK } else { 1.0 };
    let shake = CameraShake {
        amount: TRAUMA[at] * gain,
        seconds: SHAKE_SECONDS[at],
    };
    (shake, punch)
}

/// Shakes the camera for every blow the robot of this machine dealt or took: the player itself, or
/// a body that hangs from it.
pub fn felt(
    mut hits: MessageReader<Hit>,
    players: Query<(), With<Player>>,
    bodies: Query<&ChildOf, With<Avatar>>,
    (mut shakes, mut shake): (MessageWriter<CameraShake>, ResMut<Shake>),
) {
    let ours = |entity: Entity| {
        players.contains(entity)
            || bodies
                .get(entity)
                .is_ok_and(|of| players.contains(of.parent()))
    };
    for hit in hits.read() {
        let struck = ours(hit.on);
        if !struck && !ours(hit.by) {
            continue;
        }
        let (asked, punch) = of_blow(&hit.weight, struck);
        shakes.write(asked);
        if let Some(radians) = punch {
            shake.punch(radians);
        }
    }
}

/// Adds every shake asked to the shake of the camera.
pub fn gather(mut asked: MessageReader<CameraShake>, mut shake: ResMut<Shake>) {
    for one in asked.read() {
        shake.add(*one);
    }
}

/// Run condition: the camera has a shake or a punch to lay, or one to take off.
pub fn shaking(shake: Res<Shake>) -> bool {
    shake.active()
}

/// Runs the shake on and lays it on the game camera, scaled by the "Screen shake" setting, over
/// what the rig left there; once it has died down the camera is left as the rig placed it.
pub fn lay(
    (time, settings): (Res<Time>, Res<Persistent<Settings>>),
    mut shake: ResMut<Shake>,
    camera: Option<Single<(&mut Transform, &mut Projection), With<GameCamera>>>,
) {
    shake.step(time.delta_secs());
    let Some(camera) = camera else {
        return;
    };
    let (mut transform, mut projection) = camera.into_inner();
    let Projection::Perspective(perspective) = &mut *projection else {
        return;
    };
    let factor = settings.gameplay.shake.factor();
    let (rotation, fov) = shake.base(transform.rotation, perspective.fov);
    let (turn, widen) = (shake.turn(factor), shake.widen(factor));
    transform.rotation = rotation * turn;
    perspective.fov = fov + widen;
    let calm = shake.trauma <= 0.0 && shake.punch_left <= 0.0;
    shake.lens = (!calm).then_some((transform.rotation, perspective.fov, turn, widen));
}
