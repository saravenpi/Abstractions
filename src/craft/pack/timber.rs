//! A tree down: when a swing of the robot fells a tree, a toast says so. The notice of the chop
//! already counts the wood, as "Log +4.4 kg", so the toast gives no number of its own. This only
//! compares what the pack holds before and after, and says nothing when the pack took none.

use bevy::prelude::*;

use super::{Foraged, HarvestTarget, Pack};
use crate::craft::matter::{Stuff, WoodKind};
use crate::ui::{Icon, Toast, Weight};
use crate::world::trees::Felled;

/// Returns the toast for a felled tree that gave the pack logs.
pub fn down() -> Toast {
    Toast::note(Icon::Tree, "Tree down").weighing(Weight::Good)
}

/// Tells a tree a swing just felled, when the pack gained logs since this last ran: it runs
/// after the chop, on every change of the pack, so `had` is the count before the blow.
pub(super) fn tree_down(
    mut foraged: MessageReader<Foraged>,
    (felled, pack): (Res<Felled>, Res<Pack>),
    mut had: Local<u32>,
    mut toasts: Option<MessageWriter<Toast>>,
) {
    let logs = pack.count_of(&Stuff::Wood(WoodKind::Log));
    let gained = logs.saturating_sub(std::mem::replace(&mut *had, logs));
    let fell = |swing: &&Foraged| matches!(swing.target, HarvestTarget::Tree(tree) if felled.gone(tree.id));
    let trees = foraged.read().filter(fell).count();
    if let Some(toasts) = toasts.as_mut().filter(|_| trees > 0 && gained > 0) {
        toasts.write(down());
    }
}

/// Registers the toast of a felled tree, after the chop, on every change of the pack.
pub(crate) fn plugin(app: &mut App) {
    app.add_systems(
        Update,
        tree_down
            .after(super::handle_chop)
            .run_if(resource_changed::<Pack>.or_else(on_message::<Foraged>))
            .run_if(resource_exists::<Felled>),
    );
}
