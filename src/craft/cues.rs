//! Small confirmations by ear, each an interface cue that already exists: a soft tick when the
//! pack gains something while the robot is played, the confirm sound when a workbench, a chest or
//! a torch is put down, and a dry click when the trigger is pulled on an empty gun. A bow has no
//! trigger and stays silent.

use bevy::prelude::*;

use super::Pack;
use super::chest::PropPlaced;
use super::gun::{Ammo, GunState};
use super::pack::tune::CRUMB;
use crate::audio::AudioCue;
use crate::screens::in_control;

/// Seconds between two ticks of the pack: the magnet draws many heaps in at once.
const TICK_EVERY: f32 = 0.1;

/// Seconds between two dry clicks of an empty gun.
const CLICK_EVERY: f32 = 0.25;

/// Returns true when a cue last played at `last` seconds may play again at `now`, `every` seconds
/// apart, and notes `now` as its last play when it does.
pub fn due(last: &mut f32, now: f32, every: f32) -> bool {
    let due = now - *last >= every;
    if due {
        *last = now;
    }
    due
}

/// Returns true when a pack that weighed `had` kilograms the last time it changed gained something
/// to weigh `mass` now. A pack seen for the first time gained nothing.
pub fn gained(had: Option<f32>, mass: f32) -> bool {
    had.is_some_and(|had| mass > had + CRUMB)
}

/// Returns true when pulling the trigger gives a dry click: a gun is held with `loaded` rounds,
/// none of them, and it is not `busy`, the seconds left of a reload or of the gap after a shot,
/// so the pull that fires the last round does not click too.
pub fn dry(loaded: Option<u8>, busy: f32) -> bool {
    loaded == Some(0) && busy <= 0.0
}

/// Ticks softly when the pack gains mass while the player controls the robot, `control`: a thing
/// picked up, drawn in by the magnet or cut from a carcass. At most one tick each [`TICK_EVERY`].
fn tick(
    In(control): In<bool>,
    (pack, time): (Res<Pack>, Res<Time>),
    (mut had, mut last): (Local<Option<f32>>, Local<f32>),
    mut cues: MessageWriter<AudioCue>,
) {
    let mass = pack.mass();
    let more = gained(had.replace(mass), mass);
    if more && control && due(&mut last, time.elapsed_secs(), TICK_EVERY) {
        cues.write(AudioCue::UiMove);
    }
}

/// Confirms a workbench, a chest or a torch put down.
fn placed(mut cues: MessageWriter<AudioCue>) {
    cues.write(AudioCue::UiConfirm);
}

/// Run condition: the trigger was pulled this frame.
fn pulled(buttons: Option<Res<ButtonInput<MouseButton>>>) -> bool {
    buttons.is_some_and(|buttons| buttons.just_pressed(MouseButton::Left))
}

/// Clicks when the trigger is pulled on a held gun with no round in it, at most once each
/// [`CLICK_EVERY`]. A bow is left out.
fn click(
    (pack, state): (Res<Pack>, Res<GunState>),
    time: Res<Time>,
    mut last: Local<f32>,
    mut cues: MessageWriter<AudioCue>,
) {
    let gun = pack.held_gun();
    let fired = gun.filter(|gun| !matches!(gun.kind.stats().ammo, Ammo::Arrow));
    let loaded = fired.map(|gun| gun.loaded);
    let busy = state.reloading.max(state.cooldown);
    if dry(loaded, busy) && due(&mut last, time.elapsed_secs(), CLICK_EVERY) {
        cues.write(AudioCue::Switch);
    }
}

/// Registers the three cues, each run only when its event happens.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<AudioCue>().add_systems(
        Update,
        (
            in_control.pipe(tick).run_if(resource_changed::<Pack>),
            placed.run_if(on_message::<PropPlaced>),
            click
                .run_if(pulled)
                .run_if(in_control.and_then(resource_exists::<GunState>)),
        ),
    );
}
