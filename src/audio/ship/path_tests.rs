//! Tests of the Doppler shift of a ship: a tone from a ship that closes in is heard higher, and one
//! from a ship that draws away lower, by about `c / (c - v)`.

use std::f32::consts::TAU;

use super::feed::{Ch, HullSound};
use super::path::Path;
use crate::audio::mix::BLOCK;
use crate::audio::spatial::Absorb;

/// Sample rate of the tests.
const RATE: f32 = 48_000.0;

/// Tone the ship sends, in hertz.
const TONE: f32 = 1000.0;

/// Speed of sound of the tests, in metres per second.
const SOUND: f32 = 340.0;

/// Returns the pitch heard of a [`TONE`] from a ship that starts `from` metres away and closes in
/// at `speed` metres per second, a negative speed drawing away: half the zero crossings of the
/// left ear over the third second, once the delay has settled to the move.
fn heard(from: f32, speed: f32) -> f32 {
    let hull = |far: f32| {
        HullSound::default()
            .with(Ch::Present, 1.0)
            .with(Ch::Distance, far)
            .with(Ch::Sound, SOUND)
            .with(Ch::Height, 0.0)
    };
    let mut path = Path::new(RATE);
    path.clear(&hull(from), &Absorb::NONE);
    let (mut last, mut crossings) = (0.0, 0);
    for i in 0..(3.0 * RATE) as usize {
        let t = i as f32 / RATE;
        if i % BLOCK as usize == 0 {
            path.tune(&hull(from - speed * t), &Absorb::NONE);
        }
        path.write((TAU * TONE * t).sin());
        let now = path.read()[0];
        if t >= 2.0 && (now > 0.0) != (last > 0.0) {
            crossings += 1;
        }
        last = now;
    }
    crossings as f32 / 2.0
}

/// A ship closing in at 50 metres per second is heard about 17 percent higher, one drawing away
/// at the same speed about 13 percent lower, and one that holds its distance at its own pitch.
#[test]
fn the_doppler_shift_has_the_sign_of_the_move() {
    let (closing, still, leaving) = (heard(400.0, 50.0), heard(300.0, 0.0), heard(200.0, -50.0));
    let rise = SOUND / (SOUND - 50.0);
    let fall = SOUND / (SOUND + 50.0);
    assert!(
        (closing / (TONE * rise) - 1.0).abs() < 0.03,
        "closing {closing} Hz"
    );
    assert!(
        (leaving / (TONE * fall) - 1.0).abs() < 0.03,
        "leaving {leaving} Hz"
    );
    assert!((still / TONE - 1.0).abs() < 0.01, "still {still} Hz");
}
