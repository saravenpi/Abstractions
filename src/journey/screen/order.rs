//! What each list of the shelf holds, in the order it shows it: the steps of the quests in the
//! order of the chain, and the achievements branch by branch, each branch in the order of the
//! tree. Every list is worked out from the data.

use super::List;
use crate::journey::node::{Branch, Node};
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};

/// Returns the index in the tree of every achievement in the order the list shows them: branch
/// by branch, in the order of [`Branch::ALL`], and each branch in the order of the tree.
pub fn achievements() -> Vec<usize> {
    let of = |branch: Branch| {
        let own = tree::nodes().enumerate();
        own.filter(move |(_, node)| node.branch == branch)
            .map(|(at, _)| at)
    };
    Branch::ALL.into_iter().flat_map(of).collect()
}

/// Returns how many entries `list` holds.
pub fn len(list: List) -> usize {
    match list {
        List::Quests => quest::CHAIN.len(),
        List::Achievements => achievements().len(),
    }
}

/// Returns the achievement shown at `place` of `list`: the one a step meets, in the quests.
pub fn node_at(list: List, place: usize) -> Option<&'static Node> {
    match list {
        List::Quests => quest::CHAIN
            .get(place)
            .and_then(|step| tree::find(step.node)),
        List::Achievements => achievements().get(place).and_then(|at| tree::at(*at)),
    }
}

/// Returns `place` moved by `by` in a list of `len` entries, held to its first and last entry.
pub fn moved(place: usize, by: isize, len: usize) -> usize {
    let last = len.saturating_sub(1) as isize;
    (place as isize + by).clamp(0, last) as usize
}

/// Returns the place of the current quest step in the chain, or nothing once it is over.
pub fn current_place(progress: &Progress) -> Option<usize> {
    let step = quest::current(progress)?;
    quest::CHAIN
        .iter()
        .position(|other| other.node == step.node)
}

/// Returns the achievements that need `node`: what doing it opens.
pub fn opens(node: &Node) -> Vec<&'static Node> {
    let after = |other: &&'static Node| other.needs.contains(&node.id);
    tree::nodes().filter(after).collect()
}
