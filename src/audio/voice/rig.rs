//! The rig of the voice tests: a grazer or a hunter of any size, its calls, and what is measured of them.

use crate::audio::call::Call;
use crate::audio::cue::AudioCue;
use crate::audio::cues::Pool;
use crate::audio::source::SYNTH_RATE;
use crate::audio::spatial::Spot;
use crate::life::herd::fixtures::{role, species};
use crate::life::signs::calls::{Cry, voice};
use crate::life::{Activity, Guild, Habitat, Rung, Species};

/// Sample rate the tests render at.
pub const RATE: f32 = SYNTH_RATE as f32;

/// Returns a grazer of `mass` kilograms, `length` metres long, as species number `index`.
pub fn grazer(index: u16, mass: f32, length: f32) -> Species {
    let mut one = species(
        index,
        role(Guild::Grazer, Habitat::Ground, Activity::Day, 2.0),
        mass,
    );
    one.body.length = length;
    one
}

/// Returns a hunter of `mass` kilograms, `length` metres long, as species number `index`.
pub fn hunter(index: u16, mass: f32, length: f32) -> Species {
    let mut one = species(
        index,
        role(Guild::Hunter, Habitat::Ground, Activity::Day, 2.0),
        mass,
    );
    one.body.length = length;
    one
}

/// Returns the call of `cry` of `one`, pushed by `force`.
pub fn cry(one: &Species, cry: Cry, force: u8) -> Call {
    Call {
        voice: voice(one, Rung::Skeletal),
        cry,
        one: 3,
        mass: one.history.mass,
        force,
    }
}

/// Returns the left channel of `call` played alone from straight ahead, until it ends or four
/// seconds pass.
pub fn render(call: Call) -> Vec<f32> {
    let mut pool = Pool::new(RATE);
    pool.play(AudioCue::Call(call), &Spot::FLAT);
    (0..(4.0 * RATE) as usize)
        .map(|_| pool.frame()[0])
        .collect()
}

/// Returns the root mean square of `samples`.
pub fn rms(samples: &[f32]) -> f32 {
    let energy: f32 = samples.iter().map(|x| x * x).sum();
    (energy / samples.len().max(1) as f32).sqrt()
}
