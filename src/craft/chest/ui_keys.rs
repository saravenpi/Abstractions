//! The actions of the chest screen: Quick Stack and Sort, each from its button and from its key,
//! which no cap shows, and Send and Split on the chosen slot from their buttons, through one
//! function.

use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::ui::ChestPress;
use super::{ChestScreen, ChestWorld, OpenChest, stack, ui_guard, ui_ops};
use crate::audio::AudioCue;
use crate::craft::pack::Pack;

/// Key of Quick Stack, which does what its button does.
pub(super) const STACK_KEY: KeyCode = KeyCode::KeyQ;

/// Key of Sort, which does what its button does.
pub(super) const SORT_KEY: KeyCode = KeyCode::KeyS;

/// What an action of the chest screen changes: the chests, the pack and the open chest.
type Stores<'w> = (
    ResMut<'w, ChestWorld>,
    ResMut<'w, Pack>,
    ResMut<'w, OpenChest>,
);

/// Runs `press` on the open chest: Quick Stack puts the stacks of the pack that the chest already
/// holds into it, Sort orders the chest, Send moves the chosen item to the other side and Split
/// halves the chosen stack. Returns whether it asked to close the screen.
pub(super) fn run(
    press: ChestPress,
    world: &mut ChestWorld,
    pack: &mut Pack,
    open: &mut OpenChest,
) -> bool {
    match (press, open.id) {
        (ChestPress::QuickStack, Some(id)) => {
            ui_ops::quick_stack_all(world, pack, id);
        }
        (ChestPress::Sort, Some(id)) => {
            stack::sort(world, id);
            open.selected = None;
        }
        (ChestPress::Send, _) => {
            if let Some(at) = open.selected {
                ui_ops::click_slot(world, pack, open, at, true);
            }
        }
        (ChestPress::Split, _) => {
            if let Some(at) = open.selected {
                ui_ops::split_slot(world, pack, open, at);
            }
        }
        _ => {}
    }
    press == ChestPress::Close
}

/// Runs `press` on the open chest through the guard that keeps a hold in order. Returns whether it
/// asked to close the screen.
fn guarded(press: ChestPress, (world, pack, open): &mut Stores<'_>) -> bool {
    let id = open.id;
    let open = &mut **open;
    ui_guard::kept(world, pack, id, |world, pack| run(press, world, pack, open)).unwrap_or(false)
}

/// Runs the action buttons of the chest screen.
pub(super) fn on_activate(
    event: On<Activate>,
    presses: Query<&ChestPress>,
    mut stores: Stores,
    mut next: ResMut<NextState<ChestScreen>>,
) {
    let Ok(&press) = presses.get(event.entity) else {
        return;
    };
    if guarded(press, &mut stores) {
        next.set(ChestScreen::Closed);
    }
}

/// Run condition: the key of an action of the chest screen was pressed this frame.
pub(super) fn asked(keys: Res<ButtonInput<KeyCode>>) -> bool {
    keys.any_just_pressed([STACK_KEY, SORT_KEY])
}

/// Runs Quick Stack and Sort on their keys while the chest screen is open, with the sound of an
/// action.
pub(super) fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut stores: Stores,
    mut cues: MessageWriter<AudioCue>,
) {
    let binds = [
        (STACK_KEY, ChestPress::QuickStack),
        (SORT_KEY, ChestPress::Sort),
    ];
    for (_, press) in binds.into_iter().filter(|(key, _)| keys.just_pressed(*key)) {
        guarded(press, &mut stores);
        cues.write(AudioCue::UiConfirm);
    }
}
