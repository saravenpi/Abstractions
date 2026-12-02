//! The habits of small life: what a group does, where and when, and how big it is drawn.

use crate::render::smoothstep;

/// What a group of small life does.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum Habit {
    /// A shimmering swarm of tiny flyers hanging over one spot, most at dusk.
    #[default]
    Cloud,
    /// A few broad-winged flyers that flap between flowers by day.
    Flutter,
    /// Pollinators darting between blooms by day.
    Hover,
    /// Night flyers that flash, in wet or warm places and in caves.
    Glow,
    /// Walkers on the ground.
    Crawl,
    /// Striders on still water.
    Skate,
    /// Flies over a carcass.
    Carrion,
}

/// How a group of one habit is built and moves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shape {
    /// Fewest and most members.
    pub members: (u8, u8),
    /// Length of one member in metres, or the span of its wings, before the planet scales it.
    pub size: f32,
    /// Lowest and highest height in metres of the centre of the group over the ground.
    pub lift: (f32, f32),
    /// Radius in metres members keep around the centre.
    pub spread: f32,
    /// Cruising speed in metres per second.
    pub speed: f32,
    /// Restless acceleration in metres per second squared.
    pub jitter: f32,
    /// Metres the centre wanders on the shared clock.
    pub wander: f32,
}

/// Returns a shape from its numbers, in the order of the fields.
const fn shape(members: (u8, u8), size: f32, lift: (f32, f32), more: [f32; 4]) -> Shape {
    Shape {
        members,
        size,
        lift,
        spread: more[0],
        speed: more[1],
        jitter: more[2],
        wander: more[3],
    }
}

impl Habit {
    /// Every habit, in the order of the looks of a brood.
    pub const ALL: [Habit; 7] = [
        Habit::Cloud,
        Habit::Flutter,
        Habit::Hover,
        Habit::Glow,
        Habit::Crawl,
        Habit::Skate,
        Habit::Carrion,
    ];

    /// Returns true for the habits that fly, which need air and hide from rain and wind.
    pub fn flies(self) -> bool {
        !matches!(self, Habit::Crawl | Habit::Skate)
    }

    /// Returns true for the habits that stay on a surface, the ground or the water.
    pub fn grounded(self) -> bool {
        !self.flies()
    }

    /// Returns how a group of the habit is built and moves.
    pub fn shape(self) -> Shape {
        match self {
            Habit::Cloud => shape((20, 32), 0.004, (0.8, 2.5), [0.7, 1.2, 8.0, 1.5]),
            Habit::Flutter => shape((2, 5), 0.06, (0.4, 1.8), [3.0, 1.5, 3.0, 5.0]),
            Habit::Hover => shape((3, 7), 0.012, (0.3, 1.2), [2.0, 3.0, 8.0, 3.0]),
            Habit::Glow => shape((10, 24), 0.012, (0.4, 2.5), [4.0, 0.6, 1.5, 3.0]),
            Habit::Crawl => shape((4, 10), 0.012, (0.0, 0.0), [1.5, 0.08, 0.6, 0.5]),
            Habit::Skate => shape((4, 9), 0.015, (0.0, 0.0), [2.0, 0.5, 4.0, 1.5]),
            Habit::Carrion => shape((12, 24), 0.006, (0.2, 0.7), [0.6, 2.0, 10.0, 0.0]),
        }
    }

    /// Returns how much of the habit is out at `daylight`, from 0 (night) to 1 (day): swarms most
    /// at dusk, flutterers, pollinators and skaters by day, glows by night, crawlers always.
    pub fn hours(self, daylight: f32) -> f32 {
        let dusk = 1.0 - (2.0 * daylight - 1.0).abs();
        let day = smoothstep(0.3, 0.7, daylight);
        match self {
            Habit::Cloud => 0.4 + 0.6 * dusk,
            Habit::Flutter | Habit::Hover | Habit::Skate => day,
            Habit::Glow => 1.0 - smoothstep(0.05, 0.3, daylight),
            Habit::Crawl => 1.0,
            Habit::Carrion => 0.4 + 0.6 * day,
        }
    }
}
