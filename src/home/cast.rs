//! The light the glows cast around them: which of them are lamps, and how strong at an hour.

use bevy::prelude::*;

use super::glow::{Glow, Mood};

/// Share of its night power a light outside keeps at full day.
const DAY_SHARE: f32 = 0.15;

impl Glow {
    /// Returns the colour of the light the glow casts, at full strength.
    pub fn cast(self) -> Color {
        let rgb = self.tint(0.0);
        Color::linear_rgb(rgb.x, rgb.y, rgb.z)
    }

    /// Returns the power in lumens at night and the range in metres of the light the glow
    /// casts, or nothing for a glow that lights nothing around it.
    pub fn lamp(self) -> Option<(f32, f32)> {
        match self {
            Glow::Strip => Some((8_000.0, 6.0)),
            Glow::Room => Some((15_000.0, 6.0)),
            Glow::Post => Some((16_000.0, 12.0)),
            Glow::Repair => Some((1_500.0, 4.0)),
            Glow::Dock => Some((14_000.0, 7.0)),
            Glow::Beacon => Some((60_000.0, 30.0)),
            _ => None,
        }
    }

    /// Returns the power in lumens of the light the glow casts in `mood`: weak by day outside, full
    /// inside whatever the hour, and in step with the glow.
    pub fn power(self, mood: Mood) -> f32 {
        let outside = mood.night.clamp(0.0, 1.0).powi(2).max(DAY_SHARE);
        let share = if self.indoor() { 1.0 } else { outside };
        let lumens = self.lamp().map_or(0.0, |(lumens, _)| lumens);
        lumens * share * self.beat(mood.seconds) * self.work(mood.repair)
    }
}
