//! The lights of the base: what each one looks like at a time of day and when the robot is near.

use std::f32::consts::TAU;

use bevy::prelude::*;

/// Seconds between two double flashes of the beacon, and between two pulses of the antenna.
const PERIODS: (f32, f32) = (3.0, 4.5);

/// Seconds a flash of the beacon lasts.
const FLASH: f32 = 0.14;

/// One glowing part of the base. Each is its own mesh and material.
#[derive(Component, Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    /// Thin status strip above the door, and the lit switches of the door.
    Strip,
    /// Ceiling lights of the rooms of the habitat, on by day as by night.
    Room,
    /// Light at the tip of the antenna, pulsing slowly with the quantum link.
    Pulse,
    /// Soft light over the charging dock.
    Dock,
    /// Beacon on the mast of the station.
    Beacon,
    /// The corner and edge lights of the landing pad.
    Corner,
    /// Lamps on posts along the path, lit at night.
    Post,
    /// Lights of the repair station, bright while it mends the robot.
    Repair,
    /// Screens of the console in the hall.
    Screen,
}

/// Number of glowing parts.
pub const GLOWS: usize = 9;

/// What the lights answer to.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Mood {
    /// Seconds since the game started.
    pub seconds: f32,
    /// How dark it is, from 0 at full day to 1 at night.
    pub night: f32,
    /// How much the base has noticed the robot at the door, from 0 to 1.
    pub notice: f32,
    /// How hard the repair station works, from 0 at rest to 1 while it mends the robot.
    pub repair: f32,
}

impl Glow {
    /// Every glow, in the order of `self as usize`.
    pub const ALL: [Glow; GLOWS] = [
        Glow::Strip,
        Glow::Room,
        Glow::Pulse,
        Glow::Dock,
        Glow::Beacon,
        Glow::Corner,
        Glow::Post,
        Glow::Repair,
        Glow::Screen,
    ];

    /// Returns true for a glow inside the habitat, which the day outside does not dim.
    pub fn indoor(self) -> bool {
        matches!(self, Glow::Room | Glow::Repair | Glow::Screen)
    }

    /// Returns the linear colour of the glow at full strength.
    pub(super) fn tint(self, notice: f32) -> Vec3 {
        match self {
            Glow::Strip => Vec3::new(0.25, 0.95, 0.8),
            Glow::Room => Vec3::new(1.0, 0.8, 0.56).lerp(Vec3::new(1.0, 0.9, 0.74), notice),
            Glow::Pulse => Vec3::new(0.45, 0.7, 1.0),
            Glow::Dock => Vec3::new(1.0, 0.9, 0.74),
            Glow::Beacon => Vec3::new(1.0, 0.74, 0.38),
            Glow::Corner => Vec3::new(0.3, 0.62, 1.0),
            Glow::Post => Vec3::new(1.0, 0.84, 0.6),
            Glow::Repair => Vec3::new(0.35, 1.0, 0.7),
            Glow::Screen => Vec3::new(0.3, 0.85, 0.9),
        }
    }

    /// Returns the rhythm of the glow at `seconds`, around one: the flashes of the beacon, the
    /// slow pulse of the antenna and the faint breathing of the window.
    pub(super) fn beat(self, seconds: f32) -> f32 {
        let wave = |period: f32| 0.5 + 0.5 * (seconds * TAU / period).sin();
        match self {
            Glow::Room => 0.97 + 0.06 * wave(9.0),
            Glow::Screen => 0.9 + 0.2 * wave(2.3),
            Glow::Pulse => 0.25 + 3.0 * wave(PERIODS.1).powi(3),
            Glow::Beacon => 0.12 + 0.88 * flash(seconds),
            _ => 1.0,
        }
    }

    /// Returns how many times white the glow shows: above one it blooms. Dim by day, full at night.
    pub fn gain(self, mood: Mood) -> f32 {
        let (day, night, notice) = match self {
            Glow::Strip => (1.1, 2.4, 1.6),
            Glow::Room => (1.5, 1.5, 0.3),
            Glow::Pulse => (0.8, 1.0, 0.0),
            Glow::Dock => (1.0, 2.0, 0.0),
            Glow::Beacon => (2.5, 10.0, 0.0),
            Glow::Corner => (0.9, 1.8, 0.0),
            Glow::Post => (0.6, 3.0, 0.0),
            Glow::Repair => (0.5, 0.5, 0.0),
            Glow::Screen => (1.2, 1.2, 0.0),
        };
        let lit = day + (night - day) * mood.night.clamp(0.0, 1.0);
        lit * self.beat(mood.seconds) * (1.0 + notice * mood.notice) * self.work(mood.repair)
    }

    /// Returns how many times brighter the glow is while the repair station works at `repair`, from 0 to
    /// 1: only the lights of the station answer.
    pub(super) fn work(self, repair: f32) -> f32 {
        match self {
            Glow::Repair => 1.0 + 5.0 * repair.clamp(0.0, 1.0),
            _ => 1.0,
        }
    }

    /// Returns the unlit colour of the glow, brighter than white where it must bloom.
    pub fn color(self, mood: Mood) -> Color {
        let rgb = self.tint(mood.notice) * self.gain(mood);
        Color::linear_rgb(rgb.x, rgb.y, rgb.z)
    }
}

/// Returns the strength of the beacon at `seconds`, from 0 to 1: two short flashes per period.
pub fn flash(seconds: f32) -> f32 {
    let at = seconds.rem_euclid(PERIODS.0);
    let bump = |start: f32| (1.0 - ((at - start) / FLASH - 1.0).powi(2)).max(0.0);
    bump(0.1).max(bump(0.5))
}
