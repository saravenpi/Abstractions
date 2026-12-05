//! The default quests: a chain of steps along the tree, from the first steps to the first orbit,
//! then to another world and back, and on to what the workbench makes for the next trip. One
//! step is current at a time. A step suggests and never blocks: it is met when its achievement
//! unlocks, however the player got there, and the player may skip it.

use bevy::prelude::KeyCode;

use super::progress::Progress;
use super::tree;
use crate::ui::{KeyLine, KeySlot, bound};

/// The key a step asks the player to press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// The key that opens the journey.
    Journey,
    /// The key of the first hotbar slot.
    Slot,
    /// The key that opens the pack.
    Pack,
    /// The key that opens the field guide.
    Guide,
    /// The jump key.
    Jump,
    /// The key of the upward thrusters of the ship.
    Rise,
    /// The left mouse button, which breaks and digs.
    Left,
    /// The right mouse button, which places, uses and cuts.
    Right,
    /// The key that opens the map.
    Map,
    /// The key that hands the place picked on the map to the autopilot.
    Go,
}

impl Press {
    /// Returns the key as a slot of a key line, so a rebound key shows as it is bound.
    pub fn slot(self) -> KeySlot {
        match self {
            Press::Journey => bound(|keys| keys.journey),
            Press::Slot => KeySlot::Fixed(KeyCode::Digit1),
            Press::Pack => bound(|keys| keys.pack),
            Press::Guide => bound(|keys| keys.guide),
            Press::Jump => bound(|keys| keys.jump),
            Press::Rise => bound(|keys| keys.ship.rise),
            Press::Left => KeySlot::Named("Left click"),
            Press::Right => KeySlot::Named("Right click"),
            Press::Map => bound(|keys| keys.map),
            Press::Go => bound(|keys| keys.engage),
        }
    }
}

/// One step of the chain.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Step {
    /// The id of the achievement that meets the step.
    pub node: &'static str,
    /// What to do, with a `{}` where the key is named, or the place to go.
    pub words: &'static str,
    /// The key the words name, if any.
    pub press: Option<Press>,
}

impl Step {
    /// Returns the step that the achievement `node` meets.
    const fn new(node: &'static str, words: &'static str, press: Option<Press>) -> Self {
        Self { node, words, press }
    }

    /// Returns the words of the step as a line that names its key.
    pub fn line(&self) -> KeyLine {
        KeyLine::new(self.words, self.press.map(Press::slot))
    }
}

/// The steps, in order: the first hour up to orbit, then the way to another world and back, then
/// what to make for the next trip.
pub static CHAIN: [Step; 27] = [
    Step::new(
        "journey",
        "Press {} to open your journey",
        Some(Press::Journey),
    ),
    Step::new(
        "hold_tool",
        "Press {} to hold your javelin",
        Some(Press::Slot),
    ),
    Step::new(
        "first_stone",
        "Look at a rock and hold {}",
        Some(Press::Left),
    ),
    Step::new(
        "first_wood",
        "Look at a tree and hold {}",
        Some(Press::Left),
    ),
    Step::new(
        "planks",
        "Press {} and saw a log into planks",
        Some(Press::Pack),
    ),
    Step::new(
        "workbench",
        "Hold a workbench and {} to place it",
        Some(Press::Right),
    ),
    Step::new(
        "first_tool",
        "{} the bench, make an axe",
        Some(Press::Right),
    ),
    Step::new(
        "stone_pick",
        "Press {} and make a stone pickaxe",
        Some(Press::Pack),
    ),
    Step::new(
        "copper",
        "Dig pits with {} and follow a coloured band to copper",
        Some(Press::Left),
    ),
    Step::new(
        "copper_pick",
        "Press {} and make a copper pickaxe",
        Some(Press::Pack),
    ),
    Step::new("first_animal", "Walk up to an animal", None),
    Step::new(
        "field_guide",
        "Press {} to read about it",
        Some(Press::Guide),
    ),
    Step::new("first_cut", "Bring one down, {} to cut", Some(Press::Right)),
    Step::new("wings", "Jump off a height, {} again", Some(Press::Jump)),
    Step::new("board", "Go to your ship and {} it", Some(Press::Right)),
    Step::new("liftoff", "Hold {} to lift off", Some(Press::Rise)),
    Step::new("space", "Climb until the sky turns black", None),
    Step::new("orbit", "Fly fast along the horizon", None),
    Step::new("map", "Press {} to open the map", Some(Press::Map)),
    Step::new(
        "course",
        "In the ship, pick a world on the map and press {}",
        Some(Press::Go),
    ),
    Step::new(
        "offworld",
        "Land on another planet or a moon and step out",
        None,
    ),
    Step::new("homecoming", "Fly back and land on your home planet", None),
    Step::new("armor", "Make a piece of armour and wear it", None),
    Step::new(
        "chest",
        "Hold a chest and {} to place it",
        Some(Press::Right),
    ),
    Step::new("backpack", "Sew a backpack from hide and wear it", None),
    Step::new("gun", "Make a firearm", None),
    Step::new(
        "siderite_pick",
        "Dig below 2 m for a siderite vein, make a siderite pickaxe",
        None,
    ),
];

/// Returns the current step: the first one that is neither met nor skipped. Nothing once the
/// chain is over.
pub fn current(progress: &Progress) -> Option<&'static Step> {
    CHAIN
        .iter()
        .find(|step| !progress.is_done(step.node) && !progress.skipped.contains(step.node))
}

/// Skips the current step and returns it, or nothing when the chain is over.
pub fn skip(progress: &mut Progress) -> Option<&'static Step> {
    let step = current(progress)?;
    progress.skipped.insert(step.node.to_string());
    Some(step)
}

/// Returns the place of the current step in the chain, counted from 1, and the length of the
/// chain. Past the last step the place is one more than the length.
pub fn place(progress: &Progress) -> (usize, usize) {
    let at = current(progress)
        .and_then(|step| CHAIN.iter().position(|other| other.node == step.node))
        .unwrap_or(CHAIN.len());
    (at + 1, CHAIN.len())
}

/// Returns the heading of the current step `step`: its place in the chain and the name of its
/// achievement, as in "Step 3 of 15: Stone in hand".
pub fn title(step: &Step, progress: &Progress) -> String {
    let (at, of) = place(progress);
    let name = tree::find(step.node).map_or("", |node| node.name);
    format!("Step {at} of {of}: {name}")
}
