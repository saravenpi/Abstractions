//! Tests of the size of an ailment: poison and fire drain a small animal by its whole share and a
//! large one by less, so a slot of fire rounds wears a boss down but never burns it out alone.

use super::tick::loss;
use crate::combat::Ailing;
use crate::craft::gun::load::tune::{BOSS_RESIST, FIRE_SECONDS};
use crate::fauna::senses::Health;

/// Mass of a large boss, in kilograms.
const BOSS_KG: f32 = 2000.0;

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
    let share = |kg: f32| loss(&fire, kg) / (fire.drain() * Health::of(kg).max);
    assert!((share(20.0) - 1.0).abs() < 1e-5);
    assert!((share(60.0) - 1.0).abs() < 1e-5);
    let big = share(BOSS_KG);
    assert!((0.35..0.5).contains(&big), "{big}");
}

/// Sixteen fire rounds one after the other, 48 seconds of fire, burn a two tonne boss, with its two
/// and a half times health, for under a third of it.
#[test]
fn a_slot_of_fire_rounds_does_not_burn_a_boss_out() {
    let burnt = loss(&burning(), BOSS_KG) * FIRE_SECONDS * BOSS_RESIST * ROUNDS;
    let boss = Health::of(BOSS_KG).max * 2.5;
    assert!(burnt < boss / 3.0, "{burnt} of {boss}");
    assert!(
        burnt > boss / 10.0,
        "the fire still matters: {burnt} of {boss}"
    );
}
