//! The mining branch: the ladder of the pickaxes, each rung made from the ore the rung under it
//! breaks, and each node saying what its pick opens, as the pick recipes do.

use super::super::deed::Deed;
use super::super::node::{Branch, Node};
use super::ROOT;
use crate::ui::Icon;

/// The branch of every node of this file.
const B: Branch = Branch::Mine;

/// The mining branch, each node after its parent.
pub const NODES: [Node; 6] = [
    Node::new(
        B,
        [
            "stone_pick",
            "Stone pick",
            "Make a basalt or flint pickaxe, which breaks copper and digs to 2.5 m.",
        ],
        Icon::Crush,
        &[ROOT],
        (Deed::Pick, 1),
    ),
    Node::new(
        B,
        [
            "copper",
            "Copper",
            "Carry copper, or another ore only a pickaxe breaks.",
        ],
        Icon::Crystal,
        &["stone_pick"],
        (Deed::Ore, 2),
    ),
    Node::new(
        B,
        [
            "copper_pick",
            "Copper pick",
            "Make a copper pickaxe, which breaks siderite and digs to 4.5 m.",
        ],
        Icon::Crush,
        &["copper"],
        (Deed::Pick, 2),
    ),
    Node::new(
        B,
        [
            "siderite_pick",
            "Iron pick",
            "Make a pickaxe of meteoric iron, which breaks corundum and digs to 6.5 m.",
        ],
        Icon::Crush,
        &["copper_pick"],
        (Deed::Pick, 3),
    ),
    Node::new(
        B,
        [
            "corundum_pick",
            "Corundum pick",
            "Make a corundum pickaxe, which breaks moissanite and digs to 8.5 m.",
        ],
        Icon::Crush,
        &["siderite_pick"],
        (Deed::Pick, 4),
    ),
    Node::new(
        B,
        [
            "diamond_pick",
            "Diamond hard",
            "Make a moissanite or lonsdaleite pickaxe, which digs as deep as you like.",
        ],
        Icon::Crystal,
        &["corundum_pick"],
        (Deed::Pick, 5),
    ),
];
