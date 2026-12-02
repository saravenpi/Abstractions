//! The keys and the pointer of the open screen: the arrows select a node, the movement keys and
//! a drag pan the picture, the wheel and two keys zoom it, one key puts it back, one skips the
//! current quest step and one hides the tracker of the HUD. A click selects a node or closes.

use bevy::input::mouse::{AccumulatedMouseScroll, MouseScrollUnit};
use bevy::prelude::*;
use bevy::ui::RelativeCursorPosition;
use bevy::ui_widgets::Activate;
use bevy::window::PrimaryWindow;

use super::canvas::Cell;
use super::layout::{GAP, NAME, TILE, USUAL, ZOOMS, spots, toward};
use super::page::{Close, Picture};
use super::{Journey, Pan, View};
use crate::journey::progress::Progress;
use crate::journey::quest;
use crate::settings::{Keymap, Persistent, Settings};

/// The key that puts the selected node back in the middle at the usual zoom.
pub const RESET: KeyCode = KeyCode::Digit0;

/// The key that skips the current quest step.
pub const SKIP: KeyCode = KeyCode::KeyX;

/// The key that hides and shows the quest tracker of the HUD.
pub const HIDE: KeyCode = KeyCode::KeyH;

/// Pixels of the picture, at zoom 1, the movement keys pan in a second.
const PACE: f32 = 640.0;

/// Pixels of a wheel that scrolls in pixels that count as one notch.
const NOTCH: f32 = 40.0;

/// Returns the middle of the cell that stands at `spot`, at zoom 1.
pub fn centre(spot: Vec2) -> Vec2 {
    spot + Vec2::new((TILE + GAP + NAME) / 2.0, TILE / 2.0)
}

/// Selects the nearest node toward an arrow key, and puts it in the middle of the picture.
pub(super) fn select(
    keys: Res<ButtonInput<KeyCode>>,
    mut view: ResMut<View>,
    mut pan: ResMut<Pan>,
) {
    let ways = [
        (KeyCode::ArrowLeft, Vec2::NEG_X),
        (KeyCode::ArrowRight, Vec2::X),
        (KeyCode::ArrowUp, Vec2::NEG_Y),
        (KeyCode::ArrowDown, Vec2::Y),
    ];
    let Some((_, way)) = ways.iter().find(|(key, _)| keys.just_pressed(*key)) else {
        return;
    };
    let spots = spots();
    if let Some(next) = toward(&spots, view.selected, *way) {
        view.selected = next;
        pan.0 = centre(spots[next]);
    }
}

/// Zooms the picture one step with the wheel or with the minus and equal keys.
pub(super) fn zoom(
    keys: Res<ButtonInput<KeyCode>>,
    wheel: Res<AccumulatedMouseScroll>,
    mut turned: Local<f32>,
    mut view: ResMut<View>,
) {
    *turned += match wheel.unit {
        MouseScrollUnit::Line => wheel.delta.y,
        MouseScrollUnit::Pixel => wheel.delta.y / NOTCH,
    };
    let notches = turned.trunc();
    *turned -= notches;
    let closer = keys.any_just_pressed([KeyCode::Equal, KeyCode::NumpadAdd]);
    let farther = keys.any_just_pressed([KeyCode::Minus, KeyCode::NumpadSubtract]);
    let by = notches as i32 + i32::from(closer) - i32::from(farther);
    let wanted = (view.zoom as i32 + by).clamp(0, ZOOMS.len() as i32 - 1) as usize;
    if wanted != view.zoom {
        view.zoom = wanted;
    }
}

/// Puts the picture back, skips the current quest step, or hides the tracker, each on its key.
pub(super) fn acts(
    keys: Res<ButtonInput<KeyCode>>,
    (mut view, mut pan): (ResMut<View>, ResMut<Pan>),
    mut progress: ResMut<Progress>,
    settings: Option<ResMut<Persistent<Settings>>>,
) {
    if keys.just_pressed(RESET) {
        view.zoom = USUAL;
        pan.0 = spots()
            .get(view.selected)
            .copied()
            .map_or(Vec2::ZERO, centre);
    }
    if keys.just_pressed(SKIP) {
        quest::skip(&mut progress);
    }
    let Some(mut settings) = settings.filter(|_| keys.just_pressed(HIDE)) else {
        return;
    };
    if let Err(error) = settings.update(|s| s.gameplay.quest_tracker = !s.gameplay.quest_tracker) {
        warn!("could not save the settings: {error}");
    }
}

/// Pans the picture while a movement key is held.
pub(super) fn moves(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Option<Res<Persistent<Settings>>>,
    (time, view): (Res<Time>, Res<View>),
    mut pan: ResMut<Pan>,
) {
    let map = settings.map_or_else(Keymap::default, |settings| settings.controls.keys);
    let held = |key: KeyCode| f32::from(u8::from(keys.pressed(key)));
    let way = Vec2::new(
        held(map.right) - held(map.left),
        held(map.back) - held(map.forward),
    );
    if way != Vec2::ZERO {
        pan.0 += way * PACE * time.delta_secs() / view.factor();
    }
}

/// Pans the picture with a drag that starts inside its frame.
pub(super) fn pointer(
    buttons: Res<ButtonInput<MouseButton>>,
    window: Single<&Window, With<PrimaryWindow>>,
    picture: Single<&RelativeCursorPosition, With<Picture>>,
    (scale, view): (Res<UiScale>, Res<View>),
    (mut held, mut pan): (Local<Option<Vec2>>, ResMut<Pan>),
) {
    let at = window.cursor_position();
    if buttons.just_pressed(MouseButton::Left) && picture.cursor_over {
        *held = at;
    }
    if !buttons.pressed(MouseButton::Left) {
        *held = None;
    }
    let (Some(from), Some(to)) = (*held, at) else {
        return;
    };
    if from != to {
        pan.0 -= (to - from) / (scale.0 * view.factor());
        *held = Some(to);
    }
}

/// Selects the node a click activates, or closes the screen on its close action.
pub(super) fn pick(
    event: On<Activate>,
    cells: Query<&Cell>,
    close: Query<(), With<Close>>,
    mut view: ResMut<View>,
    mut next: ResMut<NextState<Journey>>,
) {
    if let Ok(Cell(at)) = cells.get(event.entity) {
        view.selected = *at;
    }
    if close.contains(event.entity) {
        next.set(Journey::Closed);
    }
}
