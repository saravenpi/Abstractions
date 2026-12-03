//! The achievement tree, as data: one root at the landing and five branches. Each branch is a
//! list in its own file, with every node after its parent. Nothing here is drawn by hand:
//! the screen lays the tree out from the `needs` of each node.

mod creatures;
mod fly;
mod friends;
mod mine;
mod survive;

use super::node::Node;

/// The id of the root: the landing.
pub const ROOT: &str = "awake";

/// The lists of the tree: the root and the survive branch first, then the other branches. The
/// survive nodes made from hide come after the creatures branch, which holds the hunt they need.
static TREE: [&[Node]; 6] = [
    &survive::NODES,
    &creatures::NODES,
    &survive::FROM_HIDE,
    &fly::NODES,
    &friends::NODES,
    &mine::NODES,
];

/// Returns every node of the tree, the root first, each node after its parent, the first of its needs.
pub fn nodes() -> impl Iterator<Item = &'static Node> + Clone {
    TREE.iter().flat_map(|list| list.iter())
}

/// Returns the node called `id`.
pub fn find(id: &str) -> Option<&'static Node> {
    nodes().find(|node| node.id == id)
}

/// Returns the index of the node called `id` in [`nodes`].
pub fn index(id: &str) -> Option<usize> {
    nodes().position(|node| node.id == id)
}

/// Returns the node at `index` of [`nodes`].
pub fn at(index: usize) -> Option<&'static Node> {
    nodes().nth(index)
}

/// Returns how many nodes the tree has.
pub fn len() -> usize {
    TREE.iter().map(|list| list.len()).sum()
}
