//! The body in the water, heard: a stroke each time the arms catch the water at the start of the
//! swim cycle, and a splash as the body goes into the water or comes out of it, louder the faster
//! it goes. Both play through the voices of the footsteps, on water.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::contact::{Footfall, landing};
use super::tune::{ARM_SHARE, BODY_KG, HAND, HARD, HUSH, ROLL, SPLASH, STANCE, STROKE};
use crate::audio::spatial::tune::STEP;
use crate::audio::{AudioCue, Contact, Origin, Sound, Step, StepSurface};
use crate::avatar::Mode;
use crate::avatar::animate::Anim;

/// Angle of one whole swim cycle, in radians: the arms catch, pull and come back once.
const CYCLE: f32 = 2.0 * TAU;

/// Returns the stroke of both arms catching the water while the swim cycle turns at `rate`
/// radians per second. The hands stay in the water for the pull, half a cycle.
pub fn stroke(rate: f32) -> Step {
    let pull = TAU / rate.max(0.1);
    Step {
        surface: StepSurface::Water,
        contact: Contact::Stride,
        force: (HAND * rate / HARD).clamp(0.0, 1.0),
        load: STROKE.1,
        mass: 2.0 * ARM_SHARE * BODY_KG,
        roll: (ROLL.0 * pull).clamp(ROLL.1, ROLL.2),
        lift: pull.min(STANCE.0),
        depth: STROKE.0,
        left: false,
        cold: false,
    }
}

/// Returns the splash of a body going into the water or out of it at `speed` metres per second
/// under a `gravity`: the whole body breaks the surface. Nothing when it is too slow to be heard.
pub fn splash(speed: f32, gravity: f32) -> Option<Step> {
    let step = landing(speed, gravity)?;
    Some(Step {
        surface: StepSurface::Water,
        depth: SPLASH,
        mass: BODY_KG,
        ..step
    })
}

/// Returns the splash and the stroke a body posed by `anim` makes in the water this frame, `dt`
/// seconds after the last, under a `gravity`. A body that goes in splashes at the speed it came
/// with, one that comes out at the speed it leaves with; a body swimming at the surface strokes
/// once a cycle, as the arms catch. It reads the mode and the rise of the last frame, so it runs
/// before the contacts with the ground keep this frame's.
pub fn water(feet: &mut Footfall, anim: &Anim, gravity: f32, dt: f32) -> [Option<Step>; 2] {
    let pose = &anim.input;
    let crossing = match (feet.mode.wet(), pose.mode.wet()) {
        (false, true) => Some(feet.rise.hypot(pose.speed)),
        (true, false) => Some(pose.vertical_speed.hypot(pose.speed)),
        _ => None,
    };
    let splashed = crossing.and_then(|speed| splash(speed, gravity));
    if splashed.is_some() {
        feet.hush = HUSH;
    }
    let moved = (anim.clock.stroke - feet.stroke).rem_euclid(CYCLE);
    let caught = pose.mode == Mode::Swim && moved > 0.0 && feet.stroke + moved >= CYCLE;
    feet.stroke = anim.clock.stroke;
    [splashed, caught.then(|| stroke(moved / dt.max(1e-4)))]
}

/// Returns `step` of a body at render position `body` in the water as a sound from there: held by
/// the listener's own body when `own`.
pub fn heard(step: Step, body: Vec3, own: bool) -> Sound {
    let from = match own {
        true => Origin::Held(body, STEP.0, STEP.1),
        false => Origin::At(body, STEP.0),
    };
    Sound {
        cue: AudioCue::Footstep(step),
        from,
    }
}
