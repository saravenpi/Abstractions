//! Tests of the passes the camera carries during the pipeline warm-up.

use super::other;

/// The warm-up draws with the passes the camera does not carry where it stands, so both sets
/// have their pipelines before the player climbs: no occlusion and no prepass for a camera on
/// the ground, both for one that loads high up, and with the setting off the prepasses alone.
#[test]
fn the_warm_up_draws_with_the_other_passes() {
    assert_eq!(other(true, (true, true)), (false, false));
    assert_eq!(other(true, (false, false)), (true, true));
    assert_eq!(other(false, (false, false)), (false, true));
    assert_eq!(other(false, (false, true)), (false, false));
    for allowed in [true, false] {
        for here in [(true, true), (false, false), (false, true)] {
            let there = other(allowed, here);
            assert_ne!(there, here);
            assert!(there.1 || !there.0, "occlusion needs its prepasses");
            assert!(allowed || !there.0, "the setting is off");
        }
    }
}
