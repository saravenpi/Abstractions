//! Short numbers and clipped words for the computer tables.

use crate::ui::units::fixed;

/// Formats a number with three significant digits under 100 and no decimals above.
pub(super) fn short(value: f64) -> String {
    match value {
        v if v < 9.995 => fixed(v, 2),
        v if v < 99.95 => fixed(v, 1),
        v => fixed(v, 0),
    }
}
