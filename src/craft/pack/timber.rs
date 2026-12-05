//! A tree down: when a swing of the robot fells a tree, a toast says so with the logs the pack
//! gained by it. The chop itself decides the logs; this only counts what the pack holds before and
//! after, so it says nothing when the pack took none.

use bevy::prelude::*;

use super::{Foraged, HarvestTarget, Pack};
use crate::craft::matter::{Stuff, WoodKind};
use crate::ui::{Icon, Toast, Weight};
use crate::world::trees::Felled;

/// Returns the toast for a felled tree that gave the pack `logs` logs.
pub fn down(logs: u32) -> Toast {
    let noun = if logs == 1 { "log" } else { "logs" };
    Toast::note(Icon::Tree, "Tree down")
        .with_detail(format!("+{logs} {noun}"))
        .weighing(Weight::Good)
}

/// Tells a tree a swing just felled, with the logs the pack gained since this last ran: it runs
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
        toasts.write(down(gained));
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
