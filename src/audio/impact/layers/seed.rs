//! The seed of a strike: it moves the pitch, the timing and the weight of each layer a little, so
//! that no two blows of a pick sound alike. Two strikes of one seed sound the same, on any machine.

use super::super::tune::{SEED_FADE, SEED_LATE, SEED_PITCH, SEED_SPREAD};
use super::Layers;
use crate::audio::cues::voice::Blip;

/// Returns a number from 0 to 1 drawn from `seed` and `salt`: the same pair always gives the same.
fn draw(seed: u8, salt: usize) -> f32 {
    let mut x = u32::from(seed).wrapping_mul(0x9E37_79B9) ^ (salt as u32).wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

/// Returns a number from -1 to 1 drawn from `seed` and `salt`.
fn signed(seed: u8, salt: usize) -> f32 {
    2.0 * draw(seed, salt) - 1.0
}

/// Scatters the layers of `out` by `seed`: the whole sound moves in pitch by up to
/// [`SEED_PITCH`], each layer by up to [`SEED_SPREAD`] more, so the modes drift apart; every layer
/// after the first starts up to [`SEED_LATE`] later and rings at [`SEED_FADE`] to all of its level,
/// so each blow rings its own mix of modes. Seed 0 leaves the recipe as written.
pub fn scatter(out: &mut Layers, seed: u8) {
    if seed == 0 {
        return;
    }
    let pitch = 1.0 + SEED_PITCH * signed(seed, 0);
    for (i, blip) in out.blips[..out.count].iter_mut().enumerate() {
        let later = f32::from(u8::from(i > 0));
        let own = pitch * (1.0 + SEED_SPREAD * signed(seed, 3 * i + 1));
        let weight = 1.0 - later * (1.0 - SEED_FADE) * draw(seed, 3 * i + 2);
        *blip = Blip {
            from: blip.from * own,
            to: blip.to * own,
            delay: blip.delay + later * SEED_LATE * draw(seed, 3 * i + 3),
            gain: blip.gain * weight,
            ..*blip
        };
    }
}
