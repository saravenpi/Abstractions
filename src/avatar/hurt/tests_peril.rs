//! Tests of perilous blows: a blow with no body behind it, as the charge of a boss, cannot be
//! parried, only blocked, while a bite met by the same guard is parried; and a guard held up costs
//! stamina by slowing its return.

use bevy::prelude::*;

use super::super::strike::stage::club;
use super::super::strike::{Act, Dir, Strike};
use super::judge::{Defence, Verdict};
use super::take::through;
use crate::avatar::blow::Blow;
use crate::combat::tune::{GUARD_REGEN, STAMINA_REST};
use crate::condition::Stamina;

/// Returns the charge of a boss from straight ahead: 1500 J, blunt, with no body to turn aside.
fn charge() -> Blow {
    Blow {
        at: Vec3::ZERO,
        joules: 1500.0,
        cut: false,
        dir: Vec3::Z,
        momentum: 2000.0,
        by: None,
        kind: crate::combat::Blow::Blunt,
        parryable: false,
    }
}

/// A guard raised just in time parries a bite but only blocks the charge of a boss, which then
/// harms through what the guard does not take.
#[test]
fn a_boss_charge_cannot_be_parried() {
    let held = club();
    let strike = Strike {
        act: Act::Guard(0.5 * held.parry()),
        dir: Dir::Up,
        ..Strike::default()
    };
    let defence = Defence::of(Some(&strike), Some(&held), None, 1.0);
    assert_eq!(defence.against(true).verdict(Vec3::Z), Verdict::Parried);
    let verdict = defence.against(charge().parryable).verdict(Vec3::Z);
    assert!(matches!(verdict, Verdict::Blocked(share) if share > 0.0 && share < 1.0));
    let (joules, _) = through(&charge(), verdict, None);
    assert!(joules > 0.0);
}

/// Stamina comes back at half its pace while a guard is up.
#[test]
fn a_raised_guard_slows_stamina() {
    let (mut open, mut guarded) = (Stamina::default(), Stamina::default());
    guarded.guarding = true;
    for stamina in [&mut open, &mut guarded] {
        stamina.spend(50.0);
        stamina.tick(STAMINA_REST);
        stamina.tick(0.5);
    }
    let back = |s: &Stamina| s.now - 50.0;
    assert!((back(&guarded) - GUARD_REGEN * back(&open)).abs() < 1e-3);
}
