//! Tests of the tree as data: one root, no cycle, no orphan, ids that are unique, needs that
//! exist and come first, names that fit beside a tile, and deeds that are all asked for.

use std::collections::HashSet;

use super::deed::Deed;
use super::node::{Branch, Node};
use super::screen::layout::NAME_CHARS;
use super::tree::{self, ROOT};

/// Returns the ids of the nodes from `node` up to the node that needs nothing, following the
/// first need, or nothing when the walk does not end within the size of the tree.
fn climb(node: &Node) -> Option<Vec<&'static str>> {
    let mut path = vec![node.id];
    let mut at = *node;
    while let Some(parent) = at.needs.first() {
        if path.len() > tree::len() {
            return None;
        }
        at = *tree::find(parent)?;
        path.push(at.id);
    }
    Some(path)
}

/// The tree has about forty nodes and exactly one of them needs nothing: the landing.
#[test]
fn the_tree_has_one_root() {
    assert!((38..=48).contains(&tree::len()), "{} nodes", tree::len());
    let roots: Vec<_> = tree::nodes().filter(|node| node.needs.is_empty()).collect();
    assert_eq!(roots.len(), 1);
    assert_eq!(roots[0].id, ROOT);
    assert_eq!(tree::index(ROOT), Some(0));
    assert_eq!(tree::at(0).map(|node| node.id), Some(ROOT));
}

/// No two nodes share an id or a name, and an id is plain lowercase that never needs changing.
#[test]
fn ids_and_names_are_unique() {
    let ids: HashSet<_> = tree::nodes().map(|node| node.id).collect();
    let names: HashSet<_> = tree::nodes().map(|node| node.name).collect();
    assert_eq!(ids.len(), tree::len());
    assert_eq!(names.len(), tree::len());
    let plain = |id: &str| {
        id.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
    };
    assert!(tree::nodes().all(|node| plain(node.id)));
}

/// Every need names a node of the tree that comes before the node that needs it, so the tree
/// has no cycle and can be read in order.
#[test]
fn every_need_exists_and_comes_first() {
    for (at, node) in tree::nodes().enumerate() {
        for need in node.needs {
            let found = tree::index(need);
            assert!(
                found.is_some(),
                "{} needs {need}, which is not a node",
                node.id
            );
            assert!(
                found < Some(at),
                "{} needs {need}, which comes later",
                node.id
            );
        }
    }
}

/// Every node is reached from the landing: none is an orphan, and no walk up goes round.
#[test]
fn every_node_hangs_from_the_root() {
    for node in tree::nodes() {
        let path = climb(node).unwrap_or_else(|| panic!("{} never reaches a root", node.id));
        assert_eq!(path.last(), Some(&ROOT), "{} hangs from {path:?}", node.id);
    }
}

/// The four branches grow from the landing: each has nodes, and the first node of a branch
/// other than the root needs the landing.
#[test]
fn the_branches_grow_from_the_landing() {
    for branch in Branch::ALL {
        let own: Vec<_> = tree::nodes()
            .filter(|node| node.branch == branch && node.id != ROOT)
            .collect();
        assert!(own.len() >= 3, "{} has {} nodes", branch.name(), own.len());
        assert_eq!(own[0].needs.first(), Some(&ROOT), "{}", own[0].id);
    }
}

/// A name fits beside its tile, a sentence is one plain sentence, and a count is at least one.
#[test]
fn the_words_fit_and_say_one_thing() {
    for node in tree::nodes() {
        assert!(node.name.len() <= NAME_CHARS, "{} is too long", node.name);
        assert!(node.sentence.ends_with('.'), "{}", node.sentence);
        assert_eq!(node.sentence.matches(". ").count(), 0, "{}", node.sentence);
        assert!(node.sentence.len() <= 96, "{}", node.sentence);
        assert!(!node.sentence.contains('\u{2014}'), "{}", node.sentence);
        assert!(node.count >= 1, "{}", node.id);
    }
}

/// The key of a deed is unique and found at its own place, and every deed is asked for by a
/// node, so no tracker works for nothing.
#[test]
fn every_deed_has_a_key_and_a_node() {
    let keys: HashSet<_> = Deed::ALL.iter().map(|(_, key)| *key).collect();
    assert_eq!(keys.len(), Deed::ALL.len());
    for (deed, key) in Deed::ALL {
        assert_eq!(deed.key(), key);
        let asked = tree::nodes().any(|node| node.deed == deed);
        assert!(asked, "no node asks for {deed:?}");
    }
}
