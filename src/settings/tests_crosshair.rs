//! Tests of the crosshair options: the defaults are the old look, a file from before them loads
//! with the defaults, every step survives a save, and the steps move and stop at both ends.

use super::{Crosshair, CrosshairColour, Settings};

/// A new settings file keeps the crosshair as it was: 100 percent, soft white.
#[test]
fn the_defaults_are_the_old_look() {
    let look = Settings::default().gameplay.crosshair;
    assert_eq!((look.size, look.colour), (100, CrosshairColour::Soft));
    assert_eq!(look.scale(), 1.0);
    assert_eq!(Crosshair::SIZES[0], 100);
    assert_eq!(CrosshairColour::ALL[0], CrosshairColour::default());
    assert!(Crosshair::SIZES.contains(&300));
}

/// A file written before the options existed loads, keeps its values and gets the defaults.
#[test]
fn an_old_file_loads_with_the_defaults() {
    let old = "[graphics]\nfov = 90\n\n[gameplay]\nhitstop = 0.5\nblood = false\n";
    let parsed: Settings = toml::from_str(old).unwrap();
    assert_eq!(parsed.gameplay.crosshair, Crosshair::default());
    assert_eq!((parsed.graphics.fov, parsed.gameplay.hitstop), (90, 0.5));
    assert!(!parsed.gameplay.blood);
    let only_size: Settings = toml::from_str("[gameplay.crosshair]\nsize = 200\n").unwrap();
    let look = only_size.gameplay.crosshair;
    assert_eq!((look.size, look.colour), (200, CrosshairColour::Soft));
}

/// Every size with every colour survives a TOML round trip.
#[test]
fn every_step_round_trips() {
    for size in Crosshair::SIZES {
        for colour in CrosshairColour::ALL {
            let mut settings = Settings::default();
            settings.gameplay.crosshair = Crosshair { size, colour };
            let text = toml::to_string(&settings).unwrap();
            let back: Settings = toml::from_str(&text).unwrap();
            assert_eq!(back, settings, "{text}");
        }
    }
}

/// A size no step names moves to the nearest step when read.
#[test]
fn a_size_off_the_steps_moves_to_the_nearest() {
    let read = |size: u32| {
        let text = format!("[gameplay.crosshair]\nsize = {size}\n");
        let parsed: Settings = toml::from_str(&text).unwrap();
        parsed.gameplay.crosshair.size
    };
    assert_eq!(
        [0, 120, 125, 180, 1000].map(read),
        [100, 100, 100, 200, 300]
    );
}

/// The sizes and the colours move one step at a time and stop at both ends, and each colour
/// has a name of its own.
#[test]
fn the_steps_move_and_stop_at_the_ends() {
    let mut look = Crosshair::default();
    assert_eq!(look.resized(-1), 100);
    let mut seen = vec![look.size_label()];
    for _ in 0..6 {
        look.size = look.resized(1);
        seen.push(look.size_label());
    }
    assert_eq!(
        seen,
        ["100%", "150%", "200%", "250%", "300%", "300%", "300%"]
    );
    assert_eq!(CrosshairColour::Soft.moved(-1), CrosshairColour::Soft);
    assert_eq!(CrosshairColour::Soft.moved(1), CrosshairColour::White);
    assert_eq!(CrosshairColour::Green.moved(1), CrosshairColour::Green);
    let mut names: Vec<&str> = CrosshairColour::ALL.map(CrosshairColour::label).to_vec();
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), CrosshairColour::ALL.len());
}
