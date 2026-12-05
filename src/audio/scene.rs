//! The audio scene: the plain numbers every continuous sound follows.

use bevy::prelude::*;

use super::ship::feed::{HULLS, HullSound};
use super::spatial::{Absorb, Air};
use crate::universe::PlanetClass;

/// Seed of the piece played on the title screen, before any world exists.
pub const TITLE_SEED: u64 = 0x00AB_5712_AC71_0115;

/// What the listener's surroundings sound like right now.
///
/// The audio module fills the fields it can read from the world itself every frame while the game
/// is played, `warping` from the instruments of the ship, and `rush`, `boost` and `flutter` from
/// the flight gear, `rain` and `dust` from the weather, and `chirr` from the small life of the
/// effects. The ship module writes `hulls` and `cockpit`.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct AudioScene {
    /// Seed of the planet whose music plays.
    pub planet_seed: u64,
    /// Whether that planet is the home planet, which gets the warm variant of its piece.
    pub home: bool,
    /// The class of that planet: it sets the mood of the piece and what its shore sounds like.
    pub class: PlanetClass,
    /// How much air is left around the listener: 1 on the ground, 0 at the top of the atmosphere.
    pub altitude_fade: f32,
    /// Whether the listener is in space, outside any atmosphere.
    pub in_space: bool,
    /// Whether the ship is in warp.
    pub warping: bool,
    /// Daylight from 0 (night) to 1 (full day).
    pub daylight: f32,
    /// How far the listener's head is under water, from 0 to 1.
    pub submerged: f32,
    /// Wind strength from 0 to 1.
    pub wind: f32,
    /// How close the shoreline is, from 0 (far) to 1 (at the water's edge).
    pub shore: f32,
    /// Where the shoreline is for the listener, from -1 (left) to 1 (right).
    pub shore_side: f32,
    /// How well the air of the planet carries sound: its density at sea level against home, 0
    /// without air and at most 1. The wind, the rain, the dust and the shore are multiplied by it.
    pub air: f32,
    /// How the air around the listener takes the high end with distance: the ships follow it.
    pub absorb: Absorb,
    /// How deep the listener is inside the cloud layer, from 0 (clear air) to 1 (its middle).
    pub cloud_depth: f32,
    /// 1 while the ears are in the ship cabin, seated with the view from the seat, 0 outside,
    /// the chase view included.
    pub cabin: f32,
    /// 1 while the ears are in the habitat of the base, 0 outside.
    pub indoors: f32,
    /// Share of the way from the shut walls of the habitat to the open air its door gives the ears
    /// in it, from 0 with the door shut to 0.7 in the open doorway.
    pub leak: f32,
    /// Rush of the air past the flying body, from 0 (still) to 1 (very fast).
    pub rush: f32,
    /// Push of the boot boosters from 0 to 1.
    pub boost: f32,
    /// Flutter of the wingsuit cloth from 0 to 1.
    pub flutter: f32,
    /// Speed of the air past the flying body from 0 (still) to 1 (very fast), whatever the air:
    /// it sets the pitch of the rush, while `rush` sets how loud it is.
    pub speed: f32,
    /// How hard the air buffets the flying body from 0 to 1, from its dynamic pressure.
    pub buffet: f32,
    /// How hard it rains on the ground and on the hull, from 0 to 1.
    pub rain: f32,
    /// How much dust the wind blows past, from 0 to 1.
    pub dust: f32,
    /// How loud the small life around the listener is, from 0 to 1.
    pub chirr: f32,
    /// What every ship in earshot sounds like: first the ship this machine flies, then the
    /// nearest of the others.
    pub hulls: [HullSound; HULLS],
    /// Whether the world stands still: the game is paused out of a session. Every sound of the
    /// world fades out and holds silent; the music and the interface play on.
    pub paused: bool,
    /// Where the cabin of the ship this machine flies is, in render space, when there is one: its
    /// relays and chimes are heard from there through the hull by ears outside it.
    pub cockpit: Option<Vec3>,
}

impl Default for AudioScene {
    /// The title screen: the title piece at full level, by day, nothing else.
    fn default() -> Self {
        Self {
            planet_seed: TITLE_SEED,
            home: true,
            class: PlanetClass::Island,
            altitude_fade: 1.0,
            in_space: false,
            warping: false,
            daylight: 1.0,
            submerged: 0.0,
            wind: 0.0,
            shore: 0.0,
            shore_side: 0.0,
            air: 1.0,
            absorb: Air::home().absorb,
            cloud_depth: 0.0,
            cabin: 0.0,
            indoors: 0.0,
            leak: 0.0,
            rush: 0.0,
            boost: 0.0,
            flutter: 0.0,
            speed: 0.0,
            buffet: 0.0,
            rain: 0.0,
            dust: 0.0,
            chirr: 0.0,
            hulls: [HullSound::default(); HULLS],
            cockpit: None,
            paused: false,
        }
    }
}

impl AudioScene {
    /// Returns the level of the music from 0 to 1: it follows the air and is silent in space and in warp.
    pub fn music_level(&self) -> f32 {
        if self.in_space || self.warping {
            return 0.0;
        }
        self.altitude_fade.clamp(0.0, 1.0)
    }
}

/// Returns how much air is left at `altitude` metres above sea level under an atmosphere `top`
/// metres high: 1 on the ground and below, 0 at the top and above, thinning faster near the ground.
pub fn altitude_fade(altitude: f32, top: f32) -> f32 {
    let left = 1.0 - (altitude / top.max(1.0)).clamp(0.0, 1.0);
    left * left
}

/// How far the sounds of the world have come up after a load, from 0 under the loading cover to 1
/// once it has lifted. The cover raises it as it fades; the music and the interface ignore it.
#[derive(Resource, Debug, Clone, Copy, PartialEq)]
pub struct Waking(pub f32);

impl Default for Waking {
    /// Full level: no load is under way.
    fn default() -> Self {
        Self(1.0)
    }
}
