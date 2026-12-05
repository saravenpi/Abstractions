//! What the boot screen says and lets be heard while it covers the world: a line that names what
//! the world is still waited for, and the sounds of the world held silent until the fade.

use bevy::prelude::*;

use super::Screen;
use super::wake::{Boot, SOUND_FADE};
use crate::audio::Waking;
use crate::ui::{Role, text, theme};

/// Marks the line under the boot lines that says what the world is still waited for.
#[derive(Component)]
pub(super) struct Progress;

/// The line that says what the world is still waited for, empty until the lines have all shown.
pub(super) fn progress() -> impl Bundle {
    let node = Node {
        margin: UiRect::top(px(theme::S4)),
        ..default()
    };
    (Progress, text("", Role::Small, theme::TEXT_2), node)
}

/// Writes what the world is still waited for under the lines once they have all shown.
pub(super) fn tell(boot: Res<Boot>, mut lines: Query<&mut Text, With<Progress>>) {
    let words = boot.waiting.filter(|_| boot.stuck()).unwrap_or_default();
    for mut line in &mut lines {
        if line.0 != words {
            line.0.clear();
            line.0.push_str(words);
        }
    }
}

/// Holds the sounds of the world silent while a world loads.
fn hush(waking: Option<ResMut<Waking>>) {
    if let Some(mut waking) = waking {
        waking.0 = 0.0;
    }
}

/// Brings the sounds of the world up from the start of the fade, to full over [`SOUND_FADE`]
/// seconds, past the end of the cover.
fn rise(time: Res<Time<Real>>, boot: Res<Boot>, waking: Option<ResMut<Waking>>) {
    let Some(mut waking) = waking.filter(|waking| waking.0 < 1.0) else {
        return;
    };
    if boot.fade_from.is_some() {
        waking.0 = (waking.0 + time.delta_secs() / SOUND_FADE).min(1.0);
    }
}

/// Gives the sounds of the world their full level when the title screen is back.
fn wake(waking: Option<ResMut<Waking>>) {
    if let Some(mut waking) = waking {
        waking.0 = 1.0;
    }
}

/// Registers the sounds of the world under the cover: silent from the start of a load, rising
/// from the start of the fade, full when the title screen is back.
pub(super) fn plugin(app: &mut App) {
    app.add_systems(OnEnter(Screen::Loading), hush)
        .add_systems(OnEnter(Screen::Title), wake)
        .add_systems(Update, rise.after(tell).run_if(in_state(Screen::Gameplay)));
}
