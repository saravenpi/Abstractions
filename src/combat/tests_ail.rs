//! Tests of ailments: timers that end, doses that never add up, the pace and the drain they give.

use super::Ailing;
use super::tune::{BURN_DRAIN, POISON_DRAIN, POISON_PACE, SLEEP_PACE};

/// A status ends after its time: a poison of 2 seconds is over after 2 seconds, not before.
#[test]
fn a_status_ends_after_its_time() {
    let mut ail = Ailing {
        poison: 2.0,
        stun: 0.5,
        ..Ailing::default()
    };
    ail.tick(0.5);
    assert_eq!(ail.stun, 0.0);
    assert!(!ail.over());
    ail.tick(1.4);
    assert!(!ail.over());
    ail.tick(0.2);
    assert!(ail.over());
    assert_eq!(ail.poison, 0.0);
}

/// A second dose keeps the longer timer of each ailment and adds nothing.
#[test]
fn doses_keep_the_longer_timer() {
    let a = Ailing {
        poison: 10.0,
        burn: 1.0,
        ..Ailing::default()
    };
    let b = Ailing {
        poison: 4.0,
        burn: 6.0,
        ..Ailing::default()
    };
    let both = a.with(b);
    assert_eq!(both.poison, 10.0);
    assert_eq!(both.burn, 6.0);
}

/// A stunned animal stops, a sleeping one walks slowest, a poisoned one a little slower.
#[test]
fn ailments_slow_the_gait() {
    let of = |ail: Ailing| ail.pace();
    assert_eq!(of(Ailing::default()), 1.0);
    let stun = Ailing {
        stun: 1.0,
        sleep: 5.0,
        ..Ailing::default()
    };
    assert_eq!(of(stun), 0.0);
    let sleep = Ailing {
        sleep: 5.0,
        poison: 5.0,
        ..Ailing::default()
    };
    assert_eq!(of(sleep), SLEEP_PACE.min(POISON_PACE));
    assert!(stun.held() && sleep.held());
}

/// Poison and fire drain health while they run, together when both do, and nothing after.
#[test]
fn poison_and_fire_drain_health() {
    let both = Ailing {
        poison: 1.0,
        burn: 1.0,
        ..Ailing::default()
    };
    assert!((both.drain() - POISON_DRAIN - BURN_DRAIN).abs() < 1e-6);
    assert_eq!(Ailing::default().drain(), 0.0);
}
