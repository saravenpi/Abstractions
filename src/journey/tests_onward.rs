//! Tests of the quests past orbit: the chain goes on to another world and back, then to what
//! the workbench makes, and a moon counts as another world. Also the words of the steps that
//! name a tool: the javelin of the kit and the axe of the catalogue.

use super::progress::Progress;
use super::quest::CHAIN;
use super::tree;
use crate::craft::build::catalog::catalog;
use crate::universe::BodyId;

/// The chain goes on past orbit: the map, a course, a walk on another world and the flight
/// home, then armour, a chest, a backpack, a firearm and the iron pick. No step asks for a boss.
#[test]
fn the_chain_goes_on_past_orbit() {
    let orbit = CHAIN.iter().position(|step| step.node == "orbit");
    let after: Vec<_> = CHAIN[orbit.expect("the orbit step") + 1..]
        .iter()
        .map(|step| step.node)
        .collect();
    let away = ["map", "course", "offworld", "homecoming"];
    let made = ["armor", "chest", "backpack", "gun", "siderite_pick"];
    assert_eq!(after, [away.as_slice(), made.as_slice()].concat());
    assert!(CHAIN.iter().all(|step| step.node != "boss"));
}

/// A walk on a moon meets the step of another world, as a walk on a planet does, and a walk at
/// home alone does not.
#[test]
fn a_moon_counts_as_another_world() {
    let home = BodyId::default();
    let moon = BodyId { moon: 1, ..home };
    let planet = BodyId {
        index: home.index + 1,
        ..home
    };
    let node = tree::find("offworld").expect("the node");
    for other in [moon, planet] {
        let mut progress = Progress::default();
        progress.walk(home, home);
        assert!(progress.level(node.deed) < node.count);
        progress.walk(other, home);
        assert_eq!(progress.level(node.deed), node.count, "{other:?}");
    }
}

/// The step that draws the first tool names the javelin of the kit, and the step of the first
/// tool asks for an axe, a recipe of the catalogue the kit does not already give.
#[test]
fn the_steps_name_the_javelin_and_the_axe() {
    let words = |node: &str| {
        CHAIN
            .iter()
            .find(|step| step.node == node)
            .map(|step| step.words)
    };
    let held = words("hold_tool").expect("the step of the held tool");
    assert!(
        held.ends_with("javelin") && !held.contains("spear"),
        "{held}"
    );
    let made = words("first_tool").expect("the step of the first tool");
    assert!(made.ends_with("make an axe"), "{made}");
    assert!(
        catalog()
            .iter()
            .any(|bp| bp.id == "axe" && bp.name == "Axe")
    );
}
