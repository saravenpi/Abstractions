//! Tests of the tails in the separation of creatures: a tail that lies in a neighbour pushes the two
//! apart, and a crowd with tails settles without overlap over the passes of one frame.

use bevy::math::{DVec3, Vec3};

use super::collide::actor::Actor;
use super::collide::pair::{separate_pair, settle};
use super::place::Spot;
use super::rig::planet;
use super::tests_collide::actor;
use crate::combat::Capsule;
use crate::combat::shape::apart;

/// Returns `body` with a tail `long` metres behind its rump along its axis, `rad` metres thick.
fn tailed(body: Actor, long: f64, rad: f32) -> Actor {
    let back = (body.tail - body.nose).normalize();
    Actor {
        lash: Some((body.tail, body.tail + back * long)),
        lash_rad: rad,
        ..body
    }
}

/// Returns the deepest metres the trunks or the tails of `a` and `b` overlap, trunk to trunk, trunk to
/// tail and tail to trunk, and 0 when they are apart.
fn overlap(a: &Actor, b: &Actor) -> f32 {
    let rod = |(from, to): (DVec3, DVec3), radius: f32| Capsule {
        from: (from - a.pos).as_vec3(),
        to: (to - a.pos).as_vec3(),
        radius,
    };
    let trunk = |x: &Actor| Some(rod((x.nose, x.tail), x.rad));
    let lash = |x: &Actor| x.lash.map(|ends| rod(ends, x.lash_rad));
    [
        (trunk(a), trunk(b)),
        (trunk(a), lash(b)),
        (lash(a), trunk(b)),
    ]
    .into_iter()
    .filter_map(|(p, q)| Some(-apart(&p?, &q?)))
    .fold(0.0, f32::max)
}

/// Returns the deepest overlap of any two bodies of `crowd`, in metres.
fn worst(crowd: &[Actor]) -> f32 {
    let mut most = 0.0_f32;
    for (i, a) in crowd.iter().enumerate() {
        for b in &crowd[i + 1..] {
            most = most.max(overlap(a, b));
        }
    }
    most
}

/// A body whose trunk is clear of its neighbour but whose tail tip lies in the flank of that neighbour
/// is pushed away from it, and the neighbour the other way, by less than the whole overlap: a tail
/// pushes softly.
#[test]
fn a_tail_in_the_flank_of_a_neighbour_pushes_both_apart() {
    let (_, globe, _) = planet(true);
    let spot = Spot::at(DVec3::Y, globe.radius());
    let bare = actor(spot, Vec3::ZERO, (1.0, 0.5), 100.0);
    let beside = actor(spot, Vec3::new(-3.0, 0.0, 0.3), (1.0, 0.5), 100.0);
    assert!(
        separate_pair(&bare, &beside).is_none(),
        "two trunks clear of each other pushed"
    );
    let long = tailed(bare, 2.5, 0.15);
    let deep = overlap(&long, &beside);
    let (pa, pb) = separate_pair(&long, &beside).expect("a tail tip in a flank");
    assert!(pa.y < 0.0 && pb.y > 0.0, "{pa} {pb}");
    let pushed = pa.length() + pb.length();
    assert!(
        pushed > 0.0 && pushed < deep,
        "pushed {pushed} m of {deep} m"
    );
}

/// Three animals crowded into each other, trunks in trunks and a tail in a flank, are pushed apart by
/// the passes of one frame until at most a few centimetres of overlap are left, none pushed far.
#[test]
fn a_crowd_with_tails_settles_without_overlap() {
    let (_, globe, _) = planet(true);
    let spot = Spot::at(DVec3::Y, globe.radius());
    let body = |x: f32, z: f32| {
        let trunk = actor(spot, Vec3::new(x, 0.0, z), (1.0, 0.5), 100.0);
        tailed(trunk, 2.0, 0.15)
    };
    let mut crowd = [body(0.0, 0.0), body(0.5, 0.6), body(-2.5, 0.3)];
    let before = worst(&crowd);
    assert!(before > 0.3, "the crowd starts apart: {before} m");
    settle(&mut crowd, |_, _| {});
    let after = worst(&crowd);
    assert!(after < 0.06, "{after} m of overlap left of {before} m");
    assert!(crowd.iter().all(|a| a.shift.length() < 1.0));
}
