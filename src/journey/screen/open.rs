//! Opening and closing the journey screen.
//!
//! Its key opens it wherever the player is in the world, on foot or in the ship, while the map,
//! the field guide, the pack and chests are closed. The same key or Escape closes it, and so
//! does a menu or any of those screens opening. While it is open the pointer is free.

use bevy::prelude::*;
use bevy::window::{CursorGrabMode, CursorOptions, PrimaryWindow};

use super::order::{current_place, len};
use super::page::spawn;
use super::{Journey, List, View};
use crate::audio::AudioCue;
use crate::computer::Computer;
use crate::fauna::guide::Guide;
use crate::journey::progress::Progress;
use crate::settings::{Keymap, Persistent, Settings};

/// Returns the state the screen moves to, if any: it opens on its key where it `can` be open,
/// and closes on its key, on Escape, or once it cannot be open.
pub fn next_state(open: bool, can: bool, (key, escape): (bool, bool)) -> Option<Journey> {
    match open {
        true if !can || key || escape => Some(Journey::Closed),
        false if can && key => Some(Journey::Open),
        _ => None,
    }
}

/// The screens that decide whether the journey opens: itself, the map, the field guide, the
/// pack and chests.
type Screens<'w> = (
    Res<'w, State<Journey>>,
    Option<Res<'w, State<Computer>>>,
    Option<Res<'w, State<Guide>>>,
    Option<Res<'w, State<crate::craft::ui::Workshop>>>,
    Option<Res<'w, State<crate::craft::chest::ChestScreen>>>,
);

/// The keyboard and the bindings.
type Keys<'w> = (
    Res<'w, ButtonInput<KeyCode>>,
    Option<Res<'w, Persistent<Settings>>>,
);

/// Opens and closes the screen. `playing` says the world is shown with no menu open.
pub(super) fn toggle(
    In(playing): In<bool>,
    (keys, settings): Keys,
    (state, computer, guide, bench, chest): Screens,
    (mut next, mut cues): (ResMut<NextState<Journey>>, MessageWriter<AudioCue>),
) {
    let bound = settings.map_or(Keymap::default().journey, |s| s.controls.keys.journey);
    let map = computer.is_some_and(|computer| *computer.get() == Computer::Open);
    let over = crate::fauna::guide::shown(guide)
        || crate::craft::ui::shown(bench)
        || crate::craft::chest::shown(chest);
    let open = *state.get() == Journey::Open;
    let pressed = (keys.just_pressed(bound), keys.just_pressed(KeyCode::Escape));
    let Some(wanted) = next_state(open, playing && !map && !over, pressed) else {
        return;
    };
    next.set(wanted);
    if pressed.0 {
        cues.write(match wanted {
            Journey::Open => AudioCue::UiConfirm,
            Journey::Closed => AudioCue::UiCancel,
        });
    }
}

/// Returns the view the screen opens on: the list and the entries chosen last time, with the
/// quests on their current step, held inside lists that may have changed.
pub fn opening(progress: &Progress, view: View) -> View {
    let quest = current_place(progress).unwrap_or(view.quest);
    View {
        quest: quest.min(len(List::Quests).saturating_sub(1)),
        node: view.node.min(len(List::Achievements).saturating_sub(1)),
        ..view
    }
}

/// Chooses the current quest step, and spawns the page. The view is written whole, so the page
/// is filled on the first frame.
pub(super) fn enter(progress: Res<Progress>, mut view: ResMut<View>, mut commands: Commands) {
    *view = opening(&progress, *view);
    spawn(&mut commands);
}

/// Frees and shows the pointer while the screen is open.
pub(super) fn free(mut cursor: Single<&mut CursorOptions, With<PrimaryWindow>>) {
    if cursor.grab_mode != CursorGrabMode::None || !cursor.visible {
        cursor.grab_mode = CursorGrabMode::None;
        cursor.visible = true;
    }
}
