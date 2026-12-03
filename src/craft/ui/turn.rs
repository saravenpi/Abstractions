//! The slow turn of the picture at the top of the recipe panel after the first craft of a
//! recipe: once around in [`FIRST_TURN`] seconds, in [`TURNS`] steps whose pictures are drawn
//! once and kept, then it rests where it started.

use bevy::prelude::*;

use super::bench::Bench;
use super::render3d::Preview3d;
use super::tune::{FIRST_TURN, TURNS};

/// The seconds since the turn started, or nothing while the picture rests.
#[derive(Resource, Debug, Default, Clone, Copy, PartialEq)]
pub struct Turn(pub Option<f32>);

/// Marks the picture of the recipe panel: the one that turns.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub struct Turning;

/// Returns the step of the turn `elapsed` seconds after it started, or nothing once it is
/// over.
pub fn step_at(elapsed: f32) -> Option<u8> {
    let share = elapsed / FIRST_TURN;
    (0.0..1.0)
        .contains(&share)
        .then(|| (share * f32::from(TURNS)) as u8 % TURNS)
}

/// Starts the turn when the note of the workshop newly says a first craft.
pub(super) fn start(bench: Res<Bench>, mut turn: ResMut<Turn>, mut last: Local<String>) {
    if bench.note == *last {
        return;
    }
    last.clone_from(&bench.note);
    if bench.note.starts_with("First ") {
        turn.0 = Some(0.0);
    }
}

/// Returns true while the picture turns.
pub(super) fn turning(turn: Res<Turn>) -> bool {
    turn.0.is_some()
}

/// Moves the turn on by the real time of the frame, so a paused game still turns it, and
/// sets its step on the picture of the panel; the last step puts it back at rest.
pub(super) fn spin(
    time: Res<Time<Real>>,
    mut turn: ResMut<Turn>,
    heroes: Query<&Children, With<Turning>>,
    mut previews: Query<&mut Preview3d>,
) {
    let elapsed = turn.0.unwrap_or(0.0) + time.delta_secs();
    let step = step_at(elapsed);
    turn.0 = step.map(|_| elapsed);
    for &child in heroes.iter().flat_map(|children| &children[..]) {
        if let Ok(mut preview) = previews.get_mut(child) {
            let at = step.unwrap_or(0);
            if preview.turn != at {
                preview.turn = at;
            }
        }
    }
}
