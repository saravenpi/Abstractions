//! Tests of the dig mode line: it names the mode, and a level dig says how far its locked height
//! lies over or under the feet, or how to lock one.

use super::words;
use crate::craft::pack::mode::DigMode;

/// Each mode is named, and only a level dig tells a height; a level dig with none says how to set
/// it, and a locked one gives it from the feet to half a metre, with no sign and no sea level.
#[test]
fn the_line_names_the_mode_and_the_locked_height() {
    assert_eq!(words(DigMode::Free, None), "Dig: freeform");
    assert_eq!(words(DigMode::Block, Some(1.5)), "Dig: block");
    assert_eq!(
        words(DigMode::Level, None),
        "Dig: level, strike to set the height"
    );
    assert_eq!(words(DigMode::Level, Some(0.2)), "Dig: level, at your feet");
    assert_eq!(
        words(DigMode::Level, Some(1.4)),
        "Dig: level, 1.5 m above your feet"
    );
    assert_eq!(
        words(DigMode::Level, Some(-2.1)),
        "Dig: level, 2.0 m below your feet"
    );
}

/// The longest line stays short enough to clear the toasts at the right edge of a 16:10 window.
#[test]
fn the_line_stays_short() {
    let lines = [
        words(DigMode::Level, None),
        words(DigMode::Level, Some(-12.5)),
    ];
    for line in lines {
        assert!(line.chars().count() <= 36, "{line}");
    }
}
