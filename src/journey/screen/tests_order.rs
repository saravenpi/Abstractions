//! Tests of what the lists hold and how an entry stands in words: every achievement is listed
//! once, branch by branch; the quests follow the chain; what a node opens needs it; a locked
//! node names what it needs; and the rows of the quests say which step is current.

use super::List;
use super::order::{achievements, len, node_at, opens};
use super::words::{Stage, met, node_words, stage, step_words, why_locked};
use crate::journey::node::Branch;
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};

/// Every achievement is listed once, the branches one after the other in the order of
/// `Branch::ALL`.
#[test]
fn every_achievement_is_listed_once_by_branch() {
    let order = achievements();
    let mut sorted = order.clone();
    sorted.sort_unstable();
    assert_eq!(sorted, (0..tree::len()).collect::<Vec<_>>());
    assert_eq!(len(List::Achievements), tree::len());
    let rank = |at: &usize| {
        let branch = tree::at(*at).unwrap().branch;
        Branch::ALL.iter().position(|b| *b == branch).unwrap()
    };
    let ranks: Vec<usize> = order.iter().map(rank).collect();
    assert!(ranks.windows(2).all(|pair| pair[0] <= pair[1]), "{ranks:?}");
}

/// The quests list the achievement of each step, in the order of the chain.
#[test]
fn the_quests_follow_the_chain() {
    assert_eq!(len(List::Quests), quest::CHAIN.len());
    for (at, step) in quest::CHAIN.iter().enumerate() {
        assert_eq!(
            node_at(List::Quests, at).map(|node| node.id),
            Some(step.node)
        );
    }
    assert!(node_at(List::Quests, quest::CHAIN.len()).is_none());
}

/// What a node opens needs it, and the root opens something.
#[test]
fn what_a_node_opens_needs_it() {
    for node in tree::nodes() {
        assert!(opens(node).iter().all(|next| next.needs.contains(&node.id)));
    }
    assert!(!opens(tree::find(tree::ROOT).unwrap()).is_empty());
}

/// A node whose needs are not done names them; once they are done it is open and says so; once
/// it is done its row says Done.
#[test]
fn a_locked_node_names_what_it_needs() {
    let mut progress = Progress::default();
    let root = tree::find(tree::ROOT).unwrap();
    let only = opens(root).into_iter().find(|node| node.needs.len() == 1);
    let next = only.expect("a node that needs the root alone");
    assert_eq!(why_locked(root, &progress), None);
    assert_eq!(why_locked(next, &progress).as_deref(), Some(root.name));
    assert_eq!(node_words(next, &progress), format!("Needs {}", root.name));
    progress.done.insert(tree::ROOT.to_string());
    assert_eq!(why_locked(next, &progress), None);
    assert!(node_words(next, &progress).starts_with("Next"));
    progress.done.insert(next.id.to_string());
    assert_eq!(node_words(next, &progress), "Done");
}

/// A counted node under way shows its count in its row.
#[test]
fn a_counted_node_shows_its_count() {
    let node = tree::nodes()
        .find(|node| node.counted())
        .expect("a counted node");
    let mut progress = Progress::default();
    for need in node.needs {
        progress.done.insert(need.to_string());
    }
    progress.raise(node.deed, 1);
    assert_eq!(
        node_words(node, &progress),
        format!("Next, 1 of {}", node.count)
    );
}

/// The rows of the quests say which step is current, which are done or skipped, and the place
/// of a later one; the count of steps behind grows with them.
#[test]
fn the_quests_say_which_step_is_current() {
    let mut progress = Progress::default();
    assert_eq!(stage(0, &progress), Stage::Now);
    assert_eq!(step_words(0, &progress), "Current step");
    assert_eq!(
        step_words(2, &progress),
        format!("Step 3 of {}", quest::CHAIN.len())
    );
    assert_eq!(met(&progress), 0);
    quest::skip(&mut progress);
    progress.done.insert(quest::CHAIN[1].node.to_string());
    assert_eq!(step_words(0, &progress), "Skipped");
    assert_eq!(step_words(1, &progress), "Done");
    assert_eq!(stage(2, &progress), Stage::Now);
    assert_eq!(met(&progress), 2);
}
