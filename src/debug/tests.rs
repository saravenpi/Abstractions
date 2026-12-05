//! Tests of the debug tools: the log file names and their rotation, the debug level, the hitch
//! line and its rate, the overlay lines and its toggle, and old settings with the debug lines
//! off.

use bevy::prelude::*;

use super::Counters;
use super::file::{debugging, filter, name, open, rotate};
use super::hitch::{Gate, line};
use super::overlay::{Panel, readout};
use super::report::differences;
use super::{Overlay, ToggleOverlay};
use crate::settings::Settings;

/// A start time names its file in UTC, so the names sort by time.
#[test]
fn a_log_file_is_named_by_its_start() {
    assert_eq!(name(0), "abstractions-1970-01-01-000000.log");
    assert_eq!(name(1_796_484_612), "abstractions-2026-12-05-153012.log");
    assert!(name(1_796_484_612) < name(1_796_484_613));
}

/// Opening a new log in a folder of seven keeps five, the newest, the new one among them.
#[test]
fn the_log_folder_keeps_five_files() {
    let dir = std::env::temp_dir().join(format!("abstractions-logs-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    for at in 0..7 {
        std::fs::write(dir.join(name(at * 60)), "old").unwrap();
    }
    let (path, _) = open(&dir, 3600).unwrap();
    let mut left: Vec<String> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    left.sort();
    assert_eq!(left.len(), 5, "{left:?}");
    assert_eq!(left[0], name(180));
    assert!(path.exists() && left[4] == name(3600));
    rotate(&dir, 0).unwrap();
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    std::fs::remove_dir_all(&dir).unwrap();
}

/// The debug lines follow the setting or the environment, and the filter asks for them.
#[test]
fn debug_lines_follow_the_setting_and_the_environment() {
    assert!(!debugging(false, None));
    assert!(!debugging(false, Some("info")));
    assert!(debugging(false, Some(" DEBUG ")));
    assert!(debugging(true, None));
    assert!(filter(true).ends_with(",abstractions=debug"));
    assert!(!filter(false).contains("abstractions="));
}

/// The hitch line names the time, every counter and the camera, and a second hitch within the
/// gap is counted into the next line instead of written.
#[test]
fn a_hitch_is_written_once_a_second_with_its_counters() {
    let counters = Counters {
        meshes: 3,
        chunks: 1,
        swaps: 2,
        passes: 1,
        settings: 0,
    };
    let said = line(83.24, &counters, (1520.4, 210.0), 4);
    assert_eq!(
        said,
        "hitch 83.2 ms: 3 new meshes, 1 chunks, 2 level swaps, 1 pass switches, 0 settings \
         applied, altitude 1520 m, speed 210 m/s, 4 hitches since the last line"
    );
    let mut gate = Gate::default();
    assert_eq!(gate.pass(10.0), Some(0));
    assert_eq!(gate.pass(10.4), None);
    assert_eq!(gate.pass(10.9), None);
    assert_eq!(gate.pass(11.1), Some(2));
}

/// The overlay reads the frame rate, the counters and the camera in four lines.
#[test]
fn the_overlay_reads_four_lines() {
    let sums = Counters {
        meshes: 12,
        ..Counters::default()
    };
    let lines = readout((1.0 / 60.0, 0.05), &sums, (950.0, 95.0, 220.0, true));
    let lines: Vec<&str> = lines.lines().collect();
    assert_eq!(lines[0], "60 fps  16.7 ms  worst 50.0 ms");
    assert!(lines[1].starts_with("12 meshes"));
    assert_eq!(lines[3], "shadow reach 220 m  occlusion on");
}

/// Settings saved before the debug setting load with the debug lines off, and a change of it
/// is one line about the gameplay section.
#[test]
fn old_settings_load_with_debug_off() {
    let old: Settings =
        toml::from_str("player_name = \"Ada\"\n[gameplay]\nblood = false\n").unwrap();
    assert!(!old.gameplay.debug_log && !old.gameplay.blood);
    let mut now = old.clone();
    now.gameplay.debug_log = true;
    let lines = differences(&old, &now);
    assert_eq!(lines.len(), 1);
    assert!(lines[0].starts_with("gameplay ") && lines[0].contains("debug_log: true"));
}

/// Returns whether the overlay text is on screen and whether [`Overlay`] says it is.
fn overlay_shown(app: &mut App) -> (bool, bool) {
    let mut panels = app.world_mut().query_filtered::<&Visibility, With<Panel>>();
    let visible = *panels.single(app.world()).unwrap() != Visibility::Hidden;
    (visible, app.world().resource::<Overlay>().shown)
}

/// No function key shows the overlay; each [`ToggleOverlay`] flips it.
#[test]
fn the_overlay_flips_on_its_message_and_on_no_key() {
    let mut app = App::new();
    app.add_plugins(MinimalPlugins)
        .init_resource::<ButtonInput<KeyCode>>()
        .add_plugins(super::overlay::plugin);
    app.update();
    assert_eq!(overlay_shown(&mut app), (false, false));
    let function_keys = [
        KeyCode::F1,
        KeyCode::F2,
        KeyCode::F3,
        KeyCode::F4,
        KeyCode::F5,
        KeyCode::F6,
        KeyCode::F7,
        KeyCode::F8,
        KeyCode::F9,
        KeyCode::F10,
        KeyCode::F11,
        KeyCode::F12,
    ];
    let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    function_keys.into_iter().for_each(|key| keys.press(key));
    app.update();
    assert_eq!(overlay_shown(&mut app), (false, false));
    app.world_mut().write_message(ToggleOverlay);
    app.update();
    assert_eq!(overlay_shown(&mut app), (true, true));
    app.world_mut().write_message(ToggleOverlay);
    app.update();
    assert_eq!(overlay_shown(&mut app), (false, false));
}
