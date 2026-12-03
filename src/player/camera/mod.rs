//! The camera in a fight: the shake, the punch of the field of view and the soft lock-on, laid over
//! the camera rig of [`crate::view`], which owns the look.

mod feel;
mod lock;
mod shake;
mod tune;

#[cfg(test)]
mod tests;

pub use lock::Lock;
use shake::Shake;

use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;

use crate::combat::Hit;
use crate::render::CameraShake;
use crate::screens::{in_control, playing};
use crate::space::on_foot;
use crate::view::ViewSet;

/// Registers the camera in a fight: blows and asked shakes gathered and laid once the rig placed
/// the camera, and the lock-on read and steered between the mouse and the rig.
pub(super) fn combat(app: &mut App) {
    app.add_message::<Hit>()
        .add_message::<CameraShake>()
        .init_resource::<Shake>()
        .init_resource::<Lock>()
        .add_systems(
            Update,
            (
                feel::felt.run_if(on_message::<Hit>),
                feel::gather.run_if(on_message::<CameraShake>),
                feel::lay.run_if(feel::shaking),
            )
                .chain()
                .after(ViewSet::Rig)
                .run_if(playing),
        )
        .add_systems(
            Update,
            (
                lock::toggle.run_if(input_just_pressed(lock::LOCK)),
                lock::steer.run_if(lock::locked),
            )
                .chain()
                .after(ViewSet::Input)
                .before(ViewSet::Rig)
                .run_if(in_control.and_then(on_foot)),
        );
}
