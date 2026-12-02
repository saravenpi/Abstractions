//! Tests of the two crosshair rows: they open on the old look, step through every size and
//! every colour, stop at both ends and name each step in words.

use super::describe::describe_general;
use super::field::{Field, step};
use super::rig::display;
use crate::settings::{Crosshair, CrosshairColour, Settings};

/// Returns every value `field` shows as its row is stepped `dir` ten times.
fn walked(settings: &mut Settings, field: Field, dir: i32) -> Vec<String> {
    let mut seen = vec![display(settings, field)];
    for _ in 0..10 {
        step(settings, field, dir);
        let shown = display(settings, field);
        if seen.last() != Some(&shown) {
            seen.push(shown);
        }
    }
    seen
}

/// The rows open on 100 percent and soft white, and a step down from there changes nothing.
#[test]
fn the_rows_open_on_the_old_look() {
    let mut settings = Settings::default();
    assert_eq!(display(&settings, Field::CrosshairSize), "100%");
    assert_eq!(display(&settings, Field::CrosshairColour), "Soft white");
    step(&mut settings, Field::CrosshairSize, -1);
    step(&mut settings, Field::CrosshairColour, -1);
    assert_eq!(settings, Settings::default());
}

/// The size row walks from 100 to 300 percent and back, and stays on both ends.
#[test]
fn the_size_row_walks_every_size() {
    let mut settings = Settings::default();
    let up = walked(&mut settings, Field::CrosshairSize, 1);
    assert_eq!(up, ["100%", "150%", "200%", "250%", "300%"]);
    assert_eq!(settings.gameplay.crosshair.size, 300);
    let down = walked(&mut settings, Field::CrosshairSize, -1);
    assert_eq!(down, ["300%", "250%", "200%", "150%", "100%"]);
    assert_eq!(settings, Settings::default());
}

/// The colour row walks every colour by its name and stays on both ends, and neither row
/// touches the other.
#[test]
fn the_colour_row_walks_every_colour() {
    let mut settings = Settings::default();
    let up = walked(&mut settings, Field::CrosshairColour, 1);
    let names = CrosshairColour::ALL.map(CrosshairColour::label);
    assert_eq!(up, names);
    assert_eq!(
        names,
        [
            "Soft white",
            "White",
            "Edged white",
            "Yellow",
            "Cyan",
            "Magenta",
            "Green"
        ]
    );
    let last = Crosshair {
        size: 100,
        colour: CrosshairColour::Green,
    };
    assert_eq!(settings.gameplay.crosshair, last);
    walked(&mut settings, Field::CrosshairColour, -1);
    assert_eq!(settings, Settings::default());
}

/// Each row says what it is for on the line under the rows.
#[test]
fn each_row_has_its_line() {
    for field in [Field::CrosshairSize, Field::CrosshairColour] {
        assert!(!describe_general(field).is_empty(), "{field:?}");
    }
}
