//! The lines of the log that say what the game runs on and what changed: the version, the system,
//! the GPU, the window and every setting at the start, and each section of the settings that
//! changes, from what it was to what it is.

use bevy::prelude::*;
use bevy::render::renderer::RenderAdapterInfo;
use bevy::window::PrimaryWindow;

use super::{Counters, LogFile};
use crate::settings::{Persistent, Settings};

/// Writes the start lines: the version, the system, the log file, the GPU, the window and the
/// settings.
pub(super) fn started(
    log: Option<Res<LogFile>>,
    adapter: Option<Res<RenderAdapterInfo>>,
    window: Query<&Window, With<PrimaryWindow>>,
    settings: Option<Res<Persistent<Settings>>>,
) {
    let (os, arch) = (std::env::consts::OS, std::env::consts::ARCH);
    info!("Abstractions {} on {os} {arch}", env!("CARGO_PKG_VERSION"));
    if let Some(log) = log {
        info!("log file {}", log.0.display());
    }
    if let Some(gpu) = adapter {
        info!(
            "GPU {} through {:?}, {:?}, driver {}",
            gpu.name, gpu.backend, gpu.device_type, gpu.driver
        );
    }
    if let Ok(window) = window.single() {
        info!(
            "window {} x {} at scale {}",
            window.width(),
            window.height(),
            window.scale_factor()
        );
    }
    if let Some(settings) = settings {
        info!("graphics {:?}", settings.graphics);
        info!("view {:?}", settings.view);
        info!("gameplay {:?}", settings.gameplay);
    }
}

/// Run condition: the settings exist and changed this frame.
pub(super) fn changed(settings: Option<Res<Persistent<Settings>>>) -> bool {
    settings.is_some_and(|settings| settings.is_changed())
}

/// Returns a line for each section that differs between `was` and `now`.
pub fn differences(was: &Settings, now: &Settings) -> Vec<String> {
    let mut lines = Vec::new();
    if was.graphics != now.graphics {
        lines.push(format!("graphics {:?} -> {:?}", was.graphics, now.graphics));
    }
    if was.view != now.view {
        lines.push(format!("view {:?} -> {:?}", was.view, now.view));
    }
    if was.gameplay != now.gameplay {
        lines.push(format!("gameplay {:?} -> {:?}", was.gameplay, now.gameplay));
    }
    if was.audio != now.audio {
        lines.push(format!("audio {:?} -> {:?}", was.audio, now.audio));
    }
    lines
}

/// Writes what changed in the settings and counts the change. The first sight of the settings is
/// the start, which [`started`] already wrote.
pub(super) fn settings(
    settings: Res<Persistent<Settings>>,
    mut counters: ResMut<Counters>,
    mut was: Local<Option<Settings>>,
) {
    let now: &Settings = &settings;
    if let Some(before) = was.as_ref() {
        let lines = differences(before, now);
        if lines.is_empty() {
            return;
        }
        counters.settings += 1;
        for line in lines {
            info!("settings changed: {line}");
        }
    }
    *was = Some(now.clone());
}
