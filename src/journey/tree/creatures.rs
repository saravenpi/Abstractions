//! The creatures branch: meeting animals, reading about them and hunting them.

use super::super::deed::Deed;
use super::super::node::{Branch, Node};
use super::ROOT;
use crate::ui::Icon;

/// The branch of every node of this file.
const B: Branch = Branch::Creatures;

/// The creatures branch, each node after its parent.
pub const NODES: [Node; 8] = [
    Node::new(
        B,
        [
            "first_animal",
            "First contact",
            "Come within sight of an animal.",
        ],
        Icon::Animal,
        &[ROOT],
        (Deed::Animals, 1),
    ),
    Node::new(
        B,
        ["field_guide", "Field notes", "Open the field guide."],
        Icon::Guide,
        &["first_animal"],
        (Deed::Guide, 1),
    ),
    Node::new(
        B,
        [
            "naturalist",
            "Naturalist",
            "Meet five animal species of one planet.",
        ],
        Icon::Footprint,
        &["field_guide"],
        (Deed::Animals, 5),
    ),
    Node::new(
        B,
        [
            "alien_life",
            "Not alone",
            "Meet an animal on a world that is not home.",
        ],
        Icon::Life,
        &["naturalist"],
        (Deed::Alien, 1),
    ),
    Node::new(
        B,
        ["spear_throw", "Long arm", "Throw a spear."],
        Icon::Throw,
        &["first_animal"],
        (Deed::Thrown, 1),
    ),
    Node::new(
        B,
        [
            "first_cut",
            "Hunter",
            "Cut a part off an animal you brought down.",
        ],
        Icon::Cut,
        &["first_animal"],
        (Deed::Cuts, 1),
    ),
    Node::new(
        B,
        ["butcher", "Butcher", "Cut ten parts off animals."],
        Icon::Diet,
        &["first_cut"],
        (Deed::Cuts, 10),
    ),
    Node::new(
        B,
        [
            "boss",
            "Big game",
            "Bring down the largest animal of a planet.",
        ],
        Icon::Skull,
        &["first_cut"],
        (Deed::Boss, 1),
    ),
];
