//! Tests of the memory of an animal: while it senses its threat it knows where the threat is, and once
//! it does not, it keeps the place it last sensed it at until its awareness runs out.

use bevy::math::Vec3;

use super::judge::recalled;
use super::{Focus, Stance};

/// Returns a focus at `x` metres along the animal's frame, `aware` sure.
fn focus(x: f32, aware: f32) -> Option<Focus> {
    let at = Vec3::new(x, 0.0, 0.0);
    Some(Focus { at, aware })
}

/// An animal whose awareness of its threat rises or holds follows the threat to where it is now.
#[test]
fn a_sensed_threat_is_where_it_is() {
    let (_, kept) = recalled(focus(10.0, 0.5), (Stance::Approach, focus(14.0, 0.6)));
    assert_eq!(kept, focus(14.0, 0.6));
    let (_, full) = recalled(focus(10.0, 1.0), (Stance::Approach, focus(14.0, 1.0)));
    assert_eq!(full, focus(14.0, 1.0));
    let (_, first) = recalled(None, (Stance::Wary, focus(14.0, 0.3)));
    assert_eq!(first, focus(14.0, 0.3));
}

/// A hunter that loses its prey, its awareness draining, keeps going to the place it last sensed it
/// at, not to where the prey went, frame after frame, and forgets it with its awareness.
#[test]
fn a_lost_threat_stays_where_it_was_last_sensed() {
    let mut held = focus(10.0, 0.9);
    for frame in 1..=20 {
        let aware = 0.9 - 0.01 * frame as f32;
        let now = focus(10.0 + 3.0 * frame as f32, aware);
        let (stance, kept) = recalled(held, (Stance::Approach, now));
        assert_eq!((stance, kept), (Stance::Approach, focus(10.0, aware)));
        held = kept;
    }
    let (stance, gone) = recalled(held, (Stance::Calm, None));
    assert_eq!((stance, gone), (Stance::Calm, None));
}
