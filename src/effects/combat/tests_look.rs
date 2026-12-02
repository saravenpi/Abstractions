//! Tests of the looks of a fight: every blow and every weight leaves a mark, heavier blows larger
//! ones, a guard its own cold mark, and the reduced flashes no flash over the picture.

use bevy::prelude::*;

use super::look::{Form, Plan, kept, of_hit, tint, weighed};
use super::moves::parry;
use super::tune::GUARD;
use crate::combat::{Blow, Hit, Weight};

/// Returns blow `i` of the eight.
fn blow(i: usize) -> Blow {
    match i {
        0 => Blow::Slash,
        1 => Blow::Pierce,
        2 => Blow::Blunt,
        3 => Blow::Shot,
        4 => Blow::Blast,
        5 => Blow::Bite,
        6 => Blow::Claw,
        _ => Blow::Spit,
    }
}

/// Returns weight `i` of the three, from the lightest.
fn weight(i: usize) -> Weight {
    match i {
        0 => Weight::Light,
        1 => Weight::Heavy,
        _ => Weight::Crushing,
    }
}

/// Returns a clean blow `b` of weight `w` on a surface facing up.
fn hit(b: usize, w: usize) -> Hit {
    Hit {
        by: Entity::PLACEHOLDER,
        on: Entity::PLACEHOLDER,
        at: Vec3::ZERO,
        normal: Vec3::Y,
        blow: blow(b),
        weight: weight(w),
        joules: 50.0,
        guarded: false,
        broke: false,
        killed: false,
    }
}

/// Returns true when `plan` holds a flash over the picture.
fn flashes(plan: &Plan) -> bool {
    plan.iter().flatten().any(|s| s.form == Form::Flash)
}

/// Every blow of every weight leaves a visible, short-lived mark first; the eight blows have eight
/// colours, and claws rake while a thrust has four spikes.
#[test]
fn every_blow_and_weight_leaves_a_mark() {
    for b in 0..8 {
        for w in 0..3 {
            let plan = of_hit(&hit(b, w));
            let lead = plan[0].expect("a lead mark");
            assert!(
                lead.size > 0.0 && lead.life > 0.0 && lead.life < 0.5,
                "{b} {w}"
            );
            assert!(plan.iter().flatten().count() >= 2, "{b} {w}");
        }
    }
    let tints: Vec<Vec3> = (0..8).map(|b| tint(&blow(b))).collect();
    for (i, a) in tints.iter().enumerate() {
        assert!(tints[i + 1..].iter().all(|b| a.distance(*b) > 0.1), "{i}");
    }
    assert_eq!(of_hit(&hit(6, 0))[0].map(|s| s.form), Some(Form::Rake));
    assert_eq!(of_hit(&hit(1, 0))[0].map(|s| s.form), Some(Form::Star(4)));
}

/// A heavier blow leaves a larger and longer mark, a ring from heavy on, and a flash only when it
/// crushes; a kill flashes and rings whatever its weight, and a blast lays its ring on the ground.
#[test]
fn heavier_blows_leave_more() {
    let sizes: Vec<f32> = (0..3).map(|w| weighed(&weight(w)).0).collect();
    assert!(sizes[0] < sizes[1] && sizes[1] < sizes[2]);
    let [light, heavy, crushing] = [0, 1, 2].map(|w| of_hit(&hit(0, w)));
    assert!(light[2].is_none() && heavy[2].is_some() && crushing[2].is_some());
    assert!(!flashes(&light) && !flashes(&heavy) && flashes(&crushing));
    let mut kill = hit(0, 0);
    kill.killed = true;
    assert!(flashes(&of_hit(&kill)) && of_hit(&kill)[2].is_some());
    let blast = of_hit(&hit(4, 0));
    assert_eq!(blast[2].map(|s| s.form), Some(Form::Floor));
}

/// A blow taken on a guard leaves the cold guard mark and no flash; a break adds a ring.
#[test]
fn a_guard_has_its_own_mark() {
    let mut guarded = hit(2, 2);
    guarded.guarded = true;
    let plan = of_hit(&guarded);
    assert_eq!(plan[0].map(|s| s.colour), Some(Vec3::from_array(GUARD)));
    assert!(!flashes(&plan) && plan[2].is_none());
    guarded.broke = true;
    assert!(of_hit(&guarded)[2].is_some());
}

/// Reduced flashes take every flash over the picture away and dim the rest; full keeps all.
#[test]
fn reduced_flashes_remove_the_flash() {
    for plan in [of_hit(&hit(4, 2)), parry()] {
        assert!(flashes(&plan));
        assert_eq!(kept(plan, true), plan);
        let calm = kept(plan, false);
        assert!(!flashes(&calm) && calm[0].is_some());
        let (was, now) = (plan[0].map(|s| s.colour), calm[0].map(|s| s.colour));
        assert!(now.zip(was).is_some_and(|(n, w)| n.length() < w.length()));
    }
}
