//! Tests of the small invertebrates of assembled lives: how many of the animals of a lush world are
//! built on an outer shell or as a swarm, and how light they stay.

use super::tests::lives;
use crate::life::{Guild, Plan, Rung};

/// Returns true for a body plan of a small invertebrate.
fn invertebrate(plan: Plan) -> bool {
    matches!(plan, Plan::Segmented | Plan::Colonial)
}

/// On the worlds of skeletal and old life at least a quarter of the animal species are
/// invertebrates, and most of them weigh under a kilogram. The plan draws give them 5 of 14 on land
/// and swarms are never rebuilt on a skeleton; before, they had 3 of 12, almost every swarm and
/// about a third of the shelled bodies were rebuilt as skeletons, and the share was near a tenth.
#[test]
fn lush_worlds_hold_many_invertebrates() {
    let (mut animals, mut shelled, mut light) = (0usize, 0usize, 0usize);
    let lush = lives(300)
        .into_iter()
        .filter(|(_, _, life)| life.rung >= Rung::Skeletal);
    for (_, _, life) in lush {
        let eaters = life
            .species
            .iter()
            .filter(|s| s.role.guild != Guild::Producer);
        for s in eaters {
            animals += 1;
            if invertebrate(s.plan) {
                shelled += 1;
                light += usize::from(s.history.mass < 1.0);
            }
        }
    }
    let share = shelled as f32 / animals.max(1) as f32;
    println!("{shelled} invertebrates of {animals} animals, {share:.3}; {light} under 1 kg");
    assert!(animals > 200, "only {animals} animals");
    assert!(share >= 0.24, "{share}");
    assert!(light * 2 >= shelled, "{light} of {shelled} under 1 kg");
}
