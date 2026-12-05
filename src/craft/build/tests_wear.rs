//! Tests of joint life, wear counting and the life of an edge.

use super::rig::{earth, example};
use super::*;
use crate::craft::matter::Mineral;

/// A bound head lasts longer than a bare friction fit, and a missing counterweight never breaks.
#[test]
fn bindings_hold_heads() {
    let bound = example(Form::Edge, Mineral::Flint.material());
    let bare = Build {
        binding: None,
        ..bound
    };
    let (a, b) = (
        lives(&bound, &swing(&bound, &earth())),
        lives(&bare, &swing(&bare, &earth())),
    );
    assert!(a[Joint::Head as usize] > b[Joint::Head as usize]);
    assert!(a[Joint::Counterweight as usize] > 1.0e9);
}

/// Wear counts every blow on every joint. The edge is dull once it has taken the blows of its
/// life, not one before, and dressing it starts that life again and leaves the other joints.
#[test]
fn an_edge_dulls_at_its_life_and_dressing_restores_it() {
    let lives = [500.0, f32::INFINITY, 3.0, 40.0];
    let mut wear = Wear::default();
    assert!(!wear.dull(&lives) && wear.edge(&lives) == 0.0);
    (0..2).for_each(|_| wear.hit());
    assert!(!wear.dull(&lives));
    wear.hit();
    assert!(wear.dull(&lives) && wear.edge(&lives) == 1.0);
    wear.repair(Joint::Edge);
    assert!(!wear.dull(&lives) && wear.edge(&lives) == 0.0);
    assert_eq!(wear.0, [3, 3, 0, 3]);
}

/// The life of an edge follows the toughness of its mineral, K_IC to the sixth: flint, basalt,
/// copper, corundum, siderite, lonsdaleite in that order, basalt at 64 blows. The most brittle
/// edges, obsidian and ice, are held to the floor. A blade and a point have an edge, a block none.
#[test]
fn edge_life_follows_toughness_down_to_a_floor() {
    let edge = |mineral: Mineral| {
        let build = example(Form::Edge, mineral.material());
        lives(&build, &swing(&build, &earth()))[Joint::Edge as usize]
    };
    let ladder = [
        Mineral::Flint,
        Mineral::Basalt,
        Mineral::Copper,
        Mineral::Corundum,
        Mineral::Siderite,
        Mineral::Lonsdaleite,
    ]
    .map(edge);
    assert!(
        ladder.windows(2).all(|pair| pair[0] < pair[1]),
        "{ladder:?}"
    );
    assert!((ladder[1] - 64.0).abs() < 0.01, "{ladder:?}");
    assert_eq!(edge(Mineral::Obsidian), super::tune::EDGE_FLOOR);
    assert_eq!(edge(Mineral::Ice), super::tune::EDGE_FLOOR);
    let flint = Mineral::Flint.material();
    assert!(edged(&example(Form::Edge, flint)) && edged(&example(Form::Point, flint)));
    assert!(!edged(&example(Form::Mass, flint)));
}
