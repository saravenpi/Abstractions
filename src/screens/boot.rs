//! The wake-up sequence: the robot's boot screen, shown over the loaded world before it fades in.
//!
//! A new world gets the full sequence. A resumed one gets a single line. No key skips it: the
//! world shows only once [`super::ready::ready_to_show`] holds. A world ready early speeds the
//! lines up; a world ready late keeps the last line on screen, with a line under it that says
//! what is still waited for.

use bevy::prelude::*;
use bevy::text::LetterSpacing;

use super::cover::{progress, tell};
use super::loading::Arrival;
use super::ready::{Load, Readiness, note, ready_to_show, waiting_for};
use super::wake::{Boot, FADE, STATUS_DELAY, line_time, script};
use super::{Screen, WarmUp};
use crate::ui::{Role, cell, root_on, text, theme, warm_up};

/// Width of the label column of the boot lines, in pixels.
const LABEL_WIDTH: f32 = 250.0;

/// Seconds after which the boot screen lifts even if the world around the player is not complete: the
/// hard end of a world that never settles, as long as the loading screen waits before it.
const HOLD_LIMIT: f32 = super::stall::START_AFTER;

/// Marks the boot screen.
#[derive(Component)]
struct BootScreen;

/// Marks the block of lines, which goes dark when the fade starts.
#[derive(Component)]
struct Lines;

/// A text that appears this many seconds into the script.
#[derive(Component, Debug, Clone, Copy)]
struct Appears(f32);

/// One boot line: its label, a dotted lead and its status word, each hidden until its time.
fn line((index, (label, status)): (usize, (&'static str, String))) -> impl Bundle {
    let at = line_time(index);
    let spaced = || (TextLayout::no_wrap(), LetterSpacing::Px(2.0));
    (
        Node {
            column_gap: px(theme::GAP_M),
            ..default()
        },
        Appears(at),
        Visibility::Hidden,
        children![
            cell(
                LABEL_WIDTH,
                (text(label, Role::Body, theme::TEXT_2), spaced())
            ),
            text("...", Role::Body, theme::TEXT_2),
            (
                text(status, Role::Body, theme::TEXT),
                spaced(),
                Appears(at + STATUS_DELAY),
                Visibility::Hidden,
            ),
        ],
    )
}

/// Covers the world with the boot screen and starts its clock.
fn enter(mut commands: Commands, arrival: Option<Res<Arrival>>) {
    let fallback = Arrival::of(None, 0);
    let lines = script(arrival.as_deref().unwrap_or(&fallback));
    commands.insert_resource(Boot::new(lines.len()));
    let shown = lines.into_iter().enumerate().map(line);
    commands.spawn((
        BootScreen,
        DespawnOnExit(WarmUp::Hidden),
        root_on(theme::BACKGROUND, JustifyContent::Center),
        GlobalZIndex(50),
        children![
            (
                Lines,
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(theme::GAP_S),
                    ..default()
                },
                Children::spawn((SpawnIter(shown), Spawn(progress()))),
            ),
            warm_up(),
        ],
    ));
}

/// Advances the clock with what the world is still waited for, and hands the world over when
/// the fade ends. No key or click skips it. After [`HOLD_LIMIT`] seconds the world counts as
/// ready whatever it still waits for.
fn advance(
    time: Res<Time>,
    (readiness, load): (Readiness, Res<Load>),
    mut boot: ResMut<Boot>,
    mut warm: ResMut<NextState<WarmUp>>,
) {
    let parts = readiness.parts(load.settled);
    boot.waiting = waiting_for(parts);
    let ready = ready_to_show(parts) || boot.clock >= HOLD_LIMIT;
    boot.step(time.delta_secs(), ready);
    if boot.ramp(FADE) >= 1.0 {
        warm.set(WarmUp::Idle);
    }
}

/// Shows each text once its time has come, and hides them all when the fade starts.
fn reveal(
    boot: Res<Boot>,
    mut texts: Query<(&Appears, &mut Visibility), Without<Lines>>,
    mut blocks: Query<&mut Visibility, With<Lines>>,
) {
    for (appears, mut visibility) in &mut texts {
        if boot.script >= appears.0 {
            visibility.set_if_neq(Visibility::Inherited);
        }
    }
    if boot.fade_from.is_some() {
        for mut visibility in &mut blocks {
            visibility.set_if_neq(Visibility::Hidden);
        }
    }
}

/// Fades the dark background out over the world.
fn fade(boot: Res<Boot>, mut screens: Query<&mut BackgroundColor, With<BootScreen>>) {
    let done = boot.ramp(FADE);
    for mut background in &mut screens {
        background.set_if_neq(BackgroundColor(theme::BACKGROUND.with_alpha(1.0 - done)));
    }
}

/// Uncovers the world at once when the title screen returns.
fn abort(mut warm: ResMut<NextState<WarmUp>>) {
    warm.set(WarmUp::Idle);
}

/// Registers the boot screen systems.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Boot>()
        .add_systems(OnEnter(WarmUp::Hidden), enter)
        .add_systems(OnEnter(Screen::Title), abort)
        .add_systems(
            Update,
            (advance.after(note), reveal, tell, fade)
                .chain()
                .run_if(in_state(WarmUp::Hidden)),
        );
}
