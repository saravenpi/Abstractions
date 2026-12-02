//! Shared test setups for combos: a click, and the strike stepped frame by frame.

use bevy::prelude::*;

use super::super::act::{Ask, Strike};
use super::super::dir::Dir;
use super::super::held::Held;
use super::{Context, advance};

/// Seconds in a frame at sixty frames per second.
pub const FRAME: f32 = 1.0 / 60.0;

/// Returns a click of the primary button, held down, with the mouse asking `dir`.
pub fn click(dir: Dir) -> Ask {
    Ask {
        strike: true,
        charge: true,
        dir,
        ..default()
    }
}

/// Steps `strike` of `held` one frame under `ask`, on the ground at a walk.
pub fn tick(strike: &mut Strike, held: &Held, ask: &Ask) {
    advance(strike, held, ask, Context::default(), FRAME);
}

/// Steps `strike` of `held` under `ask` for `seconds` in frames, on the ground at a walk.
pub fn run(strike: &mut Strike, held: &Held, ask: &Ask, seconds: f32) {
    for _ in 0..(seconds / FRAME).round() as usize {
        tick(strike, held, ask);
    }
}
