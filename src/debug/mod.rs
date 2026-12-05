//! Debug tools for finding what the player sees go wrong: the log file and its debug level, the
//! counters other areas bump in a frame, the diagnostics Bevy keeps of them, the hitch line in the
//! log, the start and settings lines, and the overlay, which a [`ToggleOverlay`] message flips.
//!
//! An area bumps a counter as `counters.meshes += 1` through `Option<ResMut<Counters>>`; the
//! counters start again from zero at the end of each frame.

mod file;
mod hitch;
mod overlay;
mod report;
mod tune;

#[cfg(test)]
mod tests;

pub use file::{LogFile, debugging, filter, folder, layer};
pub use overlay::{Overlay, ToggleOverlay};

use bevy::diagnostic::{
    Diagnostic, DiagnosticPath, Diagnostics, EntityCountDiagnosticsPlugin,
    FrameTimeDiagnosticsPlugin, RegisterDiagnostic,
};
use bevy::prelude::*;

/// What happened in this frame that may make it slow or make something flash. Each field is a
/// plain count, bumped by the area that does the thing and reset at the end of the frame.
#[derive(Resource, Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Counters {
    /// Meshes given a new `Mesh3d`, each one an upload.
    pub meshes: u32,
    /// Terrain chunks built and put in the world.
    pub chunks: u32,
    /// Terrain chunks that changed their level of detail.
    pub swaps: u32,
    /// Switches of the passes of the game camera (ambient occlusion, prepasses), each one a new
    /// pipeline for every material.
    pub passes: u32,
    /// Changes of the settings applied.
    pub settings: u32,
}

/// The diagnostics kept of the [`Counters`], with Bevy's frame time and entity count.
const PATHS: [(DiagnosticPath, &str); 5] = [
    (DiagnosticPath::const_new("abstractions/meshes"), " meshes"),
    (DiagnosticPath::const_new("abstractions/chunks"), " chunks"),
    (DiagnosticPath::const_new("abstractions/swaps"), " swaps"),
    (
        DiagnosticPath::const_new("abstractions/passes"),
        " switches",
    ),
    (
        DiagnosticPath::const_new("abstractions/settings"),
        " changes",
    ),
];

/// Records the counters of this frame in the diagnostics. It runs on every frame: a diagnostic is
/// a series of frames.
fn record(counters: Res<Counters>, mut diagnostics: Diagnostics) {
    let Counters {
        meshes,
        chunks,
        swaps,
        passes,
        settings,
    } = *counters;
    let values = [meshes, chunks, swaps, passes, settings];
    for ((path, _), value) in PATHS.iter().zip(values) {
        diagnostics.add_measurement(path, || f64::from(value));
    }
}

/// Bumps the [`Counters`] through `commands` with `what`, for an area that holds no counters:
/// `debug::bump(commands, |counters| counters.chunks += 1)`.
pub fn bump(commands: &mut Commands, what: fn(&mut Counters)) {
    commands.queue(move |world: &mut World| {
        if let Some(mut counters) = world.get_resource_mut::<Counters>() {
            what(&mut counters);
        }
    });
}

/// Counts a mesh given a new `Mesh3d`, a first one or one in place of the last.
fn meshed(_: On<Insert<Mesh3d>>, counters: Option<ResMut<Counters>>) {
    if let Some(mut counters) = counters {
        counters.meshes += 1;
    }
}

/// Starts the counters again for the next frame.
fn reset(mut counters: ResMut<Counters>) {
    *counters = Counters::default();
}

/// Registers the counters, the diagnostics, the hitch line, the start and settings lines and the
/// overlay. The frame-end systems run on every frame: they measure frames.
pub(super) fn plugin(app: &mut App) {
    app.init_resource::<Counters>().add_plugins((
        FrameTimeDiagnosticsPlugin::default(),
        EntityCountDiagnosticsPlugin::default(),
    ));
    for (path, suffix) in PATHS {
        app.register_diagnostic(Diagnostic::new(path).with_suffix(suffix));
    }
    let end = (hitch::watch, record, overlay::update).before(reset);
    app.add_observer(meshed)
        .add_plugins(overlay::plugin)
        .add_systems(Startup, report::started)
        .add_systems(Update, report::settings.run_if(report::changed))
        .add_systems(Last, (end, reset));
}
