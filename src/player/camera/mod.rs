//! Cursor grabbing, and the camera in a fight: the shake, the punch of the field of view and the
//! soft lock-on, laid over the camera rig of [`crate::view`], which owns the look.

mod feel;
mod lock;
mod shake;
mod tune;

#[cfg(test)]
mod tests;

use lock::Lock;
use shake::Shake;

use bevy::input::common_conditions::input_just_pressed;
use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use crate::combat::Hit;
use crate::computer::Computer;
use crate::render::CameraShake;
use crate::screens::{in_control, playing};
use crate::space::on_foot;
use crate::view::ViewSet;

/// Locks and hides the cursor, or releases and shows it.
fn set_cursor(cursor: &mut CursorOptions, grabbed: bool) {
    let mode = if grabbed {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
    if cursor.grab_mode != mode || cursor.visible == grabbed {
        cursor.grab_mode = mode;
        cursor.visible = !grabbed;
    }
}

/// Grabs the cursor while playing, unless a screen that needs the pointer is open.
fn grab_cursor(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    set_cursor(&mut cursor, true);
}

/// Releases the cursor everywhere else, and while a screen that needs the pointer is open: the
/// board computer, the field guide, the pack or a chest.
fn release_cursor(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    set_cursor(&mut cursor, false);
}

/// Registers the cursor systems.
pub(super) fn plugin(app: &mut App) {
    let pointing = in_state(Computer::Open)
        .or_else(crate::fauna::guide::shown)
        .or_else(crate::craft::ui::shown)
        .or_else(crate::craft::chest::shown);
    app.add_systems(
        Update,
        (
            grab_cursor.run_if(playing.and_then(not(pointing.clone()))),
            release_cursor.run_if(not(playing).or_else(pointing)),
        ),
    );
}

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
