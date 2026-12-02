//! The large marks of a hide, the ones that still read from thirty metres: cloudy patches and a dark
//! ridge on fur, saddles across a scaled back, blotches on bare skin, and a back darker than the belly
//! on all three.

use std::f32::consts::TAU;

use bevy::math::Vec3;

use super::coat::Cover;
use super::math::{ease, noise};
use super::tune::{BLOTCH, COUNTER, PATCH, RIDGE, SADDLE, SADDLES};

/// Returns the marks of a hide of `cover` at `q`, in lengths of its part, where the surface faces
/// `lift` up, from -1 under the belly to 1 on the back: the share of the mark colour in its colour,
/// and how bright it is. Seeded by `seed`.
pub fn of(cover: Cover, seed: u64, q: Vec3, lift: f32) -> (f32, f32) {
    match cover {
        Cover::Fur => {
            let patch = ease((noise(seed ^ 0xF07, q * 3.0) - 0.55) / 0.15);
            let ridge = 1.0 - RIDGE * ease((lift - 0.8) / 0.15);
            (PATCH * patch, ridge * (1.0 - COUNTER[0] * lift))
        }
        Cover::Scales => {
            let wobble = noise(seed ^ 0x5CA, q * 4.0);
            let wave = (TAU * (SADDLES * (q.y + q.z) + 0.3 * wobble)).sin();
            let saddle = ease((wave * ease(lift / 0.6) - 0.35) / 0.2);
            (SADDLE * saddle, 1.0 - COUNTER[1] * lift)
        }
        Cover::Skin => {
            let blotch = ease((noise(seed ^ 0xB10, q * 2.2) - 0.5) / 0.2);
            (BLOTCH * blotch, 1.0 - COUNTER[2] * lift)
        }
        _ => (0.0, 0.97 + 0.05 * lift),
    }
}
