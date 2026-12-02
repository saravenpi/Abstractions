//! Fur: shells of the skin of a furred part, each a copy of it pushed out along the lie of the coat.
//! The fur texture cuts each shell into clumps, fewer the further out, so the outline of the animal is
//! broken and its coat has depth. A shell hangs on the corners of its part and moves with it.

use bevy::math::Vec3;

use super::Look;
use super::coat::FROST;
use super::math::ease;
use super::sheet::Skin;
use super::tune::{
    CLUMPS, CROWD, DROOP, FUR, FUR_COLD, FUR_GIRTH, FUR_TOP, LAYERS, LEAN, MANE, SHELLS,
};
use crate::life::body::{Part, PartKind, ShapeKind};
use crate::universe::hash::child;

/// Hide coordinate down the fur texture of what is not fur on a furred part: teeth, lips and lids.
pub const PLAIN: f32 = 1.0 - 0.5 / LAYERS as f32;

/// Returns a number from 0 to 1 for `key` and `salt`.
fn dice(salt: u64, key: u64) -> f32 {
    (child(salt, key) >> 40) as f32 / (1u64 << 24) as f32
}

/// Returns the hide coordinate down the fur texture of a shell at `height`, from 0 at the skin to 1
/// at the tip of the longest strand.
pub fn layer(height: f32) -> f32 {
    (0.5 + height.clamp(0.0, 1.0) * (LAYERS - 2) as f32) / LAYERS as f32
}

/// Returns how high the fur stands at `u` across the fur texture, from 0 between two clumps to 1 at
/// the middle of the tallest clump. The same after every whole repeat.
pub fn strand(u: f32) -> f32 {
    let x = u.rem_euclid(1.0) * CLUMPS as f32;
    let clump = x.floor().min(CLUMPS as f32 - 1.0);
    let tall = 0.45 + 0.55 * dice(0xF0, clump as u64);
    let across = 2.0 * (x - clump) - 1.0;
    tall * (1.0 - across * across).max(0.0).sqrt()
}

/// Returns the length in metres of the fur of `part` of the species of `look`: longest on the trunk,
/// short on the face and the shanks, longer on a species that stands frost.
fn length(look: &Look, part: &Part) -> f32 {
    let species = look.species;
    let cold = match species.tolerance.cold < FROST {
        true => FUR_COLD,
        false => 1.0,
    };
    let trim = match part.kind {
        PartKind::Thigh => 0.8,
        PartKind::Head => 0.25,
        PartKind::Shin => 0.45,
        PartKind::Foot | PartKind::Jaw | PartKind::Antenna | PartKind::Tentacle => 0.3,
        _ => 1.0,
    };
    let thick = 0.5 * part.size.x.min(part.size.z);
    (FUR * species.body.length.max(0.05).sqrt() * cold * trim).min(FUR_GIRTH * thick)
}

/// Returns how many times as long the fur of `part` is where the surface faces `lift` up: a mane on
/// the neck, a crest along the back or a skirt under the belly, drawn once for the species of `look`.
fn ruff(look: &Look, part: &Part, lift: f32) -> f32 {
    let dice = look.roll(0x3A9E);
    let grown = |share: f32| 1.0 + (MANE - 1.0) * share;
    match part.kind {
        PartKind::Neck if dice < 0.3 => MANE,
        PartKind::Torso | PartKind::Neck | PartKind::Tail if (0.3..0.55).contains(&dice) => {
            grown(ease((lift - 0.5) / 0.4))
        }
        PartKind::Torso | PartKind::Pelvis if (0.55..0.75).contains(&dice) => {
            grown(ease((-lift - 0.2) / 0.5))
        }
        _ => 1.0,
    }
}

/// Returns the number of shells of `part` of the species of `look`.
fn shells(look: &Look, part: &Part) -> usize {
    let trunk = matches!(
        part.kind,
        PartKind::Torso | PartKind::Pelvis | PartKind::Neck | PartKind::Head | PartKind::Tail
    );
    let crowd = look.species.body.parts.len() > CROWD;
    SHELLS - usize::from(!trunk) - usize::from(crowd)
}

/// Adds a copy of the first `size.0` corners and `size.1` corner numbers of `skin`, each corner moved
/// by `offset` of its normal and given the hide coordinate `v` down the fur texture.
fn shell(skin: &mut Skin, size: (usize, usize), v: f32, offset: impl Fn(Vec3) -> Vec3) {
    let base = skin.points.len() as u32;
    for corner in 0..size.0 {
        let normal = skin.normals[corner];
        skin.points.push(skin.points[corner] + offset(normal));
        skin.normals.push(normal);
        skin.tangents.push(skin.tangents[corner]);
        skin.uvs.push([skin.uvs[corner][0], v]);
        skin.colours.push(skin.colours[corner]);
    }
    for corner in 0..size.1 {
        skin.corners.push(skin.corners[corner] + base);
    }
}

/// Grows the fur of `part` of the species of `look` on `skin`, a single tube: the tube becomes the
/// skin under the coat and each shell a copy of it further out, leaning along the part and down, away
/// from `up`, the up of the body in the frame of the part. Every ring is shifted across the texture
/// by its own amount, so the clumps do not line up along the part.
pub fn grow(skin: &mut Skin, look: &Look, part: &Part, up: Vec3) {
    let size = (skin.points.len(), skin.corners.len());
    let (long, shells) = (length(look, part), shells(look, part));
    let along = match part.shape {
        ShapeKind::Taper => Vec3::NEG_Y,
        _ => Vec3::Z,
    };
    let lie = (along - up * DROOP).normalize_or(along);
    for uv in &mut skin.uvs {
        *uv = [uv[0] + dice(0x5F7, u64::from(uv[1].to_bits())), layer(0.0)];
    }
    for number in 1..=shells {
        let share = number as f32 / shells as f32;
        let offset = |normal: Vec3| {
            let lean = (normal + lie * (LEAN * share)).normalize_or(normal);
            lean * (long * share * ruff(look, part, normal.dot(up)))
        };
        shell(skin, size, layer(FUR_TOP * share), offset);
    }
    skin.furred = skin.points.len();
}
