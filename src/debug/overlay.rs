//! The debug overlay: a few lines in the top left corner, off by default: the frame rate and the
//! mean and worst frame of the last moment, what the counters added up to, the height of the
//! camera over the sea and the ground, the shadow reach and whether ambient occlusion is on.
//!
//! No key shows it: the owner plays without function keys. A [`ToggleOverlay`] message flips it,
//! as the `/debug` command of the dev chat does, and [`Overlay`] says whether it is shown.

use bevy::light::CascadeShadowConfig;
use bevy::pbr::ScreenSpaceAmbientOcclusion;
use bevy::prelude::*;

use super::Counters;
use super::tune::REFRESH;
use crate::render::{Clearance, GameCamera, Vantage};
use crate::ui::{OverWorld, Role, Unshaded, text, theme};

/// Asks to show the overlay, or to hide it if it is shown.
#[derive(Message, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ToggleOverlay;

/// Whether the overlay is shown.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Overlay {
    /// True while the overlay is on screen.
    pub shown: bool,
}

/// Marks the overlay text and adds up the frames since its last refresh.
#[derive(Component, Debug, Default)]
pub(super) struct Panel {
    /// Seconds since the last refresh.
    since: f32,
    /// Frames since the last refresh.
    frames: u32,
    /// Slowest frame since the last refresh, in seconds.
    worst: f32,
    /// The counters added up since the last refresh.
    sums: Counters,
}

/// Where the camera is and what the passes do: the altitude and the clearance in metres, the
/// shadow reach in metres and whether ambient occlusion is on.
pub type Seen = (f32, f32, f32, bool);

/// Returns the lines of the overlay for a mean frame of `mean` seconds and a worst of `worst`,
/// the `sums` of the counters and what is `seen`.
pub fn readout((mean, worst): (f32, f32), sums: &Counters, seen: Seen) -> String {
    let (altitude, clearance, reach, occlusion) = seen;
    let fps = 1.0 / mean.max(f32::EPSILON);
    let occlusion = if occlusion { "on" } else { "off" };
    format!(
        "{fps:.0} fps  {:.1} ms  worst {:.1} ms\n\
         {} meshes  {} chunks  {} swaps  {} pass switches\n\
         altitude {altitude:.0} m  clearance {clearance:.0} m\n\
         shadow reach {reach:.0} m  occlusion {occlusion}",
        mean * 1000.0,
        worst * 1000.0,
        sums.meshes,
        sums.chunks,
        sums.swaps,
        sums.passes,
    )
}

/// Spawns the hidden overlay in the top left corner, once for the whole run.
fn spawn(mut commands: Commands) {
    let node = Node {
        position_type: PositionType::Absolute,
        top: px(theme::S6 * 2.0),
        left: px(theme::HUD_EDGE),
        ..default()
    };
    let words = text("", Role::Small, theme::TEXT);
    let hidden = (Visibility::Hidden, Pickable::IGNORE, GlobalZIndex(100));
    let marks = (Panel::default(), OverWorld, Unshaded);
    commands.spawn((marks, words, node, hidden));
}

/// Flips the overlay once for each [`ToggleOverlay`] of this frame, and shows or hides it.
fn toggle(
    mut asked: MessageReader<ToggleOverlay>,
    mut overlay: ResMut<Overlay>,
    mut panels: Query<&mut Visibility, With<Panel>>,
) {
    for _ in asked.read() {
        overlay.shown = !overlay.shown;
    }
    let wanted = match overlay.shown {
        true => Visibility::Inherited,
        false => Visibility::Hidden,
    };
    for mut shown in &mut panels {
        shown.set_if_neq(wanted);
    }
}

/// Returns what is seen from the game camera: the [`Seen`] of the overlay.
fn seen(
    (vantage, clearance): (Option<Res<Vantage>>, Option<Res<Clearance>>),
    lights: &Query<&CascadeShadowConfig>,
    cameras: &Query<Has<ScreenSpaceAmbientOcclusion>, With<GameCamera>>,
) -> Seen {
    let altitude = vantage.map_or(0.0, |at| at.altitude);
    let ground = clearance.map_or(0.0, |clear| clear.0);
    let bounds = lights
        .iter()
        .filter_map(|config| config.bounds.last().copied());
    let reach = bounds.fold(0.0, f32::max);
    (altitude, ground, reach, cameras.iter().any(|on| on))
}

/// Adds the frame up and refreshes the shown overlay a few times a second.
pub(super) fn update(
    (time, counters): (Res<Time<Real>>, Res<Counters>),
    mut overlay: Query<(&mut Panel, &mut Text, &Visibility)>,
    view: (Option<Res<Vantage>>, Option<Res<Clearance>>),
    lights: Query<&CascadeShadowConfig>,
    cameras: Query<Has<ScreenSpaceAmbientOcclusion>, With<GameCamera>>,
) {
    let Ok((mut state, mut words, shown)) = overlay.single_mut() else {
        return;
    };
    if *shown == Visibility::Hidden {
        return;
    }
    let dt = time.delta_secs();
    let sums = &mut state.sums;
    sums.meshes += counters.meshes;
    sums.chunks += counters.chunks;
    sums.swaps += counters.swaps;
    sums.passes += counters.passes;
    (state.since, state.frames, state.worst) =
        (state.since + dt, state.frames + 1, state.worst.max(dt));
    if state.since < REFRESH {
        return;
    }
    let mean = state.since / state.frames.max(1) as f32;
    words.0 = readout(
        (mean, state.worst),
        &state.sums,
        seen(view, &lights, &cameras),
    );
    *state = Panel::default();
}

/// Registers the toggle message, the state of the overlay, its text and its toggle.
pub(super) fn plugin(app: &mut App) {
    app.add_message::<ToggleOverlay>()
        .init_resource::<Overlay>()
        .add_systems(Startup, spawn)
        .add_systems(Update, toggle.run_if(on_message::<ToggleOverlay>));
}
