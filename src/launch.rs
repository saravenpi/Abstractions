//! How the game opens: the first window and the graphics backends the renderer may use.
//!
//! The first window opens maximised, so it fits the work area of the screen whatever the system
//! scaling, with the taskbar or the dock left visible. On Windows the renderer asks for Vulkan
//! and Direct3D 12 only: wgpu lists Vulkan adapters before Direct3D 12 ones of the same kind, so
//! Vulkan wins where it runs and Direct3D 12 takes over where it does not. `WGPU_BACKEND` forces
//! a backend, as wgpu reads it.

use bevy::prelude::*;
use bevy::render::RenderPlugin;
use bevy::render::settings::{Backends, WgpuSettings};
use bevy::window::WindowResizeConstraints;

/// Returns whether the first window opens maximised: not when it opens fullscreen, and not on
/// macOS, where a maximised window covers the whole desktop and the default size already fits.
pub fn maximised(fullscreen: bool, os: &str) -> bool {
    !fullscreen && os != "macos"
}

/// Returns the main window: its title, its application name for Wayland, its smallest size, and
/// maximised as [`maximised`] says. `fullscreen` is the saved setting, applied by the settings.
pub fn window(fullscreen: bool) -> Window {
    let mut window = Window {
        title: "Abstractions".into(),
        name: Some("abstractions".into()),
        resize_constraints: WindowResizeConstraints {
            min_width: 960.0,
            min_height: 540.0,
            ..default()
        },
        ..default()
    };
    if maximised(fullscreen, std::env::consts::OS) {
        window.set_maximized(true);
    }
    window
}

/// Returns the backends the renderer may use on `os` when `WGPU_BACKEND` holds `asked`: Vulkan
/// and Direct3D 12 on Windows, so OpenGL is never picked there, and nothing to change elsewhere
/// or when the player forced a backend, which Bevy then reads itself.
pub fn backends(asked: Option<&str>, os: &str) -> Option<Backends> {
    match (asked, os) {
        (None, "windows") => Some(Backends::VULKAN | Backends::DX12),
        _ => None,
    }
}

/// Returns the render plugin with the backends `chosen` by [`backends`], or Bevy's own choice.
pub fn render(chosen: Option<Backends>) -> RenderPlugin {
    let mut settings = WgpuSettings::default();
    if chosen.is_some() {
        settings.backends = chosen;
    }
    RenderPlugin {
        render_creation: settings.into(),
        ..default()
    }
}

/// Returns the log line that says which backends the renderer was asked for and why. The line
/// after it, `GPU ... through`, says which one it took.
pub fn told(asked: Option<&str>, chosen: Option<Backends>) -> String {
    match (asked, chosen) {
        (Some(list), _) => format!("graphics backend {list}, from WGPU_BACKEND"),
        (None, Some(set)) => format!("graphics backends {set:?}, Vulkan first"),
        (None, None) => "graphics backend left to wgpu".into(),
    }
}

#[cfg(test)]
mod tests;
