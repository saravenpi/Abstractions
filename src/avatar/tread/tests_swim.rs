//! The body in the water, heard: strokes in time with the swim cycle, a splash on the way in and
//! on the way out, as loud as the body is fast, and nothing from a body that stays dry.

use super::contact::Footfall;
use super::stage::moving;
use super::swim::water;
use crate::audio::{Contact, Step, StepSurface};
use crate::avatar::animate::Anim;
use crate::avatar::{AvatarPose, Mode};
use crate::universe::STANDARD_GRAVITY;

/// Gravity of home, in metres per second squared.
const HOME: f32 = STANDARD_GRAVITY as f32;

/// Seconds in a frame at sixty frames per second.
const DT: f32 = 1.0 / 60.0;

/// Moves a body for `seconds`, its state at each moment given by `script`, and returns every
/// sound it makes in the water.
fn swum(script: impl Fn(f32) -> AvatarPose, seconds: f32) -> Vec<Step> {
    let (mut anim, mut feet) = (Anim::default(), Footfall::default());
    let mut out = Vec::new();
    for frame in 0..(seconds / DT) as usize {
        let pose = script(frame as f32 * DT);
        anim.input = pose;
        anim.clock.tick(&pose, DT);
        out.extend(water(&mut feet, &anim, HOME, DT).into_iter().flatten());
        feet.mode = pose.mode;
        feet.rise = pose.vertical_speed;
    }
    out
}

/// Returns the strokes and the splashes among `sounds`.
fn split(sounds: &[Step]) -> (Vec<Step>, Vec<Step>) {
    sounds
        .iter()
        .copied()
        .partition(|step| step.contact == Contact::Stride)
}

/// Five seconds of swimming at 3 m/s stroke at least twice, once per swim cycle, every stroke on
/// water; swimming faster strokes more often and harder. A dry walk makes no sound here.
#[test]
fn swimming_strokes_with_the_cycle() {
    let (slow, _) = split(&swum(|_| moving(Mode::Swim, 1.0, 0.0), 5.0));
    let (fast, _) = split(&swum(|_| moving(Mode::Swim, 3.0, 0.0), 5.0));
    assert!(fast.len() >= 2, "{} strokes in 5 s", fast.len());
    assert!(fast.len() >= slow.len() && !slow.is_empty());
    assert!(fast.iter().all(|step| step.surface == StepSurface::Water));
    assert!(fast[0].force > slow[0].force);
    assert!(swum(|_| moving(Mode::Walk, 3.0, 0.0), 4.0).is_empty());
}

/// Falling into the water at 8 m/s splashes once, louder than wading in at 1.5 m/s, and a
/// swimmer that starts in the water and climbs out splashes in and out.
#[test]
fn going_into_the_water_splashes() {
    let dive = |t: f32| match t < 0.5 {
        true => AvatarPose {
            vertical_speed: -8.0,
            ..moving(Mode::Fall, 0.0, 0.0)
        },
        false => moving(Mode::Swim, 1.0, 0.0),
    };
    let wade = |t: f32| match t < 0.5 {
        true => moving(Mode::Walk, 1.5, 0.0),
        false => moving(Mode::Swim, 1.5, 0.0),
    };
    let (_, fell) = split(&swum(dive, 1.0));
    let (_, waded) = split(&swum(wade, 1.0));
    assert_eq!((fell.len(), waded.len()), (1, 1));
    assert!(fell[0].force > waded[0].force && fell[0].surface == StepSurface::Water);
    let out = |t: f32| match t < 0.5 {
        true => moving(Mode::Swim, 2.0, 0.0),
        false => moving(Mode::Walk, 2.0, 0.0),
    };
    let (_, left) = split(&swum(out, 1.0));
    assert_eq!(left.len(), 2);
}
