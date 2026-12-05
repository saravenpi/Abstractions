//! Unlocking: once a deed reaches the level a node asks for and everything the node needs is
//! done, the node is done, once and for good. The player is told by a toast, which the
//! interface draws. A world that is loading is credited without a word.

use bevy::prelude::*;

use super::node::Node;
use super::progress::Progress;
use super::quest::{self, Step};
use crate::settings::{Labels, Persistent, Settings};
use crate::ui::{Icon, Toast, Weight};

/// What the toast of the last quest step says: the quests are over, and the tree has more.
pub const OVER: &str = "Quests done. The Achievements of your journey have more.";

/// Returns the toast of the achievement `node`.
pub fn achieved(node: &Node) -> Toast {
    Toast::note(node.icon, node.name)
        .with_detail(node.sentence)
        .weighing(Weight::Great)
}

/// Returns the toast of a quest step met, which names the next step in `words`, or says that
/// the quests are over and where the rest of the tree is.
pub fn stepped(words: Option<String>) -> Toast {
    let toast = Toast::note(Icon::Route, "Step done").weighing(Weight::Good);
    match words {
        Some(words) => toast.with_detail(words),
        None => toast.with_detail(OVER),
    }
}

/// Unlocks every node of `progress` that can be, a node first and what it opens after, and
/// returns them in the order they unlocked.
pub fn unlock(progress: &mut Progress) -> Vec<&'static Node> {
    let mut unlocked = Vec::new();
    while let Some(node) = progress.ready() {
        progress.done.insert(node.id.to_string());
        unlocked.push(node);
    }
    unlocked
}

/// The bindings and the labels of the keys, to name the key of the next step.
type Keys<'w> = (Option<Res<'w, Persistent<Settings>>>, Labels<'w>);

/// Unlocks what the journey now proves. `live` says the player is in the world: then each
/// achievement is told, and a quest step met names the next one.
pub(super) fn judge(
    In(live): In<bool>,
    mut progress: ResMut<Progress>,
    (settings, labels): Keys,
    mut toasts: MessageWriter<Toast>,
) {
    if progress.ready().is_none() {
        return;
    }
    let before = quest::current(&progress);
    let unlocked = unlock(&mut progress);
    if !live {
        return;
    }
    toasts.write_batch(unlocked.into_iter().map(achieved));
    let after = quest::current(&progress);
    if before.is_some() && before != after {
        let keys = settings
            .map(|settings| settings.controls.keys)
            .unwrap_or_default();
        let said = |step: &Step| step.line().words(&keys, &labels.get());
        toasts.write(stepped(after.map(said)));
    }
}
