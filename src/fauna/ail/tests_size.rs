//! Tests of the size of an ailment: poison and fire drain a small animal by its whole share and a
//! large one by less, so a slot of fire rounds wears a boss down but never burns it out alone.

use super::tick::loss;
use crate::combat::Ailing;
use crate::craft::gun::load::tune::{BOSS_RESIST, FIRE_SECONDS};
use crate::fauna::senses::Health;

/// Mass of a large animal that is not the largest of its planet, in kilograms.
const LARGE_KG: f32 = 2000.0;

/// Masses of the largest animals of a planet, light to heavy, in kilograms.
const GIANTS_KG: [f32; 3] = [18_000.0, 50_000.0, 95_000.0];

/// Fire rounds fired one after the other, each burning a boss for [`FIRE_SECONDS`] cut by
/// [`BOSS_RESIST`] once the last has burnt out: 48 seconds of fire in all.
const ROUNDS: f32 = 16.0;

/// Returns an ailment of fire alone.
fn burning() -> Ailing {
    Ailing {
        burn: FIRE_SECONDS,
        ..Ailing::default()
    }
}

/// A body of 60 kg loses its whole share; a two tonne one less per joule of health, by size.
#[test]
fn a_larger_body_loses_a_smaller_share() {
    let fire = burning();
    let share = |kg: f32| {
        let full = Health::of(kg).max;
        loss(&fire, kg, full) / (fire.drain() * full)
    };
    assert!((share(20.0) - 1.0).abs() < 1e-5);
    assert!((share(60.0) - 1.0).abs() < 1e-5);
    let big = share(LARGE_KG);
    assert!((0.35..0.5).contains(&big), "{big}");
}

/// Sixteen fire rounds one after the other, 48 seconds of fire, burn the largest animal of a
/// planet for more than a tenth of its health and under half of it, whatever it weighs.
#[test]
fn a_slot_of_fire_rounds_does_not_burn_a_boss_out() {
    for kg in GIANTS_KG {
        let boss = Health::giant(kg).max;
        let burnt = loss(&burning(), kg, boss) * FIRE_SECONDS * BOSS_RESIST * ROUNDS;
        assert!(burnt < boss / 2.0, "{burnt} of {boss}");
        assert!(
            burnt > boss / 10.0,
            "the fire still matters: {burnt} of {boss}"
        );
    }
}
