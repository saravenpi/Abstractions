//! The shape of a small room as its reflections hear it: when its first reflections come back and to
//! which ear, how long its tail rings, how its walls dull it, and where its lowest modes make it boxy.
//!
//! The cabin of the ship is tuned by ear in [`super::tune::CABIN`], and the open air in
//! [`super::tune::OPEN`]. The hall of the habitat and a cave chamber are worked out from their size:
//! a listener in its middle hears each wall at twice its distance over the speed of sound, the tail
//! dies in the time Sabine's law gives, `T60 = 24 ln(10) V / (c S a)` (0.161 V / S a
//! in the air of home), the loops of the tail last about the mean free path `4 V / S` over `c`, and
//! the modes rise up to the Schroeder frequency `2000 sqrt(T60 / V)`, past which the room sounds
//! diffuse. Sources: https://en.wikipedia.org/wiki/Reverberation (the Sabine equation) and
//! https://en.wikipedia.org/wiki/Room_acoustics (the Schroeder frequency).

use bevy::prelude::*;

use super::tune::{
    ABSORB, CABIN, CAVE_ABSORB, CAVE_DAMP, CAVE_SIZE, CAVE_WET, HALL_DAMP, HALL_MODES, LOOPS, STEP,
};

/// Early reflections a room sends back.
pub const TAPS: usize = 6;

/// The shape of a room.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// The early reflections: the delay of each in milliseconds, its gain and its ear.
    pub taps: [(f32, f32, usize); TAPS],
    /// The delay in milliseconds of one pass of each of the two loops of the tail.
    pub loops: [f32; 2],
    /// Seconds the tail takes to die by 60 dB.
    pub decay: f32,
    /// Corner in hertz of the damping of the walls on each pass of the tail.
    pub damp: f32,
    /// The modes: the centre of their rise in hertz, its resonance and how much it adds.
    pub modes: (f32, f32, f32),
    /// Share of the reflections in what the ears hear.
    pub wet: f32,
}

impl Shape {
    /// Returns the hall of the habitat, a box `size` metres across, high and deep, with hard walls of
    /// mean absorption [`ABSORB`], heard by ears `ears` metres over its floor in its middle, where
    /// sound travels at `sound` metres per second.
    pub fn hall(size: Vec3, ears: f32, sound: f32) -> Self {
        Self::boxed(size, (ears, sound), ABSORB)
    }

    /// Returns a cave chamber of [`CAVE_SIZE`] in bare rock of mean absorption [`CAVE_ABSORB`],
    /// heard by ears a body high over its floor, where sound travels at `sound` metres per second:
    /// a long dark tail, with the rock taking the highs on every pass.
    pub fn cave(sound: f32) -> Self {
        Self {
            damp: CAVE_DAMP,
            wet: CAVE_WET,
            ..Self::boxed(CAVE_SIZE, (STEP.0, sound), CAVE_ABSORB)
        }
    }

    /// Returns a box `size` metres across, high and deep, with walls of mean absorption `absorb`,
    /// heard by ears `ears` metres over its floor in its middle, where sound travels at `sound`
    /// metres per second. Each wall sends one reflection, as loud as the walls keep and as quiet as
    /// its path is long against a source a metre away; the left wall and the floor to the left ear,
    /// the right wall and the ceiling to the right one, the front wall left, the back wall right.
    fn boxed(size: Vec3, (ears, sound): (f32, f32), absorb: f32) -> Self {
        let volume = size.x * size.y * size.z;
        let surface = 2.0 * (size.x * size.y + size.y * size.z + size.z * size.x);
        let decay = 24.0 * 10.0_f32.ln() * volume / (sound * surface * absorb);
        let keep = (1.0 - absorb).sqrt();
        let paths = [
            size.x,
            size.x,
            size.z,
            size.z,
            2.0 * ears,
            2.0 * (size.y - ears),
        ];
        let ear = [0, 1, 0, 1, 0, 1];
        let taps =
            std::array::from_fn(|i| (1000.0 * paths[i] / sound, keep / paths[i].max(1.0), ear[i]));
        let free = 1000.0 * 4.0 * volume / surface / sound;
        Self {
            taps,
            loops: [free, free * LOOPS],
            decay,
            damp: HALL_DAMP,
            modes: (2000.0 * (decay / volume).sqrt(), HALL_MODES.0, HALL_MODES.1),
            wet: CABIN.wet,
        }
    }
}
