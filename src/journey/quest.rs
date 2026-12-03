//! The default quests: the first hour as a chain of steps along the tree, from the first steps
//! to the first orbit. One step is current at a time. A step suggests and never blocks: it is
//! met when its achievement unlocks, however the player got there, and the player may skip it.

use bevy::prelude::KeyCode;

use super::progress::Progress;
use super::tree;
use crate::craft::pack::PICK_KEY;
use crate::ui::{KeyLine, KeySlot, bound};

/// The key a step asks the player to press.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Press {
    /// The key that opens the journey.
    Journey,
    /// The key of the first hotbar slot.
    Slot,
    /// The key that strikes a rock or a tree.
    Pick,
    /// The key that opens the pack.
    Pack,
    /// The key that boards, opens and cuts.
    Interact,
    /// The key that opens the field guide.
    Guide,
    /// The jump key.
    Jump,
    /// The key of the upward thrusters of the ship.
    Rise,
    /// The mouse button that places what is held.
    Place,
}

impl Press {
    /// Returns the key as a slot of a key line, so a rebound key shows as it is bound.
    pub fn slot(self) -> KeySlot {
        match self {
            Press::Journey => bound(|keys| keys.journey),
            Press::Slot => KeySlot::Fixed(KeyCode::Digit1),
            Press::Pick => KeySlot::Fixed(PICK_KEY),
            Press::Pack => bound(|keys| keys.pack),
            Press::Interact => bound(|keys| keys.ship.board),
            Press::Guide => bound(|keys| keys.guide),
            Press::Jump => bound(|keys| keys.jump),
            Press::Rise => bound(|keys| keys.ship.rise),
            Press::Place => KeySlot::Named("Right click"),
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

/// The first hour, in order.
pub static CHAIN: [Step; 18] = [
    Step::new(
        "journey",
        "Press {} to open your journey",
        Some(Press::Journey),
    ),
    Step::new(
        "hold_tool",
        "Press {} to hold your spear",
        Some(Press::Slot),
    ),
    Step::new(
        "first_stone",
        "Look at a rock and press {}",
        Some(Press::Pick),
    ),
    Step::new(
        "first_wood",
        "Look at a tree and press {}",
        Some(Press::Pick),
    ),
    Step::new(
        "planks",
        "Press {} and saw a log into planks",
        Some(Press::Pack),
    ),
    Step::new(
        "workbench",
        "Hold a workbench and {} to place it",
        Some(Press::Place),
    ),
    Step::new(
        "first_tool",
        "Press {} at the bench, make a tool",
        Some(Press::Interact),
    ),
    Step::new(
        "stone_pick",
        "Press {} and make a stone pickaxe",
        Some(Press::Pack),
    ),
    Step::new(
        "copper",
        "Aim at the ground, dig copper 0.6 m down with {}",
        Some(Press::Pick),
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
    Step::new(
        "first_cut",
        "Bring one down, press {} to cut",
        Some(Press::Interact),
    ),
    Step::new("wings", "Jump off a height, {} again", Some(Press::Jump)),
    Step::new(
        "board",
        "Go to your ship and press {}",
        Some(Press::Interact),
    ),
    Step::new("liftoff", "Hold {} to lift off", Some(Press::Rise)),
    Step::new("space", "Climb until the sky turns black", None),
    Step::new("orbit", "Fly fast along the horizon", None),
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
