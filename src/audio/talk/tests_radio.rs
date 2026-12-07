//! Tests of the radio as signal: its band, its compressor and its squelch.

use super::radio::{Band, Squeeze, squelch};
use super::tune::{CLICK, HISS_CLOSE, HISS_OPEN};

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Returns the gain in decibels of `run` for a sine of `hz`, measured once it settled.
fn gain_db(hz: f32, mut run: impl FnMut(f32) -> f32) -> f32 {
    let wave = |n: usize| (std::f32::consts::TAU * hz * n as f32 / RATE).sin();
    let settle = RATE as usize / 4;
    for n in 0..settle {
        run(wave(n));
    }
    let span = RATE as usize / 4;
    let (mut into, mut out) = (0.0, 0.0);
    for n in settle..settle + span {
        let x = wave(n);
        let y = run(x);
        into += x * x;
        out += y * y;
    }
    10.0 * (out / into).log10()
}

/// The band passes speech around 1 kHz whole and takes the lows and the highs away.
#[test]
fn the_band_is_a_telephone_band() {
    let at = |hz: f32| {
        let mut band = Band::new(RATE);
        gain_db(hz, |x| band.run(x))
    };
    assert!(at(1_000.0).abs() < 1.0, "1 kHz: {}", at(1_000.0));
    assert!(
        at(300.0) < -2.0 && at(300.0) > -4.5,
        "300 Hz: {}",
        at(300.0)
    );
    assert!(
        at(3_400.0) < -2.0 && at(3_400.0) > -4.5,
        "3.4 kHz: {}",
        at(3_400.0)
    );
    assert!(at(80.0) < -20.0, "80 Hz: {}", at(80.0));
    assert!(at(10_000.0) < -15.0, "10 kHz: {}", at(10_000.0));
}

/// A shout comes out of the compressor much closer to a whisper than it went in.
#[test]
fn the_compressor_brings_shout_and_whisper_closer() {
    let level = |amplitude: f32| {
        let mut squeeze = Squeeze::new(RATE);
        gain_db(500.0, |x| squeeze.run(x * amplitude))
    };
    let (whisper, shout) = (level(0.02), level(0.8));
    let went_in = 20.0 * (0.8_f32 / 0.02).log10();
    assert!(shout - whisper < 0.75 * went_in, "{whisper} {shout}");
    assert!(shout > whisper);
}

/// The squelch clicks at once, hisses a moment as it opens and longer as it closes, then is
/// silent.
#[test]
fn the_squelch_clicks_then_hisses() {
    assert_eq!(squelch(0.0, false), (CLICK.1, HISS_OPEN.1));
    assert_eq!(squelch(0.0, true), (CLICK.1, HISS_CLOSE.1));
    let (click, hiss) = squelch(CLICK.0, false);
    assert_eq!(click, 0.0);
    assert!(hiss > 0.0 && hiss < HISS_OPEN.1);
    assert_eq!(squelch(HISS_OPEN.0, false), (0.0, 0.0));
    assert!(squelch(HISS_OPEN.0, true).1 > 0.0);
    assert_eq!(squelch(HISS_CLOSE.0 + 1.0, true), (0.0, 0.0));
}
