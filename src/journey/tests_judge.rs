//! Tests of judging: every node unlocks when its deed reaches its count with its needs done,
//! exactly once, and tells the player once; a load unlocks in silence; a step met names the
//! next one.

use bevy::prelude::*;

use super::judge::{OVER, achieved, judge, stepped};
use super::node::{Node, Standing};
use super::progress::Progress;
use super::tree;
use crate::ui::{Toast, Weight};

/// Returns an app that judges the journey when it changes, as if the player were in the world
/// when `live`.
fn app(live: bool) -> App {
    let mut app = App::new();
    let judging = (move || live).pipe(judge);
    app.init_resource::<Progress>()
        .add_message::<Toast>()
        .add_systems(Update, judging.run_if(resource_changed::<Progress>));
    app.update();
    app
}

/// Returns a journey in which everything `node` needs is done and nothing else.
fn ready_for(node: &Node) -> Progress {
    Progress {
        done: node.needs.iter().map(|need| need.to_string()).collect(),
        ..Progress::default()
    }
}

/// Runs a frame of `app` and returns the toasts it wrote.
fn told(app: &mut App) -> Vec<Toast> {
    app.update();
    let mut toasts = app.world_mut().resource_mut::<Messages<Toast>>();
    let all: Vec<Toast> = toasts.drain().collect();
    all
}

/// Returns how many of `toasts` tell the achievement `node`.
fn times(toasts: &[Toast], node: &Node) -> usize {
    toasts
        .iter()
        .filter(|toast| **toast == achieved(node))
        .count()
}

/// Every node of the tree: one short of its count it stays open; at its count it unlocks and is
/// told once; more of the same deed, and more frames, never tell it again.
#[test]
fn every_node_unlocks_exactly_once() {
    for node in tree::nodes() {
        let mut app = app(true);
        let mut start = ready_for(node);
        start.raise(node.deed, node.count - 1);
        *app.world_mut().resource_mut::<Progress>() = start;
        let early = told(&mut app);
        assert_eq!(times(&early, node), 0, "{} unlocked early", node.id);
        let mut progress = app.world_mut().resource_mut::<Progress>();
        assert_eq!(progress.standing(node), Standing::Open, "{}", node.id);
        progress.raise(node.deed, node.count);
        let first = told(&mut app);
        assert_eq!(times(&first, node), 1, "{} told once", node.id);
        let mut progress = app.world_mut().resource_mut::<Progress>();
        assert!(progress.is_done(node.id), "{}", node.id);
        progress.raise(node.deed, node.count + 3);
        let later = [told(&mut app), told(&mut app)].concat();
        assert_eq!(times(&later, node), 0, "{} told again", node.id);
    }
}

/// While a world loads nothing is told: the nodes unlock in silence.
#[test]
fn a_load_unlocks_in_silence() {
    let mut app = app(false);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    for node in tree::nodes() {
        progress.raise(node.deed, node.count);
    }
    assert!(told(&mut app).is_empty());
    let progress = app.world().resource::<Progress>();
    assert_eq!(progress.done.len(), tree::len());
}

/// A quest step met while playing tells the next step, as a good toast, after the achievement.
#[test]
fn a_step_met_names_the_next_one() {
    let mut app = app(true);
    let mut progress = app.world_mut().resource_mut::<Progress>();
    progress.done.insert(tree::ROOT.to_string());
    progress.raise(super::deed::Deed::Journal, 1);
    let toasts = told(&mut app);
    assert_eq!(toasts.len(), 2);
    assert_eq!(toasts[0].weight, Weight::Great);
    assert_eq!(toasts[1].weight, Weight::Good);
    let next = toasts[1].detail.as_deref().unwrap_or_default();
    assert!(next.ends_with("to hold your javelin"), "{next}");
}

/// The toast of the last step says the quests are over and where the rest of the tree is.
#[test]
fn the_last_step_says_the_tree_has_more() {
    let toast = stepped(None);
    assert_eq!(toast.detail.as_deref(), Some(OVER));
    assert!(OVER.contains("Achievements") && OVER.contains("more"));
}
