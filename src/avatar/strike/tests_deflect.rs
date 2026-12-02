//! Tests of the deflect: guard presses made too fast shrink the parry window toward nothing, and
//! the penalty clears after a rest or on a parry that landed.

use super::act::{Act, Strike};
use super::deflect::Deflect;
use super::tune::{PARRY, SPAM, SPAM_SHARE};

/// Seconds in a frame at sixty frames per second.
const FRAME: f32 = 1.0 / 60.0;

/// Returns `deflect` after the guard goes up.
fn press(mut deflect: Deflect) -> Deflect {
    deflect.step((Act::Ready, Act::Guard(0.0)), FRAME);
    deflect
}

/// Returns `deflect` after a tap of the guard: raised, held for `held` seconds, then let down for
/// `rest` seconds.
fn tap(deflect: Deflect, held: f32, rest: f32) -> Deflect {
    let mut deflect = press(deflect);
    deflect.step((Act::Guard(0.0), Act::Guard(held)), held);
    deflect.step((Act::Guard(held), Act::Ready), rest);
    deflect
}

/// Returns a guard raised `t` seconds ago after the presses of `deflect`.
fn guard(deflect: Deflect, t: f32) -> Strike {
    Strike {
        act: Act::Guard(t),
        deflect,
        ..Strike::default()
    }
}

/// A guard raised in its own time parries over the whole window; tapped again within half a second
/// it parries over a third of it, and a third tap parries nothing.
#[test]
fn spamming_the_guard_shrinks_the_parry_window() {
    let fresh = press(Deflect::default());
    assert_eq!(fresh.share(), 1.0);
    assert!(guard(fresh, 0.9 * PARRY).parries(PARRY));
    let second = press(tap(Deflect::default(), 0.05, 0.05));
    assert_eq!(second.share(), SPAM_SHARE[1]);
    assert!(!guard(second, 0.5 * PARRY).parries(PARRY));
    assert!(guard(second, 0.2 * PARRY).parries(PARRY));
    let third = press(tap(tap(Deflect::default(), 0.05, 0.05), 0.05, 0.05));
    assert_eq!(third.share(), 0.0);
    assert!(!guard(third, 0.0).parries(PARRY));
}

/// The penalty clears once the guard rests for half a second, and at once after a parry landed.
#[test]
fn the_penalty_clears_after_a_rest_or_a_parry() {
    let rested = press(tap(Deflect::default(), 0.05, SPAM));
    assert_eq!(rested.share(), 1.0);
    let mut parried = press(tap(Deflect::default(), 0.05, 0.05));
    assert!(parried.share() < 1.0);
    parried.clear();
    assert_eq!(press(parried).share(), 1.0);
}
