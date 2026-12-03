//! How an entry stands, in words: what a row says under its name, why a locked achievement is
//! locked, and how far the quests and each branch are. The rows and the panel read them here, so
//! the list and the panel never say two different things.

use crate::journey::node::{Branch, Node, Standing};
use crate::journey::progress::Progress;
use crate::journey::{quest, tree};

/// What the goal says once every step of the quests is met or skipped.
pub const OVER: &str =
    "The quests of the first hour are done. Switch to Achievements and pick any marked Next.";

/// How a step of the quests stands.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Stage {
    /// Its achievement is done.
    Done,
    /// The player skipped it.
    Skipped,
    /// It is the current step.
    Now,
    /// It comes after the current step.
    Later,
}

/// Returns how the step at `at` of the chain stands.
pub fn stage(at: usize, progress: &Progress) -> Stage {
    let Some(step) = quest::CHAIN.get(at) else {
        return Stage::Later;
    };
    let now = quest::current(progress).is_some_and(|current| current.node == step.node);
    match (
        progress.is_done(step.node),
        progress.skipped.contains(step.node),
        now,
    ) {
        (true, _, _) => Stage::Done,
        (_, true, _) => Stage::Skipped,
        (_, _, true) => Stage::Now,
        _ => Stage::Later,
    }
}

/// Returns the names of what `node` still needs, or nothing when it is done or open: the
/// reason it is locked.
pub fn why_locked(node: &Node, progress: &Progress) -> Option<String> {
    let missing = node.needs.iter().filter(|id| !progress.is_done(id));
    let names: Vec<&str> = missing
        .filter_map(|id| tree::find(id))
        .map(|n| n.name)
        .collect();
    (!names.is_empty() && !progress.is_done(node.id)).then(|| names.join(", "))
}

/// Returns the count of a counted `node` still under way, as "2 of 5", or nothing.
pub fn so_far(node: &Node, progress: &Progress) -> Option<(f32, String)> {
    let (has, of) = progress.share(node);
    let under_way = node.counted() && !progress.is_done(node.id);
    under_way.then(|| (has as f32 / of.max(1) as f32, format!("{has} of {of}")))
}

/// Returns what the row of `node` says under its name in the list of achievements: done, next
/// with its count, or what it needs first.
pub fn node_words(node: &Node, progress: &Progress) -> String {
    if let Some(names) = why_locked(node, progress) {
        return format!("Needs {names}");
    }
    match (progress.standing(node), so_far(node, progress)) {
        (Standing::Done, _) => "Done".to_string(),
        (_, Some((_, count))) => format!("Next, {count}"),
        _ => "Next".to_string(),
    }
}

/// Returns what the row of the step at `at` says under its name in the quests.
pub fn step_words(at: usize, progress: &Progress) -> String {
    let count = quest::CHAIN
        .get(at)
        .and_then(|step| tree::find(step.node))
        .and_then(|node| so_far(node, progress));
    match (stage(at, progress), count) {
        (Stage::Done, _) => "Done".to_string(),
        (Stage::Skipped, _) => "Skipped".to_string(),
        (Stage::Now, Some((_, count))) => format!("Current step, {count}"),
        (Stage::Now, None) => "Current step".to_string(),
        (Stage::Later, _) => format!("Step {} of {}", at + 1, quest::CHAIN.len()),
    }
}

/// Returns how many steps of the quests are met or skipped.
pub fn met(progress: &Progress) -> usize {
    let behind = |at: &usize| matches!(stage(*at, progress), Stage::Done | Stage::Skipped);
    (0..quest::CHAIN.len()).filter(behind).count()
}

/// Returns how many achievements of `branch` are done, and how many it has.
pub fn count(branch: Branch, progress: &Progress) -> (usize, usize) {
    let own = tree::nodes().filter(|node| node.branch == branch);
    let done = own.clone().filter(|node| progress.is_done(node.id));
    (done.count(), own.count())
}
