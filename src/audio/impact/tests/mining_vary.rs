//! Tests of the variation of mining: two blows in a row never share a seed and sound apart, a seed
//! moves the pitch by a few percent at most, and the places struck are kept only near and briefly.

use bevy::prelude::*;

use super::super::kind::{Kind, Matter};
use super::super::layers::layers;
use super::super::mining::tune::{KEEP, NEAR};
use super::super::mining::{Mined, Struck};
use super::super::rotor::Rotor;
use super::super::strike::Strike;
use super::samples;

/// A blow on stone at a firm level, as written.
const BLOW: Strike = Strike {
    kind: Kind::Chip,
    matter: Matter::Stone,
    heft: 0,
    level: 0.7,
    size: 1.0,
    variant: 0,
    seed: 0,
};

/// Every seed is set, no two blows in a row share one, and the variant is left alone.
#[test]
fn no_blow_takes_the_seed_of_the_one_before() {
    let mut rotor = Rotor::default();
    let plays: Vec<Strike> = (0..600).map(|_| rotor.seed(BLOW)).collect();
    assert!(plays.iter().all(|play| play.seed != 0 && play.variant == 0));
    assert!(plays.windows(2).all(|pair| pair[0].seed != pair[1].seed));
}

/// Whatever its seed, every layer of a blow stays within about 4 % of the pitch it was written at,
/// and the first layer keeps its time.
#[test]
fn a_seed_moves_the_pitch_a_little() {
    let plain = layers(&BLOW, 1.0);
    for seed in 1..=u8::MAX {
        let moved = layers(&Strike { seed, ..BLOW }, 1.0);
        for (a, b) in plain.slice().iter().zip(moved.slice()) {
            let ratio = b.from / a.from;
            assert!((0.955..=1.045).contains(&ratio), "seed {seed}: {ratio}");
        }
        assert_eq!(plain.slice()[0].delay, moved.slice()[0].delay);
    }
}

/// Two blows of a pick in a row on crystal render as two different sounds.
#[test]
fn two_blows_in_a_row_sound_apart() {
    let mut rotor = Rotor::default();
    let crystal = Strike {
        matter: Matter::Crystal,
        ..BLOW
    };
    let one = samples(rotor.seed(crystal), 0.3);
    let two = samples(rotor.seed(crystal), 0.3);
    let apart: f32 = one.iter().zip(&two).map(|(a, b)| (a - b).abs()).sum();
    let loud: f32 = one.iter().map(|a| a.abs()).sum();
    assert!(apart > 0.2 * loud, "{apart} of {loud}");
}

/// A place struck is found at the same point and soon after, not a step away, not long after,
/// and not once newer blows have taken every slot.
#[test]
fn a_place_struck_is_kept_near_and_briefly() {
    let mut mined = Mined::default();
    let at = Vec3::new(3.0, 1.0, -2.0);
    mined.mark(at, 10.0, Struck::Rock { node: true });
    assert_eq!(mined.near(at, 10.1), Some(Struck::Rock { node: true }));
    assert_eq!(mined.near(at + Vec3::X * 2.0 * NEAR, 10.1), None);
    assert_eq!(mined.near(at, 10.0 + 2.0 * KEEP), None);
    mined.mark(at, 10.2, Struck::Face);
    assert_eq!(mined.near(at, 10.25), Some(Struck::Face));
    for i in 0..20 {
        mined.mark(Vec3::splat(10.0 + i as f32), 10.3, Struck::Face);
    }
    assert_eq!(mined.near(at, 10.31), None);
}
