//! The backpack on the back of the torso: a hide sack with a flap, on a pad and a harness.
//!
//! Everything is in the frame of the torso. The sack starts [`FRONT`] behind the spine: behind the
//! bare back plate and its roll, and behind the back plate of a chestplate, which ends 3 mm before
//! it. The pad under it fills the gap to a bare back and is buried in a chestplate. The straps are
//! thick enough to stand proud of a breastplate. Nothing reaches past the flanks, where the fabric
//! of the wingsuit takes root, so the wings never cross it.

use bevy::prelude::*;

use super::tones::{Tones, soup};
use crate::avatar::tune::SHADE;
use crate::craft::matter::Bag;
use crate::skin::{Detail, Disc, Plate, Rgb, Soup, discs};

/// How far behind the spine the sack starts, in meters.
pub const FRONT: f32 = 0.143;

/// Height of the middle of the sack above the waist joint, in meters.
const MID: f32 = 0.235;

/// Half the distance between the two shoulder straps, in meters: inside the flanks.
const STRAPS: f32 = 0.118;

/// sRGB colours of the hide, its seams and the dark harness.
const HIDE: Tones = Tones {
    face: [0.42, 0.27, 0.15],
    edge: [0.52, 0.36, 0.22],
    trim: [0.2, 0.13, 0.08],
};

/// sRGB colour of the bedroll.
const ROLL: Rgb = [0.56, 0.44, 0.3];

/// Returns the half width, the half height and the depth of the sack of `bag`, in meters.
fn size(bag: Bag) -> [f32; 3] {
    match bag {
        Bag::Satchel => [0.115, 0.09, 0.07],
        Bag::Rucksack => [0.125, 0.11, 0.1],
        Bag::Expedition => [0.135, 0.125, 0.13],
    }
}

/// Returns the pad on the back, the sack, its flap and the buckle that closes it.
fn sack([w, h, d]: [f32; 3]) -> [Plate; 4] {
    let lid = FRONT + d + 0.004;
    [
        HIDE.strip([0.0, MID, FRONT - 0.0115], [0.07, 0.07, 0.0135]),
        HIDE.plate([0.0, MID, FRONT + d * 0.5], [w, h, d * 0.5]),
        HIDE.strip([0.0, MID + h * 0.5, lid], [w * 0.92, h * 0.45, 0.006]),
        Plate::new(
            [0.0, MID + h * 0.05, lid + 0.008],
            [0.014, 0.014, 0.004],
            [SHADE; 2],
        )
        .cut(0.002),
    ]
}

/// Returns the harness: on each side a strap down the chest, over the shoulder and down to the
/// sack, and one strap across the chest under the breastplate.
fn harness() -> [Plate; 7] {
    let side = |sign: f32| {
        [
            HIDE.strip([sign * STRAPS, 0.3, -0.131], [0.014, 0.1, 0.019]),
            HIDE.strip([sign * STRAPS, 0.407, 0.0], [0.014, 0.011, 0.146]),
            HIDE.strip([sign * STRAPS, 0.34, 0.137], [0.014, 0.075, 0.009]),
        ]
    };
    let ([a, b, c], [d, e, f]) = (side(-1.0), side(1.0));
    let chest = HIDE.strip([0.0, 0.2, -0.132], [STRAPS, 0.01, 0.018]);
    [a, b, c, d, e, f, chest]
}

/// Returns the bedroll strapped on top of a sack of half width `w` and half height `h`, `d` deep.
fn bedroll([w, h, d]: [f32; 3]) -> [Disc; 3] {
    let at = |x: f32| [x, MID + h + 0.032, FRONT + d * 0.5];
    [
        Disc::new(at(0.0), Vec3::X, [0.034, w * 0.95], ROLL),
        Disc::new(at(w * 0.5), Vec3::X, [0.037, 0.008], HIDE.trim),
        Disc::new(at(-w * 0.5), Vec3::X, [0.037, 0.008], HIDE.trim),
    ]
}

/// Builds the backpack `bag` in the frame of the torso. A satchel is the sack on its harness, a
/// rucksack carries a bedroll on top, and an expedition pack a pouch on its back as well.
pub fn bag(bag: Bag) -> Soup {
    let [w, h, d] = size(bag);
    let mut all = soup(&sack([w, h, d]));
    all.extend(&soup(&harness()), (Vec3::ZERO, Quat::IDENTITY));
    if bag != Bag::Satchel {
        discs(&mut all, &bedroll([w, h, d]), Detail::Near);
    }
    if bag == Bag::Expedition {
        let pouch = HIDE.plate(
            [0.0, MID - h * 0.45, FRONT + d + 0.02],
            [w * 0.6, h * 0.3, 0.022],
        );
        all.extend(&soup(&[pouch]), (Vec3::ZERO, Quat::IDENTITY));
    }
    all
}
