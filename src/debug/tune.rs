//! Tuning of the debug tools.

/// Frame time in milliseconds above which a frame is a hitch and the log says why.
pub const HITCH_MS: f32 = 50.0;

/// Seconds between two hitch lines in the log; the hitches in between are counted.
pub const HITCH_GAP: f64 = 1.0;

/// Log files kept in the logs folder, the one of this run included.
pub const KEEP: usize = 5;

/// Seconds between two refreshes of the debug overlay.
pub const REFRESH: f32 = 0.25;
