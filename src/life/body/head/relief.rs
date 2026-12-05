//! The relief of a face: the masses that model a skull past the plain wedge of its kin. A head reads
//! as several masses blended smoothly (Inigo Quilez, <https://iquilezles.org/articles/raymarchingdf>):
//! the vault of the cranium, a brow ridge over the eye, cheekbones that widen the skull behind the
//! eye, a lower jaw with a marked angle under the ear, a muzzle whose section runs from round to
//! square, and nostrils that swell its tip. A predator has broad cheekbones, a heavy brow and a deep
//! jaw with a sharp angle; a grazer a smoother, rounder face. The dice of the species vary each.

use super::face::vary;
use super::mouth::beaked;
use super::shape::{Nose, Shape};
use super::tune::{
    BROW, FLARE, GONION, JOWL, POWER_RANGE, RELIEF_VARY, SQUARE, SQUARE_VARY, VAULT, ZYGOMA,
};
use crate::life::Guild;

/// The relief of one face.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Relief {
    /// Height of the brow ridge over the line of the forehead, in half heights of the head.
    pub brow: f32,
    /// Height of the vault of the cranium over the line of the crown, in half heights of the head.
    pub vault: f32,
    /// How square the section of the tip of the muzzle is: 2 is round.
    pub square: f32,
    /// Share of the head behind the hinge over which the jaw rises from its angle to the throat:
    /// the smaller, the sharper the angle.
    pub gonion: f32,
    /// Power of the curve the lower outline of the jaw follows from the chin down to its angle:
    /// under 1 it deepens early, the deep plate of the jaw under the cheek muscle.
    pub jowl: f32,
    /// Share by which the nostrils widen the tip of the muzzle.
    pub flare: f32,
    /// Share by which the cheekbones stand out of the muzzle and the nape.
    pub zygoma: f32,
}

/// Returns 0 for a hunter or an ambusher, 1 for a grazer or a browser and 2 for any other eater:
/// the column of a tuning by diet.
fn diet(guild: Guild) -> usize {
    match guild {
        Guild::Hunter | Guild::Ambusher => 0,
        Guild::Grazer | Guild::Browser => 1,
        _ => 2,
    }
}

impl Relief {
    /// Returns the relief of the head numbered `code` of the kin of skull `shape`, on a species
    /// that eats as `guild`. A beak or a bill has no nostrils that swell.
    pub fn read(code: f32, guild: Guild, shape: &Shape) -> Self {
        let d = diet(guild);
        let fleshy = shape.nose != Nose::Bill && !beaked(guild);
        let square = shape.power + SQUARE[d] + SQUARE_VARY * (vary(code, 9, 1.0) - 1.0);
        Self {
            brow: BROW[d] * vary(code, 7, RELIEF_VARY),
            vault: VAULT[d] * vary(code, 8, RELIEF_VARY),
            square: square.clamp(POWER_RANGE.0, POWER_RANGE.1),
            gonion: GONION[d] * vary(code, 10, RELIEF_VARY),
            jowl: JOWL[d],
            flare: FLARE[d] * vary(code, 11, RELIEF_VARY) * f32::from(u8::from(fleshy)),
            zygoma: ZYGOMA[d] * vary(code, 12, RELIEF_VARY),
        }
    }
}
