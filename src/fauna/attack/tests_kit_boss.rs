//! Tests of the close attacks of the largest animal against the 6 m test boss: the crush covers the
//! ground under its belly and a jump does not clear it, the kick strikes by its legs and not under the
//! belly nor in front, the tail of a charge sweeps its flank and behind it and not ahead, and the spike
//! line of a rift strikes a robot that jumps and misses one that steps aside, and a slam or a rear
//! bucks off a robot riding the back and not one that jumped off.

use bevy::math::{DQuat, DVec3, Vec2, Vec3};

use super::boss_crush::crushes;
use super::boss_kick::{kicks, reach};
use super::boss_rift::{Rift, erupts};
use super::boss_tail::lashes;
use super::buck::{bucks, top};
use super::kit::apex;
use super::kit::tune::{RIDE_CLEAR, RIFT_HIGH, RIFT_WIDE};
use super::rig::{G, drawn, flat, on, open, robot};
use super::span::Drawn;
use crate::fauna::place::Spot;
use crate::player::BODY_RADIUS;

/// The boss at the origin, facing -z.
const AT: (Vec3, Vec2) = (Vec3::ZERO, Vec2::NEG_Y);

/// Returns the middle of a robot whose soles are at `(x, y, z)`.
fn middle(x: f32, y: f32, z: f32) -> Vec3 {
    let [rod] = robot(x, y, z);
    0.5 * (rod.from + rod.to)
}

/// A robot under the belly is crushed, standing or at the top of its jump; one a metre past the side
/// of the body, which ran out, is not.
#[test]
fn a_crush_covers_the_belly_and_a_jump_does_not_clear_it() {
    let (body, rest) = drawn("boss");
    let boss = Drawn {
        body: &body,
        rest: &rest,
    };
    let ground = on(&flat, &open, None);
    let girth = boss.spine().2;
    assert!(
        crushes(&ground, &boss, AT, &robot(0.0, 0.0, 0.0)),
        "under the belly"
    );
    assert!(
        crushes(&ground, &boss, AT, &robot(0.0, apex(G), 0.0)),
        "a jump does not clear it"
    );
    assert!(
        !crushes(&ground, &boss, AT, &robot(girth + 1.0, 0.0, 0.0)),
        "it ran out"
    );
}

/// A robot by the legs is kicked, even at the top of its jump; one under the belly, one in front of
/// the head and one past the reach of the hooves are not.
#[test]
fn a_kick_strikes_by_the_legs_and_not_under_the_belly() {
    let (body, rest) = drawn("boss");
    let boss = Drawn {
        body: &body,
        rest: &rest,
    };
    let ground = on(&flat, &open, None);
    let skirt = reach(&boss, AT, 0.0);
    let side = 0.5 * (skirt.reach.0 + skirt.reach.1);
    let ahead = boss.fore() + side;
    assert!(
        kicks(&ground, &boss, AT, &robot(side, 0.0, 0.0)),
        "by the legs"
    );
    assert!(
        kicks(&ground, &boss, AT, &robot(-side, apex(G), 0.0)),
        "a jump does not clear it"
    );
    assert!(
        !kicks(&ground, &boss, AT, &robot(0.0, 0.0, 0.0)),
        "under the belly"
    );
    assert!(
        !kicks(&ground, &boss, AT, &robot(0.0, 0.0, -ahead)),
        "in front"
    );
    assert!(
        !kicks(&ground, &boss, AT, &robot(skirt.reach.1 + 1.0, 0.0, 0.0)),
        "out of reach"
    );
}

/// After a charge the tail sweeps a robot behind the body and at its flank, and not one ahead of it
/// nor one past its tip; a body with no tail sweeps nothing.
#[test]
fn the_tail_of_a_charge_sweeps_behind_and_not_ahead() {
    let (body, rest) = drawn("boss");
    let tail = Drawn {
        body: &body,
        rest: &rest,
    }
    .tail();
    let ground = on(&flat, &open, None);
    let near = 0.8 * tail;
    assert!(tail > 1.0, "the boss has a tail");
    assert!(lashes(&ground, AT, tail, &robot(0.0, 0.0, near)), "behind");
    assert!(
        lashes(&ground, AT, tail, &robot(near, 0.0, 0.0)),
        "at the flank"
    );
    assert!(!lashes(&ground, AT, tail, &robot(0.0, 0.0, -near)), "ahead");
    assert!(
        !lashes(&ground, AT, tail, &robot(0.0, 0.0, tail + 1.0)),
        "past its tip"
    );
    assert!(!lashes(&ground, AT, 0.0, &robot(0.0, 0.0, near)), "no tail");
}

/// The head of a spike line passing 5 m out strikes a robot on its line, standing or at the top of its
/// jump; a robot one step aside of the line, and one it has not reached yet, are not struck.
#[test]
fn a_rift_strikes_through_a_jump_and_misses_a_sidestep() {
    let rift = Rift {
        spot: Spot {
            origin: DVec3::ZERO,
            rot: DQuat::IDENTITY,
        },
        from: Vec2::ZERO,
        way: Vec2::NEG_Y,
        run: 6.0,
        reach: 36.0,
        high: RIFT_HIGH * apex(G),
        next: 0.0,
        struck: false,
    };
    let aside = RIFT_WIDE + BODY_RADIUS + 0.1;
    assert!(
        erupts(&rift, 4.0, middle(0.0, 0.0, -5.0), 0.0),
        "on the line"
    );
    assert!(
        erupts(&rift, 4.0, middle(0.0, apex(G), -5.0), 0.0),
        "a jump does not clear it"
    );
    assert!(
        !erupts(&rift, 4.0, middle(aside, 0.0, -5.0), 0.0),
        "a step aside"
    );
    assert!(
        !erupts(&rift, 4.0, middle(0.0, 0.0, -10.0), 0.0),
        "not reached yet"
    );
}

/// A robot standing on the back of the boss is bucked off by its slam or its rear; one that jumped a
/// metre clear of the hide, one beside the body and one under the belly on the ground are not.
#[test]
fn a_slam_bucks_off_a_rider_and_not_one_that_jumped() {
    let (body, rest) = drawn("boss");
    let boss = Drawn {
        body: &body,
        rest: &rest,
    };
    let ground = on(&flat, &open, None);
    let hide = top(&boss).max(body.height);
    let girth = boss.spine().2;
    assert!(
        bucks(&ground, &boss, AT, &robot(0.0, hide, 0.0)),
        "on its back"
    );
    assert!(
        !bucks(
            &ground,
            &boss,
            AT,
            &robot(0.0, hide + RIDE_CLEAR + 1.0, 0.0)
        ),
        "jumped clear"
    );
    assert!(
        !bucks(&ground, &boss, AT, &robot(girth + 2.0, hide, 0.0)),
        "beside it"
    );
    assert!(
        !bucks(&ground, &boss, AT, &robot(0.0, 0.0, 0.0)),
        "under the belly"
    );
}
