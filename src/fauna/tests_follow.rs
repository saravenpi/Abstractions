//! Tests of the follower's chase: a follower at rest eases onto its place instead of jumping between
//! standing and walking, and a small animal never catches up faster than it can run.

use bevy::prelude::*;

use super::chase::chase;

/// A follower whose owner stands asks for no speed on a tiny error, a speed that grows smoothly from
/// nothing as the error grows, and the full pull past a few centimetres more.
#[test]
fn a_follower_at_rest_eases_onto_its_place() {
    let way = Vec3::X;
    let ask = |gap: f32| chase(Vec3::ZERO, way * gap, (gap, 0.0), (3.0, true)).length();
    assert_eq!(ask(0.05), 0.0, "a follower crept on a tiny error");
    let mut last = 0.0;
    for step in 1..=40 {
        let now = ask(0.05 + step as f32 * 0.005);
        assert!(
            now >= last && now - last < 0.1,
            "the chase jumped from {last} to {now} m/s"
        );
        last = now;
    }
    assert!((ask(0.5) - 2.5).abs() < 1e-4, "full pull {} m/s", ask(0.5));
}

/// A small animal that runs at 1 m/s catches up at twice that at most, and a follower still keeps up
/// with an owner faster than its own top speed.
#[test]
fn a_follower_catches_up_within_its_legs() {
    let far = chase(Vec3::ZERO, Vec3::X * 5.0, (5.0, 0.0), (1.0, true));
    assert!(
        (far.length() - 2.0).abs() < 1e-4,
        "caught up at {} m/s",
        far.length()
    );
    let owner = Vec3::NEG_Z * 4.0;
    let kept = chase(owner, Vec3::X * 0.3, (0.3, 4.0), (1.0, true));
    assert!(
        kept.length() > 4.0,
        "fell behind an owner at 4 m/s: {}",
        kept.length()
    );
}
