//! Tests of the quest chain: it walks the tree in an order the tree allows, one step is current
//! at a time, an achievement advances it however it was earned, a step can be skipped, and the
//! words of a step name the key as it is bound.

use bevy::prelude::KeyCode;

use super::hud::WIDTH;
use super::progress::Progress;
use super::quest::{CHAIN, current, place, skip, title};
use super::tree;
use crate::settings::{KeyLabels, Keymap};
use crate::ui::Role;

/// Marks the achievement of the step at `at` of the chain as done.
fn meet(progress: &mut Progress, at: usize) {
    progress.done.insert(CHAIN[at].node.to_string());
}

/// Every step names a node of the tree, no node twice, and the chain ends at the iron pick.
#[test]
fn the_chain_walks_the_tree() {
    let mut seen = Vec::new();
    for step in &CHAIN {
        assert!(
            tree::find(step.node).is_some(),
            "{} is not a node",
            step.node
        );
        assert!(!seen.contains(&step.node), "{} comes twice", step.node);
        seen.push(step.node);
    }
    assert_eq!(CHAIN[0].node, "journey");
    assert_eq!(CHAIN[CHAIN.len() - 1].node, "siderite_pick");
}

/// Followed in order the chain never asks for a locked node: what a step needs was met by an
/// earlier step or is the landing.
#[test]
fn the_chain_can_be_followed_in_order() {
    let mut met = vec![tree::ROOT];
    for step in &CHAIN {
        let node = tree::find(step.node).expect("a node");
        let open = node.needs.iter().all(|need| met.contains(need));
        assert!(open, "{} needs {:?} before it", step.node, node.needs);
        met.push(step.node);
    }
}

/// The current step is the first one not met; meeting it moves to the next, and the last one
/// met ends the chain.
#[test]
fn the_chain_advances_one_step_at_a_time() {
    let mut progress = Progress::default();
    for (at, step) in CHAIN.iter().enumerate() {
        assert_eq!(current(&progress), Some(step));
        assert_eq!(place(&progress), (at + 1, CHAIN.len()));
        meet(&mut progress, at);
    }
    assert_eq!(current(&progress), None);
    assert_eq!(place(&progress), (CHAIN.len() + 1, CHAIN.len()));
}

/// An achievement earned out of order is not asked for again: the chain steps over it.
#[test]
fn a_step_met_early_is_stepped_over() {
    let mut progress = Progress::default();
    meet(&mut progress, 1);
    meet(&mut progress, 2);
    assert_eq!(current(&progress), Some(&CHAIN[0]));
    meet(&mut progress, 0);
    assert_eq!(current(&progress), Some(&CHAIN[3]));
}

/// A skipped step is passed without being done: the node stays to be unlocked, and nothing
/// blocks the next step.
#[test]
fn a_step_can_be_skipped() {
    let mut progress = Progress::default();
    assert_eq!(skip(&mut progress), Some(&CHAIN[0]));
    assert_eq!(current(&progress), Some(&CHAIN[1]));
    assert!(!progress.is_done(CHAIN[0].node));
    for _ in 1..CHAIN.len() {
        assert!(skip(&mut progress).is_some());
    }
    assert_eq!(current(&progress), None);
    assert_eq!(skip(&mut progress), None);
    assert!(progress.done.is_empty());
}

/// A step names its key as it is bound: rebinding the key changes the words.
#[test]
fn a_step_names_the_key_as_bound() {
    let labels = KeyLabels::default();
    let mut keys = Keymap::default();
    let usual = CHAIN[0].line().words(&keys, &labels);
    assert_eq!(usual, "Press P to open your journey");
    keys.journey = KeyCode::KeyY;
    let rebound = CHAIN[0].line().words(&keys, &labels);
    assert_eq!(rebound, "Press Y to open your journey");
    assert!(
        CHAIN
            .iter()
            .all(|step| step.press.is_some() == step.words.contains("{}"))
    );
}

/// The words of every step fit on two lines of the tracker with a key name of six letters,
/// and the title of a step on one.
#[test]
fn the_words_fit_the_tracker() {
    let across = (WIDTH / Role::Small.glyph()) as usize;
    let progress = Progress::default();
    for step in &CHAIN {
        let words = step.words.replace("{}", "Escape");
        assert!(words.len() <= 2 * across - 8, "{words} is too long");
        assert!(!words.contains('\u{2014}'));
    }
    let longest = CHAIN.iter().map(|step| title(step, &progress).len()).max();
    assert!(
        longest.unwrap_or(0) <= across - 4,
        "{longest:?} letters in {across}"
    );
}
