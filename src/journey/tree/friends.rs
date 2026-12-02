//! The friends branch: a world other people can join, and the people in it.

use super::super::deed::Deed;
use super::super::node::{Branch, Node};
use super::ROOT;
use crate::ui::Icon;

/// The branch of every node of this file.
const B: Branch = Branch::Friends;

/// The friends branch, each node after its parent.
pub const NODES: [Node; 3] = [
    Node::new(
        B,
        [
            "shared",
            "Open door",
            "Open your world to your network, or join a server.",
        ],
        Icon::Wifi,
        &[ROOT],
        (Deed::Shared, 1),
    ),
    Node::new(
        B,
        ["company", "Company", "Play in a world with another player."],
        Icon::Users,
        &["shared"],
        (Deed::Company, 2),
    ),
    Node::new(
        B,
        [
            "party",
            "Full crew",
            "Play in a world with four players at once.",
        ],
        Icon::Swarm,
        &["company"],
        (Deed::Company, 4),
    ),
];
