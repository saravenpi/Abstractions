//! The rooms around the ears: the cabin of the ship, and the hall of the habitat with the walls
//! between it and the open air. Ears in the habitat hear the beds of the open air, the wind, the rain,
//! the sea and the ships, through its walls: 15 dB down and dull over 650 Hz, less so the more the
//! door lets in. The sounds made inside ring in the hall, and so does what comes through.
//!
//! Every share here moves smoothly, so walking through the door makes no click: the walls fade in
//! as a mix of the open air and the air through them, and the hall takes what it is sent as far as
//! the ears are in it. The walls cost two one-pole low-passes a side.

use super::room::{Room, Seat};
use super::shape::Shape;
use super::tune::{STEP, WALL, WALL_POLE};
use crate::audio::dsp::filter::{Lag, pole};
use crate::home::HALL;

/// Where the ears are, each from 0 to 1 and smoothed.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Place {
    /// How far they are in the cabin of the ship.
    pub cabin: f32,
    /// How far they are in the habitat.
    pub indoors: f32,
    /// Share of the way from its shut walls to the open air its door gives them.
    pub leak: f32,
}

impl Place {
    /// Returns how far the walls of the habitat stand between the ears and the open air: 1 indoors
    /// with the door shut, 0 outdoors.
    pub fn walls(&self) -> f32 {
        (self.indoors * (1.0 - self.leak)).clamp(0.0, 1.0)
    }
}

/// The cabin, the hall and the walls of the habitat.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rooms {
    /// The seat and the cabin round it.
    seat: Seat,
    /// The hall of the habitat.
    hall: Room,
    /// The two poles of the low-pass of the walls, on each side.
    lows: [[Lag; 2]; 2],
    /// Coefficient of each pole.
    k: f32,
}

impl Rooms {
    /// Builds the rooms for a sample `rate`, the hall in air where sound travels at `sound` metres
    /// per second: the base stands on home, so it is the air of home.
    pub fn new(rate: f32, sound: f32) -> Self {
        Self {
            seat: Seat::new(rate),
            hall: Room::new(rate, &Shape::hall(HALL, STEP.0, sound)),
            lows: [[Lag::default(); 2]; 2],
            k: pole(WALL_POLE, rate),
        }
    }

    /// Returns one side `x` of the open air heard through walls that stand `walls` of the way.
    fn wall(&mut self, side: usize, x: f32, walls: f32) -> f32 {
        let [first, second] = &mut self.lows[side];
        let low = second.to(first.to(x, self.k), self.k);
        x * (1.0 - walls) + low * WALL.0 * walls
    }

    /// Renders one frame of the beds of the open `air` and of the `ships`, heard from `place`, with
    /// the reflections of the room round the ears of them and of what the one-shot sounds `sent` it.
    pub fn frame(
        &mut self,
        (air, ships): ([f32; 2], [f32; 2]),
        sent: f32,
        place: Place,
    ) -> [f32; 2] {
        let ships = self
            .seat
            .frame(ships, sent * (1.0 - place.indoors), place.cabin);
        let walls = place.walls();
        let heard = [0, 1].map(|side| self.wall(side, air[side] + ships[side], walls));
        let bed = 0.5 * (heard[0] + heard[1]);
        let echo = self.hall.frame((bed + sent) * place.indoors);
        [heard[0] + echo[0], heard[1] + echo[1]]
    }
}
