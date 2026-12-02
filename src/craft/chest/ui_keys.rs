//! The actions of the chest screen, Quick Stack and Sort: each runs from its button and from the
//! key the button shows, through one function.

use abstractions_net::wire::ChestAct;
use bevy::prelude::*;
use bevy::ui_widgets::Activate;

use super::ui::ChestPress;
use super::{ChestScreen, ChestWorld, OpenChest, ui_ops};
use crate::audio::AudioCue;
use crate::craft::pack::Pack;

/// Key of Quick Stack, as its button shows it.
pub(super) const STACK_KEY: KeyCode = KeyCode::KeyQ;

/// Key of Sort, as its button shows it.
pub(super) const SORT_KEY: KeyCode = KeyCode::KeyS;

/// What an action of the chest screen changes: the chests, the pack and the open chest.
type Stores<'w> = (
    ResMut<'w, ChestWorld>,
    ResMut<'w, Pack>,
    ResMut<'w, OpenChest>,
);

/// Runs `press` on the open chest: Quick Stack puts the stacks of the pack that the chest already
/// holds into it, Sort orders the chest. Returns whether it asked to close the screen.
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
            world.emit(ChestAct::Sort { id });
            open.selected = None;
        }
        _ => {}
    }
    press == ChestPress::Close
}

/// Runs the action buttons of the chest screen.
pub(super) fn on_activate(
    event: On<Activate>,
    presses: Query<&ChestPress>,
    (mut world, mut pack, mut open): Stores,
    mut next: ResMut<NextState<ChestScreen>>,
) {
    let Ok(&press) = presses.get(event.entity) else {
        return;
    };
    if run(press, &mut world, &mut pack, &mut open) {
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
    (mut world, mut pack, mut open): Stores,
    mut cues: MessageWriter<AudioCue>,
) {
    let binds = [
        (STACK_KEY, ChestPress::QuickStack),
        (SORT_KEY, ChestPress::Sort),
    ];
    for (_, press) in binds.into_iter().filter(|(key, _)| keys.just_pressed(*key)) {
        run(press, &mut world, &mut pack, &mut open);
        cues.write(AudioCue::UiConfirm);
    }
}
