//! Tests of the dig mode line: it names the mode, and a level dig says its locked height in metres
//! above sea level, or how to lock one.

use super::words;
use crate::craft::pack::mode::DigMode;

/// Each mode is named; a level dig with no height says the first blow locks it, and a locked one
/// gives the height to half a metre, under the sea too.
#[test]
fn the_line_names_the_mode_and_the_locked_height() {
    assert_eq!(words(DigMode::Free, None), "Dig: freeform");
    assert_eq!(words(DigMode::Block, Some(3)), "Dig: block");
    assert_eq!(
        words(DigMode::Level, None),
        "Dig: level, the first blow locks the height"
    );
    assert_eq!(words(DigMode::Level, Some(3)), "Dig: level at 1.5 m");
    assert_eq!(words(DigMode::Level, Some(-4)), "Dig: level at -2.0 m");
}
