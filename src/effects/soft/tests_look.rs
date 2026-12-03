//! Tests of the families of the soft sheet: a spark is a streak stretched along its flight and as wide
//! as it is given, hot gas cools from white-yellow through orange to a dim red, hot sprites carry the
//! code that makes them glow, and sparks fall and skip while drops end on their ground.

use bevy::prelude::*;

use super::heat::ramp;
use super::pool::{Soft, Sprite};
use super::quad::{View, billboard};
use super::sim::advance;
use super::streak::streak;
use super::tune::{HOT, STRETCH, TAIL};
use super::{Look, Puff};

/// The eye five metres in front of the origin, looking at it.
const VIEW: View = View {
    eye: Vec3::new(0.0, 0.0, 5.0),
    right: Vec3::X,
    up: Vec3::Y,
};

/// Returns the sprite a puff of `look` at the origin, flying at `velocity`, starts as a tenth of the
/// way through its life, over level ground a metre under it.
fn sprite(look: Look, velocity: Vec3) -> Sprite {
    let puff = Puff {
        at: Vec3::ZERO,
        velocity,
        radius: 0.03,
        grow: 0.0,
        life: 1.0,
        colour: [1.0, 0.9, 0.6],
        alpha: 1.0,
        ground: (Vec3::NEG_Y, Vec3::Y),
        look,
    };
    let mut soft = Soft::default();
    soft.start(&puff, Vec3::ZERO);
    let mut sprite = soft.sprites.into_iter().flatten().next().expect("a sprite");
    sprite.age = 0.1;
    sprite
}

/// A spark flying along x is drawn along x, as long as its flight over [`STRETCH`] seconds plus a
/// radius at each end, and across y exactly twice its radius; its head is brighter than its tail and
/// it carries the glowing code.
#[test]
fn a_streak_stretches_along_its_velocity_with_its_width() {
    let spark = sprite(Look::Spark, Vec3::X * 20.0);
    let quad = streak(&spark, &VIEW);
    let xs = quad.map(|c| c.at.x);
    let ys = quad.map(|c| c.at.y);
    let long =
        xs.iter().copied().fold(f32::MIN, f32::max) - xs.iter().copied().fold(f32::MAX, f32::min);
    let wide =
        ys.iter().copied().fold(f32::MIN, f32::max) - ys.iter().copied().fold(f32::MAX, f32::min);
    assert!(
        (long - (20.0 * STRETCH + 2.0 * 0.03)).abs() < 1e-4,
        "{long}"
    );
    assert!((wide - 2.0 * 0.03).abs() < 1e-4, "{wide}");
    assert!(quad.iter().all(|c| c.at.z.abs() < 1e-5), "it faces the eye");
    assert!((quad[0].colour[3] - TAIL * quad[2].colour[3]).abs() < 1e-5);
    assert!(quad.iter().all(|c| c.fade[1] <= HOT));
    let faster = streak(&sprite(Look::Spark, Vec3::X * 40.0), &VIEW);
    assert!(faster[2].at.x - faster[0].at.x > quad[2].at.x - quad[0].at.x);
}

/// Hot gas starts at its colour, is orange by a third of its life and a dim red at its end, dimmer at
/// every step.
#[test]
fn hot_gas_cools_from_white_yellow_through_orange_to_dim_red() {
    let start = [1.0, 0.95, 0.7];
    let light = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let (a, b, c) = (ramp(start, 0.0), ramp(start, 0.3), ramp(start, 1.0));
    assert_eq!(a, start);
    assert!(b[0] > b[1] && b[1] > b[2], "orange {b:?}");
    assert!(c[0] > 3.0 * c[1] && c[0] < 0.5, "dim red {c:?}");
    assert!(light(a) > light(b) && light(b) > light(c));
    let mid = ramp(start, 0.6);
    assert!(light(b) > light(mid) && light(mid) > light(c));
}

/// A hot puff glows: it carries the code at or under [`HOT`] and is coloured along the ramp; a cool puff
/// carries its height over the ground and its own colour.
#[test]
fn hot_puffs_glow_and_cool_puffs_are_lit() {
    let hot = billboard(&sprite(Look::Hot, Vec3::ZERO), &VIEW);
    assert!(hot.iter().all(|c| c.fade[1] <= HOT));
    assert_eq!(hot[0].colour[..3], ramp([1.0, 0.9, 0.6], 0.1));
    let cool = billboard(&sprite(Look::Gas, Vec3::ZERO), &VIEW);
    assert!(cool.iter().all(|c| c.fade[1] > 0.0));
    assert_eq!(cool[0].colour[..3], [1.0, 0.9, 0.6]);
}

/// A spark falls and skips off its ground, never under it; a drop ends where it meets its ground.
#[test]
fn sparks_skip_and_drops_end_on_their_ground() {
    let pull = (Vec3::new(0.0, -9.81, 0.0), 1.0);
    let mut spark = Some(sprite(Look::Spark, Vec3::new(3.0, -6.0, 0.0)));
    for _ in 0..40 {
        let Some(s) = spark else { break };
        assert!(s.at.y >= -1.0 - 1e-4, "under its ground at {}", s.at);
        spark = advance(s, pull, 1.0 / 60.0);
    }
    assert!(spark.is_some(), "a spark lives its life");
    let mut drop = Some(sprite(Look::Drop(0.9), Vec3::new(3.0, -6.0, 0.0)));
    let mut frames = 0;
    while let Some(d) = drop {
        drop = advance(d, pull, 1.0 / 60.0);
        frames += 1;
    }
    assert!(frames < 20, "the drop met its ground after {frames} frames");
}
