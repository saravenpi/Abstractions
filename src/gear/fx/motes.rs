//! The particles of the boots, handed to the soft sheet of `crate::effects`: sparks while they brake a
//! fall, drawn as glowing streaks that fall and skip off the ground, and a ring of dust or of spray
//! mist rolling out when they push close over ground or water, drawn as soft lit puffs. None is a
//! square card, and none outlives its life when the player boards a ship: the sheet ages them.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::scene::{SOLES, Scene};
use crate::effects::{Look, Puff};
use crate::gear::Mode;
use crate::render::smoothstep as smooth;

/// Returns a fixed number in `[0, 1)` for `slot` and `salt`: the same on every run.
pub fn noise(slot: u32, salt: u32) -> f32 {
    let mut x = slot.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 16;
    x = x.wrapping_mul(0x7feb_352d);
    x ^= x >> 15;
    x = x.wrapping_mul(0x846c_a68b);
    x ^= x >> 16;
    (x >> 8) as f32 / 16_777_216.0
}

/// Sparks per second at the hardest braking.
const SPARK_RATE: f32 = 45.0;

/// Puffs per second at full push right over the surface.
const PUFF_RATE: f32 = 26.0;

/// Free height under the soles below which the boots raise dust or spray, in metres.
pub const PUFF_HEIGHT: f32 = 3.5;

/// Linear RGB colour a spark leaves the nozzle with: white-yellow, cooling to red as it falls.
const SPARK_HOT: [f32; 3] = [1.0, 0.82, 0.45];

/// Linear RGB colour and opacity of the dust the boots raise, and of their spray mist.
const LOOKS: [([f32; 3], f32); 2] = [([0.6, 0.42, 0.18], 0.55), ([0.85, 0.9, 1.0], 0.45)];

/// How many particles are owed, carried between frames, and a counter that seeds them.
#[derive(Debug, Clone, Copy, Default)]
pub struct Owed {
    /// Sparks owed.
    sparks: f32,
    /// Puffs owed.
    puffs: f32,
    /// Particles emitted so far.
    serial: u32,
}

/// Returns the sparks and puffs per second the boots throw in this scene.
///
/// Sparks need the boots to hold more than the weight, which is a braked fall. Puffs need a
/// surface close under the soles.
pub fn rates(scene: &Scene) -> (f32, f32) {
    let push = scene.push();
    let braking = scene.state.mode == Mode::BootFall;
    let hard = smooth(1.15, 2.2, scene.state.load) * f32::from(u8::from(braking));
    let near = 1.0 - smooth(0.5, PUFF_HEIGHT, scene.clearance);
    (SPARK_RATE * push * hard, PUFF_RATE * push * near)
}

/// Returns the soles, the unit up, a unit way out along the ground rolled by `serial`, and the ground
/// under the soles as a point and its up.
fn frame(serial: u32, scene: &Scene) -> (Vec3, Vec3, Vec3, (Vec3, Vec3)) {
    let up = scene.tilt * Vec3::Y;
    let turn = noise(serial, 11) * TAU;
    let out = scene.tilt * Vec3::new(turn.cos(), 0.0, turn.sin());
    let soles = scene.at(Vec3::NEG_Y * SOLES);
    (soles, up, out, (soles - up * scene.clearance, up))
}

/// Returns spark number `serial`: thrown down and out of the soles, keeping some of the speed of the
/// body, glowing and cooling for a quarter to half a second.
fn spark(serial: u32, scene: &Scene) -> Puff {
    let (soles, up, out, ground) = frame(serial, scene);
    Puff {
        at: soles,
        velocity: scene.velocity() * 0.4 + out * (1.0 + 2.5 * noise(serial, 12))
            - up * (3.0 + 5.0 * noise(serial, 13)),
        radius: 0.012,
        grow: -0.01,
        life: 0.25 + 0.3 * noise(serial, 14),
        colour: SPARK_HOT,
        alpha: 1.0,
        ground,
        look: Look::Spark,
    }
}

/// Returns puff number `serial`: dust, or spray mist over water, rolling out along the ground from
/// under the soles, swelling and thinning over about two thirds of a second.
fn puff(serial: u32, scene: &Scene) -> Puff {
    let (_, up, out, ground) = frame(serial, scene);
    let (colour, alpha) = LOOKS[usize::from(scene.wet)];
    Puff {
        at: ground.0 + out * 0.25 + up * 0.1,
        velocity: out * (3.0 + 3.5 * noise(serial, 12)) + up * (0.3 + 0.8 * noise(serial, 13)),
        radius: 0.08 + 0.04 * noise(serial, 15),
        grow: 0.6,
        life: 0.5 + 0.4 * noise(serial, 14),
        colour,
        alpha,
        ground,
        look: Look::Gas,
    }
}

/// Sends what the boots owe this frame to the soft sheet: sparks while they brake a fall, puffs while
/// they push close over a surface. A frame without a player on foot owes nothing.
pub fn step(scene: Res<Scene>, mut owed: Local<Owed>, mut puffs: MessageWriter<Puff>) {
    let (sparks, rate) = rates(&scene);
    owed.sparks = (owed.sparks + sparks * scene.dt).min(8.0);
    owed.puffs = (owed.puffs + rate * scene.dt).min(8.0);
    while owed.sparks >= 1.0 {
        owed.sparks -= 1.0;
        owed.serial = owed.serial.wrapping_add(1);
        puffs.write(spark(owed.serial, &scene));
    }
    while owed.puffs >= 1.0 {
        owed.puffs -= 1.0;
        owed.serial = owed.serial.wrapping_add(1);
        puffs.write(puff(owed.serial, &scene));
    }
}
