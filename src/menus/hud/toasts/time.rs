//! The life of one toast in seconds: it enters, holds for as long as its weight asks, then
//! leaves. Every duration comes from `ui::motion`.

use super::tune::{STALE_GOOD, STALE_NOTE, STALE_WARN};
use crate::ui::{Weight, motion};

/// Returns the seconds a toast of `weight` holds between its entry and its exit.
pub const fn hold(weight: Weight) -> f32 {
    match weight {
        Weight::Note => motion::TOAST_NOTE,
        Weight::Good => motion::TOAST_GOOD,
        Weight::Warn => motion::TOAST_WARN,
        Weight::Great => motion::TOAST_GREAT,
    }
}

/// Returns the seconds a toast of `weight` is on screen, its entry and its exit included.
pub fn life(weight: Weight) -> f32 {
    motion::TOAST_IN + hold(weight) + motion::TOAST_OUT
}

/// Returns the seconds a toast of `weight` may wait before it is stale. One for something rare
/// never is.
pub const fn keeps(weight: Weight) -> f32 {
    match weight {
        Weight::Note => STALE_NOTE,
        Weight::Good => STALE_GOOD,
        Weight::Warn => STALE_WARN,
        Weight::Great => f32::INFINITY,
    }
}

/// Returns how much a weight matters, from 0 for an ordinary toast to 3 for a rare one.
pub const fn rank(weight: Weight) -> u8 {
    match weight {
        Weight::Note => 0,
        Weight::Good => 1,
        Weight::Warn => 2,
        Weight::Great => 3,
    }
}

/// Returns whether a toast of `weight` shown for `age` seconds is on its way out: a repeat no
/// longer joins it.
pub fn leaving(age: f32, weight: Weight) -> bool {
    age >= motion::TOAST_IN + hold(weight)
}

/// Returns the opacity of a toast of `weight` shown for `age` seconds: it eases in, holds whole,
/// then eases out.
pub fn opacity(age: f32, weight: Weight) -> f32 {
    let left = life(weight) - age;
    motion::ease_out((age / motion::TOAST_IN).min(left / motion::TOAST_OUT))
}

/// Returns the pixels a toast shown for `age` seconds still stands from its place, toward the
/// screen edge. It is nothing once the toast has entered, and always nothing when `calm`, the
/// reduce motion setting.
pub fn slide(age: f32, calm: bool) -> f32 {
    match calm {
        true => 0.0,
        false => motion::TOAST_SLIDE * (1.0 - motion::ease_out(age / motion::TOAST_IN)),
    }
}
