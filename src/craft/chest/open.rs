//! Opening a placed chest on interact (`F`) and closing the overlay on Escape, Tab, or Pack.

use abstractions_net::chest::PlaceableKind;
use bevy::prelude::*;

use super::show::PropEntity;
use super::{ChestScreen, ChestWorld, OpenChest};
use crate::audio::AudioCue;
use crate::menus::Menu;
use crate::player::{Aimed, Interact, Verb};
use crate::screens::Screen;
use crate::settings::{Persistent, Settings};

/// Active gameplay screen and menu states.
type AppScreens<'w> = (Option<Res<'w, State<Screen>>>, Option<Res<'w, State<Menu>>>);

/// Returns the id of the placed chest the robot aims at, if it aims at one.
fn aimed(aimed: &Aimed, props: &Query<&PropEntity>) -> Option<u64> {
    let prop = props.get(aimed.entity?).ok()?;
    (prop.kind == PlaceableKind::Chest).then_some(prop.id)
}

/// Offers [`Verb::Open`] on the aimed chest and opens [`ChestScreen::Open`] when interact is pressed.
pub(super) fn aim_and_open(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (mut interact, mut open, mut next): (
        ResMut<Interact>,
        ResMut<OpenChest>,
        ResMut<NextState<ChestScreen>>,
    ),
    (aim, props): (Res<Aimed>, Query<&PropEntity>),
    mut cues: MessageWriter<AudioCue>,
) {
    let Some(id) = aimed(&aim, &props) else {
        return;
    };
    interact.offer(Verb::Open, "chest");
    let key = settings.controls.keys.ship.board;
    if !interact.pressed(Verb::Open, &keys, key) {
        return;
    }
    open.id = Some(id);
    open.selected = None;
    next.set(ChestScreen::Open);
    cues.write(AudioCue::UiConfirm);
}

/// Closes [`ChestScreen::Open`] on Escape, Tab, Pack key, pause menu, or if the chest vanished.
pub(super) fn close(
    (keys, settings): (Res<ButtonInput<KeyCode>>, Res<Persistent<Settings>>),
    (screen, menu): AppScreens,
    (world, open): (Res<ChestWorld>, Res<OpenChest>),
    mut next: ResMut<NextState<ChestScreen>>,
    mut cues: MessageWriter<AudioCue>,
) {
    let playing = screen.is_some_and(|s| *s.get() == Screen::Gameplay)
        && menu.is_none_or(|m| *m.get() == Menu::None);
    let gone = open.id.is_none_or(|id| world.chests.find(id).is_none());
    let key = keys.just_pressed(KeyCode::Escape)
        || keys.just_pressed(KeyCode::Tab)
        || keys.just_pressed(settings.controls.keys.pack);
    if !playing || gone || key {
        next.set(ChestScreen::Closed);
        cues.write(AudioCue::UiCancel);
    }
}

/// Clears the active chest handle and slot selection when leaving [`ChestScreen::Open`].
pub(super) fn clear(mut open: ResMut<OpenChest>) {
    open.id = None;
    open.selected = None;
}
