//! The lower leg past its bones: a foot under every leg, by the stance of the donor animals, and the
//! joints of an upright leg, each a little wider than the bone under it.
//!
//! Mammals stand in one of three postures: plantigrade on the whole sole (bears), digitigrade on the
//! toes (cats, dogs), unguligrade on the tip of a hoof (deer, horses); Cuyer 1905, "Anatomy for
//! artists" (<https://www.gutenberg.org/files/38315/38315-h/38315-h.htm>), is the anatomy source of
//! the legs these feet end. The pillar foot and the three-toed foot stand for the elephant and the
//! running birds. The shapes are design rules.
//!
//! A foot is a mass on the last bone of its leg, so it costs no part. Its lowest point is level with
//! the tip of that bone, which is the point the motion model plants on the ground: the foot rests on
//! the ground and never under it.

use bevy::math::{Quat, Vec3};

use super::super::{Body, Part, ShapeKind, frames, length};
use super::Mass;
use super::masses::inside;
use super::tune::{
    FETLOCK, FETLOCK_AT, FOOT_LEVEL, FOOT_THIN, HOOF, JOINT, Lobe, PAW, PILLAR, SOLE, TOES,
};

/// The foot a leg ends in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Stance {
    /// No foot: the thin jointed leg of a spider or a centipede ends in its tip.
    Bare,
    /// Plantigrade: the long flat sole of a bear.
    Sole,
    /// Digitigrade: the compact paw of a cat or a wolf.
    Paw,
    /// Unguligrade: the hoof of a deer or a horse.
    Hoof,
    /// The three toes of a running bird or a theropod.
    Toes,
    /// The round pad of an elephant or a rhinoceros.
    Pillar,
}

impl Stance {
    /// Returns the lobes of this foot.
    fn lobes(self) -> &'static [Lobe] {
        match self {
            Self::Bare => &[],
            Self::Sole => &SOLE,
            Self::Paw => &PAW,
            Self::Hoof => &HOOF,
            Self::Toes => &TOES,
            Self::Pillar => &PILLAR,
        }
    }
}

/// Returns the lobe `shape` of a foot under `bone`, part `index`, which rests at `place` in the body
/// frame, no thinner than `thin` metres: an ellipsoid whose lowest point is level with the tip of the
/// bone. Under a bone that leans it is a ball of the same volume under the tip.
fn lobe((bone, index): (&Part, u8), (_, turn): (Vec3, Quat), shape: &Lobe, thin: f32) -> Mass {
    let cannon = (0.5 * bone.size.x.min(bone.size.z) * bone.taper).max(thin);
    let up = turn.inverse() * Vec3::Y;
    let shaped = Vec3::new(shape[0], shape[1], shape[2]) * cannon;
    let (radii, ahead) = match up.y >= FOOT_LEVEL {
        true => (shaped, shape[3] * cannon),
        false => (Vec3::splat(shaped.element_product().cbrt()), 0.0),
    };
    let radii = radii.max(Vec3::splat(thin));
    let tip = Vec3::NEG_Y * bone.size.y;
    let fore = turn.inverse() * Vec3::NEG_Z;
    Mass {
        part: index,
        at: tip + up * (radii * up).length() + fore * ahead,
        radii,
        foot: true,
    }
}

/// Adds the foot `stance` under the last bone of every leg of `body` that the hide draws.
pub fn feet(body: &Body, stance: Stance, out: &mut Vec<Mass>) {
    let at = frames(&body.parts);
    let thin = FOOT_THIN * length(&body.parts);
    for leg in &body.legs {
        let Some(&last) = leg.bones.last() else {
            continue;
        };
        let bone = &body.parts[usize::from(last)];
        if bone.shape != ShapeKind::Taper {
            continue;
        }
        let place = at[usize::from(last)];
        out.extend(
            stance
                .lobes()
                .iter()
                .map(|l| lobe((bone, last), place, l, thin)),
        );
    }
}

/// Adds the joints of every three-bone leg of `body`: an elbow or a knee at the end of its first bone,
/// a hock at the end of its second, each [`JOINT`] times as wide as the bone under it, and a fetlock
/// low on its cannon.
pub fn joints(body: &Body, out: &mut Vec<Mass>) {
    let part = |i: u8| body.parts[usize::from(i)];
    for leg in body.legs.iter().filter(|l| l.bones.len() == 3) {
        for pair in leg.bones.windows(2) {
            let (upper, lower) = (part(pair[0]), part(pair[1]));
            let radii = 0.5 * JOINT * Vec3::new(lower.size.x, lower.size.z, lower.size.z);
            let end = Vec3::NEG_Y * upper.size.y;
            out.push(inside(&upper, pair[0], end, radii));
        }
        let cannon = part(leg.bones[2]);
        let radius = 0.5 * FETLOCK * cannon.taper * cannon.size.x.min(cannon.size.z);
        let at = Vec3::NEG_Y * FETLOCK_AT * cannon.size.y;
        out.push(inside(&cannon, leg.bones[2], at, Vec3::splat(radius)));
    }
}
