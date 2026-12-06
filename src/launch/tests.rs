//! Checks of how the game opens: the maximised first window and the backends asked for.

use bevy::render::settings::Backends;

use super::{backends, maximised, told};

/// The first window opens maximised on Windows and Linux, not fullscreen and not on macOS.
#[test]
fn the_first_window_opens_maximised_where_it_helps() {
    assert!(maximised(false, "windows"));
    assert!(maximised(false, "linux"));
    assert!(!maximised(true, "windows"));
    assert!(!maximised(false, "macos"));
}

/// Windows asks for Vulkan and Direct3D 12 only; a forced backend and the other systems are
/// left to Bevy.
#[test]
fn windows_asks_for_vulkan_and_dx12_unless_forced() {
    assert_eq!(
        backends(None, "windows"),
        Some(Backends::VULKAN | Backends::DX12)
    );
    assert_eq!(backends(Some("dx12"), "windows"), None);
    assert_eq!(backends(None, "macos"), None);
    assert_eq!(backends(None, "linux"), None);
}

/// The log line names the forced backend, or the set asked for.
#[test]
fn the_log_line_says_why() {
    assert!(told(Some("dx12"), None).contains("dx12, from WGPU_BACKEND"));
    let windows = told(None, backends(None, "windows"));
    assert!(windows.contains("VULKAN") && windows.contains("DX12"));
    assert_eq!(told(None, None), "graphics backend left to wgpu");
}
