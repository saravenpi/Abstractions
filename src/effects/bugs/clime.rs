//! How much small life a place supports: warmth, wetness, plants, height, the hour and the weather.
//!
//! Insect activity starts near 10 to 15 C and is held back by rain and wind; abundance rises with
//! temperature, water and plants, and is highest where all three are.

use super::habit::Habit;
use super::tune::{GALE, HOT, RAIN_OUT, THIN, WARM};
use crate::render::smoothstep;

/// The place around the camera as small life reads it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Clime {
    /// True on a living planet whose life has reached shells, with air: small life can be there.
    pub alive: bool,
    /// True when the air is thick enough to fly in.
    pub flight: bool,
    /// True when the planet has a liquid for striders to skate on.
    pub sea: bool,
    /// Air temperature in kelvin.
    pub temperature: f32,
    /// Wetness of the climate, from 0 (no rain at all) to 1 (the coasts of home).
    pub moisture: f32,
    /// Plants around, from 0 (bare) to 1 (every slot of the plants read is filled).
    pub plants: f32,
    /// Plants in flower around, from 0 to 1, as a share of the same slots.
    pub flowers: f32,
    /// Daylight from 0 (night) to 1 (day).
    pub daylight: f32,
    /// How hard it rains, from 0 to 1.
    pub rain: f32,
    /// Wind in metres per second.
    pub wind: f32,
    /// Height above sea level in metres.
    pub height: f32,
    /// True under the ground, in a cave.
    pub under: bool,
}

/// Returns how much small life the place of `c` supports, from 0 to 1, whatever the hour and the
/// weather: none on a dead, airless or frozen world, and more with warmth, wetness and plants.
pub fn abundance(c: &Clime) -> f32 {
    if !c.alive {
        return 0.0;
    }
    let t = c.temperature;
    let warm = smoothstep(WARM.0, WARM.1, t) * (1.0 - smoothstep(HOT.0, HOT.1, t));
    let wet = 0.25 + 0.75 * c.moisture.clamp(0.0, 1.0);
    let green = match c.under {
        true => 0.6,
        false => 0.3 + 0.7 * c.plants.clamp(0.0, 1.0),
    };
    let thin = 1.0 - smoothstep(THIN.0, THIN.1, c.height);
    warm * wet * green * thin
}

/// Returns how far the weather of `c` lets flyers out, from 0 to 1: none from [`RAIN_OUT`] of rain
/// or a wind of [`GALE`].
pub fn calm(c: &Clime) -> f32 {
    let dry = (1.0 - c.rain / RAIN_OUT).clamp(0.0, 1.0);
    dry * (1.0 - smoothstep(0.5 * GALE, GALE, c.wind))
}

/// Returns what a group of `habit` needs of the place of `c`, from 0 to 1: flowers for flutterers
/// and pollinators, wetness or heat for glows, water for skaters, and only glows in a cave. Flies
/// of carrion are never rolled in a cell: a carcass calls them.
fn needs(c: &Clime, habit: Habit) -> f32 {
    let flowers = c.flowers.clamp(0.0, 1.0);
    let wet = c.moisture.clamp(0.0, 1.0);
    match habit {
        _ if c.under => f32::from(u8::from(habit == Habit::Glow)),
        Habit::Flutter => 0.15 + 0.85 * flowers,
        Habit::Hover => flowers,
        Habit::Glow => wet.max(smoothstep(295.0, 305.0, c.temperature)),
        Habit::Skate => f32::from(u8::from(c.sea)),
        Habit::Cloud => 0.5 + 0.5 * wet,
        Habit::Crawl => 1.0,
        Habit::Carrion => 0.0,
    }
}

/// Returns the share of the cells around `c` that hold a group of `habit` now, from 0 to 1: the
/// abundance, the hour of the habit, the weather and what the habit needs. Flyers need air and calm
/// weather; walkers and skaters only slow down in the rain.
pub fn share(c: &Clime, habit: Habit) -> f32 {
    let weather = match habit.flies() {
        true => calm(c) * f32::from(u8::from(c.flight)),
        false => 1.0 - 0.5 * c.rain.clamp(0.0, 1.0),
    };
    abundance(c) * habit.hours(c.daylight) * weather * needs(c, habit)
}

#[cfg(test)]
#[path = "tests_clime.rs"]
mod tests;
