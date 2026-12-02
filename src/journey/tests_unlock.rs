//! Tests of unlocking as a rule: a locked node waits for its needs, one deed can open a chain in
//! the order of the tree, and an achievement is told as a great toast.

use super::judge::{achieved, unlock};
use super::node::Standing;
use super::progress::Progress;
use super::tree;
use crate::ui::Weight;

/// A node whose needs are not done waits, however far its deed went, and unlocks as soon as
/// they are done.
#[test]
fn a_locked_node_waits_for_its_needs() {
    let node = tree::find("planks").expect("the planks node");
    let mut progress = Progress::default();
    progress.raise(node.deed, 9);
    assert!(unlock(&mut progress).is_empty());
    assert_eq!(progress.standing(node), Standing::Locked);
    progress.done.insert("first_wood".to_string());
    let unlocked = unlock(&mut progress);
    assert_eq!(
        unlocked.iter().map(|node| node.id).collect::<Vec<_>>(),
        ["planks"]
    );
    assert!(unlock(&mut progress).is_empty());
}

/// One deed can open a chain: a node unlocks, and what it opens unlocks after it, in order.
#[test]
fn unlocking_follows_the_tree() {
    let mut progress = Progress::default();
    for node in tree::nodes() {
        progress.raise(node.deed, node.count);
    }
    let unlocked = unlock(&mut progress);
    assert_eq!(unlocked.len(), tree::len());
    assert_eq!(unlocked[0].id, tree::ROOT);
    for (at, node) in unlocked.iter().enumerate() {
        let before = |need: &&str| unlocked[..at].iter().any(|done| done.id == **need);
        assert!(node.needs.iter().all(before), "{} came too soon", node.id);
    }
}

/// An achievement is told with its icon, its name and its sentence, as a great toast.
#[test]
fn an_achievement_is_a_great_toast() {
    let node = tree::find("orbit").expect("the orbit node");
    let toast = achieved(node);
    assert_eq!(toast.weight, Weight::Great);
    assert_eq!((toast.icon, toast.title.as_str()), (node.icon, node.name));
    assert_eq!(toast.detail.as_deref(), Some(node.sentence));
}
