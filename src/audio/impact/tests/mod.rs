//! Tests of the impact sounds: every blow and matter maps to a sound that renders clean and ends,
//! repeats vary, loud events reach farther, and the game side picks the right recipe.

mod blast;
mod game;
mod guns;
mod hurt;
mod mining;
mod mining_vary;
mod reach;
mod shield;
mod sound;
mod timber;

use super::bank::Bank;
use super::strike::Strike;
use crate::audio::spatial::Spot;

/// Sample rate of the offline renders.
const RATE: f32 = 48_000.0;

/// What a render of a strike measured.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Heard {
    /// Highest absolute sample.
    peak: f32,
    /// Largest step between two samples: a click shows as a large one.
    jump: f32,
    /// True when every sample is a number.
    finite: bool,
    /// True when the bank still sounds at the end of the render.
    busy: bool,
}

/// Renders `seconds` of `strike` alone, heard flat, and measures the left channel.
fn render(strike: Strike, seconds: f32) -> Heard {
    let mut bank = Bank::new(RATE);
    bank.play(strike, &Spot::FLAT);
    let mut heard = Heard {
        peak: 0.0,
        jump: 0.0,
        finite: true,
        busy: false,
    };
    let mut last = 0.0;
    for _ in 0..(seconds * RATE) as usize {
        let x = bank.frame().0[0];
        heard.finite &= x.is_finite();
        heard.peak = heard.peak.max(x.abs());
        heard.jump = heard.jump.max((x - last).abs());
        last = x;
    }
    heard.busy = bank.busy();
    heard
}

/// Renders `seconds` of `strike` and returns the left channel.
fn samples(strike: Strike, seconds: f32) -> Vec<f32> {
    let mut bank = Bank::new(RATE);
    bank.play(strike, &Spot::FLAT);
    (0..(seconds * RATE) as usize)
        .map(|_| bank.frame().0[0])
        .collect()
}
