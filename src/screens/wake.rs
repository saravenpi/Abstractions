//! The script and the timing of the wake-up sequence: its lines play on their own clock, faster
//! once the world is ready, and the cover fades only once the world has been drawn ready.

use bevy::prelude::*;

use super::loading::Arrival;

/// Seconds before the first line, and between two lines.
const PACE: (f32, f32) = (0.3, 0.8);

/// Seconds between a line and its status word.
pub const STATUS_DELAY: f32 = 0.45;

/// Seconds the finished sequence stays before the fade.
const HOLD: f32 = 0.65;

/// Seconds the fade to the world takes.
pub const FADE: f32 = 0.4;

/// Most seconds the lines left take once the world is ready: they speed up to end within it.
pub const RUSH: f32 = 0.6;

/// Frames the world is drawn ready under the cover before it fades: pipelines specialise and
/// shadows fill.
pub const SETTLE_FRAMES: u32 = 4;

/// Seconds the sounds of the world take to come up once the fade starts.
pub const SOUND_FADE: f32 = 1.0;

/// Returns the lines of the sequence as label and status: the full wake-up of a new world, or
/// the single line of a resumed one.
pub fn script(arrival: &Arrival) -> Vec<(&'static str, String)> {
    if !arrival.fresh {
        return vec![("LINK", "RESTORED".to_string())];
    }
    let place = format!("{}, {}", arrival.planet, arrival.star).to_uppercase();
    vec![
        ("QUANTUM LINK", "ESTABLISHED".to_string()),
        ("OPERATOR", "CONNECTED".to_string()),
        ("UNIT 01", "ONLINE".to_string()),
        ("COMPANION UNIT", "ONLINE".to_string()),
        ("LOCATION", place),
    ]
}

/// Returns the second at which line `index` appears.
pub fn line_time(index: usize) -> f32 {
    PACE.0 + PACE.1 * index as f32
}

/// Returns the second at which a sequence of `lines` lines starts to fade, and the second it ends.
pub fn timeline(lines: usize) -> (f32, f32) {
    let fade_at = line_time(lines.saturating_sub(1)) + STATUS_DELAY + HOLD;
    (fade_at, fade_at + FADE)
}

/// The clock of the boot screen.
#[derive(Resource, Debug, Clone, Copy, PartialEq, Default)]
pub struct Boot {
    /// Real seconds since the boot screen appeared.
    pub clock: f32,
    /// Seconds into the script: the lines shown so far.
    pub script: f32,
    /// Second of the script at which every line is shown and has been held.
    pub end: f32,
    /// How fast the script plays: 1, or faster once the world is ready.
    rate: f32,
    /// Frames in a row the world has been ready.
    ready_frames: u32,
    /// Second of [`Boot::clock`] at which the fade started.
    pub fade_from: Option<f32>,
    /// Words of what the world is still waited for, or nothing once it is ready.
    pub waiting: Option<&'static str>,
}

impl Boot {
    /// Returns the clock of a boot screen of `lines` lines, at its start.
    pub fn new(lines: usize) -> Self {
        Self {
            end: timeline(lines).0,
            rate: 1.0,
            ..default()
        }
    }

    /// Moves the clock on by a frame of `delta` seconds, in which the world was ready or not. Once
    /// ready the lines left speed up to end within [`RUSH`]. The fade starts once every line is
    /// shown and the world has been drawn ready [`SETTLE_FRAMES`] frames in a row.
    pub fn step(&mut self, delta: f32, ready: bool) {
        self.clock += delta;
        if ready && self.ready_frames == 0 {
            self.rate = self.rate.max((self.end - self.script) / RUSH);
        }
        self.ready_frames = if ready { self.ready_frames + 1 } else { 0 };
        self.script = (self.script + delta * self.rate).min(self.end);
        let settled = self.ready_frames >= SETTLE_FRAMES;
        if self.fade_from.is_none() && settled && self.script >= self.end {
            self.fade_from = Some(self.clock);
        }
    }

    /// Returns how far a ramp of `seconds` that starts with the fade has come, from 0 to 1: the
    /// fade itself over [`FADE`], the sounds of the world over [`SOUND_FADE`].
    pub fn ramp(&self, seconds: f32) -> f32 {
        self.fade_from
            .map_or(0.0, |from| ((self.clock - from) / seconds).clamp(0.0, 1.0))
    }

    /// Returns true once every line is shown and the world is still waited for: the progress
    /// line says what for.
    pub fn stuck(&self) -> bool {
        self.script >= self.end && self.fade_from.is_none()
    }
}
