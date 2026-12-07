//! The door of the habitat, as the cues play it: a heavy leaf that a motor slides along a rail.
//! Opening, the seal lets go first, a hiss of air and a pneumatic puff. Closing, the leaf lands on
//! its frame with a soft thud and the latch clicks home after it. Between the two, the motor whines
//! up while it pushes the leaf for the first half of the run and down while it brakes it for the
//! second, and the leaf rumbles on its rail the same way, all timed to the seconds the motor runs.

use super::sounds::{deep, noise, tone};
use super::voice::Blip;

/// Blips of one sound of the door.
pub const BLIPS: usize = 6;

/// Shortest run in seconds a sound of the door is timed to: a door turned back just before it
/// stops still slides a little.
const SHORTEST: f32 = 0.08;

/// The seal letting go as the door starts to open: a high hiss of air and a short pneumatic puff.
const SEAL: [Blip; 2] = [
    noise(3800.0, 0.42, 0.002, 0.0, 0.08),
    noise(900.0, 0.16, 0.001, 0.0, 0.06),
];

/// Returns `blip` growing to its end, faded in over 30 ms.
const fn swelling(blip: Blip) -> Blip {
    Blip {
        swell: true,
        attack: 0.03,
        ..blip
    }
}

/// Returns the motor and the rail over a run of `run` seconds: a tone that rises while the motor
/// pushes and falls while it brakes, and a low rumble that grows and dies with the speed of the
/// leaf. The motor of a door that opens sings a little higher than one that closes.
fn travel(run: f32, open: bool) -> [Blip; 4] {
    let half = 0.5 * run;
    let (low, high) = if open { (78.0, 132.0) } else { (70.0, 112.0) };
    [
        swelling(tone(low, high, half, 0.0, 0.07)),
        Blip {
            attack: 0.03,
            ..tone(high, 0.8 * low, half, half, 0.07)
        },
        swelling(noise(170.0, half, 0.03, 0.0, 0.03)),
        noise(140.0, half, 0.03, half, 0.03),
    ]
}

/// Returns the leaf landing on its frame `run` seconds after it started to close: a soft low thud,
/// and the click of the latch 40 ms after it.
fn latch(run: f32) -> [Blip; 2] {
    [
        deep(tone(92.0, 46.0, 0.32, run, 0.26)),
        noise(2400.0, 0.025, 0.0005, run + 0.04, 0.08),
    ]
}

/// Returns the blips of the door that starts to open, when `open`, or to close, its motor running
/// `run` seconds. The ends come first, so a busy pool loses the rail before the seal or the latch.
pub fn blips(open: bool, run: f32) -> [Blip; BLIPS] {
    let run = run.max(SHORTEST);
    let [push, brake, roll, stop] = travel(run, open);
    let [first, second] = if open { SEAL } else { latch(run) };
    [first, second, push, brake, roll, stop]
}
