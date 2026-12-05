//! Tests of the HUD size setting: each step scales the HUD by its share while the menus keep the
//! interface size, every scale lands text on whole pixels, the setting survives a save and an old
//! file loads at the usual size, and the stepper walks the steps.

use bevy::math::Vec2;

use super::field::{Field, step};
use crate::settings::{HUD_SIZES, InterfaceSize, Settings, hud_factor};
use crate::ui::{hud_scale, ui_scale};

/// Returns the scale of the HUD at each step in a window of `window` logical pixels.
fn steps(window: Vec2) -> [f32; 6] {
    HUD_SIZES.map(|percent| hud_scale(window, InterfaceSize::Normal, hud_factor(percent)))
}

/// At 1440 pixels the HUD at 50 percent is half the size of the menus, which keep theirs, and
/// every step is its own; at 720 the steps land on the nearest quarter, never under a half.
#[test]
fn each_step_scales_the_hud_and_not_the_menus() {
    let large = Vec2::new(2560.0, 1440.0);
    let menus = ui_scale(large, InterfaceSize::Normal);
    assert_eq!(menus, 2.0);
    assert_eq!(steps(large), [1.0, 1.25, 1.5, 1.75, 2.0, 2.5]);
    assert_eq!(
        steps(large)[0],
        menus / 2.0,
        "the HUD at 50 percent is half size"
    );
    assert_eq!(
        steps(Vec2::new(1280.0, 720.0)),
        [0.5, 0.5, 0.75, 1.0, 1.0, 1.25]
    );
}

/// Every scale of the HUD is a multiple of a quarter, so the type scale lands on whole pixels.
#[test]
fn every_hud_scale_keeps_text_on_whole_pixels() {
    for window in [
        Vec2::new(960.0, 540.0),
        Vec2::new(1280.0, 720.0),
        Vec2::new(2560.0, 1440.0),
    ] {
        for scale in steps(window) {
            for text in [16.0, 20.0, 32.0, 72.0] {
                assert_eq!(text * scale, (text * scale).round(), "{text} at {scale}");
            }
        }
    }
}

/// The step is saved with the settings, and a file from before it loads at 100 percent.
#[test]
fn the_hud_size_survives_a_save_and_old_files_load_usual() {
    let mut settings = Settings::default();
    settings.gameplay.hud_size = 75;
    let saved = toml::to_string(&settings).unwrap();
    let loaded: Settings = toml::from_str(&saved).unwrap();
    assert_eq!(loaded.gameplay.hud_size, 75);
    let old: Settings =
        toml::from_str("[gameplay]\nhitstop = 0.5\ninterface = \"Large\"\n").unwrap();
    assert_eq!(old.gameplay.hud_size, 100);
}

/// The stepper walks the steps and stops on the first and the last; a size between steps moves
/// from the nearest one.
#[test]
fn the_stepper_walks_the_hud_sizes() {
    let mut settings = Settings::default();
    let mut press = |dir| {
        step(&mut settings, Field::HudSize, dir);
        settings.gameplay.hud_size
    };
    assert_eq!([press(1), press(1)], [125, 125]);
    let down: Vec<u8> = (0..6).map(|_| press(-1)).collect();
    assert_eq!(down, vec![100, 90, 75, 60, 50, 50]);
    settings.gameplay.hud_size = 80;
    step(&mut settings, Field::HudSize, 1);
    assert_eq!(settings.gameplay.hud_size, 90);
}
