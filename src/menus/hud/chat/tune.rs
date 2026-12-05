//! Tuning constants of the chat.

/// How many of the last lines the chat keeps and shows above its field, in lines.
pub const LINES: usize = 8;

/// Seconds a new line stays fully shown while the chat is closed.
pub const SHOW: f64 = 8.0;

/// Seconds a line takes to fade out once [`SHOW`] is over.
pub const FADE: f64 = 1.0;

/// The most characters a line takes, in characters.
pub const CHARS: usize = 120;

/// Width of the chat column, in logical pixels at the 720 pixel reference.
pub const WIDTH: f32 = 480.0;
