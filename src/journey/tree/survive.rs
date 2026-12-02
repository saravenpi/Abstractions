//! The root of the tree and its survive branch: tools, stone, wood, the workbench and what is
//! made at it.

use super::super::deed::Deed;
use super::super::node::{Branch, Node};
use super::ROOT;
use crate::ui::Icon;

/// The branch of every node of this file.
const B: Branch = Branch::Survive;

/// The landing, then the survive branch, each node after its parent.
pub const NODES: [Node; 15] = [
    Node::new(
        B,
        [ROOT, "Awake", "Your robot woke on its home planet."],
        Icon::Power,
        &[],
        (Deed::Woke, 1),
    ),
    Node::new(
        B,
        [
            "journey",
            "The plan",
            "Open your journey and see what lies ahead.",
        ],
        Icon::Route,
        &[ROOT],
        (Deed::Journal, 1),
    ),
    Node::new(
        B,
        ["hold_tool", "Armed", "Hold a tool from your hotbar."],
        Icon::Pierce,
        &[ROOT],
        (Deed::Held, 1),
    ),
    Node::new(
        B,
        [
            "home_workshop",
            "Home bench",
            "Stand at the workshop under the canopy of your base.",
        ],
        Icon::Home,
        &["hold_tool"],
        (Deed::Workshop, 1),
    ),
    Node::new(
        B,
        ["first_stone", "Stone in hand", "Break a piece off a rock."],
        Icon::Terrain,
        &["hold_tool"],
        (Deed::Stone, 1),
    ),
    Node::new(
        B,
        [
            "rock_kinds",
            "Rock hound",
            "Carry five kinds of stone at once.",
        ],
        Icon::Crystal,
        &["first_stone"],
        (Deed::Stone, 5),
    ),
    Node::new(
        B,
        ["first_wood", "Timber", "Chop a log off a tree."],
        Icon::Tree,
        &["first_stone"],
        (Deed::Log, 1),
    ),
    Node::new(
        B,
        ["planks", "Sawn straight", "Saw a log into planks."],
        Icon::Segments,
        &["first_wood"],
        (Deed::Plank, 1),
    ),
    Node::new(
        B,
        ["torch", "Night light", "Stand a torch on the ground."],
        Icon::Light,
        &["planks"],
        (Deed::Torch, 1),
    ),
    Node::new(
        B,
        [
            "workbench",
            "Set up shop",
            "Make a workbench and put it on the ground.",
        ],
        Icon::Workshop,
        &["planks"],
        (Deed::Bench, 1),
    ),
    Node::new(
        B,
        ["first_tool", "Toolmaker", "Make a tool of your own."],
        Icon::Crush,
        &["workbench"],
        (Deed::Tool, 1),
    ),
    Node::new(
        B,
        ["gun", "Powder", "Make a firearm."],
        Icon::Zone,
        &["first_tool"],
        (Deed::Gun, 1),
    ),
    Node::new(
        B,
        ["chest", "Stowed", "Put a chest on the ground."],
        Icon::Yield,
        &["workbench"],
        (Deed::Chest, 1),
    ),
    Node::new(
        B,
        ["armor", "Plated", "Wear a piece of armour."],
        Icon::Shield,
        &["workbench"],
        (Deed::Armor, 1),
    ),
    Node::new(
        B,
        [
            "full_armor",
            "Head to toe",
            "Wear armour on your head, chest, legs and feet.",
        ],
        Icon::User,
        &["armor"],
        (Deed::Armor, 4),
    ),
];

/// The survive nodes that also need a hunt, read after the creatures branch so every need comes
/// first. On the screen they still hang from the workbench, their first need.
pub const FROM_HIDE: [Node; 1] = [Node::new(
    B,
    ["backpack", "More room", "Wear a backpack sewn from hide."],
    Icon::Pack,
    &["workbench", "first_cut"],
    (Deed::Bag, 1),
)];
