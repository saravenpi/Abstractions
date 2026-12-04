//! The fireball of a burst, in layers that start together and die in turn: a white core gone in a
//! few frames, lobes of flame that roll out and cool, sparks thrown far, and dark smoke that rises
//! and lingers. All of it soft sprites of `crate::effects`, sized by the reach of the burst.

use bevy::prelude::*;

use crate::condition::luck;
use crate::effects::{Look, Puff};

/// Lobes of flame a burst rolls out.
const LOBES: u32 = 7;

/// Sparks a burst throws.
const SPARKS: u32 = 22;

/// Puffs of smoke a burst leaves.
const SMOKE: u32 = 6;

/// Returns a unit way out of a burst over a ground of unit `up`, picked by `key`: anywhere in the
/// half of space above the ground, leaning up by `lift`.
fn out(up: Vec3, key: u32, lift: f32) -> Vec3 {
    let (u, v) = up.any_orthonormal_pair();
    let turn = luck(key) * std::f32::consts::TAU;
    let rise = luck(key ^ 0x6b43_a9b5) + lift;
    (u * turn.cos() + v * turn.sin() + up * rise).normalize_or(up)
}

/// Returns layer `look` of a burst of `size` at `at`: `count` puffs thrown out at up to `speed`,
/// each `radius` wide and living about `life` seconds, picked by `seed`.
fn layer(
    (at, up, size): (Vec3, Vec3, f32),
    (look, count, colour): (Look, u32, [f32; 3]),
    (speed, radius, life): (f32, f32, f32),
    seed: u32,
) -> impl Iterator<Item = Puff> {
    (0..count).map(move |k| {
        let key = seed ^ k.wrapping_mul(0x9e37_79b9) ^ count;
        let way = out(up, key, if look == Look::Gas { 0.8 } else { 0.15 });
        let share = 0.5 + 0.5 * luck(key ^ 0x51ed);
        Puff {
            at: at + way * radius * size * 0.5,
            velocity: way * speed * size * share,
            radius: radius * size * share,
            grow: radius * size * if look == Look::Spark { 0.0 } else { 2.5 },
            life: life * (0.7 + 0.6 * luck(key ^ 0x2f)),
            colour,
            alpha: if look == Look::Gas { 0.55 } else { 1.0 },
            ground: (at, up),
            look,
        }
    })
}

/// Sends the fireball of a burst of `size` metres at `at`, over a ground of unit `up`, picked by
/// `seed`.
pub fn fireball(puffs: &mut MessageWriter<Puff>, (at, up): (Vec3, Vec3), size: f32, seed: u32) {
    let place = (at + up * 0.15, up, size);
    puffs.write(Puff {
        at: place.0,
        velocity: Vec3::ZERO,
        radius: 0.3 * size,
        grow: 4.0 * size,
        life: 0.1,
        colour: [1.0, 0.97, 0.85],
        alpha: 1.0,
        ground: (at, up),
        look: Look::Hot,
    });
    let flame = (Look::Hot, LOBES, [1.0, 0.72, 0.3]);
    puffs.write_batch(layer(place, flame, (1.6, 0.22, 0.4), seed));
    let sparks = (Look::Spark, SPARKS, [1.0, 0.8, 0.4]);
    puffs.write_batch(layer(place, sparks, (4.5, 0.012, 0.8), seed ^ 0xa5a5));
    let smoke = (Look::Gas, SMOKE, [0.09, 0.085, 0.08]);
    puffs.write_batch(layer(place, smoke, (0.5, 0.3, 2.2), seed ^ 0x3c3c));
}
