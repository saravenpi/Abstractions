//! Records of the field besides hunting: blows on robots, wounds, impacts, attacks of animals
//! and taken rocks. The server keeps wounds and rocks, relays the rest, and stamps the player.

use serde::{Deserialize, Serialize};

use super::hunt::AnimalKey;
use crate::ids::BodyId;
use crate::log::PlayerId;

/// Result class of a swing: it cut or crushed through the outer layer.
pub const CLEAN: u8 = 0;

/// Result class of a swing: it glanced off.
pub const DEFLECTED: u8 = 1;

/// Result class of a swing: it was stopped by a layer.
pub const STOPPED: u8 = 2;

/// Result class of a swing: it hit nothing.
pub const MISS: u8 = 3;

/// A blow on the robot of a player. Only the victim hears it, and its client decides what the blow
/// does to its robot and tells the result in its records.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Blow {
    /// The player whose robot was hit.
    pub victim: PlayerId,
    /// Contact point in metres from the centre of the victim's body, in axes whose Y is the local up.
    pub at: [f32; 3],
    /// Energy delivered, in joules.
    pub joules: f32,
    /// True when an edge or a point carried it.
    pub cut: bool,
    /// Unit direction the blow travelled, in the same axes.
    pub dir: [f32; 3],
    /// Momentum delivered, in kilogram metres per second.
    pub momentum: f32,
    /// Which kind of blow, as the game numbers them: a slash, a point, a blunt blow, a shot, a
    /// blast, a bite, a claw or spit, 0 to 7. A number the game does not know reads by `cut`.
    /// Added last in 0.14, within protocol 8.
    pub kind: u8,
}

/// A wound on a part of an animal: every client lets it bleed the same way from the same time.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Wound {
    /// Index of the part.
    pub part: u8,
    /// Depth in metres.
    pub depth: f32,
    /// Width in metres.
    pub width: f32,
    /// Which major vessel it opened, 0 for none.
    pub vessel: u8,
    /// Universe time it opened, in seconds.
    pub opened: f64,
    /// True once a spear plugs it.
    pub plugged: bool,
}

/// What a swing or a throw did where it landed, for the sound and the chips.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Impact {
    /// The body it happened on.
    pub body: BodyId,
    /// Where, in metres in the turning frame of the body.
    pub at: [f64; 3],
    /// Energy delivered, in joules.
    pub joules: f32,
    /// True when an edge or a point carried it.
    pub cut: bool,
    /// Class of the outer layer struck, as the game numbers them.
    pub outer: u8,
    /// Class of the tool, as the game numbers them.
    pub tool: u8,
    /// How it went: [`CLEAN`], [`DEFLECTED`], [`STOPPED`] or [`MISS`].
    pub result: u8,
}

/// First number of the attacks only the largest animal of a planet makes, in [`Attack::kind`]: this
/// number is its stomp, the next its charge, the one after its spit. The client that steers the animal
/// tells them, [`Attack::target`] is the player it goes for, and it tells an attack again every second
/// while it lasts, with the same start, so a player who joins sees it.
pub const BOSS_ATTACK: u8 = 16;

/// An attack an animal starts, so that its wind-up, lunge and recovery play in step everywhere.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Attack {
    /// The animal.
    pub animal: AnimalKey,
    /// Which attack, as the game numbers them, or [`BOSS_ATTACK`] and up.
    pub kind: u8,
    /// The player it goes for, or nothing for another animal.
    pub target: Option<PlayerId>,
    /// Universe time it starts, in seconds.
    pub started: f64,
}

/// A piece broken off a rock. The pieces add up, and a rock with nothing left stays gone for
/// everyone. In the list of a world, a record holds all that was taken of its rock.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Rock {
    /// The planet it lay on.
    pub planet: BodyId,
    /// Its id on that planet.
    pub id: u64,
    /// The mass taken, in grams.
    pub grams: u32,
    /// The mass of the whole rock, in grams.
    pub whole: u32,
}

/// Returns true when every number is finite.
pub fn finite(numbers: &[f32]) -> bool {
    numbers.iter().all(|x| x.is_finite())
}

/// Wound with its animal, as the room keeps it.
pub type Opened = (AnimalKey, Wound);
